//! Sound: DirectSound buffers and CD music, mixed in software and sent to SDL3.
//! Time decides how much to mix, so buffers finish with or without a device.
//!
//! The mixer has a thread of its own, so that sound plays on while the game is
//! busy, as DirectSound's did: until 2026-12-25 it only ran when the game asked
//! for messages, and each pause of the game longer than what the device had
//! waiting (46 ms) silenced everything (GitHub dwn-rust #2). The game's calls
//! and the thread share the `Mixer` behind a lock.

use crate::cpu::{Cpu, GuestFn};
use crate::host::{ddraw, table};
use crate::sys;
use lewton::inside_ogg::OggStreamReader;
use std::collections::{HashMap, VecDeque};
use std::ffi::{c_int, c_void};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::time::{Duration, Instant};

const DS_OK: u32 = 0;
const MIX_RATE: f64 = 44_100.0;
const MAX_MIX_SECONDS: f64 = 0.25;
/// Frames of silence put ahead of the sound when the device has run dry (46 ms),
/// so that late and uneven rounds don't leave it waiting.
const CUSHION: usize = 2048;
/// With this many frames waiting at the device, new sound is dropped.
const MOST_QUEUED: usize = 4 * CUSHION;
/// How often the mixer's thread makes sound.
const ROUND: Duration = Duration::from_millis(5);
/// How long the mixer goes on by itself while the game gives no sign of life. The
/// game's streams are written about a second ahead; past that, a looping buffer would
/// repeat what it played before, so a longer pause (a scene loading) is silent and the
/// sound goes on where it was.
const ALONE: Duration = Duration::from_millis(500);
/// A pause of the game worth a line in the log: longer than what the device has waiting.
const PAUSE: Duration = Duration::from_millis(46);
/// At most this many lines about pauses, and about a dry device, in one run's log.
const MOST_LINES: u32 = 20;
const FORMAT_F32: u32 = 0x8120;
const PLAYBACK_DEVICE: u32 = 0xffff_ffff;
const INIT_AUDIO: u32 = 0x10;
const MUSIC_LEVEL: f32 = 0.7;
const STATUS_PLAYING: u32 = 1;
const STATUS_LOOPING: u32 = 4;
const PLAY_LOOPING: u32 = 1;
const BUFFER_PRIMARY: u32 = 1;
const MCI_OPEN: u32 = 0x803;
const MCI_PLAY: u32 = 0x806;
const MCI_STOP: u32 = 0x808;
const MCI_STATUS: u32 = 0x814;
const MCI_DEVICE: u32 = 1;
const MM_MCINOTIFY: u32 = 0x3b9;
const MCI_NOTIFY_SUCCESSFUL: u32 = 1;

type Pointer = *mut c_void;

#[derive(Clone, Copy, Default)]
struct Buffer {
    data: u32,
    size: u32,
    channels: u32,
    bits: u32,
    frequency: f64,
    volume: f64,
    pan: f64,
    playing: bool,
    looping: bool,
    position: f64,
    /// COM references: 1 when made, and the buffer and its samples are freed at 0.
    references: u32,
}

struct Music {
    reader: OggStreamReader<std::fs::File>,
    samples: VecDeque<f32>,
    channels: usize,
    rate: f64,
    fraction: f64,
    track: u32,
    last_track: u32,
}

/// The guest's memory, for reading samples from the mixer's thread. The game may write
/// a buffer at the same moment, as it could under DirectSound's own mixer.
#[derive(Clone, Copy)]
struct Samples(*const u8);

// The guest's memory stays mapped until the program ends.
unsafe impl Send for Samples {}

impl Samples {
    fn of(cpu: &Cpu) -> Samples {
        Samples(cpu.memory)
    }
    fn r8(self, at: u32) -> u8 {
        unsafe { self.0.add(at as usize).read_volatile() }
    }
    fn r16(self, at: u32) -> u16 {
        u16::from_le_bytes([self.r8(at), self.r8(at.wrapping_add(1))])
    }
}

/// What the game's calls and the mixer's thread share.
struct Mixer {
    /// Known since the game's first call.
    samples: Samples,
    buffers: HashMap<u32, Buffer>,
    stream: Pointer,
    put_data: Option<unsafe extern "C" fn(Pointer, *const c_void, c_int) -> bool>,
    /// The bytes put and not yet taken by the device.
    queued: Option<unsafe extern "C" fn(Pointer) -> c_int>,
    last_mix: Instant,
    /// When the game last asked for messages, or played or stopped a sound.
    game_seen: Instant,
    music: Option<Music>,
    /// A CD track that has ended, with the last one to play: the game's thread starts
    /// the next or tells the game.
    track_over: Option<(u32, u32)>,
    /// The loudest sample since the last `audio` script step, for headless checks.
    peak: f32,
    peak_music: f32,
    /// The CD line's volume in the mixer, from 0 to `MIXER_MAXIMUM`, which
    /// scales the music as it did the CD's output.
    music_volume: u32,
    /// The script's `sound-record`: the stereo mix (sounds and music), as the
    /// device gets it, also with no device.
    recording: Option<Recording>,
    /// Lines written so far about pauses of the game, and about a dry device.
    pauses: u32,
    dry: u32,
}

// The device's stream is SDL's, which any thread may feed.
unsafe impl Send for Mixer {}

pub struct Audio {
    mixer: Arc<Mutex<Mixer>>,
    /// Buffers freed since the start, for the heap log line.
    freed: u64,
    device_vtable: u32,
    buffer_vtable: u32,
}

impl Audio {
    /// The mixer's state. Held only for a moment, and never across a call into the game.
    fn mixer(&self) -> MutexGuard<'_, Mixer> {
        self.mixer.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// For the heap log line: the sound buffers and the guest memory of their samples.
    pub fn held(&self) -> String {
        let mixer = self.mixer();
        let bytes: u64 = mixer.buffers.values().filter(|b| b.data != 0).map(|b| b.size as u64).sum();
        format!("{} sound buffers ({} MiB; {} freed so far)", mixer.buffers.len(), bytes >> 20, self.freed)
    }

    /// The loudest sample and the loudest of the music since the last call.
    pub fn take_peaks(&self) -> (f32, f32) {
        let mut mixer = self.mixer();
        (std::mem::take(&mut mixer.peak), std::mem::take(&mut mixer.peak_music))
    }

