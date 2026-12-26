//! Guest threads, one at a time.
//!
//! Each guest thread runs its recompiled code on a host thread of its own,
//! since every guest function is a native function with its frames on the
//! host stack. Only one of them runs at any moment: a thread holds the turn
//! until it blocks as Windows would (`WaitForSingleObject`,
//! `WaitForMultipleObjects`, `Sleep`, a taken critical section) or yields
//! (`Sleep(0)`, and the main thread once per `PeekMessage`), and then hands
//! it to the next thread that can go on, in turn. So the game's own code
//! never runs in parallel with itself, as on a single-core machine of 1999,
//! and the runtime's state needs no locks.
//!
//! Every thread has its own registers, guest stack, thread block (`fs`) and
//! thread-local storage; guest memory and the runtime's state are shared.
//! Events, semaphores, mutexes, critical sections and thread handles are real,
//! so waits mean what they mean on Windows.
//!
//! Dungeon Keeper 2 needs this: its engine runs an event thread at start-up,
//! and QMIXER.DLL mixes sound on a thread of its own.

use super::table;
use crate::cpu::{Cpu, GuestFn};
use std::cell::Cell;
use std::collections::HashMap;
use std::mem::ManuallyDrop;
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

const WAIT_OBJECT_0: u32 = 0;
const WAIT_TIMEOUT: u32 = 0x102;
const INFINITE: u32 = u32::MAX;
const STILL_ACTIVE: u32 = 0x103;
const CREATE_SUSPENDED: u32 = 4;
const ERROR_INVALID_PARAMETER: u32 = 87;
/// GetCurrentThread's pseudo handle.
const CURRENT_THREAD: u32 = 0xffff_fffe;
const MAIN: u32 = 1;
/// A guest thread's stack. The game asks for the default, 1 MB.
const GUEST_STACK: u32 = 1 << 20;
/// A host thread's stack: recompiled code nests deeply.
const HOST_STACK: usize = 256 << 20;

enum Object {
    Event { manual: bool, signaled: bool },
    Semaphore { count: u32, max: u32 },
    Mutex { owner: u32, count: u32 },
    Thread { id: u32, exit: Option<u32> },
}

#[derive(Clone)]
enum Wait {
    /// Runnable.
    Not,
    /// For any or all of these handles, until a time if one is given.
    Objects { handles: Vec<u32>, all: bool, until: Option<Instant> },
    /// For the critical section at this guest address to be free.
    Section(u32),
    /// Created suspended, or finished: never runs again until resumed.
    Never,
}

struct Thread {
    id: u32,
    wait: Wait,
    /// SuspendThread's count, which ResumeThread lowers: the thread runs only at 0.
    /// Discworld Noir's file-read thread suspends itself when it has nothing to do,
    /// and the main thread resumes it with work.
    suspended: u32,
    /// Thread-local storage, by TlsAlloc's index.
    tls: Vec<u32>,
}

struct Scheduler {
    /// The thread whose turn it is.
    current: u32,
    threads: Vec<Thread>,
    objects: HashMap<u32, Object>,
    /// Critical sections by guest address: owner and recursion count.
    sections: HashMap<u32, (u32, u32)>,
    next_id: u32,
    deadlock_reported: bool,
    /// Counts hand-overs of the turn, for the watchdog.
    handoffs: u64,
}

static SCHEDULER: Mutex<Option<Scheduler>> = Mutex::new(None);
static TURN: Condvar = Condvar::new();

thread_local! {
    /// The guest thread this host thread runs.
    static ME: Cell<u32> = const { Cell::new(MAIN) };
}

fn me() -> u32 {
    ME.with(Cell::get)
}

fn lock() -> MutexGuard<'static, Option<Scheduler>> {
    let mut guard = SCHEDULER.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.get_or_insert_with(|| Scheduler {
        current: MAIN,
        threads: vec![Thread { id: MAIN, wait: Wait::Not, suspended: 0, tls: Vec::new() }],
        objects: HashMap::new(),
        sections: HashMap::new(),
        next_id: MAIN + 1,
        deadlock_reported: false,
        handoffs: 0,
    });
    guard
}

