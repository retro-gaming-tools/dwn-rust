//! Tinsel's processes in Discworld Noir, each on a host thread of its own.
//!
//! The game's scripts run as Tinsel processes, each with a small stack inside
//! its process record. The original switches between them with Borland's
//! setjmp (0x41abd8) and longjmp (0x41abf5): its dispatcher (0x45c4bc) picks
//! the next process that may run and longjmps onto that process's stack, or
//! back to the main loop's stack at the end of the list. Every guest function
//! is a Rust function here, with its frames on the host stack, so a longjmp
//! into another stack can't be done. Instead each process runs on a host
//! thread of its own (a fiber), and only one fiber runs at a time: the
//! dispatcher, replaced by a mod with `dispatch` below, hands the turn to the
//! chosen fiber and waits until the turn comes back.
//!
//! Every place that calls the dispatcher right after its setjmp returned 0
//! (the tick at 0x45c18c, sleep at 0x45c598, reschedule at 0x45c664) goes on
//! to the same code whether setjmp returned 1 or the dispatcher returned, so
//! returning from `dispatch` with eax 1 is the longjmp landing there. Killing
//! the running process (0x45c3cc) also ends in the dispatcher, and the original
//! never returns to that stack: its fiber waits until its record is used again.
//!
//! A record is new when its saved esp is its stack top (0x43fcf0 sets it so),
//! since a live process's setjmp always saves a deeper esp. It then gets a new
//! fiber, starting at the saved eip on that stack, as the longjmp would; the
//! record's old fiber, if any, unwinds and ends.
//!
//! The fibers all run the game's first guest thread (`threads::is_main`), so
//! Windows calls from them behave as on the main thread; the x87 state goes with
//! the turn, and the OpenGL context only when a fiber draws (video.rs). Record
//! layout: `docs/formats.md`.

use super::threads::{sibling, Carried};
use crate::cpu::Cpu;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::mem::ManuallyDrop;
use std::sync::{Condvar, Mutex, MutexGuard};

/// Holds the address of the process records' pool.
const POOL: u32 = 0x5c_8a18;
/// The pool's size in bytes.
const POOL_SIZE: u32 = 0x2_5068;
/// The running process's record, 0 on the main loop's stack.
const CURRENT: u32 = 0x5c_81bc;
/// Where the tick (0x45c18c) goes on after its call to the dispatcher: a
/// dispatcher called with this return address runs on the main loop's stack.
const TICK_RETURN: u32 = 0x45_c1a7;
/// A fiber's host stack: process code nests through the script interpreter.
const HOST_STACK: usize = 64 << 20;

/// A process record (`docs/formats.md`, "Process record").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Process(pub u32);

/// Process states, at record +0x24.
pub const RUNNING: u32 = 1;
pub const READY: u32 = 2;
pub const SLEEPING: u32 = 3;
/// The byte the creator (0x45c310) puts at +0x58, under the stack: overwritten
/// means the process's stack ran over.
const STACK_GUARD: u8 = 0x77;

impl Process {
    const NEXT: u32 = 0x00;
    const JUMP: u32 = 0x04;
    const STATE: u32 = 0x24;
    const REASON: u32 = 0x28;
    const TICKS: u32 = 0x2c;
    const GUARD: u32 = 0x58;
    const STACK_END: u32 = 0x857;

    pub fn next(self, cpu: &Cpu) -> u32 {
        cpu.r32(self.0 + Self::NEXT)
    }
    pub fn jump(self) -> JumpBuffer {
        JumpBuffer(self.0 + Self::JUMP)
    }
    pub fn state(self, cpu: &Cpu) -> u32 {
        cpu.r32(self.0 + Self::STATE)
    }
    fn set_state(self, cpu: &mut Cpu, state: u32) {
        cpu.w32(self.0 + Self::STATE, state);
    }
    fn set_reason(self, cpu: &mut Cpu, reason: u32) {
        cpu.w32(self.0 + Self::REASON, reason);
    }
    fn ticks(self, cpu: &Cpu) -> u32 {
        cpu.r32(self.0 + Self::TICKS)
    }
    fn set_ticks(self, cpu: &mut Cpu, ticks: u32) {
        cpu.w32(self.0 + Self::TICKS, ticks);
    }
    fn guard_intact(self, cpu: &Cpu) -> bool {
        cpu.r8(self.0 + Self::GUARD) == STACK_GUARD
    }
    /// The highest address of its stack, where a new process starts.
    pub fn stack_top(self) -> u32 {
        (self.0 + Self::STACK_END) & !3
    }
}

/// Borland's jmp_buf, as setjmp at 0x41abd8 fills it.
#[derive(Clone, Copy)]
pub struct JumpBuffer(pub u32);