    /// The script's `sound-record:NAME`: records the stereo mix from now on.
    pub(crate) fn record(&mut self, path: &std::path::Path) -> std::io::Result<()> {
        self.mixer().recording = Some(Recording::create(path)?);
        Ok(())
    }
}

/// A 16-bit stereo WAV file at `MIX_RATE` whose header is kept true, so that
/// it's whole when a script's `quit` ends the program (Drakan's).
struct Recording {
    file: std::fs::File,
    bytes: u32,
}

impl Recording {
    fn create(path: &std::path::Path) -> std::io::Result<Recording> {
        use std::io::Write;
        let mut recording = Recording { file: std::fs::File::create(path)?, bytes: 0 };
        recording.file.write_all(&wav_header(0))?;
        Ok(recording)
    }

    fn add(&mut self, samples: &[f32]) -> std::io::Result<()> {
        use std::io::{Seek, SeekFrom, Write};
        let bytes: Vec<u8> = samples.iter().flat_map(|&value| ((value * 32767.0) as i16).to_le_bytes()).collect();
        self.file.seek(SeekFrom::End(0))?;
        self.file.write_all(&bytes)?;
        self.bytes = self.bytes.saturating_add(bytes.len() as u32);
        self.file.seek(SeekFrom::Start(0))?;
        self.file.write_all(&wav_header(self.bytes))
    }
}

fn wav_header(bytes: u32) -> Vec<u8> {
    let rate = MIX_RATE as u32;
    let mut header = b"RIFF".to_vec();
    header.extend(bytes.saturating_add(36).to_le_bytes());
    header.extend(b"WAVEfmt ");
    header.extend(16u32.to_le_bytes());
    header.extend([1, 0, 2, 0]);
    header.extend(rate.to_le_bytes());
    header.extend((rate * 4).to_le_bytes());
    header.extend([4, 0, 16, 0]);
    header.extend(b"data");
    header.extend(bytes.to_le_bytes());
    header
}

/// One reference more to a buffer; 1 for one not known (made by nobody here).
fn add_ref_buffer(cpu: &mut Cpu, this: u32) -> u32 {
    match cpu.host.audio.mixer().buffers.get_mut(&this) {
        Some(buffer) => {
            buffer.references += 1;
            buffer.references
        }
        None => 1,
    }
}

/// One reference fewer; at none the buffer stops and its samples and object are
/// freed, as DirectSound frees them. Until 2026-12-11 Release did nothing and
/// every buffer's samples stayed on the game's heap (Drakan's copy: 241 buffers,
/// 13 MiB, after some level loads).
fn release_buffer(cpu: &mut Cpu, this: u32) -> u32 {
    let mut mixer = cpu.host.audio.mixer();
    let Some(buffer) = mixer.buffers.get_mut(&this) else { return 0 };
    buffer.references = buffer.references.saturating_sub(1);
    let left = buffer.references;
    if left == 0 {
        // Out of the mixer's sight before its samples are given back.
        let removed = mixer.buffers.remove(&this).unwrap();
        drop(mixer);
        cpu.host.audio.freed += 1;
        if removed.data != 0 {
            cpu.release(removed.data);
        }
        cpu.release(this);
    }
    left
}

impl Default for Audio {
    fn default() -> Audio {
        Audio { mixer: Arc::new(Mutex::new(Mixer::new())), freed: 0, device_vtable: 0, buffer_vtable: 0 }
    }
}

impl Mixer {
    fn new() -> Mixer {
        Mixer {
            samples: Samples(std::ptr::null()),
            buffers: HashMap::new(),
            stream: std::ptr::null_mut(),
            put_data: None,
            queued: None,
            last_mix: Instant::now(),
            game_seen: Instant::now(),
            music: None,
            track_over: None,
            peak: 0.0,
            peak_music: 0.0,
            // A game that never sets it plays its music as loud as the CD was.
            music_volume: MIXER_MAXIMUM,
            recording: None,
            pauses: 0,
            dry: 0,
        }
    }

    fn buffer(&mut self, at: u32) -> &mut Buffer {
        self.buffers.entry(at).or_default()
    }

    /// The game's own round, before a buffer starts, stops or moves and at every look for
    /// messages: the mix is up to now, and the game is alive.
    fn catch_up(&mut self, samples: Samples, now: Instant) {
        self.samples = samples;
        let pause = now.saturating_duration_since(self.game_seen);
        if pause > PAUSE && self.pauses < MOST_LINES && self.buffers.values().any(|buffer| buffer.playing) {
            self.pauses += 1;
            crate::runlog::line(&format!("sound: the game stood still for {} ms", pause.as_millis()));
        }
        self.game_seen = now;
        self.round(now);
    }

    /// The thread's round. A game that has been still for too long gets silence, and its
    /// sounds stay where they are.
    fn round_alone(&mut self, now: Instant) {
        if now.saturating_duration_since(self.game_seen) > ALONE {
            self.last_mix = now;
        } else {
            self.round(now);
        }
    }
}

/// The mixer's thread. It ends when the game's sound state is gone.
fn run_alone(mixer: Weak<Mutex<Mixer>>) {
    while let Some(shared) = mixer.upgrade() {
        shared.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).round_alone(Instant::now());
        drop(shared);
        std::thread::sleep(ROUND);
    }
}

macro_rules! method {
    ($offset:expr, $arguments:expr, |$cpu:ident| $body:block) => {
        ($offset, $arguments, (|$cpu: &mut Cpu| { let result: u32 = $body; $cpu.finish(result, $arguments); }) as GuestFn)
    };
}

/// A copy of a buffer's state as it is now.
fn buffer_now(cpu: &Cpu, at: u32) -> Buffer {
    *cpu.host.audio.mixer().buffer(at)
}