/// Raised every time slice while the game has more than one thread. Loops
/// poll it at their backward jumps (`Cpu::poll`), so a thread that busy-waits
/// gives the turn away, as Windows would preempt it. QMIXER.DLL measures the
/// processor's speed this way: a thread counts in a loop while the main thread
/// waits a second for it.
pub static SLICE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Windows 98 gave a thread about 20 ms; less keeps the sound mixer fed.
const TIME_SLICE: Duration = Duration::from_millis(10);

/// A loop saw the slice end: lets the other threads have their turn.
#[cold]
#[inline(never)]
pub fn slice_over() {
    SLICE.store(false, std::sync::atomic::Ordering::Relaxed);
    yield_now();
}

fn start_slicer() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let _ = std::thread::Builder::new().name("time slices".into()).spawn(|| loop {
            std::thread::sleep(TIME_SLICE);
            SLICE.store(true, std::sync::atomic::Ordering::Relaxed);
        });
    });
}

/// Guest memory, for the watchdog to read a stack.
static MEMORY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The values on the guest stack, from where the game last called the
/// runtime, that point into code: a rough call stack, as the script's
/// `stack` step gives. Code is the program's (from 0x401000) and its DLLs'.
fn stack_codes() -> String {
    let memory = MEMORY.load(std::sync::atomic::Ordering::Relaxed) as *const u8;
    let esp = crate::sys::LAST_STACK.load(std::sync::atomic::Ordering::Relaxed);
    if memory.is_null() || esp == 0 {
        return String::new();
    }
    let looks_like_code = |value: u32| (0x40_1000..0x80_0000).contains(&value) || (0x1000_0000..0x1200_0000).contains(&value);
    let mut found = Vec::new();
    for index in 0..512u32 {
        let at = esp.wrapping_add(index * 4) as usize;
        let value = unsafe { std::ptr::read_unaligned(memory.add(at) as *const u32) };
        if looks_like_code(value) {
            found.push(format!("{value:#x}"));
            if found.len() == 16 {
                break;
            }
        }
    }
    found.join(" ")
}

/// Reports a thread that keeps the turn for 5 seconds without waiting: on
/// Windows it would have been preempted, here every other thread stands
/// still. Says where it last called the runtime, to find its loop.
fn start_watchdog() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let _ = std::thread::Builder::new().name("thread watchdog".into()).spawn(|| {
            const PERIOD: Duration = Duration::from_secs(5);
            let mut last = u64::MAX;
            loop {
                std::thread::sleep(PERIOD);
                let guard = lock();
                let scheduler = guard.as_ref().unwrap();
                if scheduler.handoffs == last && scheduler.threads.len() > 1 {
                    println!("threads: thread {} has kept the turn for {} s; it last called the runtime from {:#x}; code addresses on its stack: {}", scheduler.current, PERIOD.as_secs(), crate::sys::last_caller(), stack_codes());
                }
                last = scheduler.handoffs;
            }
        });
    });
}

/// The guest thread this host thread runs, 1 for the game's first.
pub fn current() -> u32 {
    me()
}

/// Whether this host thread runs the game's first thread, the one that owns
/// the window, the script and the graphics context.
pub fn is_main() -> bool {
    me() == MAIN
}

impl Scheduler {
    fn thread(&mut self, id: u32) -> &mut Thread {
        self.threads.iter_mut().find(|thread| thread.id == id).expect("a known thread")
    }

    fn signaled(&self, handle: u32, by: u32) -> bool {
        match self.objects.get(&handle) {
            Some(Object::Event { signaled, .. }) => *signaled,
            Some(Object::Semaphore { count, .. }) => *count > 0,
            Some(Object::Mutex { owner, .. }) => *owner == 0 || *owner == by,
            Some(Object::Thread { exit, .. }) => exit.is_some(),
            // Files, processes and anything else count as signaled, as the
            // runtime always answered before threads.
            None => true,
        }
    }