impl JumpBuffer {
    /// ebx, ecx, edx, esi, edi, ebp, in this order from +0.
    fn registers(self, cpu: &Cpu) -> [u32; 6] {
        std::array::from_fn(|index| cpu.r32(self.0 + index as u32 * 4))
    }
    fn eip(self, cpu: &Cpu) -> u32 {
        cpu.r32(self.0 + 0x18)
    }
    pub fn esp(self, cpu: &Cpu) -> u32 {
        cpu.r32(self.0 + 0x1c)
    }
}

/// Whether `record` lies in the pool, as the original's checks ask.
fn in_pool(cpu: &Cpu, record: u32) -> bool {
    let pool = cpu.r32(POOL);
    record >= pool && record <= pool + POOL_SIZE
}

/// The dispatcher's walk (0x45c4bc) from `first`: a sleeping process counts a
/// tick down and is ready at 0 (with wake reason 0); the first ready one
/// becomes the running and current process. None at the list's end, with no
/// current process.
pub fn pick(cpu: &mut Cpu, first: u32) -> Option<Process> {
    let mut at = first;
    while at != 0 {
        let process = Process(at);
        if process.state(cpu) == SLEEPING {
            let ticks = process.ticks(cpu).wrapping_sub(1);
            process.set_ticks(cpu, ticks);
            if ticks as i32 <= 0 {
                process.set_state(cpu, READY);
                process.set_reason(cpu, 0);
            }
        }
        if process.state(cpu) == READY {
            process.set_state(cpu, RUNNING);
            cpu.w32(CURRENT, at);
            return Some(process);
        }
        at = process.next(cpu);
    }
    cpu.w32(CURRENT, 0);
    None
}

/// The x87 state, handed from fiber to fiber as one processor's would be.
#[derive(Clone, Copy)]
struct Fpu {
    st: [f64; 8],
    top: usize,
    flags: [bool; 4],
    control: u16,
}

impl Fpu {
    fn take(cpu: &Cpu) -> Fpu {
        Fpu { st: cpu.st, top: cpu.top, flags: [cpu.c0, cpu.c1, cpu.c2, cpu.c3], control: cpu.fpu_control }
    }
    fn give(self, cpu: &mut Cpu) {
        (cpu.st, cpu.top, cpu.fpu_control) = (self.st, self.top, self.control);
        [cpu.c0, cpu.c1, cpu.c2, cpu.c3] = self.flags;
    }
}

/// Fiber 0 is the host thread the game started on.
const FIRST: u64 = 0;

struct Fibers {
    /// The fiber that may run.
    active: u64,
    next_id: u64,
    /// The live fiber of each record.
    by_record: HashMap<u32, u64>,
    /// Fibers whose record was used again: they unwind when woken.
    ending: HashSet<u64>,
    /// The fiber whose stack has the tick's setjmp, where the dispatcher goes
    /// at the list's end.
    main: u64,
    fpu: Option<Fpu>,
    /// Records whose stack guard was found overwritten, logged once each.
    overrun: HashSet<u32>,
}

static FIBERS: Mutex<Option<Fibers>> = Mutex::new(None);
static SWITCH: Condvar = Condvar::new();

thread_local! {
    static ME: Cell<u64> = const { Cell::new(FIRST) };
}

fn lock() -> MutexGuard<'static, Option<Fibers>> {
    let mut guard = FIBERS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.get_or_insert_with(|| Fibers {
        active: FIRST,
        next_id: FIRST + 1,
        by_record: HashMap::new(),
        ending: HashSet::new(),
        main: FIRST,
        fpu: None,
        overrun: HashSet::new(),
    });
    guard
}

/// What an ending fiber unwinds with.
struct Ended;

/// Hands the turn to `target` and waits until it comes back to this fiber.
/// An ending fiber unwinds from here instead.
fn switch(cpu: &mut Cpu, mut guard: MutexGuard<'static, Option<Fibers>>, target: u64) {
    let me = ME.with(Cell::get);
    if target == me {
        return;
    }
    let fibers = guard.as_mut().unwrap();
    fibers.fpu = Some(Fpu::take(cpu));
    fibers.active = target;
    SWITCH.notify_all();
    loop {
        let fibers = guard.as_mut().unwrap();
        if fibers.ending.remove(&me) {
            drop(guard);
            super::video::gl_release();
            std::panic::resume_unwind(Box::new(Ended));
        }
        if fibers.active == me {
            break;
        }
        guard = SWITCH.wait(guard).unwrap_or_else(|poisoned| poisoned.into_inner());
        super::video::gl_give();
    }
    if let Some(fpu) = guard.as_ref().unwrap().fpu {
        fpu.give(cpu);
    }
}

/// Wakes the fibers that wait for their turn, for the one that has the OpenGL context.
pub fn wake_waiting() {
    SWITCH.notify_all();
}