fn open_stream(audio: &mut Mixer) {
    if std::env::var_os("RECOMP_HEADLESS").is_some() {
        return;
    }
    unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            return;
        }
        let find = |name: &str| sys::symbol(library, name);
        let init: unsafe extern "C" fn(u32) -> bool = std::mem::transmute(find("SDL_InitSubSystem"));
        if !init(INIT_AUDIO) {
            return;
        }
        let open: unsafe extern "C" fn(u32, *const [c_int; 3], Pointer, Pointer) -> Pointer = std::mem::transmute(find("SDL_OpenAudioDeviceStream"));
        let resume: unsafe extern "C" fn(Pointer) -> bool = std::mem::transmute(find("SDL_ResumeAudioStreamDevice"));
        let spec = [FORMAT_F32 as c_int, 2, MIX_RATE as c_int];
        let stream = open(PLAYBACK_DEVICE, &spec, std::ptr::null_mut(), std::ptr::null_mut());
        if !stream.is_null() {
            resume(stream);
            audio.stream = stream;
            audio.put_data = Some(std::mem::transmute(find("SDL_PutAudioStreamData")));
            audio.queued = Some(std::mem::transmute(find("SDL_GetAudioStreamQueued")));
            log_device(stream, &find);
        }
    }
}

/// Which driver plays the sound, at what rate, and how much it takes at once: for reports of
/// gaps or delays.
unsafe fn log_device(stream: Pointer, find: &dyn Fn(&str) -> Pointer) {
    let (driver, device_of, format_of) = (find("SDL_GetCurrentAudioDriver"), find("SDL_GetAudioStreamDevice"), find("SDL_GetAudioDeviceFormat"));
    if driver.is_null() || device_of.is_null() || format_of.is_null() {
        return;
    }
    let driver: unsafe extern "C" fn() -> *const std::ffi::c_char = std::mem::transmute(driver);
    let device_of: unsafe extern "C" fn(Pointer) -> u32 = std::mem::transmute(device_of);
    let format_of: unsafe extern "C" fn(u32, *mut [c_int; 3], *mut c_int) -> bool = std::mem::transmute(format_of);
    let name = driver();
    let name = if name.is_null() { "unknown".into() } else { std::ffi::CStr::from_ptr(name).to_string_lossy() };
    let (mut spec, mut frames) = ([0; 3], 0);
    format_of(device_of(stream), &mut spec, &mut frames);
    crate::runlog::line(&format!("sound: driver {name}, {} channels at {} Hz, {frames} frames at a time", spec[1], spec[2]));
}

fn create_buffer(cpu: &mut Cpu) -> u32 {
    const DSERR_OUTOFMEMORY: u32 = 0x8007_000e;
    let (description, out) = (cpu.arg(1), cpu.arg(2));
    let flags = cpu.r32(description + 4);
    let size = cpu.r32(description + 8);
    let format = cpu.r32(description + 16);
    let (channels, rate, bits) = if format != 0 {
        (cpu.r16(format + 2) as u32, cpu.r32(format + 4), cpu.r16(format + 14) as u32)
    } else {
        (2, 22_050, 16)
    };
    let data = if flags & BUFFER_PRIMARY != 0 { 0 } else { cpu.allocate(size.max(1)) };
    if data != 0 {
        cpu.fill(data, size, 0);
    } else if flags & BUFFER_PRIMARY == 0 {
        return DSERR_OUTOFMEMORY;
    }
    let vtable = cpu.host.audio.buffer_vtable;
    let at = ddraw::object(cpu, vtable);
    *cpu.host.audio.mixer().buffer(at) = Buffer { data, size, channels, bits, frequency: rate as f64, references: 1, ..Buffer::default() };
    cpu.w32(out, at);
    DS_OK
}

fn lock(cpu: &mut Cpu) -> u32 {
    let (this, offset, wanted, first, first_size, second, second_size) =
        (cpu.arg(0), cpu.arg(1), cpu.arg(2), cpu.arg(3), cpu.arg(4), cpu.arg(5), cpu.arg(6));
    let buffer = buffer_now(cpu, this);
    let wanted = wanted.min(buffer.size);
    let offset = offset % buffer.size.max(1);
    let run = wanted.min(buffer.size - offset);
    cpu.w32(first, buffer.data + offset);
    cpu.w32(first_size, run);
    if second != 0 {
        cpu.w32(second, if wanted > run { buffer.data } else { 0 });
    }
    if second_size != 0 {
        cpu.w32(second_size, wanted - run);
    }
    DS_OK
}

fn build_tables(cpu: &mut Cpu) {
    if cpu.host.audio.device_vtable != 0 {
        return;
    }
    let common: [ddraw::Method; 2] = [method!(0x04, 1, |_cpu| { 1 }), method!(0x08, 1, |_cpu| { 0 })];
    let mut device = common.to_vec();
    device.extend([
        method!(0x0c, 4, |cpu| { create_buffer(cpu) }),
        method!(0x18, 3, |_cpu| { DS_OK }),
    ]);
    // A buffer counts its references, and its last Release frees it.
    let mut buffer = vec![
        method!(0x04, 1, |cpu| { let this = cpu.arg(0); add_ref_buffer(cpu, this) }),
        method!(0x08, 1, |cpu| { let this = cpu.arg(0); release_buffer(cpu, this) }),
    ];
    buffer.extend([
        method!(0x10, 3, |cpu| {
            let (this, play, write) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
            let at = reported_position(&buffer_now(cpu, this));
            if play != 0 { cpu.w32(play, at); }
            if write != 0 { cpu.w32(write, at); }
            DS_OK
        }),
        method!(0x18, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = buffer_now(cpu, this).volume as i32 as u32; cpu.w32(at, value); DS_OK }),
        method!(0x1c, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = buffer_now(cpu, this).pan as i32 as u32; cpu.w32(at, value); DS_OK }),
        method!(0x20, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = buffer_now(cpu, this).frequency as u32; cpu.w32(at, value); DS_OK }),
        method!(0x24, 2, |cpu| {
            let (this, at) = (cpu.arg(0), cpu.arg(1));
            let buffer = buffer_now(cpu, this);
            let status = if buffer.playing { STATUS_PLAYING | if buffer.looping { STATUS_LOOPING } else { 0 } } else { 0 };
            cpu.w32(at, status);
            DS_OK
        }),
        method!(0x2c, 8, |cpu| { lock(cpu) }),
        method!(0x30, 4, |cpu| {
            let (this, flags) = (cpu.arg(0), cpu.arg(3));
            play(cpu, this, flags);
            DS_OK
        }),
        method!(0x34, 2, |cpu| {
            let (this, at) = (cpu.arg(0), cpu.arg(1));
            let samples = Samples::of(cpu);
            let mut mixer = cpu.host.audio.mixer();
            mixer.catch_up(samples, Instant::now());
            mixer.buffer(this).position = at as f64;
            DS_OK
        }),
        method!(0x3c, 2, |cpu| { let (this, value) = (cpu.arg(0), cpu.arg(1) as i32); cpu.host.audio.mixer().buffer(this).volume = value as f64; DS_OK }),
        method!(0x40, 2, |cpu| { let (this, value) = (cpu.arg(0), cpu.arg(1) as i32); cpu.host.audio.mixer().buffer(this).pan = value as f64; DS_OK }),
        method!(0x44, 2, |cpu| { let (this, value) = (cpu.arg(0), cpu.arg(1)); if value != 0 { cpu.host.audio.mixer().buffer(this).frequency = value as f64; } DS_OK }),
        method!(0x48, 1, |cpu| { let this = cpu.arg(0); stop(cpu, this); DS_OK }),
        method!(0x4c, 5, |_cpu| { DS_OK }),
        method!(0x50, 1, |_cpu| { DS_OK }),
    ]);
    cpu.host.audio.device_vtable = ddraw::build_vtable(cpu, "IDirectSound", 11, &device);
    cpu.host.audio.buffer_vtable = ddraw::build_vtable(cpu, "IDirectSoundBuffer", 21, &buffer);
    let samples = Samples::of(cpu);
    {
        let mut mixer = cpu.host.audio.mixer();
        mixer.samples = samples;
        open_stream(&mut mixer);
    }
    // The unit tests make their rounds themselves.
    if !cfg!(test) {
        let mixer = Arc::downgrade(&cpu.host.audio.mixer);
        if let Err(error) = std::thread::Builder::new().name("sound".into()).spawn(move || run_alone(mixer)) {
            crate::runlog::line(&format!("sound: no thread for the mixer ({error}); sound pauses when the game does"));
        }
    }
}