    /// Takes what a satisfied wait takes: an auto-reset event's signal, a
    /// semaphore's count, a mutex's ownership.
    fn consume(&mut self, handle: u32, by: u32) {
        match self.objects.get_mut(&handle) {
            Some(Object::Event { manual: false, signaled }) => *signaled = false,
            Some(Object::Semaphore { count, .. }) => *count -= 1,
            Some(Object::Mutex { owner, count }) => {
                *owner = by;
                *count += 1;
            }
            _ => {}
        }
    }

    fn section_free(&self, address: u32, by: u32) -> bool {
        self.sections.get(&address).is_none_or(|(owner, _)| *owner == 0 || *owner == by)
    }

    fn ready(&self, thread: &Thread, now: Instant) -> bool {
        if thread.suspended > 0 {
            return false;
        }
        match &thread.wait {
            Wait::Not => true,
            Wait::Never => false,
            Wait::Section(address) => self.section_free(*address, thread.id),
            Wait::Objects { handles, all, until } => {
                let met = if *all {
                    handles.iter().all(|handle| self.signaled(*handle, thread.id))
                } else {
                    handles.iter().any(|handle| self.signaled(*handle, thread.id))
                };
                met || until.is_some_and(|until| now >= until)
            }
        }
    }

    /// The next thread after `after` that can go on, `after` itself last.
    fn next(&self, after: u32) -> Option<u32> {
        let now = Instant::now();
        let start = self.threads.iter().position(|thread| thread.id == after).unwrap_or(0);
        (1..=self.threads.len()).map(|step| &self.threads[(start + step) % self.threads.len()]).find(|thread| self.ready(thread, now)).map(|thread| thread.id)
    }

    /// SuspendThread: raises the thread's count, and gives the count before.
    fn suspend(&mut self, id: u32) -> u32 {
        let thread = self.thread(id);
        thread.suspended += 1;
        thread.suspended - 1
    }

    /// ResumeThread: starts a thread created suspended, or lowers its count; gives
    /// the count before (0 for a thread that wasn't suspended).
    fn resume(&mut self, id: u32) -> u32 {
        let finished = self.objects.values().any(|object| matches!(object, Object::Thread { id: other, exit: Some(_) } if *other == id));
        let thread = self.thread(id);
        if matches!(thread.wait, Wait::Never) && !finished {
            thread.wait = Wait::Not;
            return 1;
        }
        let before = thread.suspended;
        thread.suspended = before.saturating_sub(1);
        before
    }

    fn earliest_deadline(&self) -> Option<Instant> {
        self.threads.iter().filter_map(|thread| match &thread.wait {
            Wait::Objects { until, .. } => *until,
            _ => None,
        }).min()
    }
}

/// Hands the turn on until it comes back to this thread with its wait met.
/// Returns false when no thread can ever go on again (a deadlock): the wait
/// then ends as if it timed out, and the log says so once.
fn take_turns(mut guard: MutexGuard<'static, Option<Scheduler>>, me: u32) -> (MutexGuard<'static, Option<Scheduler>>, bool) {
    // The others go first only when this thread gives up the turn; once it
    // has the turn back with its wait met, it goes on. (Otherwise a thread
    // that busy-waits got the turn straight back from a thread whose wait had
    // just timed out, again and again.)
    let mut handing_on = true;
    loop {
        let scheduler = guard.as_mut().unwrap();
        if !handing_on {
            let now = Instant::now();
            let thread = scheduler.threads.iter().find(|thread| thread.id == me).expect("a known thread");
            if scheduler.ready(thread, now) {
                return (guard, true);
            }
        }
        handing_on = false;
        match scheduler.next(me) {
            Some(next) if next == me => return (guard, true),
            Some(next) => {
                scheduler.current = next;
                scheduler.handoffs += 1;
                TURN.notify_all();
                while guard.as_ref().unwrap().current != me {
                    guard = TURN.wait(guard).unwrap_or_else(|poisoned| poisoned.into_inner());
                    // The thread that has the turn may want to draw (video.rs).
                    super::video::gl_give();
                }
            }
            None => match scheduler.earliest_deadline() {
                Some(deadline) => {
                    let pause = deadline.saturating_duration_since(Instant::now());
                    drop(guard);
                    std::thread::sleep(pause);
                    guard = lock();
                }
                None => {
                    if !scheduler.deadlock_reported {
                        scheduler.deadlock_reported = true;
                        println!("threads: every thread waits for ever; thread {me}'s wait ends as a timeout");
                    }
                    return (guard, false);
                }
            },
        }
    }
}