/// Starts a fiber for a new process: at the saved eip, on its own stack, with
/// the saved registers and eax 1, as the longjmp would. Gives its id.
fn start_fiber(cpu: &mut Cpu, fibers: &mut Fibers, process: Process) -> u64 {
    let id = fibers.next_id;
    fibers.next_id += 1;
    if let Some(old) = fibers.by_record.insert(process.0, id) {
        fibers.ending.insert(old);
        SWITCH.notify_all();
    }
    let jump = process.jump();
    let start = jump.eip(cpu);
    let mut child = sibling(cpu, jump.esp(cpu), cpu.fs_base);
    [child.ebx, child.ecx, child.edx, child.esi, child.edi, child.ebp] = jump.registers(cpu);
    child.eax = 1;
    if cpu.trace {
        println!("  tinsel: process {:#x} starts at {start:#x} on fiber {id}", process.0);
    }
    let carried = Carried(ManuallyDrop::new(child));
    let spawned = std::thread::Builder::new().name(format!("tinsel process {:#x}", process.0)).stack_size(HOST_STACK).spawn(move || {
        let carried = carried;
        let mut cpu = carried.0;
        ME.with(|cell| cell.set(id));
        super::video::gl_not_here();
        let mut guard = lock();
        loop {
            let fibers = guard.as_mut().unwrap();
            if fibers.ending.remove(&id) {
                return;
            }
            if fibers.active == id {
                break;
            }
            guard = SWITCH.wait(guard).unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        if let Some(fpu) = guard.as_ref().unwrap().fpu {
            fpu.give(&mut cpu);
        }
        drop(guard);
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            // The process's code is entered as the longjmp enters it: esp at
            // the stack top, whose word stands as its return address.
            cpu.call(start);
            // The original can't survive this (it returns to whatever lies
            // above the stack). Leave the process running, never picked
            // again, and dispatch from its next one.
            println!("tinsel: process {:#x}'s code at {start:#x} returned; it stops", process.0);
            loop {
                cpu.eax = process.next(&cpu);
                cpu.push(0);
                dispatch(&mut cpu);
            }
        }));
        if let Err(payload) = ran {
            if !payload.is::<Ended>() {
                // An error in a process ends the game, as one on the first
                // thread does (the panic hook has logged and shown it).
                std::process::exit(1);
            }
        }
    });
    if spawned.is_err() {
        panic!("tinsel: no host thread for process {:#x}", process.0);
    }
    id
}