/// The buffer's `Play`. The mix is brought up to now first: the game can be
/// busy for a second right before it plays a sound (loading the title), and
/// `pump` makes up to a quarter second of sound for the time since its last
/// round. Left for after `Play`, that time was mixed into the buffer that had
/// only just started: a stream's play position ran ahead of what the game had
/// written, so the title music began with a short burst of its first chunk,
/// then silence while the position crossed the empty rest of the buffer, and
/// only after the wrap played in order, a second and a half late.
fn play(cpu: &mut Cpu, this: u32, flags: u32) {
    let samples = Samples::of(cpu);
    let mut mixer = cpu.host.audio.mixer();
    mixer.catch_up(samples, Instant::now());
    let buffer = mixer.buffer(this);
    buffer.playing = true;
    buffer.looping = flags & PLAY_LOOPING != 0;
}

/// The buffer's `Stop`, after the mix is up to now, so what it played until
/// the game stopped it is heard and its position is where it stopped.
fn stop(cpu: &mut Cpu, this: u32) {
    let samples = Samples::of(cpu);
    let mut mixer = cpu.host.audio.mixer();
    mixer.catch_up(samples, Instant::now());
    mixer.buffer(this).playing = false;
}

/// The play position the game is told: a whole frame inside the buffer, as
/// DirectSound gives it. The mixer stops between two frames when the rates
/// differ; Discworld Noir starts each spoken line where this says, and half a
/// sample on, its 16-bit samples were one byte off: noise.
fn reported_position(buffer: &Buffer) -> u32 {
    let frame_size = (buffer.channels * buffer.bits / 8).max(1);
    let at = buffer.position as u32 / frame_size * frame_size;
    if at < buffer.size { at } else { 0 }
}

fn sample_at(samples: Samples, buffer: &Buffer, frame: u32, channel: u32) -> f32 {
    let channel = channel.min(buffer.channels.max(1) - 1);
    let width = buffer.bits / 8;
    let at = buffer.data + (frame * buffer.channels + channel) * width;
    if at + width > buffer.data + buffer.size {
        return 0.0;
    }
    if width == 1 {
        (samples.r8(at) as f32 - 128.0) / 128.0
    } else {
        samples.r16(at) as i16 as f32 / 32768.0
    }
}

/// The sound between two frames, `frame` counted in fractions (the shared rule:
/// taking the nearest frame mirrors a low-rate sound around its own rate, as
/// Drakan's 11025 Hz cave rumble became a whine at 11 kHz).
fn sample_between(samples: Samples, buffer: &Buffer, frame: f64, frames: f64, channel: u32) -> f32 {
    recomp_host::sound::between(|at| sample_at(samples, buffer, at, channel), frame, frames, buffer.looping)
}

/// Adds one playing buffer to the mix, and moves its position on. Volume and
/// pan are DirectSound's, as the shared rules (`recomp_host::sound`) apply them.
fn mix_buffer(samples: Samples, buffer: &mut Buffer, mix: &mut [f32], peak: &mut f32) {
    let gain = recomp_host::sound::amplitude(buffer.volume);
    let (left, right) = recomp_host::sound::pan_gains(buffer.pan);
    let (left_gain, right_gain) = (gain * left, gain * right);
    let frame_size = (buffer.channels * buffer.bits / 8).max(1) as f64;
    let step = buffer.frequency / MIX_RATE;
    let frames = buffer.size as f64 / frame_size;
    let mut frame = buffer.position / frame_size;
    for output in mix.chunks_exact_mut(2) {
        if frame >= frames {
            if !buffer.looping {
                buffer.playing = false;
                frame = 0.0;
                break;
            }
            frame -= frames;
        }
        let (left, right) = (sample_between(samples, buffer, frame, frames, 0), sample_between(samples, buffer, frame, frames, 1));
        output[0] += left * left_gain;
        output[1] += right * right_gain;
        *peak = peak.max(left.abs());
        frame += step;
    }
    buffer.position = frame * frame_size;
}