/// Waits for handles as WaitForMultipleObjects does: the index of the
/// handle that ended the wait (of the first, with `all`), or WAIT_TIMEOUT.
fn wait_for(handles: Vec<u32>, all: bool, milliseconds: u32) -> u32 {
    let me = me();
    let until = (milliseconds != INFINITE).then(|| Instant::now() + Duration::from_millis(milliseconds as u64));
    let mut guard = lock();
    let scheduler = guard.as_mut().unwrap();
    scheduler.thread(me).wait = Wait::Objects { handles: handles.clone(), all, until };
    let (mut guard, met) = take_turns(guard, me);
    let scheduler = guard.as_mut().unwrap();
    scheduler.thread(me).wait = Wait::Not;
    if !met {
        return WAIT_TIMEOUT;
    }
    if all {
        if handles.iter().all(|handle| scheduler.signaled(*handle, me)) {
            for handle in &handles {
                scheduler.consume(*handle, me);
            }
            return WAIT_OBJECT_0;
        }
        return WAIT_TIMEOUT;
    }
    match handles.iter().position(|handle| scheduler.signaled(*handle, me)) {
        Some(index) => {
            scheduler.consume(handles[index], me);
            WAIT_OBJECT_0 + index as u32
        }
        None => WAIT_TIMEOUT,
    }
}

/// Wakes the threads that wait for their turn, for the one that has the OpenGL context.
pub fn wake_waiting() {
    TURN.notify_all();
}

/// Lets every other thread that can go on run until it blocks. Cheap when
/// the game has only one thread.
pub fn yield_now() {
    let guard = lock();
    if guard.as_ref().unwrap().threads.len() == 1 {
        return;
    }
    let _ = take_turns(guard, me());
}

/// Sleep: a wait for nothing, with a deadline. The time spent counts for
/// the script's `fps` step, as before threads.
fn sleep(cpu: &mut Cpu, milliseconds: u32) {
    let started = Instant::now();
    let single = lock().as_ref().unwrap().threads.len() == 1;
    if single {
        std::thread::sleep(Duration::from_millis(milliseconds as u64));
    } else if milliseconds == 0 {
        yield_now();
    } else {
        wait_for(Vec::new(), false, milliseconds);
    }
    cpu.host.waited += started.elapsed().as_secs_f64();
}

/// Passes the turn on for good, when a thread's code has returned or called
/// ExitThread.
fn finish(code: u32) {
    let me = me();
    let mut guard = lock();
    let scheduler = guard.as_mut().unwrap();
    scheduler.thread(me).wait = Wait::Never;
    for object in scheduler.objects.values_mut() {
        if let Object::Thread { id, exit } = object {
            if *id == me {
                *exit = Some(code);
            }
        }
    }
    // Mutexes it held are abandoned, and free again.
    for object in scheduler.objects.values_mut() {
        if let Object::Mutex { owner, count } = object {
            if *owner == me {
                (*owner, *count) = (0, 0);
            }
        }
    }
    let _ = take_turns(guard, me);
}

/// Lets a host thread carry its guest thread's Cpu: only one of them runs
/// at a time, so the shared parts are never used at once.
pub(crate) struct Carried(pub(crate) ManuallyDrop<Cpu>);
unsafe impl Send for Carried {}