/// The dispatcher (0x45c4bc), Borland register call: the process to start the
/// walk from in eax. Runs the chosen process, or the main loop at the list's
/// end, and returns with eax 1 when the turn comes back to this stack.
pub fn dispatch(cpu: &mut Cpu) {
    let first = cpu.eax;
    if first != 0 && !in_pool(cpu, first) {
        println!("tinsel: dispatch from {first:#x}, outside the process pool");
    }
    let mut guard = lock();
    let fibers = guard.as_mut().unwrap();
    let me = ME.with(Cell::get);
    if cpu.r32(cpu.esp) == TICK_RETURN {
        fibers.main = me;
    }
    let target = match pick(cpu, first) {
        None => fibers.main,
        Some(process) => {
            if !process.guard_intact(cpu) && fibers.overrun.insert(process.0) {
                println!("tinsel: process {:#x} ran over its stack (guard byte {:#x})", process.0, cpu.r8(process.0 + Process::GUARD));
            }
            let saved_esp = process.jump().esp(cpu);
            if saved_esp == process.stack_top() {
                start_fiber(cpu, fibers, process)
            } else {
                match fibers.by_record.get(&process.0) {
                    Some(&id) => id,
                    None => panic!("tinsel: process {:#x} is to run on, but has no fiber (saved esp {saved_esp:#x}, stack top {:#x})", process.0, process.stack_top()),
                }
            }
        }
    };
    switch(cpu, guard, target);
    cpu.eax = 1;
    cpu.esp = cpu.esp.wrapping_add(4);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpu::test_cpu;

    const POOL_AT: u32 = 0x0100_0000;
    const RECORD: u32 = 0x858;

    fn pool(cpu: &mut Cpu) -> [Process; 3] {
        cpu.w32(POOL, POOL_AT);
        cpu.fill(POOL_AT, POOL_SIZE, 0);
        let records = [0, 1, 2].map(|index| Process(POOL_AT + index * RECORD));
        for pair in records.windows(2) {
            cpu.w32(pair[0].0, pair[1].0);
        }
        records
    }

    #[test]
    fn the_walk_counts_sleepers_down_and_runs_the_first_ready() {
        let mut cpu = test_cpu();
        let [a, b, c] = pool(&mut cpu);
        a.set_state(&mut cpu, SLEEPING);
        a.set_ticks(&mut cpu, 2);
        b.set_state(&mut cpu, SLEEPING);
        b.set_ticks(&mut cpu, 1);
        b.set_reason(&mut cpu, 7);
        c.set_state(&mut cpu, READY);
        assert_eq!(pick(&mut cpu, a.0), Some(b));
        assert_eq!((a.ticks(&cpu), a.state(&cpu)), (1, SLEEPING));
        assert_eq!((b.state(&cpu), cpu.r32(b.0 + Process::REASON)), (RUNNING, 0));
        assert_eq!(cpu.r32(CURRENT), b.0);
        // From b's next: c is ready.
        assert_eq!(pick(&mut cpu, c.0), Some(c));
        // A walk that finds nothing leaves no current process.
        assert_eq!(pick(&mut cpu, 0), None);
        assert_eq!(cpu.r32(CURRENT), 0);
        assert_eq!(Process(0x1000).stack_top(), 0x1854);
    }

    /// Guest memory for the switching test: the order the processes ran in.
    const TRACE: u32 = 0x0200_0000;

    fn note(cpu: &mut Cpu, mark: u32) {
        let count = cpu.r32(TRACE);
        cpu.w32(TRACE + 4 + count * 4, mark);
        cpu.w32(TRACE, count + 1);
    }

    /// What the game's sleep (0x45c598) does: state 3 for some ticks, setjmp,
    /// dispatch from the next process.
    fn sleep(cpu: &mut Cpu, ticks: u32) {
        let process = Process(cpu.r32(CURRENT));
        process.set_ticks(cpu, ticks);
        process.set_state(cpu, SLEEPING);
        cpu.w32(process.jump().0 + 0x1c, cpu.esp);
        cpu.eax = process.next(cpu);
        cpu.push(0x45_c60c);
        dispatch(cpu);
        assert_eq!(cpu.eax, 1);
    }

    fn process_code(cpu: &mut Cpu, name: u32) {
        let process = cpu.r32(CURRENT);
        // As a real process's frame does: its setjmp saves a deeper esp.
        cpu.push(cpu.ebp);
        note(cpu, name * 100 + 1);
        sleep(cpu, 1);
        assert_eq!(cpu.r32(CURRENT), process);
        note(cpu, name * 100 + 2);
        sleep(cpu, 1000);
        unreachable!("the test ends before");
    }

    fn code_a(cpu: &mut Cpu) {
        process_code(cpu, 1);
    }
    fn code_b(cpu: &mut Cpu) {
        process_code(cpu, 2);
    }

    /// Two processes with code, run by two ticks of the main loop: each runs
    /// until it sleeps, the turn goes on to the next and back to the main loop
    /// at the list's end, and a woken process goes on after its sleep. The x87
    /// control word goes with the turn.
    #[test]
    fn processes_run_in_turn_and_go_on_after_sleeping() {
        let mut cpu = test_cpu();
        let [a, b, _] = pool(&mut cpu);
        cpu.w32(b.0, 0);
        cpu.fill(TRACE, 0x100, 0);
        cpu.functions.insert(0x50_0000, code_a);
        cpu.functions.insert(0x50_0010, code_b);
        for (process, code) in [(a, 0x50_0000), (b, 0x50_0010)] {
            // As 0x43fdb4 leaves a new process: sleeping one tick, its saved
            // esp at the stack top, its saved eip at its code.
            process.set_state(&mut cpu, SLEEPING);
            process.set_ticks(&mut cpu, 1);
            cpu.w8(process.0 + Process::GUARD, STACK_GUARD);
            cpu.w32(process.jump().0 + 0x18, code);
            cpu.w32(process.jump().0 + 0x1c, process.stack_top());
        }
        cpu.esp = 0x0300_0000;
        cpu.fpu_control = 0x37f;
        let tick = |cpu: &mut Cpu| {
            let esp = cpu.esp;
            cpu.eax = a.0;
            cpu.push(TICK_RETURN);
            dispatch(cpu);
            assert_eq!((cpu.eax, cpu.esp, cpu.r32(CURRENT)), (1, esp, 0));
        };
        tick(&mut cpu);
        let marks = |cpu: &Cpu| (0..cpu.r32(TRACE)).map(|index| cpu.r32(TRACE + 4 + index * 4)).collect::<Vec<_>>();
        assert_eq!(marks(&cpu), vec![101, 201]);
        tick(&mut cpu);
        assert_eq!(marks(&cpu), vec![101, 201, 102, 202]);
        assert_eq!(cpu.fpu_control, 0x37f);
        // Neither ran over: no host stack of the test was used as guest stack.
        assert!(a.jump().esp(&cpu) < a.stack_top() && a.jump().esp(&cpu) > a.0 + Process::GUARD);
    }
}