fn mix_music(music: &mut Music, volume: u32, mix: &mut [f32], peak: &mut f32) -> bool {
    let step = music.rate / MIX_RATE;
    let level = MUSIC_LEVEL * music_gain(volume);
    for output in mix.chunks_exact_mut(2) {
        while music.samples.len() < music.channels * 2 {
            match music.reader.read_dec_packet_itl() {
                Ok(Some(packet)) => music.samples.extend(packet.iter().map(|&s| s as f32 / 32768.0)),
                _ => return false,
            }
        }
        let left = music.samples[0];
        let right = music.samples[music.channels - 1];
        output[0] += left * level;
        output[1] += right * level;
        *peak = peak.max((left * level / MUSIC_LEVEL).abs());
        music.fraction += step;
        while music.fraction >= 1.0 {
            music.fraction -= 1.0;
            for _ in 0..music.channels {
                music.samples.pop_front();
            }
        }
    }
    true
}

/// The whole frames due since sound was made up to `last`, and the time they
/// reach. The rest of a frame is left for the next round: rounds come hundreds
/// of times a second, and dropping it each time made too little sound, which the
/// device filled with gaps. After a long stall only the last part is made.
fn frames_due(last: Instant, now: Instant) -> (usize, Instant) {
    let seconds = now.duration_since(last).as_secs_f64();
    if seconds > MAX_MIX_SECONDS {
        return ((MAX_MIX_SECONDS * MIX_RATE) as usize, now);
    }
    let frames = (seconds * MIX_RATE) as usize;
    (frames, last + Duration::from_secs_f64(frames as f64 / MIX_RATE))
}

/// What goes to a device that has `queued` frames waiting, when `frames` are
/// new: the frames of silence put ahead, and how many of the oldest new ones
/// are left out. A dry device has already played silence where a long stall's
/// sound belonged, so only the end of it follows: all of it would stay behind
/// as delay.
fn feed(queued: usize, frames: usize) -> (usize, usize) {
    if queued == 0 {
        (CUSHION, frames.saturating_sub(CUSHION))
    } else if queued >= MOST_QUEUED {
        (0, frames)
    } else {
        (0, 0)
    }
}

impl Mixer {
    /// Mixes what time has passed, and sends it to the device if there is one.
    fn round(&mut self, now: Instant) {
        let since = now.saturating_duration_since(self.last_mix);
        let (frames, reached) = frames_due(self.last_mix, now);
        if frames == 0 {
            return;
        }
        self.last_mix = reached;
        let mut mix = vec![0f32; frames * 2];
        let mut peak = 0f32;
        let mut playing = false;
        for buffer in self.buffers.values_mut().filter(|buffer| buffer.playing && buffer.data != 0) {
            playing = true;
            mix_buffer(self.samples, buffer, &mut mix, &mut peak);
        }
        self.peak = self.peak.max(peak);
        let mut music_peak = 0f32;
        if let Some(mut music) = self.music.take() {
            if mix_music(&mut music, self.music_volume, &mut mix, &mut music_peak) {
                self.music = Some(music);
            } else {
                self.track_over = Some((music.track, music.last_track));
            }
        }
        self.peak_music = self.peak_music.max(music_peak);
        for sample in &mut mix {
            *sample = sample.clamp(-1.0, 1.0);
        }
        if let Some(recording) = self.recording.as_mut() {
            if let Err(error) = recording.add(&mix) {
                println!("sound: recording stopped: {error}");
                self.recording = None;
            }
        }
        if let (Some(put), Some(queued)) = (self.put_data, self.queued) {
            let stream = self.stream;
            let send = |samples: &[f32]| unsafe { put(stream, samples.as_ptr() as *const c_void, (samples.len() * 4) as c_int) };
            // Two samples of four bytes make a frame.
            let (silence, left_out) = feed(unsafe { queued(stream) }.max(0) as usize / 8, frames);
            if silence > 0 {
                if playing && self.dry < MOST_LINES {
                    self.dry += 1;
                    crate::runlog::line(&format!("sound: the device had nothing left, {} ms after the last round", since.as_millis()));
                }
                send(&vec![0f32; silence * 2]);
            }
            if left_out < frames {
                send(&mix[left_out * 2..]);
            }
        }
    }
}

/// The game's round, at each look for messages. A CD track that has ended is followed by
/// the next, or the game is told.
pub fn pump(cpu: &mut Cpu) {
    let samples = Samples::of(cpu);
    let over = {
        let mut mixer = cpu.host.audio.mixer();
        mixer.catch_up(samples, Instant::now());
        mixer.track_over.take()
    };
    if let Some((track, last_track)) = over {
        if track + 1 < last_track {
            start_track(cpu, track + 1, last_track);
        } else {
            cpu.host.messages.push_back((MM_MCINOTIFY, MCI_NOTIFY_SUCCESSFUL, MCI_DEVICE));
        }
    }
}

/// The prefix for CD tracks now, from the game's `recompMusic`: the first whose
/// condition holds, or else the one without a condition. Incubation's cutscenes
/// use `music/Track`, whose files hold their speech and sound, and the rest of
/// the game `music/Arack`, as GOG's own CD shim does.
fn music_prefix(cpu: &Cpu) -> Option<&'static str> {
    let music = cpu.host.music;
    let matching = music.iter().find(|(_, address, value)| *address != 0 && cpu.r32(*address) == *value);
    matching.or_else(|| music.iter().find(|(_, address, _)| *address == 0)).map(|(prefix, _, _)| *prefix)
}

/// The prefix's folder and the start of its file names.
fn music_place(cpu: &Cpu, prefix: &str) -> (std::path::PathBuf, String) {
    let (folder, start) = prefix.rsplit_once('/').unwrap_or(("", prefix));
    (cpu.host.folder.join(folder), start.to_lowercase())
}

/// The highest track number any prefix has a file for: the "disc's" track count.
fn track_count(cpu: &Cpu) -> u32 {
    let mut highest = 0;
    for (prefix, _, _) in cpu.host.music {
        let (folder, start) = music_place(cpu, prefix);
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            let number = name.strip_prefix(&start).and_then(|rest| rest.strip_suffix(".ogg")).and_then(|digits| digits.parse::<u32>().ok());
            highest = highest.max(number.unwrap_or(0));
        }
    }
    highest
}