/// A Cpu for another host thread that shares this one's guest memory, code
/// and runtime state, with cleared registers, the given stack and thread
/// block. The x87 control word is carried over. Never drop it: the runtime
/// state belongs to `cpu` (wrap it in `Carried`).
pub(crate) fn sibling(cpu: &mut Cpu, esp: u32, fs_base: u32) -> Cpu {
    Cpu {
        eax: 0, ecx: 0, edx: 0, ebx: 0, esp, ebp: 0, esi: 0, edi: 0,
        cf: false, zf: false, sf: false, of: false, df: false, parity: 1,
        fs_base,
        st: [0.0; 8], top: 0, c0: false, c1: false, c2: false, c3: false, fpu_control: cpu.fpu_control,
        memory: cpu.memory,
        functions: cpu.functions.clone(),
        imports: cpu.imports.clone(),
        // The same runtime state: never dropped by this Cpu (ManuallyDrop).
        host: unsafe { Box::from_raw(&mut *cpu.host as *mut super::State) },
        trace: cpu.trace,
        trace_filter: cpu.trace_filter.clone(),
        watched: cpu.watched.clone(),
        watch_counts: HashMap::new(),
        profiling: false,
        hits: HashMap::new(),
        error_function: cpu.error_function,
    }
}

fn create_thread(cpu: &mut Cpu) -> u32 {
    let (start, parameter, flags, id_out) = (cpu.arg(2), cpu.arg(3), cpu.arg(4), cpu.arg(5));
    let handle = cpu.host.handle();
    let id = {
        let mut guard = lock();
        let scheduler = guard.as_mut().unwrap();
        let id = scheduler.next_id;
        scheduler.next_id += 1;
        let wait = if flags & CREATE_SUSPENDED != 0 { Wait::Never } else { Wait::Not };
        scheduler.threads.push(Thread { id, wait, suspended: 0, tls: Vec::new() });
        scheduler.objects.insert(handle, Object::Thread { id, exit: None });
        id
    };
    if id_out != 0 {
        cpu.w32(id_out, id);
    }
    // Its stack, and a thread block as the loader makes the first one.
    let stack = cpu.allocate(GUEST_STACK);
    let block = cpu.allocate(0x1000);
    cpu.fill(block, 0x1000, 0);
    cpu.w32(block, 0xffff_ffff); // No exception handlers yet.
    cpu.w32(block + 4, stack + GUEST_STACK);
    cpu.w32(block + 8, stack);
    cpu.w32(block + 0x18, block);
    cpu.w32(block + 0x24, id);
    let mut child = sibling(cpu, stack + GUEST_STACK - 0x100, block);
    // A new thread starts with Windows' default control word.
    child.fpu_control = 0x27f;
    let carried = Carried(ManuallyDrop::new(child));
    if cpu.trace {
        println!("  thread {id} starts at {start:#x} with {parameter:#x}");
    }
    MEMORY.store(cpu.memory as usize, std::sync::atomic::Ordering::Relaxed);
    start_watchdog();
    start_slicer();
    let spawned = std::thread::Builder::new().name(format!("guest thread {id}")).stack_size(HOST_STACK).spawn(move || {
        let carried = carried;
        let mut cpu = carried.0;
        ME.with(|cell| cell.set(id));
        super::video::gl_not_here();
        let mut guard = lock();
        while guard.as_ref().unwrap().current != id {
            guard = TURN.wait(guard).unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        drop(guard);
        // An error on any thread ends the game, as one on the first does
        // (the panic hook has logged and shown it). Otherwise this thread
        // died with the turn and every other thread waited for it for ever.
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| super::call_guest(&mut cpu, start, &[parameter])));
        match ran {
            Ok(code) => finish(code),
            Err(_) => std::process::exit(1),
        }
    });
    if spawned.is_err() {
        return 0;
    }
    handle
}

fn thread_of(handle: u32) -> Option<u32> {
    let guard = lock();
    let scheduler = guard.as_ref().unwrap();
    if handle == CURRENT_THREAD {
        return Some(me());
    }
    match scheduler.objects.get(&handle) {
        Some(Object::Thread { id, .. }) => Some(*id),
        _ => None,
    }
}

fn tls_get(index: u32) -> u32 {
    let me = me();
    let mut guard = lock();
    guard.as_mut().unwrap().thread(me).tls.get(index as usize).copied().unwrap_or(0)
}

fn tls_set(index: u32, value: u32) {
    let me = me();
    let mut guard = lock();
    let tls = &mut guard.as_mut().unwrap().thread(me).tls;
    if tls.len() <= index as usize {
        tls.resize(index as usize + 1, 0);
    }
    tls[index as usize] = value;
}

fn enter_section(address: u32) {
    let me = me();
    let mut guard = lock();
    if !guard.as_ref().unwrap().section_free(address, me) {
        guard.as_mut().unwrap().thread(me).wait = Wait::Section(address);
        guard = take_turns(guard, me).0;
        guard.as_mut().unwrap().thread(me).wait = Wait::Not;
    }
    let entry = guard.as_mut().unwrap().sections.entry(address).or_insert((0, 0));
    *entry = (me, entry.1 + 1);
}

fn leave_section(address: u32) {
    let mut guard = lock();
    if let Some(entry) = guard.as_mut().unwrap().sections.get_mut(&address) {
        entry.1 = entry.1.saturating_sub(1);
        if entry.1 == 0 {
            entry.0 = 0;
        }
    }
}

/// Sets an event for the runtime itself, as SetEvent does: DirectInput's
/// notification when new data arrives.
pub fn set_event(handle: u32) {
    with_object(handle, |object| match object {
        Object::Event { signaled, .. } => {
            *signaled = true;
            true
        }
        _ => false,
    });
}

fn add_object(cpu: &mut Cpu, object: Object) -> u32 {
    let handle = cpu.host.handle();
    lock().as_mut().unwrap().objects.insert(handle, object);
    handle
}

/// Runs `change` on the object behind `handle`; false if there is none.
fn with_object(handle: u32, change: impl FnOnce(&mut Object) -> bool) -> u32 {
    let mut guard = lock();
    match guard.as_mut().unwrap().objects.get_mut(&handle) {
        Some(object) => u32::from(change(object)),
        None => 0,
    }
}