/// CD track N is `<prefix>NN.ogg` in the game's folder.
fn start_track(cpu: &mut Cpu, track: u32, last_track: u32) {
    let file = music_prefix(cpu).and_then(|prefix| {
        let (folder, start) = music_place(cpu, prefix);
        let name = format!("{start}{track:02}.ogg");
        if std::env::var_os("RECOMP_TRACE").is_some() {
            println!("  CD track {track} from {prefix}");
        }
        let entries = std::fs::read_dir(&folder).ok()?;
        entries.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(&name)).map(|e| e.path())
    });
    let music = file.and_then(|path| {
        let reader = OggStreamReader::new(std::fs::File::open(path).ok()?).ok()?;
        let (channels, rate) = (reader.ident_hdr.audio_channels as usize, reader.ident_hdr.audio_sample_rate as f64);
        Some(Music { reader, samples: VecDeque::new(), channels, rate, fraction: 0.0, track, last_track })
    });
    let none = music.is_none();
    {
        let mut mixer = cpu.host.audio.mixer();
        mixer.music = music;
        mixer.track_over = None;
    }
    if none {
        cpu.host.messages.push_back((MM_MCINOTIFY, MCI_NOTIFY_SUCCESSFUL, MCI_DEVICE));
    }
}

fn send_command(cpu: &mut Cpu) -> u32 {
    const STATUS_ITEM_MODE: u32 = 4;
    const STATUS_NUMBER_OF_TRACKS: u32 = 3;
    const STATUS_ITEM_FLAG: u32 = 0x100;
    const MODE_STOP: u32 = 526;
    let (command, flags, parameters) = (cpu.arg(1), cpu.arg(2), cpu.arg(3));
    match command {
        MCI_OPEN => cpu.w32(parameters + 4, MCI_DEVICE),
        MCI_PLAY => {
            let (first, last) = (cpu.r32(parameters + 4), cpu.r32(parameters + 8));
            if std::env::var_os("RECOMP_TRACE").is_some() {
                println!("  CD play {first} to {last}");
            }
            start_track(cpu, first, last.max(first + 1));
        }
        MCI_STOP => {
            let mut mixer = cpu.host.audio.mixer();
            (mixer.music, mixer.track_over) = (None, None);
        }
        MCI_STATUS if flags & STATUS_ITEM_FLAG != 0 => {
            let item = cpu.r32(parameters + 8);
            let value = match item {
                STATUS_NUMBER_OF_TRACKS => track_count(cpu),
                STATUS_ITEM_MODE => MODE_STOP,
                _ => 0,
            };
            cpu.w32(parameters + 4, value);
        }
        _ => {}
    }
    0
}

pub fn find_dsound(name: &str) -> Option<GuestFn> {
    table! { name;
        "DirectSoundCreate" 3 |cpu| {
            build_tables(cpu);
            let vtable = cpu.host.audio.device_vtable;
            let at = ddraw::object(cpu, vtable);
            let out = cpu.arg(1);
            cpu.w32(out, at);
            DS_OK
        }
    }
}

/// The mixer's volume, as Windows' volume control applied it: in proportion.
pub(crate) fn music_gain(volume: u32) -> f32 {
    volume.min(MIXER_MAXIMUM) as f32 / MIXER_MAXIMUM as f32
}

const MIXER_MAXIMUM: u32 = 0xffff;
const MIXER_HANDLE: u32 = 0x4d58;
const MIXERR_INVALLINE: u32 = 1024;
const MIXERR_INVALCONTROL: u32 = 1025;
const MMSYSERR_INVALPARAM: u32 = 11;
const COMPONENTTYPE_SRC_COMPACTDISC: u32 = 0x1005;
const CONTROLTYPE_VOLUME: u32 = 0x5003_0001;
const GETLINEINFOF_COMPONENTTYPE: u32 = 3;
const GETLINECONTROLSF_ONEBYTYPE: u32 = 2;
const CD_LINE: u32 = 0x0001_0000;
const CD_VOLUME: u32 = 1;

/// One mixer with a CD audio line, whose volume control sets how loud the
/// music plays. Games such as Incubation set their music volume there, since
/// CD audio went from the drive to the sound card by cable, not through the
/// program. Other lines don't exist, and the game falls back or gives up.
fn mixer_line_info(cpu: &mut Cpu) -> u32 {
    let (line, flags) = (cpu.arg(1), cpu.arg(2));
    if flags & 0xf != GETLINEINFOF_COMPONENTTYPE || cpu.r32(line + 24) != COMPONENTTYPE_SRC_COMPACTDISC {
        return MIXERR_INVALLINE;
    }
    cpu.w32(line + 12, CD_LINE);
    cpu.w32(line + 28, 2); // Channels.
    cpu.w32(line + 32, 0); // Connections.
    cpu.w32(line + 36, 1); // Controls.
    0
}

fn mixer_line_controls(cpu: &mut Cpu) -> u32 {
    const CONTROL_SIZE: u32 = 0x94;
    let (controls, flags) = (cpu.arg(1), cpu.arg(2));
    let wanted = cpu.r32(controls + 8);
    if flags & 0xf != GETLINECONTROLSF_ONEBYTYPE || cpu.r32(controls + 4) != CD_LINE || wanted != CONTROLTYPE_VOLUME {
        return MIXERR_INVALCONTROL;
    }
    if cpu.r32(controls + 16) < CONTROL_SIZE {
        return MMSYSERR_INVALPARAM;
    }
    let control = cpu.r32(controls + 20);
    for offset in (0..CONTROL_SIZE).step_by(4) {
        cpu.w32(control + offset, 0);
    }
    cpu.w32(control, CONTROL_SIZE);
    cpu.w32(control + 4, CD_VOLUME);
    cpu.w32(control + 8, CONTROLTYPE_VOLUME);
    for (offset, text) in [(20u32, &b"CD Volume"[..]), (36, &b"CD Audio Volume"[..])] {
        for (index, byte) in text.iter().enumerate() {
            cpu.w8(control + offset + index as u32, *byte);
        }
    }
    cpu.w32(control + 104, MIXER_MAXIMUM); // Bounds: 0 to the maximum.
    cpu.w32(control + 124, MIXER_MAXIMUM); // Steps.
    0
}