pub fn find_kernel32(name: &str) -> Option<GuestFn> {
    table! { name;
        "CreateThread" 6 |cpu| { create_thread(cpu) }
        "ExitThread" 1 |cpu| {
            finish(cpu.arg(0));
            // This host thread never gets the turn again.
            loop { std::thread::park(); }
        }
        "ResumeThread" 1 |cpu| {
            let Some(id) = thread_of(cpu.arg(0)) else { return u32::MAX };
            lock().as_mut().unwrap().resume(id)
        }
        "SuspendThread" 1 |cpu| {
            let Some(id) = thread_of(cpu.arg(0)) else { return u32::MAX };
            let mut guard = lock();
            let before = guard.as_mut().unwrap().suspend(id);
            // A thread that suspends itself waits for its turn to come back resumed.
            if id == me() {
                let _ = take_turns(guard, id);
            }
            before
        }
        "TerminateThread" 2 |cpu| {
            let (handle, code) = (cpu.arg(0), cpu.arg(1));
            let Some(id) = thread_of(handle) else { return 0 };
            let mut guard = lock();
            let scheduler = guard.as_mut().unwrap();
            scheduler.thread(id).wait = Wait::Never;
            for object in scheduler.objects.values_mut() {
                if let Object::Thread { id: other, exit } = object {
                    if *other == id { *exit = Some(code); }
                }
            }
            1
        }
        "GetExitCodeThread" 2 |cpu| {
            let (handle, at) = (cpu.arg(0), cpu.arg(1));
            let guard = lock();
            let code = match guard.as_ref().unwrap().objects.get(&handle) {
                Some(Object::Thread { exit, .. }) => exit.unwrap_or(STILL_ACTIVE),
                _ => STILL_ACTIVE,
            };
            drop(guard);
            cpu.w32(at, code);
            1
        }
        "GetCurrentThreadId" 0 |_cpu| { me() }
        "GetCurrentThread" 0 |_cpu| { CURRENT_THREAD }
        "SetThreadPriority" 2 |_cpu| { 1 }
        "GetThreadPriority" 1 |_cpu| { 0 }

        "TlsAlloc" 0 |cpu| { cpu.host.tls.push(0); cpu.host.tls.len() as u32 - 1 }
        "TlsFree" 1 |_cpu| { 1 }
        // An index TlsAlloc never gave out fails, as on Windows.
        "TlsGetValue" 1 |cpu| {
            let index = cpu.arg(0);
            if index as usize >= cpu.host.tls.len() { cpu.host.last_error = ERROR_INVALID_PARAMETER; return 0; }
            cpu.host.last_error = 0;
            tls_get(index)
        }
        "TlsSetValue" 2 |cpu| {
            let (index, value) = (cpu.arg(0), cpu.arg(1));
            if index as usize >= cpu.host.tls.len() { cpu.host.last_error = ERROR_INVALID_PARAMETER; return 0; }
            tls_set(index, value);
            1
        }

        "CreateEventA" 4 |cpu| {
            let (manual, initial) = (cpu.arg(1) != 0, cpu.arg(2) != 0);
            cpu.host.last_error = 0;
            add_object(cpu, Object::Event { manual, signaled: initial })
        }
        "SetEvent" 1 |cpu| { with_object(cpu.arg(0), |object| match object { Object::Event { signaled, .. } => { *signaled = true; true } _ => false }) }
        "ResetEvent" 1 |cpu| { with_object(cpu.arg(0), |object| match object { Object::Event { signaled, .. } => { *signaled = false; true } _ => false }) }
        // Wakes what waits now: here, the event stays set until a waiter
        // takes it (auto-reset) or the next ResetEvent (manual).
        "PulseEvent" 1 |cpu| { with_object(cpu.arg(0), |object| match object { Object::Event { signaled, .. } => { *signaled = true; true } _ => false }) }
        "CreateSemaphoreA" 4 |cpu| {
            let (count, max) = (cpu.arg(1), cpu.arg(2));
            cpu.host.last_error = 0;
            add_object(cpu, Object::Semaphore { count, max })
        }
        "ReleaseSemaphore" 3 |cpu| {
            let (handle, add, previous) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
            let mut before = 0;
            let done = with_object(handle, |object| match object {
                Object::Semaphore { count, max } if *count + add <= *max => { before = *count; *count += add; true }
                _ => false,
            });
            if previous != 0 { cpu.w32(previous, before); }
            done
        }
        "CreateMutexA" 3 |cpu| {
            let owned = cpu.arg(1) != 0;
            cpu.host.last_error = 0;
            let owner = if owned { me() } else { 0 };
            add_object(cpu, Object::Mutex { owner, count: u32::from(owned) })
        }
        "ReleaseMutex" 1 |cpu| {
            let me = me();
            with_object(cpu.arg(0), |object| match object {
                Object::Mutex { owner, count } if *owner == me => {
                    *count -= 1;
                    if *count == 0 { *owner = 0; }
                    true
                }
                _ => false,
            })
        }
        "WaitForSingleObject" 2 |cpu| { let (handle, time) = (cpu.arg(0), cpu.arg(1)); wait_for(vec![handle], false, time) }
        "WaitForMultipleObjects" 4 |cpu| {
            let (count, at, all, time) = (cpu.arg(0), cpu.arg(1), cpu.arg(2) != 0, cpu.arg(3));
            let handles: Vec<u32> = (0..count).map(|index| cpu.r32(at + index * 4)).collect();
            wait_for(handles, all, time)
        }
        "Sleep" 1 |cpu| { let time = cpu.arg(0); sleep(cpu, time); 0 }
        "SwitchToThread" 0 |_cpu| { yield_now(); 1 }

        "InitializeCriticalSection" 1 |cpu| { let at = cpu.arg(0); cpu.fill(at, 24, 0); lock().as_mut().unwrap().sections.remove(&at); 0 }
        "DeleteCriticalSection" 1 |cpu| { let at = cpu.arg(0); lock().as_mut().unwrap().sections.remove(&at); 0 }
        "EnterCriticalSection" 1 |cpu| { enter_section(cpu.arg(0)); 0 }
        "LeaveCriticalSection" 1 |cpu| { leave_section(cpu.arg(0)); 0 }
        "TryEnterCriticalSection" 1 |cpu| {
            let (at, me) = (cpu.arg(0), me());
            let mut guard = lock();
            let scheduler = guard.as_mut().unwrap();
            if !scheduler.section_free(at, me) { return 0; }
            let entry = scheduler.sections.entry(at).or_insert((0, 0));
            *entry = (me, entry.1 + 1);
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Scheduler {
        Scheduler { current: MAIN, threads: vec![Thread { id: MAIN, wait: Wait::Not, suspended: 0, tls: Vec::new() }], objects: HashMap::new(), sections: HashMap::new(), next_id: 2, deadlock_reported: false, handoffs: 0 }
    }

    #[test]
    fn auto_reset_events_are_taken_by_one_wait() {
        let mut scheduler = fresh();
        scheduler.objects.insert(10, Object::Event { manual: false, signaled: true });
        scheduler.objects.insert(11, Object::Event { manual: true, signaled: true });
        assert!(scheduler.signaled(10, MAIN));
        scheduler.consume(10, MAIN);
        scheduler.consume(11, MAIN);
        assert!(!scheduler.signaled(10, MAIN));
        assert!(scheduler.signaled(11, MAIN));
    }

    #[test]
    fn semaphores_count_and_mutexes_belong_to_one_thread() {
        let mut scheduler = fresh();
        scheduler.objects.insert(20, Object::Semaphore { count: 1, max: 2 });
        scheduler.consume(20, MAIN);
        assert!(!scheduler.signaled(20, MAIN));
        scheduler.objects.insert(21, Object::Mutex { owner: 0, count: 0 });
        scheduler.consume(21, 2);
        assert!(scheduler.signaled(21, 2));
        assert!(!scheduler.signaled(21, MAIN));
    }

    /// Discworld Noir's read thread suspends itself and the main thread resumes it with
    /// work: a suspended thread doesn't get the turn until its count is back to 0.
    #[test]
    fn a_suspended_thread_waits_until_resumed_as_often() {
        let mut scheduler = fresh();
        scheduler.threads.push(Thread { id: 2, wait: Wait::Not, suspended: 0, tls: Vec::new() });
        assert_eq!(scheduler.suspend(2), 0);
        assert_eq!(scheduler.suspend(2), 1);
        assert_eq!(scheduler.next(MAIN), Some(MAIN));
        assert_eq!(scheduler.resume(2), 2);
        assert_eq!(scheduler.next(MAIN), Some(MAIN));
        assert_eq!(scheduler.resume(2), 1);
        assert_eq!(scheduler.next(MAIN), Some(2));
        // Resuming a running thread changes nothing.
        assert_eq!(scheduler.resume(2), 0);
        assert_eq!(scheduler.next(MAIN), Some(2));
    }

    #[test]
    fn a_thread_created_suspended_starts_on_resume() {
        let mut scheduler = fresh();
        scheduler.threads.push(Thread { id: 2, wait: Wait::Never, suspended: 0, tls: Vec::new() });
        assert_eq!(scheduler.next(MAIN), Some(MAIN));
        assert_eq!(scheduler.resume(2), 1);
        assert_eq!(scheduler.next(MAIN), Some(2));
    }

    #[test]
    fn the_turn_goes_to_the_next_ready_thread_and_comes_back_last() {
        let mut scheduler = fresh();
        scheduler.threads.push(Thread { id: 2, wait: Wait::Objects { handles: vec![30], all: false, until: None }, suspended: 0, tls: Vec::new() });
        scheduler.threads.push(Thread { id: 3, wait: Wait::Not, suspended: 0, tls: Vec::new() });
        scheduler.objects.insert(30, Object::Event { manual: false, signaled: false });
        assert_eq!(scheduler.next(MAIN), Some(3));
        scheduler.objects.insert(30, Object::Event { manual: false, signaled: true });
        assert_eq!(scheduler.next(MAIN), Some(2));
        scheduler.threads[1].wait = Wait::Never;
        scheduler.threads[2].wait = Wait::Never;
        assert_eq!(scheduler.next(MAIN), Some(MAIN));
        scheduler.threads[0].wait = Wait::Section(0x100);
        scheduler.sections.insert(0x100, (3, 1));
        assert_eq!(scheduler.next(MAIN), None);
    }
}