/// Reads or writes the CD volume, the same for every channel asked for.
fn mixer_control_details(cpu: &mut Cpu, set: bool) -> u32 {
    let details = cpu.arg(1);
    if cpu.r32(details + 4) != CD_VOLUME {
        return MIXERR_INVALCONTROL;
    }
    let (channels, values) = (cpu.r32(details + 8).max(1), cpu.r32(details + 20));
    if set {
        let volume = cpu.r32(values).min(MIXER_MAXIMUM);
        cpu.host.audio.mixer().music_volume = volume;
        println!("  music volume {volume}");
    } else {
        let volume = cpu.host.audio.mixer().music_volume;
        for channel in 0..channels {
            cpu.w32(values + channel * 4, volume);
        }
    }
    0
}

pub fn find_mci(name: &str) -> Option<GuestFn> {
    table! { name;
        "mciSendCommandA" 4 |cpu| { send_command(cpu) }
        "mixerGetNumDevs" 0 |_cpu| { 1 }
        "mixerOpen" 5 |cpu| {
            let (out, device) = (cpu.arg(0), cpu.arg(1));
            if device != 0 { MMSYSERR_INVALPARAM } else { cpu.w32(out, MIXER_HANDLE); 0 }
        }
        "mixerClose" 1 |_cpu| { 0 }
        "mixerGetLineInfoA" 3 |cpu| { mixer_line_info(cpu) }
        "mixerGetLineControlsA" 3 |cpu| { mixer_line_controls(cpu) }
        "mixerGetControlDetailsA" 3 |cpu| { mixer_control_details(cpu, false) }
        "mixerSetControlDetails" 3 |cpu| { mixer_control_details(cpu, true) }
    }
}

#[cfg(test)]
mod tests {
    use super::{feed, frames_due, music_gain, CUSHION, MAX_MIX_SECONDS, MIX_RATE, MOST_QUEUED};
    use std::time::{Duration, Instant};

    #[test]
    fn a_low_rate_buffer_has_no_mirror_tone_near_its_rate() {
        // A 200 Hz hum made for 11025 Hz: held samples put a copy at 10825 Hz
        // only 35 dB down (Drakan's cave whine). The shared measurement.
        use recomp_host::sound::measure;
        let mut cpu = crate::cpu::test_cpu();
        let tone = measure::tone(200.0, 11_025.0);
        let frames = tone.len() as u32;
        let data = cpu.allocate(frames * 2);
        for (frame, value) in tone.iter().enumerate() {
            cpu.w16(data + frame as u32 * 2, *value as u16);
        }
        let mut buffer = super::Buffer { data, size: frames * 2, channels: 1, bits: 16, frequency: 11_025.0, playing: true, looping: true, ..super::Buffer::default() };
        let mut mix = vec![0f32; 44_100 * 2];
        let mut peak = 0f32;
        super::mix_buffer(super::Samples::of(&cpu), &mut buffer, &mut mix, &mut peak);
        let left: Vec<f32> = mix.iter().step_by(2).copied().collect();
        let below = measure::mirror_below(&left, 200.0, 11_025.0, MIX_RATE);
        assert!(below < -55.0, "the mirror tone is only {below:.1} dB below the hum");
        // A volume of -600 is half, and a pan to the right quietens the left only;
        // an 8-bit sound at 22050 Hz read between frames.
        let mut ramp = super::Buffer { data, size: 2, channels: 1, bits: 8, frequency: 22_050.0, volume: -600.0, pan: 2000.0, playing: true, ..super::Buffer::default() };
        cpu.w8(data, 128);
        cpu.w8(data + 1, 192);
        let mut short = vec![0f32; 4];
        super::mix_buffer(super::Samples::of(&cpu), &mut ramp, &mut short, &mut peak);
        let half = recomp_host::sound::amplitude(-600.0);
        let expected = [0.0, 0.0, 0.25 * half * 0.1, 0.25 * half];
        for (got, want) in short.iter().zip(expected) {
            assert!((got - want).abs() < 1e-6, "{short:?}");
        }
    }

    #[test]
    fn a_recording_is_a_whole_wav_file_after_each_round() {
        let folder = std::env::temp_dir().join(format!("recomp-recording-test-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("mix.wav");
        let mut recording = super::Recording::create(&path).unwrap();
        recording.add(&[0.5, -0.5, 1.0, -1.0]).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(bytes[4..8].try_into().unwrap()), 36 + 8);
        assert_eq!(u32::from_le_bytes(bytes[24..28].try_into().unwrap()), 44_100);
        assert_eq!(u32::from_le_bytes(bytes[40..44].try_into().unwrap()), 8, "the data chunk holds two frames");
        assert_eq!(i16::from_le_bytes([bytes[44], bytes[45]]), 16383);
        assert_eq!(bytes.len(), 44 + 8);
    }

    #[test]
    fn the_play_position_is_a_whole_frame_inside_the_buffer() {
        let at = |position, channels, bits| {
            super::reported_position(&super::Buffer { size: 66_150, channels, bits, position, ..super::Buffer::default() })
        };
        // 22,050 Hz sound mixed at 44,100 Hz stops half a frame on, every other round.
        assert_eq!(at(18_327.0, 1, 16), 18_326);
        assert_eq!(at(18_326.0, 1, 16), 18_326);
        assert_eq!(at(118_778.0 - 66_150.0 + 2.0, 2, 16), 52_628);
        assert_eq!(at(101.5, 1, 8), 101);
        // The end is the start again.
        assert_eq!(at(66_150.0, 1, 16), 0);
        assert_eq!(super::reported_position(&super::Buffer::default()), 0);
    }

    #[test]
    fn a_buffer_and_its_samples_are_freed_at_its_last_release() {
        let mut cpu = crate::cpu::test_cpu();
        let (buffer, data) = (cpu.allocate(8), cpu.allocate(100));
        cpu.host.audio.mixer().buffers.insert(buffer, super::Buffer { data, size: 100, references: 1, ..super::Buffer::default() });
        assert_eq!(super::add_ref_buffer(&mut cpu, buffer), 2);
        assert_eq!(super::release_buffer(&mut cpu, buffer), 1);
        assert!(!cpu.host.quarantine.contains(&data));
        assert_eq!(super::release_buffer(&mut cpu, buffer), 0);
        assert!(cpu.host.audio.mixer().buffers.is_empty());
        assert!(cpu.host.quarantine.contains(&data) && cpu.host.quarantine.contains(&buffer));
        // A late Release finds nothing and frees nothing twice.
        assert_eq!(super::release_buffer(&mut cpu, buffer), 0);
        assert_eq!(cpu.host.audio.freed, 1);
        assert_eq!(super::add_ref_buffer(&mut cpu, buffer), 1);
    }

    #[test]
    fn frequent_rounds_make_all_the_sound_that_is_due() {
        let start = Instant::now();
        let (mut last, mut made) = (start, 0);
        // Ten seconds of rounds 1.23 ms apart.
        for round in 1..=8130u64 {
            let (frames, reached) = frames_due(last, start + Duration::from_micros(round * 1230));
            made += frames;
            last = reached;
        }
        let due = (8130.0 * 0.00123 * MIX_RATE) as usize;
        assert!(made <= due && due - made <= 1, "{made} of {due}");
    }

    #[test]
    fn a_long_stall_makes_only_its_last_part() {
        let start = Instant::now();
        let now = start + Duration::from_secs(3);
        assert_eq!(frames_due(start, now), ((MAX_MIX_SECONDS * MIX_RATE) as usize, now));
    }

    #[test]
    fn a_buffer_played_after_a_stall_counts_only_the_time_since_play() {
        let mut cpu = crate::cpu::test_cpu();
        let (buffer, data) = (cpu.allocate(8), cpu.allocate(88_200));
        let made = super::Buffer { data, size: 88_200, channels: 2, bits: 16, frequency: 22_050.0, references: 1, ..super::Buffer::default() };
        cpu.host.audio.mixer().buffers.insert(buffer, made);
        // The game was busy for a second (the title loading) before it plays.
        cpu.host.audio.mixer().last_mix = Instant::now().checked_sub(Duration::from_secs(1)).unwrap();
        super::play(&mut cpu, buffer, super::PLAY_LOOPING);
        super::pump(&mut cpu);
        let position = super::buffer_now(&cpu, buffer).position;
        // 88,200 bytes are a second of this sound. The quarter second a stall
        // is mixed for, put on the new buffer, was 22,050 bytes: the title
        // music's burst and silence.
        assert!(position < 4_410.0, "the buffer ran {position} bytes ahead at once");
    }

    #[test]
    fn a_buffer_stopped_after_a_stall_has_played_up_to_the_stop() {
        let mut cpu = crate::cpu::test_cpu();
        let (buffer, data) = (cpu.allocate(8), cpu.allocate(88_200));
        let made = super::Buffer { data, size: 88_200, channels: 2, bits: 16, frequency: 22_050.0, playing: true, looping: true, references: 1, ..super::Buffer::default() };
        cpu.host.audio.mixer().buffers.insert(buffer, made);
        cpu.host.audio.mixer().last_mix = Instant::now().checked_sub(Duration::from_millis(100)).unwrap();
        super::stop(&mut cpu, buffer);
        let position = super::buffer_now(&cpu, buffer).position;
        // The hundred milliseconds before the stop are 8,820 bytes.
        assert!(!super::buffer_now(&cpu, buffer).playing);
        assert!(position > 8_000.0 && position < 10_000.0, "{position}");
    }

    /// A mixer with one second of sound that plays in a loop, and its buffer's address.
    fn playing_mixer(cpu: &mut crate::cpu::Cpu) -> u32 {
        let (buffer, data) = (cpu.allocate(8), cpu.allocate(88_200));
        let made = super::Buffer { data, size: 88_200, channels: 2, bits: 16, frequency: 22_050.0, playing: true, looping: true, references: 1, ..super::Buffer::default() };
        let samples = super::Samples::of(cpu);
        let mut mixer = cpu.host.audio.mixer();
        mixer.samples = samples;
        mixer.buffers.insert(buffer, made);
        buffer
    }

    #[test]
    fn sound_plays_on_by_itself_while_the_game_stands_still() {
        // GitHub dwn-rust #2: each pause of the game silenced everything.
        let mut cpu = crate::cpu::test_cpu();
        let buffer = playing_mixer(&mut cpu);
        let start = Instant::now();
        {
            let mut mixer = cpu.host.audio.mixer();
            (mixer.last_mix, mixer.game_seen) = (start, start);
            for round in 1..=60 {
                mixer.round_alone(start + round * super::ROUND);
            }
        }
        // 300 ms of 88,200 bytes a second.
        let position = super::buffer_now(&cpu, buffer).position;
        assert!((position - 26_460.0).abs() < 16.0, "{position}");
    }

    #[test]
    fn a_long_pause_of_the_game_is_silent_and_the_sound_goes_on_where_it_was() {
        // A stream's buffer would repeat itself: the game writes about a second ahead.
        let mut cpu = crate::cpu::test_cpu();
        let buffer = playing_mixer(&mut cpu);
        let start = Instant::now();
        let end = start + Duration::from_secs(3);
        {
            let mut mixer = cpu.host.audio.mixer();
            (mixer.last_mix, mixer.game_seen) = (start, start);
            for round in 1..=600 {
                mixer.round_alone(start + round * super::ROUND);
            }
        }
        let held = super::buffer_now(&cpu, buffer).position;
        assert!((held - 44_100.0).abs() < 500.0, "{held}: not the first half second");
        let samples = super::Samples::of(&cpu);
        cpu.host.audio.mixer().catch_up(samples, end + Duration::from_millis(10));
        let position = super::buffer_now(&cpu, buffer).position;
        assert!((position - held - 882.0).abs() < 16.0, "{position} after {held}: the pause was made up for");
    }

    #[test]
    fn a_dry_device_gets_a_reserve_and_a_full_one_no_more() {
        assert_eq!(feed(0, 44), (CUSHION, 0));
        assert_eq!(feed(1000, 44), (0, 0));
        assert_eq!(feed(MOST_QUEUED, 44), (0, 44));
        // After a stall, only the end of what is new follows the reserve.
        assert_eq!(feed(0, 11_025), (CUSHION, 11_025 - CUSHION));
    }

    #[test]
    fn mixer_volume_scales_music_in_proportion() {
        assert_eq!(music_gain(0), 0.0);
        assert_eq!(music_gain(0xffff), 1.0);
        assert_eq!(music_gain(0x1_0000), 1.0);
        assert!((music_gain(25000) - 0.381).abs() < 0.001);
    }
}
