//! The window, through SDL3, which is loaded when the game starts. Without it
//! the game still runs, with no window, for tests.

use crate::cpu::Cpu;
use crate::host::{gamepad, hotkeys};
use crate::host::gl::{self, Cover, Gl};
use crate::host::present::Present;
use crate::host::scaling::{self, Mode};
use crate::sys;
use std::collections::VecDeque;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::time::{Duration, Instant};

/// SDL hints set before SDL starts. Relative mode (the window holds the mouse)
/// moves by the system's pointer speed and acceleration, not raw counts, which
/// feel slow. Text input stays on from the window's start (typed characters
/// reach the game as WM_CHAR), which on a Steam Deck in game mode would show
/// Steam's on-screen keyboard over the game: SDL's text input shows the screen
/// keyboard on some platforms, so it is switched off.
const SDL_HINTS: [(&CStr, &CStr); 2] = [
    (c"SDL_MOUSE_RELATIVE_SYSTEM_SCALE", c"1"),
    (c"SDL_ENABLE_SCREEN_KEYBOARD", c"0"),
];

mod dialog;

const INIT_VIDEO: u32 = 0x20;
const INIT_GAMEPAD: u32 = 0x2000;
const WINDOW_FULLSCREEN: u64 = 0x1;
const WINDOW_OPENGL: u64 = 0x2;
const WINDOW_RESIZABLE: u64 = 0x20;
const GL_CONTEXT_MAJOR_VERSION: c_int = 17;
const GL_CONTEXT_MINOR_VERSION: c_int = 18;
const GL_CONTEXT_PROFILE_MASK: c_int = 20;
const GL_CONTEXT_PROFILE_CORE: c_int = 1;
/// Where an SDL_Surface keeps its pixels.
const SURFACE_PIXELS: usize = 24;
const LOGICAL_LETTERBOX: c_int = 2;
const LOGICAL_INTEGER_SCALE: c_int = 4;
/// SDL_ScaleMode: nearest, linear, and (SDL 3.4 on) pixel art.
const SCALE_NEAREST: c_int = 0;
const SCALE_LINEAR: c_int = 1;
const SCALE_PIXELART: c_int = 2;
const PIXELFORMAT_RGB565: u32 = 0x1515_1002;
const PIXELFORMAT_RGBA32: u32 = 0x1676_2004;
const PIXELFORMAT_XRGB8888: u32 = 0x1616_1804;
const ICON_SIZE: c_int = 64;
const TEXTUREACCESS_STREAMING: c_int = 1;
const EVENT_QUIT: u32 = 0x100;
const EVENT_KEY_DOWN: u32 = 0x300;
const EVENT_KEY_UP: u32 = 0x301;
const EVENT_TEXT_INPUT: u32 = 0x303;
const KEY_LEFT_SHIFT: u32 = 0x4000_00e1;
const SCANCODE_LEFT_SHIFT: u32 = 225;
const EVENT_MOUSE_MOTION: u32 = 0x400;
const EVENT_MOUSE_BUTTON_DOWN: u32 = 0x401;
const EVENT_MOUSE_BUTTON_UP: u32 = 0x402;
const EVENT_MOUSE_WHEEL: u32 = 0x403;
const EVENT_GAMEPAD_AXIS: u32 = 0x650;
const EVENT_GAMEPAD_BUTTON_DOWN: u32 = 0x651;
const EVENT_GAMEPAD_BUTTON_UP: u32 = 0x652;
const EVENT_GAMEPAD_ADDED: u32 = 0x653;
const EVENT_GAMEPAD_REMOVED: u32 = 0x654;
const WINDOW_SCALE: c_int = 2;
const WIDTH: c_int = crate::host::GAME_WIDTH as c_int;
const HEIGHT: c_int = crate::host::GAME_HEIGHT as c_int;
/// The rows of the game's screen that the window shows (`GAME_VIEW_HEIGHT`).
const VIEW_HEIGHT: c_int = crate::host::GAME_VIEW_HEIGHT as c_int;
/// Longer than a frame at 30 a second, so a game that flips is shown only at its flips.
const NOT_FLIPPING: Duration = Duration::from_millis(50);
/// How often a game that draws to the front buffer without flipping is shown.
const REFRESH: Duration = Duration::from_micros(16_667);
/// The refresh assumed when the display doesn't say, or there's no window.
pub const DEFAULT_REFRESH: Duration = REFRESH;
const MK_LBUTTON: u32 = 1;
const MK_RBUTTON: u32 = 2;
const MK_MBUTTON: u32 = 0x10;
const MK_XBUTTON1: u32 = 0x20;
const MK_XBUTTON2: u32 = 0x40;
const WM_LBUTTONDBLCLK: u32 = 0x203;
const WM_RBUTTONDBLCLK: u32 = 0x206;
const WM_MBUTTONDOWN: u32 = 0x207;
const WM_MBUTTONUP: u32 = 0x208;
const WM_MBUTTONDBLCLK: u32 = 0x209;
const WM_XBUTTONDBLCLK: u32 = 0x20d;
const WM_MOUSEWHEEL: u32 = 0x20a;
const WM_XBUTTONDOWN: u32 = 0x20b;
const WM_XBUTTONUP: u32 = 0x20c;
/// One notch of a wheel, as Windows counts it.
const WHEEL_DELTA: f32 = 120.0;
const WM_CLOSE: u32 = 0x10;
const WM_KEYDOWN: u32 = 0x100;
pub const WM_SYSKEYDOWN: u32 = 0x104;
const WM_SYSKEYUP: u32 = 0x105;
const WM_SYSCHAR: u32 = 0x106;
/// The virtual key of Alt.
pub const VK_MENU: u32 = 0x12;
const KEY_ENTER: u32 = 13;
const KEY_LEFT_ALT: u32 = 0x4000_00e2;
const SCANCODE_LEFT_ALT: u32 = 226;
/// SDL_Keymod: left Alt, both Ctrl keys and AltGr.
const MOD_LEFT_ALT: u32 = 0x100;
const MOD_CTRL: u32 = 0xc0;
const MOD_ALTGR: u32 = 0x4000;
const WM_KEYUP: u32 = 0x101;
const WM_CHAR: u32 = 0x102;
const WM_MOUSEMOVE: u32 = 0x200;
const WM_LBUTTONDOWN: u32 = 0x201;
const WM_LBUTTONUP: u32 = 0x202;
const WM_RBUTTONDOWN: u32 = 0x204;
const WM_RBUTTONUP: u32 = 0x205;
/// How long a note from `host::show_note` stays on screen.
const NOTE_TIME: std::time::Duration = std::time::Duration::from_secs(3);
const BLEND_NONE: u32 = 0;
const BLEND_ALPHA: u32 = 1;
const MESSAGEBOX_ERROR: u32 = 0x10;

/// An SDL_Event is a union of at most 128 bytes.
#[repr(C, align(8))]
pub(crate) struct Event(pub(crate) [u8; 128]);

impl Event {
    pub(crate) fn u32_at(&self, at: usize) -> u32 {
        u32::from_le_bytes(self.0[at..at + 4].try_into().unwrap())
    }
    pub(crate) fn f32_at(&self, at: usize) -> f32 {
        f32::from_bits(self.u32_at(at))
    }
    fn set_f32(&mut self, at: usize, value: f32) {
        self.0[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    fn set_u32(&mut self, at: usize, value: u32) {
        self.0[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    fn u64_at(&self, at: usize) -> u64 {
        u64::from_le_bytes(self.0[at..at + 8].try_into().unwrap())
    }
}

/// The window drawn with OpenGL, which Glide then draws with too. Pictures
/// reach the window as textures, and the frame counter and the dialog are
/// drawn by SDL into a surface that goes over them.
struct GlScreen {
    gl: &'static Gl,
    cover: Cover,
    /// The scaling's filter and the vivid colours (`scaling.rs`).
    present: Present,
    /// For pictures that come as pixels: DirectDraw's, or the rasterizer's.
    frame: u32,
    /// The size of what `frame` holds.
    frame_size: (c_int, c_int),
    /// The surface's pixels on the card.
    overlay: u32,
    /// 640x480, drawn to through `Video::renderer`.
    surface: Pointer,
    /// The texture last shown, which the dialog dims.
    shown: u32,
    /// Whether the surface went over it.
    overlay_shown: bool,
    /// The overlay's pixels (`Video::hud`) on the card.
    hud_texture: u32,
    /// Whether the overlay goes over the picture.
    hud_shown: bool,
    swap: unsafe extern "C" fn(Pointer) -> bool,
    size: unsafe extern "C" fn(Pointer, *mut c_int, *mut c_int) -> bool,
    size_in_pixels: unsafe extern "C" fn(Pointer, *mut c_int, *mut c_int) -> bool,
    flush: unsafe extern "C" fn(Pointer) -> bool,
}

/// What to put in the window.
enum Picture {
    /// A texture, with the game's top row first.
    Texture(u32),
    /// Pixels: their size, OpenGL format and type.
    Pixels(*const c_void, c_int, c_int, u32, u32),
    /// What was shown last.
    Last,
}

impl GlScreen {
    /// Makes the window's OpenGL context and what drawing to it needs. None,
    /// with the reason printed, if this machine's OpenGL won't do. Software
    /// OpenGL is turned down unless `forced`, since the rasterizer is faster.
    unsafe fn open(library: Pointer, window: Pointer, forced: bool) -> Option<(GlScreen, Pointer, bool)> {
        let create_context: unsafe extern "C" fn(Pointer) -> Pointer = symbol(library, "SDL_GL_CreateContext");
        let destroy_context: unsafe extern "C" fn(Pointer) -> bool = symbol(library, "SDL_GL_DestroyContext");
        let address: unsafe extern "C" fn(*const c_char) -> Pointer = symbol(library, "SDL_GL_GetProcAddress");
        let set_interval: unsafe extern "C" fn(c_int) -> bool = symbol(library, "SDL_GL_SetSwapInterval");
        let create_surface: unsafe extern "C" fn(c_int, c_int, u32) -> Pointer = symbol(library, "SDL_CreateSurface");
        let software_renderer: unsafe extern "C" fn(Pointer) -> Pointer = symbol(library, "SDL_CreateSoftwareRenderer");
        let context = create_context(window);
        // Mesa's llvmpipe can put in its own fault handlers, which only print
        // "Segmentation fault": the runtime's crash report takes them back.
        crate::sys::catch_faults();
        if context.is_null() {
            crate::runlog::say("no OpenGL 3.3 here, so the processor draws");
            return None;
        }
        GL_CONTEXT.store(context, std::sync::atomic::Ordering::Relaxed);
        GL_HELD.store(true, std::sync::atomic::Ordering::Release);
        GL_WINDOW.store(window, std::sync::atomic::Ordering::Relaxed);
        let _ = MAKE_CURRENT.set(symbol(library, "SDL_GL_MakeCurrent"));
        let _ = GET_ERROR.set(symbol(library, "SDL_GetError"));
        let finish = address(c"glFinish".as_ptr());
        if !finish.is_null() {
            let _ = GL_FINISH.set(std::mem::transmute::<Pointer, unsafe extern "C" fn()>(finish));
        }
        let made = (|| {
            let gl = Gl::load(address)?;
            // Anti-aliasing's functions, from the same context (none: it stays off).
            recomp_msaa::load(address);
            let (renderer, version) = (gl.string(gl::RENDERER), gl.string(gl::VERSION));
            let lower = renderer.to_lowercase();
            if !forced && ["llvmpipe", "softpipe", "swrast", "software"].iter().any(|name| lower.contains(name)) {
                crate::runlog::say(&format!("OpenGL here is software ({renderer}), so the processor draws"));
                return None;
            }
            crate::runlog::say(&format!("OpenGL {version} on {renderer}"));
            let cover = match Cover::new(&gl) {
                Ok(cover) => cover,
                Err(problem) => {
                    crate::runlog::say(&format!("OpenGL can't be used, so the processor draws: {problem}"));
                    return None;
                }
            };
            let present = match Present::new(&gl) {
                Ok(present) => present,
                Err(problem) => {
                    crate::runlog::say(&format!("OpenGL can't be used, so the processor draws: {problem}"));
                    return None;
                }
            };
            let surface = create_surface(WIDTH, HEIGHT, PIXELFORMAT_RGBA32);
            let renderer = if surface.is_null() { surface } else { software_renderer(surface) };
            if renderer.is_null() {
                return None;
            }
            let (frame, overlay, hud_texture) = (gl.texture(gl::LINEAR), gl.texture(gl::NEAREST), gl.texture(gl::NEAREST));
            let screen = GlScreen {
                gl: Box::leak(Box::new(gl)),
                cover,
                present,
                frame_size: (WIDTH, HEIGHT),
                frame,
                overlay,
                surface,
                shown: 0,
                overlay_shown: false,
                hud_texture,
                hud_shown: false,
                swap: symbol(library, "SDL_GL_SwapWindow"),
                size: symbol(library, "SDL_GetWindowSize"),
                size_in_pixels: symbol(library, "SDL_GetWindowSizeInPixels"),
                flush: symbol(library, "SDL_FlushRenderer"),
            };
            Some((screen, renderer))
        })();
        let Some((screen, renderer)) = made else {
            destroy_context(context);
            return None;
        };
        let vsync = if std::env::var_os("RECOMP_NO_VSYNC").is_none() {
            set_interval(1)
        } else {
            set_interval(0);
            false
        };
        Some((screen, renderer, vsync))
    }

    /// Where the picture is in a window of this size, by the chosen scaling: x, y, width and
    /// height, in the window's pixels or in its points (the mouse's units).
    fn area(&self, window: Pointer, in_pixels: bool) -> (c_int, c_int, c_int, c_int) {
        let (mut width, mut height) = (0, 0);
        unsafe { (if in_pixels { self.size_in_pixels } else { self.size })(window, &mut width, &mut height) };
        let mode = scaling::mode();
        if in_pixels || mode != Mode::Pixel {
            return scaling::area(mode, (width, height), (WIDTH, VIEW_HEIGHT));
        }
        // Whole steps are counted in pixels, and a point is more than one on a scaled screen.
        let (mut wide, mut high) = (0, 0);
        unsafe { (self.size_in_pixels)(window, &mut wide, &mut high) };
        let (x, y, across, down) = scaling::area(mode, (wide, high), (WIDTH, VIEW_HEIGHT));
        let (along, up) = (width as f32 / wide.max(1) as f32, height as f32 / high.max(1) as f32);
        ((x as f32 * along).round() as c_int, (y as f32 * up).round() as c_int, (across as f32 * along).round() as c_int, (down as f32 * up).round() as c_int)
    }
}

type Pointer = *mut c_void;

/// The window's OpenGL context. It is current on one thread at a time, and only the
/// thread that has the turn (threads.rs, tinsel.rs) draws. It stays with the thread that
/// drew last: one that wants to draw asks for it (`gl_acquire`), and the thread that has
/// it gives it up where it waits for its turn (`gl_give`). Until 2026-12-25 it went along
/// at every change of the turn, which is dozens of times a tick with Tinsel's processes,
/// each time with a wait for the graphics card (`glFinish`), and each new process took it
/// on a new thread. On an NVIDIA card under Windows that first time took about 12 ms, so
/// each line of dialogue, which starts several processes, stopped the game for 60 to
/// 220 ms, and the hand-overs took 82% of all time (measured; GitHub dwn-rust #2).
static GL_CONTEXT: std::sync::atomic::AtomicPtr<c_void> = std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());
static GL_WINDOW: std::sync::atomic::AtomicPtr<c_void> = std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());
static MAKE_CURRENT: std::sync::OnceLock<unsafe extern "C" fn(Pointer, Pointer) -> bool> = std::sync::OnceLock::new();
static GET_ERROR: std::sync::OnceLock<unsafe extern "C" fn() -> *const c_char> = std::sync::OnceLock::new();
static GL_FINISH: std::sync::OnceLock<unsafe extern "C" fn()> = std::sync::OnceLock::new();

thread_local! {
    /// Whether the context is current on this host thread. It's made on the
    /// game's first thread, which has it from the start.
    static HAS_GL: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// Whether the context is current on some thread.
static GL_HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Whether the thread that has the turn waits for the context.
static GL_WANTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Gives the context to a thread that asked for it. For a thread that waits for its turn,
/// each time it wakes.
pub fn gl_give() {
    if GL_WANTED.load(std::sync::atomic::Ordering::Acquire) {
        gl_release();
    }
}

/// Marks a new host thread as not having the context yet.
pub fn gl_not_here() {
    HAS_GL.with(|has| has.set(false));
}

/// Gives up the context, if this thread has it: for another that wants it, or because
/// this thread ends. Everything drawn so far has to be done before another takes it.
pub fn gl_release() {
    let context = GL_CONTEXT.load(std::sync::atomic::Ordering::Relaxed);
    if context.is_null() || !HAS_GL.with(|has| has.get()) {
        return;
    }
    if let Some(finish) = GL_FINISH.get() {
        unsafe { finish() };
    }
    if let Some(make_current) = MAKE_CURRENT.get() {
        if !unsafe { make_current(GL_WINDOW.load(std::sync::atomic::Ordering::Relaxed), std::ptr::null_mut()) } {
            gl_problem("release");
        }
    }
    HAS_GL.with(|has| has.set(false));
    GL_HELD.store(false, std::sync::atomic::Ordering::Release);
}

/// Takes the context before drawing, on the thread that has the turn. The thread that has
/// it waits for its turn, and is woken until it has let go.
pub fn gl_acquire() {
    let context = GL_CONTEXT.load(std::sync::atomic::Ordering::Relaxed);
    if context.is_null() || HAS_GL.with(|has| has.get()) {
        return;
    }
    const PATIENCE: Duration = Duration::from_secs(2);
    let started = Instant::now();
    while GL_HELD.load(std::sync::atomic::Ordering::Acquire) {
        if started.elapsed() > PATIENCE {
            gl_problem("request");
            break;
        }
        GL_WANTED.store(true, std::sync::atomic::Ordering::Release);
        super::threads::wake_waiting();
        super::tinsel::wake_waiting();
        std::thread::sleep(Duration::from_micros(50));
    }
    GL_WANTED.store(false, std::sync::atomic::Ordering::Release);
    if let Some(make_current) = MAKE_CURRENT.get() {
        if !unsafe { make_current(GL_WINDOW.load(std::sync::atomic::Ordering::Relaxed), context) } {
            gl_problem("move");
        }
    }
    HAS_GL.with(|has| has.set(true));
    GL_HELD.store(true, std::sync::atomic::Ordering::Release);
}

/// Says once that moving the context between threads failed.
fn gl_problem(what: &str) {
    static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !SAID.swap(true, std::sync::atomic::Ordering::Relaxed) {
        let error = GET_ERROR.get().map_or(String::new(), |get_error| unsafe { std::ffi::CStr::from_ptr(get_error()).to_string_lossy().into_owned() });
        println!("OpenGL: the context's {what} on {:?} failed: {error}", std::thread::current().name());
    }
}

pub(crate) unsafe fn symbol<T: Copy>(library: Pointer, name: &str) -> T {
    let found = sys::symbol(library, name);
    assert!(!found.is_null(), "this SDL3 has no {name}");
    std::mem::transmute_copy(&found)
}

pub struct Video {
    window: Pointer,
    /// A key that runs a port hotkey was pressed: the text its press brings is not typed.
    hotkey_typed: bool,
    /// Draws to the window, or with OpenGL to the surface that goes over the picture.
    renderer: Pointer,
    /// The game's picture in a window SDL draws (no OpenGL).
    texture: Pointer,
    /// Whether that texture takes 32-bit pixels instead of the game's 16-bit ones.
    true_colour: bool,
    gl: Option<GlScreen>,
    last_present: Instant,
    /// The last frame shown: whether it was Glide's, and its swap or flip count.
    shown_frame: Option<(bool, u64)>,
    stats: bool,
    /// A short line over the game and when it began (`host::show_note`).
    note: Option<(String, Instant)>,
    frame_times: VecDeque<f32>,
    /// The frame counter and notes, drawn by the `recomp-hud` crate.
    hud: Option<recomp_hud::Hud>,
    fullscreen: bool,
    /// Whether presenting waits for the display's refresh.
    vsync: bool,
    set_swap_interval: unsafe extern "C" fn(c_int) -> bool,
    set_render_vsync: unsafe extern "C" fn(Pointer, c_int) -> bool,
    display_for_window: unsafe extern "C" fn(Pointer) -> u32,
    display_mode: unsafe extern "C" fn(u32) -> *const DisplayMode,
    /// True while the game holds the cursor in place during a drag, so the
    /// pointer follows the mouse's movement rather than its position.
    relative: bool,
    /// Movement below a game pixel, kept for the next event.
    remainder: (f32, f32),
    set_relative: unsafe extern "C" fn(Pointer, bool) -> bool,
    to_window: unsafe extern "C" fn(Pointer, f32, f32, *mut f32, *mut f32) -> bool,
    warp_mouse: unsafe extern "C" fn(Pointer, f32, f32),
    create_texture: unsafe extern "C" fn(Pointer, u32, c_int, c_int, c_int) -> Pointer,
    update_texture: unsafe extern "C" fn(Pointer, *const c_void, *const c_void, c_int) -> bool,
    render_clear: unsafe extern "C" fn(Pointer) -> bool,
    render_texture: unsafe extern "C" fn(Pointer, Pointer, *const c_void, *const c_void) -> bool,
    set_texture_blend: unsafe extern "C" fn(Pointer, u32) -> bool,
    destroy_texture: unsafe extern "C" fn(Pointer),
    render_present: unsafe extern "C" fn(Pointer) -> bool,
    poll_event: unsafe extern "C" fn(*mut Event) -> bool,
    convert_coordinates: unsafe extern "C" fn(Pointer, *mut Event) -> bool,
    set_fullscreen: unsafe extern "C" fn(Pointer, bool) -> bool,
    open_gamepad: unsafe extern "C" fn(u32) -> Pointer,
    set_blend: unsafe extern "C" fn(Pointer, u32) -> bool,
    set_color: unsafe extern "C" fn(Pointer, u8, u8, u8, u8) -> bool,
    fill_rect: unsafe extern "C" fn(Pointer, *const f32) -> bool,
    draw_line: unsafe extern "C" fn(Pointer, f32, f32, f32, f32) -> bool,
    debug_text: unsafe extern "C" fn(Pointer, f32, f32, *const c_char) -> bool,
    set_scale: unsafe extern "C" fn(Pointer, f32, f32) -> bool,
    show_cursor: unsafe extern "C" fn() -> bool,
    hide_cursor: unsafe extern "C" fn() -> bool,
    /// The scaling of a window SDL draws (no OpenGL): the renderer's logical size and its
    /// texture's filter.
    set_logical: unsafe extern "C" fn(Pointer, c_int, c_int, c_int) -> bool,
    set_scale_mode: unsafe extern "C" fn(Pointer, c_int) -> bool,
}

impl Video {
    /// Opens the window, or returns None if SDL3 isn't there or has no display.
    pub fn open(title: &str, icon: &'static [u8]) -> Option<Video> {
        if std::env::var_os("RECOMP_HEADLESS").is_some() {
            return None;
        }
        // The launcher's choices of scaling and vivid colours (or the command line's).
        scaling::from_environment();
        unsafe {
            let library = sys::open_sdl();
            if library.is_null() {
                return None;
            }
            let init: unsafe extern "C" fn(u32) -> bool = symbol(library, "SDL_Init");
            let create_window: unsafe extern "C" fn(*const c_char, c_int, c_int, u64) -> Pointer = symbol(library, "SDL_CreateWindow");
            let create_renderer: unsafe extern "C" fn(Pointer, *const c_char) -> Pointer = symbol(library, "SDL_CreateRenderer");
            let set_logical: unsafe extern "C" fn(Pointer, c_int, c_int, c_int) -> bool = symbol(library, "SDL_SetRenderLogicalPresentation");
            let create_texture: unsafe extern "C" fn(Pointer, u32, c_int, c_int, c_int) -> Pointer = symbol(library, "SDL_CreateTexture");
            let hide_cursor: unsafe extern "C" fn() -> bool = symbol(library, "SDL_HideCursor");
            let set_hint: unsafe extern "C" fn(*const c_char, *const c_char) -> bool = symbol(library, "SDL_SetHint");
            for (name, value) in SDL_HINTS {
                set_hint(name.as_ptr(), value.as_ptr());
            }
            if !init(INIT_VIDEO) {
                return None;
            }
            init(INIT_GAMEPAD); // The game runs without one.
            let name = CString::new(title).unwrap();
            // The window is drawn with OpenGL, so that Glide can draw on the
            // graphics card, unless the player chose the processor with
            // `RECOMP_GLIDE=cpu` or OpenGL 3.3 isn't to be had. `gpu` takes
            // software OpenGL too, for tests.
            let choice = std::env::var("RECOMP_GLIDE").unwrap_or_default();
            let mut window = std::ptr::null_mut();
            let mut screen = None;
            // The launcher, or --fullscreen, can ask for fullscreen. The window is made that
            // way: switched afterwards, it showed as a window, off to one side, until the
            // game first read its events, about a second later (user, 2026-12-04).
            let fullscreen = std::env::var_os("RECOMP_FULLSCREEN").is_some_and(|value| value == "1");
            let flags = WINDOW_RESIZABLE | if fullscreen { WINDOW_FULLSCREEN } else { 0 };
            if choice != "cpu" {
                let set_attribute: unsafe extern "C" fn(c_int, c_int) -> bool = symbol(library, "SDL_GL_SetAttribute");
                let destroy_window: unsafe extern "C" fn(Pointer) = symbol(library, "SDL_DestroyWindow");
                set_attribute(GL_CONTEXT_MAJOR_VERSION, 3);
                set_attribute(GL_CONTEXT_MINOR_VERSION, 3);
                set_attribute(GL_CONTEXT_PROFILE_MASK, GL_CONTEXT_PROFILE_CORE);
                window = create_window(name.as_ptr(), WIDTH * WINDOW_SCALE, VIEW_HEIGHT * WINDOW_SCALE, flags | WINDOW_OPENGL);
                if !window.is_null() {
                    screen = GlScreen::open(library, window, choice == "gpu");
                    if screen.is_none() {
                        destroy_window(window);
                        window = std::ptr::null_mut();
                    }
                }
            }
            if window.is_null() {
                window = create_window(name.as_ptr(), WIDTH * WINDOW_SCALE, VIEW_HEIGHT * WINDOW_SCALE, flags);
            }
            if window.is_null() {
                return None;
            }
            if icon.len() == ICON_SIZE as usize * ICON_SIZE as usize * 4 {
                let create_surface: unsafe extern "C" fn(c_int, c_int, u32, *const u8, c_int) -> Pointer = symbol(library, "SDL_CreateSurfaceFrom");
                let set_icon: unsafe extern "C" fn(Pointer, Pointer) -> bool = symbol(library, "SDL_SetWindowIcon");
                let surface = create_surface(ICON_SIZE, ICON_SIZE, PIXELFORMAT_RGBA32, icon.as_ptr(), ICON_SIZE * 4);
                if !surface.is_null() {
                    set_icon(window, surface);
                }
            }
            // Frames are shown at a refresh, so none is torn, and each stays
            // on screen for whole refreshes. `ddraw::wait_for_refresh` paces them.
            let (gl, renderer, texture, vsync) = match screen {
                Some((screen, renderer, vsync)) => (Some(screen), renderer, std::ptr::null_mut(), vsync),
                None => {
                    let renderer = create_renderer(window, std::ptr::null());
                    if renderer.is_null() {
                        return None;
                    }
                    let set_vsync: unsafe extern "C" fn(Pointer, c_int) -> bool = symbol(library, "SDL_SetRenderVSync");
                    let vsync = std::env::var_os("RECOMP_NO_VSYNC").is_none() && set_vsync(renderer, 1);
                    set_logical(renderer, WIDTH, VIEW_HEIGHT, LOGICAL_LETTERBOX);
                    let texture = create_texture(renderer, PIXELFORMAT_RGB565, TEXTUREACCESS_STREAMING, WIDTH, HEIGHT);
                    (None, renderer, texture, vsync)
                }
            };
            hide_cursor();
            // Windows gives a game the characters the player's keyboard layout types
            // (WM_CHAR), with Shift and dead keys, and text fields such as a save's
            // name take them; SDL gives them only while text input is on.
            let start_text_input: unsafe extern "C" fn(Pointer) -> bool = symbol(library, "SDL_StartTextInput");
            if !start_text_input(window) {
                println!("video: text input couldn't be turned on: typed names get no characters");
            }
            let set_fullscreen: unsafe extern "C" fn(Pointer, bool) -> bool = symbol(library, "SDL_SetWindowFullscreen");
            if fullscreen {
                // Wait until the system has made it so.
                let sync: unsafe extern "C" fn(Pointer) -> bool = symbol(library, "SDL_SyncWindow");
                sync(window);
            }
            let mut video = Video {
                window,
                hotkey_typed: false,
                renderer,
                texture,
                true_colour: false,
                gl,
                last_present: Instant::now(),
                shown_frame: None,
                stats: false,
                note: None,
                frame_times: VecDeque::with_capacity(recomp_hud::FRAMES),
                hud: recomp_hud::Hud::load(library, sys::symbol),
                fullscreen,
                vsync,
                set_swap_interval: symbol(library, "SDL_GL_SetSwapInterval"),
                set_render_vsync: symbol(library, "SDL_SetRenderVSync"),
                display_for_window: symbol(library, "SDL_GetDisplayForWindow"),
                display_mode: symbol(library, "SDL_GetCurrentDisplayMode"),
                relative: false,
                remainder: (0.0, 0.0),
                set_relative: symbol(library, "SDL_SetWindowRelativeMouseMode"),
                to_window: symbol(library, "SDL_RenderCoordinatesToWindow"),
                warp_mouse: symbol(library, "SDL_WarpMouseInWindow"),
                create_texture,
                update_texture: symbol(library, "SDL_UpdateTexture"),
                render_clear: symbol(library, "SDL_RenderClear"),
                render_texture: symbol(library, "SDL_RenderTexture"),
                set_texture_blend: symbol(library, "SDL_SetTextureBlendMode"),
                destroy_texture: symbol(library, "SDL_DestroyTexture"),
                render_present: symbol(library, "SDL_RenderPresent"),
                poll_event: symbol(library, "SDL_PollEvent"),
                convert_coordinates: symbol(library, "SDL_ConvertEventToRenderCoordinates"),
                set_fullscreen,
                open_gamepad: symbol(library, "SDL_OpenGamepad"),
                set_blend: symbol(library, "SDL_SetRenderDrawBlendMode"),
                set_color: symbol(library, "SDL_SetRenderDrawColor"),
                fill_rect: symbol(library, "SDL_RenderFillRect"),
                draw_line: symbol(library, "SDL_RenderLine"),
                debug_text: symbol(library, "SDL_RenderDebugText"),
                set_scale: symbol(library, "SDL_SetRenderScale"),
                show_cursor: symbol(library, "SDL_ShowCursor"),
                hide_cursor: symbol(library, "SDL_HideCursor"),
                set_logical,
                set_scale_mode: symbol(library, "SDL_SetTextureScaleMode"),
            };
            video.apply_scaling();
            if fullscreen {
                // With OpenGL on Wayland the buffer being drawn to can still have the size the
                // window was made with while the window already reports the screen's: the next
                // swap brings the new one. The opening logo, shown with that first buffer, was
                // placed for 1920x1080 in 1280x960 and stretched, off to the right and cut
                // (user, 2026-12-04). So two black pictures go first.
                for _ in 0..2 {
                    video.present_gl(Picture::Last, false);
                }
            }
            Some(video)
        }
    }
}

/// Frame rate and a graph of recent frames, over the picture: each column is a
/// frame, as tall as it took. The lines mark 60 and 30 frames a second.
/// The start of SDL_DisplayMode, up to the refresh rate.
#[repr(C)]
pub struct DisplayMode {
    display: u32,
    format: u32,
    width: c_int,
    height: c_int,
    pixel_density: f32,
    refresh_rate: f32,
}

impl Video {
    /// How long the display's refresh takes, where the window is now.
    pub fn refresh(&self) -> Duration {
        const SLOWEST: f32 = 24.0;
        let mode = unsafe { (self.display_mode)((self.display_for_window)(self.window)) };
        match unsafe { mode.as_ref() } {
            Some(mode) if mode.refresh_rate >= SLOWEST => Duration::from_secs_f32(1.0 / mode.refresh_rate),
            _ => DEFAULT_REFRESH,
        }
    }

    pub fn vsync(&self) -> bool {
        self.vsync
    }

    /// Puts the chosen scaling in the window when SDL draws it (no OpenGL, which reads the
    /// choice at each frame): the renderer's logical size and the texture's filter. Sharp is SDL's
    /// pixel-art filter where it has one, else the blend.
    fn apply_scaling(&mut self) {
        if self.gl.is_some() {
            return;
        }
        let (presentation, filter) = match scaling::mode() {
            Mode::Smooth | Mode::Enhanced => (LOGICAL_LETTERBOX, SCALE_LINEAR),
            Mode::Sharp => (LOGICAL_LETTERBOX, SCALE_PIXELART),
            Mode::Pixel => (LOGICAL_INTEGER_SCALE, SCALE_NEAREST),
        };
        unsafe {
            (self.set_logical)(self.renderer, WIDTH, VIEW_HEIGHT, presentation);
            if !(self.set_scale_mode)(self.texture, filter) {
                (self.set_scale_mode)(self.texture, SCALE_LINEAR);
            }
        }
    }

    /// Turns waiting for the display's refresh on or off while the game runs.
    /// Returns whether it's on now: a driver can refuse either.
    fn set_vsync(&mut self, wanted: bool) -> bool {
        gl_acquire();
        let done = unsafe {
            match self.gl {
                Some(_) => (self.set_swap_interval)(wanted as c_int),
                None => (self.set_render_vsync)(self.renderer, wanted as c_int),
            }
        };
        if done {
            self.vsync = wanted;
        }
        self.vsync
    }

    /// OpenGL, when the window is drawn with it.
    pub fn gl(&self) -> Option<&'static Gl> {
        gl_acquire();
        self.gl.as_ref().map(|screen| screen.gl)
    }

    /// Turns a mouse event's window position into the game's.
    fn convert(&self, event: &mut Event) {
        let Some(screen) = self.gl.as_ref() else {
            unsafe { (self.convert_coordinates)(self.renderer, event) };
            return;
        };
        let kind = event.u32_at(0);
        if !matches!(kind, EVENT_MOUSE_MOTION | EVENT_MOUSE_BUTTON_DOWN | EVENT_MOUSE_BUTTON_UP) {
            return;
        }
        let (x, y, width, height) = screen.area(self.window, false);
        let (across, down) = (WIDTH as f32 / width as f32, VIEW_HEIGHT as f32 / height as f32);
        event.set_f32(28, (event.f32_at(28) - x as f32) * across);
        event.set_f32(32, (event.f32_at(32) - y as f32) * down);
        if kind == EVENT_MOUSE_MOTION {
            event.set_f32(36, event.f32_at(36) * across);
            event.set_f32(40, event.f32_at(40) * down);
        }
    }

    /// Where a game position is in the window.
    fn game_to_window(&self, x: f32, y: f32) -> (f32, f32) {
        let Some(screen) = self.gl.as_ref() else {
            let (mut window_x, mut window_y) = (0.0, 0.0);
            unsafe { (self.to_window)(self.renderer, x, y, &mut window_x, &mut window_y) };
            return (window_x, window_y);
        };
        let (left, top, width, height) = screen.area(self.window, false);
        (left as f32 + x * width as f32 / WIDTH as f32, top as f32 + y * height as f32 / VIEW_HEIGHT as f32)
    }

    /// Empties the surface that goes over the picture, for new drawing.
    fn clear_overlay(&self) {
        unsafe {
            (self.set_color)(self.renderer, 0, 0, 0, 0);
            (self.render_clear)(self.renderer);
        }
    }

    /// Puts a picture in the window with OpenGL, as large as fits, and over
    /// it what was drawn to the surface since `clear_overlay`.
    fn present_gl(&mut self, picture: Picture, overlay: bool) {
        self.draw_gl(picture, overlay);
        if let Some(screen) = self.gl.as_ref() {
            unsafe { (screen.swap)(self.window) };
        }
    }

    /// Makes SDL's texture take frames of this kind (`ddraw::WindowFrame::true_colour`): the
    /// game's gamma changes it, so only when the slider leaves its start or comes back.
    /// False if SDL can't, and the frame isn't shown then.
    fn take_format(&mut self, true_colour: bool) -> bool {
        if self.true_colour == true_colour {
            return true;
        }
        let format = if true_colour { PIXELFORMAT_XRGB8888 } else { PIXELFORMAT_RGB565 };
        let texture = unsafe { (self.create_texture)(self.renderer, format, TEXTUREACCESS_STREAMING, WIDTH, HEIGHT) };
        if texture.is_null() {
            return false;
        }
        unsafe { (self.destroy_texture)(self.texture) };
        self.texture = texture;
        self.true_colour = true_colour;
        // The filter belongs to the texture.
        self.apply_scaling();
        true
    }

    /// Draws the texture to a window without OpenGL, not yet presented.
    fn draw_sdl(&self) {
        unsafe {
            // The bars beside the picture take the draw colour, which the
            // frame counter leaves white.
            (self.set_color)(self.renderer, 0, 0, 0, 255);
            (self.render_clear)(self.renderer);
            // Only the rows the game draws in: an SDL_FRect of x, y, width, height.
            let shown = [0.0f32, 0.0, WIDTH as f32, VIEW_HEIGHT as f32];
            (self.render_texture)(self.renderer, self.texture, shown.as_ptr() as *const c_void, std::ptr::null());
        }
    }

    /// `window_picture` for a window SDL draws: the picture without its bars, drawn again
    /// and read back.
    fn window_picture_sdl(&self) -> Option<(u32, u32, Vec<u8>)> {
        const PIXELFORMAT_RGB24: u32 = 0x1710_1803;
        self.draw_sdl();
        unsafe {
            let library = sys::open_sdl();
            if library.is_null() {
                return None;
            }
            let read_pixels: unsafe extern "C" fn(Pointer, *const c_void) -> Pointer = symbol(library, "SDL_RenderReadPixels");
            let convert: unsafe extern "C" fn(Pointer, u32) -> Pointer = symbol(library, "SDL_ConvertSurface");
            let destroy: unsafe extern "C" fn(Pointer) = symbol(library, "SDL_DestroySurface");
            let read = read_pixels(self.renderer, std::ptr::null());
            if read.is_null() {
                return None;
            }
            let rgb = convert(read, PIXELFORMAT_RGB24);
            destroy(read);
            if rgb.is_null() {
                return None;
            }
            // SDL_Surface: flags, format, width, height, bytes a row, then the pixels.
            let sizes = (rgb as *const u8).add(8) as *const c_int;
            let (width, height, pitch) = (*sizes as usize, *sizes.add(1) as usize, *sizes.add(2) as usize);
            let pixels = *((rgb as *const u8).add(SURFACE_PIXELS) as *const *const u8);
            let rows = (0..height).flat_map(|y| std::slice::from_raw_parts(pixels.add(y * pitch), width * 3).iter().copied()).collect();
            destroy(rgb);
            Some((width as u32, height as u32, rows))
        }
    }

    /// What the window shows, as RGB with the top row first, for a script's
    /// `window` step: it's drawn again and read back.
    pub fn window_picture(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        if self.gl.is_none() {
            return self.window_picture_sdl();
        }
        let overlay = self.gl.as_ref()?.overlay_shown;
        self.draw_gl(Picture::Last, overlay);
        let screen = self.gl.as_ref()?;
        let (mut width, mut height) = (0, 0);
        let mut pixels;
        unsafe {
            (screen.size_in_pixels)(self.window, &mut width, &mut height);
            pixels = vec![0u8; (width * height * 3) as usize];
            (screen.gl.pixel_store)(gl::PACK_ALIGNMENT, 1);
            (screen.gl.read_pixels)(0, 0, width, height, gl::RGB, gl::UNSIGNED_BYTE, pixels.as_mut_ptr() as *mut c_void);
        }
        // The window's rows come bottom first.
        let rows: Vec<u8> = pixels.chunks((width * 3) as usize).rev().flatten().copied().collect();
        Some((width as u32, height as u32, rows))
    }

    fn draw_gl(&mut self, picture: Picture, overlay: bool) {
        gl_acquire();
        let Some(screen) = self.gl.as_mut() else { return };
        let gl = screen.gl;
        screen.overlay_shown = overlay;
        unsafe {
            match picture {
                Picture::Texture(texture) => screen.shown = texture,
                Picture::Pixels(pixels, width, height, format, kind) => {
                    (gl.bind_texture)(gl::TEXTURE_2D, screen.frame);
                    (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGB8 as i32, width, height, 0, format, kind, pixels);
                    screen.shown = screen.frame;
                    screen.frame_size = (width, height);
                }
                Picture::Last => {}
            }
            let (mut width, mut height) = (0, 0);
            (screen.size_in_pixels)(self.window, &mut width, &mut height);
            let (window_width, window_height) = (width, height);
            (gl.bind_framebuffer)(gl::FRAMEBUFFER, 0);
            (gl.viewport)(0, 0, width, height);
            (gl.disable)(gl::SCISSOR_TEST);
            (gl.disable)(gl::BLEND);
            (gl.color_mask)(1, 1, 1, 1);
            (gl.clear_color)(0.0, 0.0, 0.0, 1.0);
            (gl.clear)(gl::COLOR_BUFFER_BIT);
            let (x, y, width, height) = screen.area(self.window, true);
            (gl.viewport)(x, y, width, height);
            if screen.shown == screen.frame {
                // DirectDraw's picture, or the processor's: through the scaling's filter.
                let crop = VIEW_HEIGHT as f32 / HEIGHT as f32;
                let view = (screen.frame_size.0 as f32, screen.frame_size.1 as f32 * crop);
                let filter = scaling::filter(scaling::mode(), (window_width, window_height), (WIDTH, VIEW_HEIGHT));
                screen.present.draw(gl, screen.frame, screen.frame_size, view, (x, y, width, height), filter, scaling::vivid().amounts());
            } else if screen.shown != 0 {
                screen.cover.draw_top(gl, screen.shown, true, false, VIEW_HEIGHT as f32 / HEIGHT as f32);
            }
            if overlay {
                (screen.flush)(self.renderer);
                let pixels = *((screen.surface as *const u8).add(SURFACE_PIXELS) as *const *const c_void);
                (gl.bind_texture)(gl::TEXTURE_2D, screen.overlay);
                (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGBA8 as i32, WIDTH, HEIGHT, 0, gl::RGBA, gl::UNSIGNED_BYTE, pixels);
                // SDL blended onto nothing, so the colours are already
                // multiplied by their alpha.
                (gl.enable)(gl::BLEND);
                (gl.blend_func)(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
                screen.cover.draw_top(gl, screen.overlay, true, false, VIEW_HEIGHT as f32 / HEIGHT as f32);
                (gl.disable)(gl::BLEND);
            }
            if let Some(pixels) = self.hud.as_ref().filter(|_| screen.hud_shown).and_then(|hud| hud.pixels()) {
                // Its own corner of the window, at the window's resolution.
                (gl.viewport)(0, window_height - pixels.height, pixels.width, pixels.height);
                (gl.bind_texture)(gl::TEXTURE_2D, screen.hud_texture);
                (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGBA8 as i32, pixels.width, pixels.height, 0, gl::RGBA, gl::UNSIGNED_BYTE, pixels.data);
                (gl.enable)(gl::BLEND);
                (gl.blend_func)(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
                screen.cover.draw(gl, screen.hud_texture, true, false);
                (gl.disable)(gl::BLEND);
            }
        }
    }

    /// When the last frame was put on screen.
    pub fn last_present(&self) -> Instant {
        self.last_present
    }

    pub fn record_frame(&mut self, milliseconds: f32) {
        recomp_hud::record_frame(&mut self.frame_times, milliseconds);
    }

    /// Shows a line for `NOTE_TIME`, as `host::show_note` asks.
    pub fn show_note(&mut self, text: &str) {
        self.note = Some((text.to_string(), Instant::now()));
    }

    /// Whether a note is still to be shown.
    fn note_showing(&self) -> bool {
        self.note.as_ref().is_some_and(|(_, since)| since.elapsed() < NOTE_TIME)
    }

    /// Draws the frame counter, when it's on, and the note, on `renderer`
    /// with `scale` pixels to a unit.
    fn draw_hud(&self, renderer: Pointer, scale: f32) {
        let Some(hud) = self.hud.as_ref() else { return };
        let note = self.note.as_ref().filter(|_| self.note_showing()).map(|(text, _)| text.as_str());
        hud.draw(renderer, scale, self.stats.then_some(&self.frame_times), note);
    }

    /// Makes the overlay's surface for this window's height and empties it,
    /// and gives its renderer and the pixels a unit. None without OpenGL (the
    /// window's own renderer draws the overlay then, a unit a pixel of the
    /// game's 640x480 picture) or if SDL won't make it.
    fn hud_for_gl(&mut self) -> Option<(Pointer, f32)> {
        gl_acquire();
        let screen = self.gl.as_ref()?;
        let (mut width, mut height) = (0, 0);
        unsafe { (screen.size_in_pixels)(self.window, &mut width, &mut height) };
        let fit = self.hud.as_mut()?.fit(height)?;
        if fit.made {
            crate::runlog::say(&format!("overlay drawn at the window's resolution: {} pixels a unit, window {width}x{height}", fit.scale));
        }
        self.hud.as_ref()?.clear(fit.renderer);
        Some((fit.renderer, fit.scale))
    }
}

/// The nearest place on the game's picture to one the game asks for. The numbers are signed:
/// Discworld Noir's arrow keys step past the left and top edges.
fn kept_on_picture(x: u32, y: u32) -> (u32, u32) {
    ((x as i32).clamp(0, WIDTH as i32 - 1) as u32, (y as i32).clamp(0, VIEW_HEIGHT as i32 - 1) as u32)
}

/// The game's `SetCursorPos`. Games that scroll or turn on a drag put the cursor
/// back each frame and read how far it went. Only the game's pointer moves, so
/// the next mouse event would report the real cursor, still far away, and the
/// view would jump. While a button is held, the pointer follows the mouse's
/// movement instead.
pub fn set_cursor(cpu: &mut Cpu, x: u32, y: u32) {
    cpu.host.pointer = kept_on_picture(x, y);
    let held = cpu.host.mouse.buttons;
    if let Some(video) = cpu.host.video.as_mut() {
        if held != 0 && !video.relative {
            video.relative = true;
            video.remainder = (0.0, 0.0);
            unsafe { (video.set_relative)(video.window, true) };
        }
    }
}

/// Shows or hides the frame counter.
pub fn toggle_stats(cpu: &mut Cpu) {
    if let Some(video) = cpu.host.video.as_mut() {
        video.stats = !video.stats;
    }
}

impl Video {
    /// Replaces the 640x480 texture with one for Glide's larger picture.
    pub fn use_glide_size(&mut self, width: usize, height: usize) {
        unsafe {
            let texture = (self.create_texture)(self.renderer, PIXELFORMAT_XRGB8888, TEXTUREACCESS_STREAMING, width as c_int, height as c_int);
            if !texture.is_null() {
                self.texture = texture;
                self.true_colour = true;
            }
        }
    }
}

/// Shows an error to the player, in a box if SDL3 can, and always on the console.
pub fn show_error(title: &str, text: &str) {
    eprintln!("{text}");
    // A scripted run has nobody to close the box: it would wait for ever.
    if std::env::var_os("RECOMP_SCRIPT").is_some() {
        return;
    }
    unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            return;
        }
        let show: unsafe extern "C" fn(u32, *const c_char, *const c_char, Pointer) -> bool = symbol(library, "SDL_ShowSimpleMessageBox");
        let (title, text) = (CString::new(title).unwrap(), CString::new(text).unwrap());
        show(MESSAGEBOX_ERROR, title.as_ptr(), text.as_ptr(), std::ptr::null_mut());
    }
}

/// Asks the player a yes or no question over the game's window, for mods,
/// with the mouse, keys or a controller. See `dialog`. With no window, as in
/// scripted runs, the answer is the script's, yes unless an `answer:no` step
/// said otherwise.
pub fn ask(cpu: &mut Cpu, title: &str, text: &str, yes: &str, no: &str) -> bool {
    if cpu.host.video.is_none() || cpu.host.script.scripted {
        println!("question: {title} {}", if cpu.host.script.answer { yes } else { no });
        // A scripted run with a display shows the question once, so that a
        // `window` step can photograph it, and doesn't wait for an answer.
        if cpu.host.video.is_some() {
            dialog::show_once(cpu, title, text, yes, no);
        }
        return cpu.host.script.answer;
    }
    dialog::run(cpu, title, text, yes, no)
}

/// Windows virtual-key codes for the SDL keys the game cares about.
fn virtual_key(key: u32) -> Option<u32> {
    const SCANCODE_MASK: u32 = 0x4000_0000;
    Some(match key {
        97..=122 => key - 32,
        48..=57 | 13 | 27 | 8 | 9 | 32 => key,
        0x4000_004f => 0x27, // Right.
        0x4000_0050 => 0x25, // Left.
        0x4000_0051 => 0x28, // Down.
        0x4000_0052 => 0x26, // Up.
        0x4000_004a => 0x24, // Home.
        0x4000_004d => 0x23, // End.
        0x4000_004b => 0x21, // Page up.
        0x4000_004e => 0x22, // Page down.
        0x4000_0049 => 0x2d, // Insert.
        127 => 0x2e,         // Delete.
        0x4000_00e0 | 0x4000_00e4 => 0x11, // Ctrl.
        0x4000_00e1 | 0x4000_00e5 => 0x10, // Shift.
        0x4000_00e2 | 0x4000_00e6 => 0x12, // Alt.
        _ if key & SCANCODE_MASK != 0 && (0x3a..=0x45).contains(&(key & 0xff)) => 0x70 + (key & 0xff) - 0x3a,
        _ => return None,
    })
}

/// The set-1 scan code Windows puts into a key message's lParam for a virtual key,
/// with bit 8 set for the extended keys (arrows, Home, End, Insert, Delete ...).
fn scan_code(code: u32) -> u32 {
    const LETTERS: &[u8; 26] = b"\x1e\x30\x2e\x20\x12\x21\x22\x23\x17\x24\x25\x26\x32\x31\x18\x19\x10\x13\x1f\x14\x16\x2f\x11\x2d\x15\x2c";
    match code {
        0x41..=0x5a => LETTERS[(code - 0x41) as usize] as u32,
        0x31..=0x39 => code - 0x31 + 2,
        0x30 => 0x0b,
        0x70..=0x79 => code - 0x70 + 0x3b,
        0x1b => 0x01,
        0x08 => 0x0e,
        0x09 => 0x0f,
        0x0d => 0x1c,
        0x20 => 0x39,
        0x10 => 0x2a,
        0x11 => 0x1d,
        0x12 => 0x38,
        0x26 => 0x148,
        0x28 => 0x150,
        0x25 => 0x14b,
        0x27 => 0x14d,
        0x24 => 0x147,
        0x23 => 0x14f,
        0x21 => 0x149,
        0x22 => 0x151,
        0x2d => 0x152,
        0x2e => 0x153,
        _ => 0,
    }
}

/// The lParam Windows gives WM_KEYDOWN, WM_KEYUP and WM_CHAR for a key: a repeat
/// count of 1, the scan code, and for a release the previous-state and transition
/// bits. Discworld Noir takes a WM_CHAR (Escape, Enter, Space) only with a repeat
/// count of exactly 1 (0x4485d1), so an lParam of 0 lost every such key.
pub fn key_lparam(code: u32, down: bool) -> u32 {
    let scan = scan_code(code);
    let mut lparam = 1 | (scan & 0xff) << 16 | (scan >> 8) << 24;
    if !down {
        lparam |= 3 << 30;
    }
    lparam
}

/// Posts a key's press or release as Windows does, and with a press its WM_CHAR:
/// `character`, or for Enter, Backspace, Tab and Escape the key itself.
pub fn post_key(cpu: &mut Cpu, code: u32, down: bool, character: Option<u32>) {
    let lparam = key_lparam(code, down);
    cpu.host.post((if down { WM_KEYDOWN } else { WM_KEYUP }, code, lparam));
    let character = character.or(matches!(code, 8 | 9 | 13 | 27).then_some(code));
    if let (true, Some(character)) = (down, character) {
        cpu.host.post((WM_CHAR, character, lparam));
    }
}

/// The left Alt key.
#[derive(Default)]
pub struct AltKey {
    pub held: bool,
    /// Another key was pressed while it was held.
    used: bool,
}

/// Whether a key pressed with these SDL modifiers is one of Windows' Alt combinations.
/// Ctrl+Alt isn't, and only the left Alt counts: the right one is AltGr on many
/// keyboards, which types characters.
fn with_alt(modifiers: u32) -> bool {
    modifiers & MOD_LEFT_ALT != 0 && modifiers & (MOD_CTRL | MOD_ALTGR) == 0
}

/// The left Alt key itself, as Windows reports it: a system key, except for its release
/// after a combination, which is a plain WM_KEYUP.
fn post_alt(cpu: &mut Cpu, down: bool, repeated: bool) {
    const ALT_DOWN: u32 = 1 << 29;
    let lparam = key_lparam(VK_MENU, down);
    cpu.host.alt.held = down;
    if down {
        cpu.host.alt.used &= repeated;
        cpu.host.post((WM_SYSKEYDOWN, VK_MENU, lparam | ALT_DOWN));
    } else {
        let message = if cpu.host.alt.used { WM_KEYUP } else { WM_SYSKEYUP };
        cpu.host.post((message, VK_MENU, lparam));
    }
}

/// A key pressed or released while Alt is held. Discworld Noir quits on F4 in
/// WM_SYSKEYDOWN (0x4485a2) and on X in WM_SYSCHAR (0x43e21c); as plain key messages
/// both did nothing. `key` is SDL's keycode, which for a character is the character.
fn post_with_alt(cpu: &mut Cpu, code: u32, key: u32, down: bool) {
    const ALT_DOWN: u32 = 1 << 29;
    let lparam = key_lparam(code, down) | ALT_DOWN;
    cpu.host.alt.used = true;
    cpu.host.post((if down { WM_SYSKEYDOWN } else { WM_SYSKEYUP }, code, lparam));
    if down && (33..127).contains(&key) {
        cpu.host.post((WM_SYSCHAR, key, lparam));
    }
}

/// Between full screen and a window.
fn toggle_fullscreen(cpu: &mut Cpu) {
    if let Some(video) = cpu.host.video.as_mut() {
        video.fullscreen = !video.fullscreen;
        unsafe { (video.set_fullscreen)(video.window, video.fullscreen) };
    }
}

/// For the script's `alt:KEY` step: Alt and a key (`x`, `f4`, `enter`) pressed and
/// released, as SDL delivers them, through the same code as a player's.
pub(crate) fn script_alt(cpu: &mut Cpu, name: &str) {
    let (scancode, key) = match name {
        "f4" => (61, 0x4000_003d),
        "enter" => (40, KEY_ENTER),
        _ => match name.chars().next().and_then(us_key) {
            Some((scancode, key, _)) => (scancode, key),
            None => return println!("alt step: no such key: {name:?}"),
        },
    };
    for (kind, scancode, key, modifiers) in [
        (EVENT_KEY_DOWN, SCANCODE_LEFT_ALT, KEY_LEFT_ALT, MOD_LEFT_ALT),
        (EVENT_KEY_DOWN, scancode, key, MOD_LEFT_ALT),
        (EVENT_KEY_UP, scancode, key, MOD_LEFT_ALT),
        (EVENT_KEY_UP, SCANCODE_LEFT_ALT, KEY_LEFT_ALT, 0),
    ] {
        let mut event = Event([0; 128]);
        event.set_u32(0, kind);
        event.set_u32(24, scancode);
        event.set_u32(28, key);
        event.set_u32(32, modifiers);
        event.0[36] = (kind == EVENT_KEY_DOWN) as u8;
        handle_event(cpu, &event);
    }
}

/// What the real mouse is doing.
#[derive(Default)]
pub struct Mouse {
    /// Buttons held, as SDL numbers them, one bit each.
    buttons: u32,
    /// A wheel's travel short of a whole notch, in Windows' units.
    wheel: f32,
}

/// Windows' MK_ flags for the SDL buttons held (bit N for button N).
fn mouse_keys(buttons: u32) -> u32 {
    let mut keys = 0;
    for (button, flag) in [(1, MK_LBUTTON), (2, MK_MBUTTON), (3, MK_RBUTTON), (4, MK_XBUTTON1), (5, MK_XBUTTON2)] {
        if buttons & (1 << button) != 0 {
            keys |= flag;
        }
    }
    keys
}

/// The mouse buttons every mouse message reports as held, as Windows does: the
/// mouse's own and the ones the controller is clicking with. A game may take
/// the held buttons from any mouse message, a move included.
pub fn held_keys(cpu: &Cpu) -> u32 {
    mouse_keys(cpu.host.mouse.buttons) | cpu.host.pad.held_buttons()
}

/// The message and wParam for a mouse button going down or up, with `held` the
/// buttons down after the change and `clicks` SDL's count of quick presses in a row (1 for
/// the first, 2 for the second, 3 for the third). Nothing for a button Windows has no name for.
///
/// Windows turns the second press of a double click into a `WM_xBUTTONDBLCLK` message in
/// place of the `WM_xBUTTONDOWN` (the sequence is down, up, double click, up), and Discworld
/// Noir takes its double click from it: that is what interacts with an item (its handler
/// at 0x43fa42 posts the same event as the Return key). The third press is a plain press
/// again, and the fourth a double click again, as in Windows.
fn button_message(button: u8, down: bool, held: u32, clicks: u8) -> Option<(u32, u32)> {
    let (pressed, doubled, released, which) = match button {
        1 => (WM_LBUTTONDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONUP, 0),
        2 => (WM_MBUTTONDOWN, WM_MBUTTONDBLCLK, WM_MBUTTONUP, 0),
        3 => (WM_RBUTTONDOWN, WM_RBUTTONDBLCLK, WM_RBUTTONUP, 0),
        // The side buttons share a message, which names the button in the high word.
        4 => (WM_XBUTTONDOWN, WM_XBUTTONDBLCLK, WM_XBUTTONUP, 1),
        5 => (WM_XBUTTONDOWN, WM_XBUTTONDBLCLK, WM_XBUTTONUP, 2),
        _ => return None,
    };
    let message = if !down {
        released
    } else if clicks >= 2 && clicks % 2 == 0 {
        doubled
    } else {
        pressed
    };
    Some((message, which << 16 | held))
}

/// Whole notches in a wheel's travel plus what's left over from before, in
/// Windows' units, and the new rest: a smooth wheel's fractions add up.
fn wheel_notches(rest: f32, turned: f32) -> (i32, f32) {
    let travel = rest + turned * WHEEL_DELTA;
    let notches = (travel / WHEEL_DELTA).trunc();
    (notches as i32, travel - notches * WHEEL_DELTA)
}

/// For the script steps: a mouse event as SDL would deliver it, through the
/// same code as a real one. `button` 1-5 presses or releases that button; 0
/// moves the pointer by (dx, dy) window pixels.
pub(crate) fn script_mouse(cpu: &mut Cpu, button: u8, down: bool, dx: f32, dy: f32) {
    let mut event = Event([0; 128]);
    let kind = if button == 0 {
        EVENT_MOUSE_MOTION
    } else if down {
        EVENT_MOUSE_BUTTON_DOWN
    } else {
        EVENT_MOUSE_BUTTON_UP
    };
    event.0[0..4].copy_from_slice(&kind.to_le_bytes());
    event.0[24] = button;
    event.set_f32(36, dx);
    event.set_f32(40, dy);
    handle_event(cpu, &event);
}

/// For the script's `wheel` step: the wheel turned by `notches`, positive away
/// from the player.
pub(crate) fn script_wheel(cpu: &mut Cpu, notches: f32) {
    let mut event = Event([0; 128]);
    event.0[0..4].copy_from_slice(&EVENT_MOUSE_WHEEL.to_le_bytes());
    event.set_f32(28, notches);
    handle_event(cpu, &event);
}

/// For the script's `keyboard:TEXT` step: each character typed on a US keyboard as
/// SDL delivers it (Shift down if needed, the key down, its text, the key up),
/// through the same code as a player's. `~` stands for a space, which ends a step.
/// Needs no window: the events go straight to `handle_event`.
pub(crate) fn script_typing(cpu: &mut Cpu, text: &str) {
    for character in text.chars().map(|c| if c == '~' { ' ' } else { c }) {
        let Some((scancode, key, shift)) = us_key(character) else {
            println!("keyboard step: no US key types {character:?}, skipped");
            continue;
        };
        let key_event = |cpu: &mut Cpu, kind: u32, scancode: u32, key: u32| {
            let mut event = Event([0; 128]);
            event.set_u32(0, kind);
            event.set_u32(24, scancode);
            event.set_u32(28, key);
            event.0[36] = (kind == EVENT_KEY_DOWN) as u8;
            handle_event(cpu, &event);
        };
        if shift {
            key_event(cpu, EVENT_KEY_DOWN, SCANCODE_LEFT_SHIFT, KEY_LEFT_SHIFT);
        }
        key_event(cpu, EVENT_KEY_DOWN, scancode, key);
        let typed = CString::new(character.to_string()).unwrap();
        let mut event = Event([0; 128]);
        event.set_u32(0, EVENT_TEXT_INPUT);
        event.0[24..32].copy_from_slice(&(typed.as_ptr() as usize as u64).to_le_bytes());
        handle_event(cpu, &event);
        key_event(cpu, EVENT_KEY_UP, scancode, key);
        if shift {
            key_event(cpu, EVENT_KEY_UP, SCANCODE_LEFT_SHIFT, KEY_LEFT_SHIFT);
        }
    }
}

/// The SDL scancode and keycode of the key that types `character` on a US
/// keyboard, and whether Shift goes with it.
fn us_key(character: char) -> Option<(u32, u32, bool)> {
    Some(match character {
        'a'..='z' => (4 + character as u32 - 'a' as u32, character as u32, false),
        'A'..='Z' => (4 + character as u32 - 'A' as u32, character.to_ascii_lowercase() as u32, true),
        '1'..='9' => (30 + character as u32 - '1' as u32, character as u32, false),
        '0' => (39, '0' as u32, false),
        ' ' => (44, ' ' as u32, false),
        '-' => (45, '-' as u32, false),
        '_' => (45, '-' as u32, true),
        '=' => (46, '=' as u32, false),
        ',' => (54, ',' as u32, false),
        '.' => (55, '.' as u32, false),
        '!' => (30, '1' as u32, true),
        _ => return None,
    })
}

/// The character code Windows would give the game for `character` in WM_CHAR: the
/// game's code page is Windows-1252 (English, German), the same as Unicode up to 0xff
/// except for 0x80-0x9f. None for anything else. What the game then takes is its own
/// business.
fn windows_character(character: char) -> Option<u32> {
    const HIGH: [(char, u32); 27] = [
        ('€', 0x80), ('‚', 0x82), ('ƒ', 0x83), ('„', 0x84), ('…', 0x85), ('†', 0x86), ('‡', 0x87),
        ('ˆ', 0x88), ('‰', 0x89), ('Š', 0x8a), ('‹', 0x8b), ('Œ', 0x8c), ('Ž', 0x8e), ('‘', 0x91),
        ('’', 0x92), ('“', 0x93), ('”', 0x94), ('•', 0x95), ('–', 0x96), ('—', 0x97), ('˜', 0x98),
        ('™', 0x99), ('š', 0x9a), ('›', 0x9b), ('œ', 0x9c), ('ž', 0x9e), ('Ÿ', 0x9f),
    ];
    let code = character as u32;
    match code {
        0x20..=0x7e | 0xa0..=0xff => Some(code),
        _ => HIGH.iter().find(|(c, _)| *c == character).map(|(_, code)| *code),
    }
}

/// How long the game may take to end after its window was closed.
const CLOSING_LIMIT: Duration = Duration::from_secs(5);

/// The player closed the window. As Windows does, the port tells the game with WM_CLOSE
/// and lets it end by itself: Discworld Noir writes its options (volumes, subtitles) only
/// then, on WM_DESTROY (0x448286). Ending the program here lost them (user, 2026-12-23).
/// A second click on the cross changes nothing.
pub(crate) fn close_window(cpu: &mut Cpu) {
    if cpu.host.closing.is_none() {
        cpu.host.closing = Some(Instant::now());
        cpu.host.messages.push_back((WM_CLOSE, 0, 0));
    }
}

/// Whether the game was told to end at `closing` and still runs too long after it.
fn close_overdue(closing: Option<Instant>, now: Instant) -> bool {
    closing.is_some_and(|since| now.duration_since(since) >= CLOSING_LIMIT)
}

/// Ends the program when the game doesn't react to its window being closed.
pub(crate) fn end_if_overdue(cpu: &Cpu) {
    if close_overdue(cpu.host.closing, Instant::now()) {
        crate::runlog::say("the game didn't end after its window was closed: ending it");
        std::process::exit(if cpu.host.script.scripted { 3 } else { 0 });
    }
}

pub(crate) fn handle_event(cpu: &mut Cpu, event: &Event) {
    match event.u32_at(0) {
        EVENT_QUIT => close_window(cpu),
        EVENT_MOUSE_MOTION => {
            // The pointer follows the mouse's movement. A script's `mousemove`
            // runs without a window too.
            let (mut dx, mut dy) = (event.f32_at(36), event.f32_at(40));
            if let Some(video) = cpu.host.video.as_mut() {
                if !video.relative {
                    // The game has the mouse to itself, as the fullscreen original
                    // did: the window holds on to it, so the pointer can't leave
                    // the picture into the letterbox bars, where the game's pointer
                    // would stay at the edge until the cursor came back. Dialogs
                    // drawn by the runtime release it while they are open.
                    video.relative = true;
                    video.remainder = (0.0, 0.0);
                    unsafe { (video.set_relative)(video.window, true) };
                }
                // What's short of a game pixel is kept for the next event.
                (dx, dy) = (dx + video.remainder.0, dy + video.remainder.1);
                video.remainder = (dx.fract(), dy.fract());
            }
            let (x, y) = cpu.host.pointer;
            let (x, y) = ((x as f32 + dx.trunc()).clamp(0.0, 639.0) as u32, (y as f32 + dy.trunc()).clamp(0.0, VIEW_HEIGHT as f32 - 1.0) as u32);
            cpu.host.pointer = (x, y);
            let held = held_keys(cpu);
            cpu.host.post((WM_MOUSEMOVE, held, x | (y << 16)));
        }
        kind @ (EVENT_MOUSE_BUTTON_DOWN | EVENT_MOUSE_BUTTON_UP) => {
            let down = kind == EVENT_MOUSE_BUTTON_DOWN;
            let (x, y) = cpu.host.pointer;
            let bit = 1u32 << (event.0[24] & 31);
            let buttons = &mut cpu.host.mouse.buttons;
            *buttons = if down { *buttons | bit } else { *buttons & !bit };
            // SDL's mouse button event holds the button at 24 and the click count at 26. Only
            // a window class with CS_DBLCLKS gets the double click messages, as in Windows;
            // for any other the second press stays a plain press.
            let clicks = if cpu.host.double_clicks { event.0[26] } else { 1 };
            if let Some((message, wparam)) = button_message(event.0[24], down, held_keys(cpu), clicks) {
                cpu.host.post((message, wparam, x | (y << 16)));
            }
        }
        EVENT_MOUSE_WHEEL => {
            let (notches, rest) = wheel_notches(cpu.host.mouse.wheel, event.f32_at(28));
            cpu.host.mouse.wheel = rest;
            if notches != 0 {
                let delta = (notches * WHEEL_DELTA as i32) as u32 & 0xffff;
                let held = held_keys(cpu);
                let (x, y) = cpu.host.pointer;
                cpu.host.post((WM_MOUSEWHEEL, delta << 16 | held, x | (y << 16)));
            }
        }
        EVENT_GAMEPAD_ADDED => {
            if let Some(video) = cpu.host.video.as_ref() {
                unsafe { (video.open_gamepad)(event.u32_at(16)) };
            }
        }
        EVENT_GAMEPAD_REMOVED => cpu.host.pad.sticks = [[0.0; 2]; 2],
        EVENT_GAMEPAD_AXIS => {
            let value = i16::from_le_bytes([event.0[24], event.0[25]]);
            gamepad::set_axis(cpu, event.0[20], value as f32 / i16::MAX as f32);
        }
        kind @ (EVENT_GAMEPAD_BUTTON_DOWN | EVENT_GAMEPAD_BUTTON_UP) => {
            let down = kind == EVENT_GAMEPAD_BUTTON_DOWN;
            // A button the player made a hotkey does that and doesn't reach the game.
            if run_hotkey(cpu, hotkeys::action(hotkeys::pad(event.0[20])), down) {
                return;
            }
            gamepad::set_button(cpu, event.0[20], down);
        }
        kind @ (EVENT_KEY_DOWN | EVENT_KEY_UP) => {
            let key = event.u32_at(28);
            let down = kind == EVENT_KEY_DOWN;
            // The port's own keys, as the launcher's "Hotkeys..." page set them.
            if run_hotkey(cpu, hotkeys::action(key), down) {
                if down && (32..127).contains(&key) {
                    if let Some(video) = cpu.host.video.as_mut() {
                        video.hotkey_typed = true;
                    }
                }
                return;
            }
            let (modifiers, repeated) = (event.u32_at(32) & 0xffff, event.0[37] != 0);
            // Alt+Enter, as F11. The game's own switch (0x4484d9) would only change how it
            // draws into a window it doesn't have here, so it doesn't get the key.
            if key == KEY_ENTER && with_alt(modifiers) {
                cpu.host.alt.used = true;
                if down && !repeated {
                    toggle_fullscreen(cpu);
                }
                return;
            }
            cpu.host.input.key(event.u32_at(24), down);
            // A release of Alt that was pressed counts even if Ctrl is down by now.
            if key == KEY_LEFT_ALT && (with_alt(modifiers | MOD_LEFT_ALT) || !down && cpu.host.alt.held) {
                post_alt(cpu, down, repeated);
                return;
            }
            if let Some(code) = virtual_key(key).filter(|_| with_alt(modifiers)) {
                post_with_alt(cpu, code, key, down);
            } else if let Some(code) = virtual_key(key) {
                // Windows sends a character for Enter, Backspace, Tab and Escape too,
                // and text fields such as a save's name wait for it. Other characters
                // come as text (EVENT_TEXT_INPUT), in the player's keyboard layout:
                // SDL's keycode knows no Shift, so a capital letter was typed as a
                // small one, and keys like "-" have no virtual key here.
                post_key(cpu, code, down, None);
            }
        }
        // With Alt held a letter is a command, not text.
        EVENT_TEXT_INPUT if cpu.host.alt.held => {}
        EVENT_TEXT_INPUT => {
            if let Some(video) = cpu.host.video.as_mut() {
                if std::mem::take(&mut video.hotkey_typed) {
                    return;
                }
            }
            let text = event.u64_at(24) as usize as *const c_char;
            if text.is_null() {
                return;
            }
            let text = unsafe { std::ffi::CStr::from_ptr(text) }.to_string_lossy();
            for character in text.chars() {
                match windows_character(character) {
                    // Discworld Noir takes a WM_CHAR only with a repeat count of 1 in
                    // its lParam (0x4485d1).
                    Some(code) => cpu.host.post((WM_CHAR, code, 1)),
                    None => println!("keyboard: {character:?} has no character in the game's code page, not typed"),
                }
            }
        }
        _ => {}
    }
}

/// Turns waiting for the display's refresh on or off, says which, and keeps the
/// choice for the next start. Scripted runs don't keep it, so one test run can't
/// change the next.
fn toggle_vsync(cpu: &mut Cpu) {
    use crate::host::hotkeys;
    let Some(video) = cpu.host.video.as_mut() else { return };
    let wanted = !video.vsync;
    let on = video.set_vsync(wanted);
    if on != wanted {
        crate::host::show_note(cpu, "VSync can't be changed here");
        return;
    }
    if !cpu.host.script.scripted {
        crate::host::launcher::save_setting(cpu.host.title, "vsync", if on { "1" } else { "0" });
    }
    let key = hotkeys::display_name(hotkeys::key(hotkeys::VSYNC));
    crate::host::show_note(cpu, &format!("VSync {} ({key})", if on { "on" } else { "off" }));
}

/// Keeps a choice made with a hotkey for the next start. Scripted runs don't keep it.
fn keep_choice(cpu: &Cpu, key: &str, value: &str) {
    if !cpu.host.script.scripted {
        crate::host::launcher::save_setting(cpu.host.title, key, value);
    }
}

/// The scaling hotkey: the next mode, shown in a note and kept for the next start.
fn step_scaling(cpu: &mut Cpu) {
    let mode = scaling::mode().after(1);
    scaling::set_mode(mode);
    if let Some(video) = cpu.host.video.as_mut() {
        video.apply_scaling();
    }
    keep_choice(cpu, "scaling", mode.name());
    if mode == Mode::Enhanced && cpu.host.video.as_ref().is_some_and(|video| video.gl.is_none()) {
        crate::host::show_note(cpu, "Enhanced scaling needs OpenGL");
        return;
    }
    let key = hotkeys::display_name(hotkeys::key(hotkeys::SCALING));
    crate::host::show_note(cpu, &format!("Scaling: {} ({key})", mode.label()));
}

/// The vivid colours' hotkey: Off, Light, Strong, round, shown in a note and kept for the next
/// start. Only a window drawn with OpenGL can do it.
fn step_vivid(cpu: &mut Cpu) {
    let drawn_by_gl = cpu.host.video.as_ref().is_some_and(|video| video.gl.is_some());
    let key = hotkeys::display_name(hotkeys::key(hotkeys::VIVID));
    if !drawn_by_gl {
        crate::host::show_note(cpu, "Vivid colours need OpenGL");
        return;
    }
    let vivid = scaling::vivid().after(1);
    scaling::set_vivid(vivid);
    keep_choice(cpu, "vivid", vivid.name());
    crate::host::show_note(cpu, &format!("Vivid colours: {} ({key})", vivid.label()));
}

/// A script's `hotkey:NAME` step: does what pressing that hotkey's key does.
pub fn script_hotkey(cpu: &mut Cpu, name: &str) {
    use crate::host::hotkeys;
    let Some(index) = hotkeys::HOTKEYS.iter().position(|hotkey| hotkey.name == name) else {
        println!("no hotkey {name}");
        return;
    };
    println!("hotkey {name}");
    run_hotkey(cpu, hotkeys::action(hotkeys::key(index)), true);
}

/// Does what a hotkey (a key or controller button the launcher's "Hotkeys..." page set)
/// stands for, on its press. True when it was one, so the game doesn't get it.
fn run_hotkey(cpu: &mut Cpu, hotkey: Option<usize>, down: bool) -> bool {
    let Some(hotkey) = hotkey else { return false };
    if !down {
        return true;
    }
    match hotkey {
        hotkeys::STATS => toggle_stats(cpu),
        hotkeys::VSYNC => toggle_vsync(cpu),
        hotkeys::SCALING => step_scaling(cpu),
        hotkeys::VIVID => step_vivid(cpu),
        hotkeys::FULLSCREEN => toggle_fullscreen(cpu),
        _ => {}
    }
    true
}

/// Reads input and shows the current frame, at most once per display refresh.
pub fn pump(cpu: &mut Cpu) {
    let Some(mut video) = cpu.host.video.take() else { return };
    let mut event = Event([0; 128]);
    while unsafe { (video.poll_event)(&mut event) } {
        video.convert(&mut event);
        cpu.host.video = Some(video);
        handle_event(cpu, &event);
        video = cpu.host.video.take().unwrap();
    }
    // Show every new frame: a Glide swap or a DirectDraw Flip. Waiting a full
    // refresh since the last present instead skipped every other Flip, since
    // presents run a little after the flips, so 60 game frames showed as 30.
    // Glide only changes at a swap, so showing it again would only cost time.
    // A screen drawn straight to the front buffer never flips, so DirectDraw is
    // still shown once a refresh when the game hasn't flipped for a while, as
    // Incubation's menus do with the software renderer. Those refreshes are its
    // frames for the counter, since no Flip times them.
    let glide = cpu.host.glide.as_ref().map(|glide| glide.updates);
    let frame = (glide.is_some(), glide.unwrap_or(cpu.host.draw.frames));
    let new_frame = Some(frame) != video.shown_frame;
    let since_present = video.last_present.elapsed();
    let not_flipping = glide.is_none() && cpu.host.draw.last_flip.elapsed() >= NOT_FLIPPING && since_present >= REFRESH;
    if not_flipping && !new_frame {
        video.record_frame(since_present.as_secs_f32() * 1000.0);
    }
    if new_frame || not_flipping {
        video.shown_frame = Some(frame);
        if video.gl.is_some() {
            // With OpenGL the picture is a texture already when the card
            // drew it, and otherwise its pixels become one.
            let from_card = crate::host::glide::front_texture(cpu).map(Picture::Texture);
            let from_processor = crate::host::glide::front(cpu)
                .map(|(width, height, pixels)| Picture::Pixels(pixels.as_ptr() as *const c_void, width as c_int, height as c_int, gl::BGRA, gl::UNSIGNED_BYTE));
            let picture = from_card.or(from_processor).or_else(|| {
                let frame = crate::host::ddraw::window_frame(cpu)?;
                let (format, kind) = if frame.true_colour { (gl::BGRA, gl::UNSIGNED_BYTE) } else { (gl::RGB, gl::UNSIGNED_SHORT_5_6_5) };
                Some(Picture::Pixels(frame.pixels as *const c_void, WIDTH, HEIGHT, format, kind))
            });
            if let Some(picture) = picture {
                let started = Instant::now();
                let hud = (video.stats || video.note_showing()).then(|| video.hud_for_gl()).flatten();
                if let Some((renderer, scale)) = hud {
                    video.draw_hud(renderer, scale);
                }
                if let Some(screen) = video.gl.as_mut() {
                    screen.hud_shown = hud.is_some();
                }
                video.present_gl(picture, false);
                cpu.host.presented += started.elapsed().as_secs_f64();
                video.last_present = Instant::now();
            }
            cpu.host.video = Some(video);
            return;
        }
        let frame = match crate::host::glide::front(cpu) {
            Some((width, _, pixels)) => Some((pixels.as_ptr() as *const c_void, width as c_int * 4)),
            None => crate::host::ddraw::window_frame(cpu)
                .filter(|frame| video.take_format(frame.true_colour))
                .map(|frame| (frame.pixels as *const c_void, frame.pitch as c_int)),
        };
        if let Some((pixels, pitch)) = frame {
            let started = Instant::now();
            unsafe {
                (video.update_texture)(video.texture, std::ptr::null(), pixels, pitch);
                video.draw_sdl();
                video.draw_hud(video.renderer, 1.0);
                (video.render_present)(video.renderer);
            }
            cpu.host.presented += started.elapsed().as_secs_f64();
            video.last_present = Instant::now();
        }
    }
    cpu.host.video = Some(video);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_context_moves_only_when_another_thread_wants_to_draw() {
        use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
        static MOVES: AtomicU32 = AtomicU32::new(0);
        unsafe extern "C" fn count(_window: Pointer, _context: Pointer) -> bool {
            MOVES.fetch_add(1, SeqCst);
            true
        }
        let _ = MAKE_CURRENT.set(count);
        GL_CONTEXT.store(8 as Pointer, SeqCst);
        GL_HELD.store(true, SeqCst);
        // This thread has it, as the game's first does, and goes on having it at each wake.
        gl_give();
        gl_give();
        assert_eq!(MOVES.load(SeqCst), 0, "nobody asked");
        let drawn = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let other = std::thread::spawn({
            let drawn = drawn.clone();
            move || {
                gl_not_here();
                gl_acquire();
                drawn.store(HAS_GL.with(|has| has.get()), SeqCst);
                // It ends, so it gives the context up.
                gl_release();
            }
        });
        let started = Instant::now();
        while !drawn.load(SeqCst) && started.elapsed() < Duration::from_secs(1) {
            gl_give();
            std::thread::yield_now();
        }
        other.join().unwrap();
        let taken = drawn.load(SeqCst);
        gl_acquire();
        // Out, in, out, in.
        let moves = MOVES.load(SeqCst);
        GL_CONTEXT.store(std::ptr::null_mut(), SeqCst);
        GL_HELD.store(false, SeqCst);
        assert!(taken, "the other thread never got it");
        assert_eq!(moves, 4);
    }

    #[test]
    fn a_pointer_set_past_an_edge_stays_at_that_edge() {
        assert_eq!(kept_on_picture(-1i32 as u32, 200), (0, 200), "left");
        assert_eq!(kept_on_picture(300, -20i32 as u32), (300, 0), "top");
        assert_eq!(kept_on_picture(640, 432), (639, 431), "right and bottom");
        assert_eq!(kept_on_picture(339, 234), (339, 234));
    }

    #[test]
    fn closing_the_window_tells_the_game_once_and_leaves_the_end_to_it() {
        let mut cpu = crate::cpu::test_cpu();
        cpu.host.messages.clear();
        let mut event = Event([0; 128]);
        event.set_u32(0, EVENT_QUIT);
        handle_event(&mut cpu, &event);
        handle_event(&mut cpu, &event);
        let messages: Vec<_> = cpu.host.messages.iter().copied().collect();
        assert_eq!(messages, [(WM_CLOSE, 0, 0)]);
    }

    #[test]
    fn a_game_that_ignores_the_closed_window_is_ended_after_a_while() {
        let closed = Instant::now();
        assert!(!close_overdue(None, closed + CLOSING_LIMIT * 9));
        assert!(!close_overdue(Some(closed), closed + CLOSING_LIMIT / 2));
        assert!(close_overdue(Some(closed), closed + CLOSING_LIMIT));
    }

    #[test]
    fn mouse_messages_report_every_button_held() {
        assert_eq!(mouse_keys(0), 0);
        assert_eq!(mouse_keys(1 << 1 | 1 << 3), MK_LBUTTON | MK_RBUTTON);
        assert_eq!(mouse_keys(1 << 2), MK_MBUTTON);
        assert_eq!(mouse_keys(1 << 4 | 1 << 5), MK_XBUTTON1 | MK_XBUTTON2);
    }

    #[test]
    fn each_button_has_its_message() {
        assert_eq!(button_message(2, true, MK_MBUTTON, 1), Some((WM_MBUTTONDOWN, MK_MBUTTON)));
        // A release keeps what's still held.
        assert_eq!(button_message(2, false, MK_LBUTTON, 1), Some((WM_MBUTTONUP, MK_LBUTTON)));
        assert_eq!(button_message(4, true, MK_XBUTTON1, 1), Some((WM_XBUTTONDOWN, 1 << 16 | MK_XBUTTON1)));
        assert_eq!(button_message(5, false, 0, 1), Some((WM_XBUTTONUP, 2 << 16)));
        assert_eq!(button_message(9, true, 0, 1), None);
    }

    #[test]
    fn the_second_quick_press_is_a_double_click_message() {
        // Discworld Noir's mouse handler takes its double click (interacting with an item)
        // only from WM_LBUTTONDBLCLK; two plain presses are two single clicks.
        assert_eq!(button_message(1, true, MK_LBUTTON, 1), Some((WM_LBUTTONDOWN, MK_LBUTTON)));
        assert_eq!(button_message(1, true, MK_LBUTTON, 2), Some((WM_LBUTTONDBLCLK, MK_LBUTTON)));
        // The third press is a plain press again and the fourth a double click again.
        assert_eq!(button_message(1, true, MK_LBUTTON, 3), Some((WM_LBUTTONDOWN, MK_LBUTTON)));
        assert_eq!(button_message(1, true, MK_LBUTTON, 4), Some((WM_LBUTTONDBLCLK, MK_LBUTTON)));
        // A count of 0 (a scripted press) is a single press, and a release is never a double click.
        assert_eq!(button_message(1, true, MK_LBUTTON, 0), Some((WM_LBUTTONDOWN, MK_LBUTTON)));
        assert_eq!(button_message(1, false, 0, 2), Some((WM_LBUTTONUP, 0)));
        assert_eq!(button_message(3, true, MK_RBUTTON, 2), Some((WM_RBUTTONDBLCLK, MK_RBUTTON)));
        assert_eq!(button_message(2, true, MK_MBUTTON, 2), Some((WM_MBUTTONDBLCLK, MK_MBUTTON)));
        assert_eq!(button_message(5, true, MK_XBUTTON2, 2), Some((WM_XBUTTONDBLCLK, 2 << 16 | MK_XBUTTON2)));
    }

    #[test]
    fn a_double_click_of_the_mouse_reaches_the_game_as_down_up_double_click_up() {
        // The whole way, from the SDL events with their click counts to the posted messages.
        let double_click = |double_clicks: bool| {
            let mut cpu = crate::cpu::test_cpu();
            cpu.host.double_clicks = double_clicks;
            cpu.host.messages.clear();
            for (down, clicks) in [(true, 1u8), (false, 1), (true, 2), (false, 2)] {
                let mut event = Event([0; 128]);
                let kind = if down { EVENT_MOUSE_BUTTON_DOWN } else { EVENT_MOUSE_BUTTON_UP };
                event.0[0..4].copy_from_slice(&kind.to_le_bytes());
                event.0[24] = 1;
                event.0[26] = clicks;
                handle_event(&mut cpu, &event);
            }
            cpu.host.messages.iter().map(|message| message.0).collect::<Vec<u32>>()
        };
        // A window class with CS_DBLCLKS (Discworld Noir's, style 8) gets the double click.
        assert_eq!(double_click(true), [WM_LBUTTONDOWN, WM_LBUTTONUP, WM_LBUTTONDBLCLK, WM_LBUTTONUP]);
        // Any other class gets the second press as a plain press, as in Windows.
        assert_eq!(double_click(false), [WM_LBUTTONDOWN, WM_LBUTTONUP, WM_LBUTTONDOWN, WM_LBUTTONUP]);
    }

    /// The WM_CHAR codes posted so far.
    fn typed(cpu: &Cpu) -> Vec<u32> {
        cpu.host.messages.iter().filter(|message| message.0 == WM_CHAR).map(|message| message.1).collect()
    }

    #[test]
    fn a_name_typed_with_capitals_and_signs_reaches_the_game_as_typed() {
        // User, 2026-12-20: save names did not take capital letters and "-". The keys
        // brought SDL's keycode, which knows no Shift and has no virtual key for "-";
        // now the text SDL types is what the game gets, one WM_CHAR per character.
        let mut cpu = crate::cpu::test_cpu();
        cpu.host.messages.clear();
        script_typing(&mut cpu, "Te~st-1_!");
        let expected: Vec<u32> = "Te st-1_!".chars().map(|c| c as u32).collect();
        assert_eq!(typed(&cpu), expected);
    }

    #[test]
    fn typed_characters_carry_a_repeat_count_of_one() {
        // Discworld Noir's WM_CHAR handler (0x4485d1) takes a character only then.
        let mut cpu = crate::cpu::test_cpu();
        cpu.host.messages.clear();
        script_typing(&mut cpu, "A");
        let chars: Vec<_> = cpu.host.messages.iter().filter(|message| message.0 == WM_CHAR).collect();
        assert_eq!(chars.len(), 1);
        assert_eq!(chars[0].2 & 0xffff, 1);
    }

    #[test]
    fn a_key_press_alone_sends_no_character_except_enter_backspace_tab_and_escape() {
        // The characters come with the text event now; a second one from the key
        // would type everything twice.
        let key_down = |key: u32, scancode: u32| {
            let mut cpu = crate::cpu::test_cpu();
            cpu.host.messages.clear();
            let mut event = Event([0; 128]);
            event.set_u32(0, EVENT_KEY_DOWN);
            event.set_u32(24, scancode);
            event.set_u32(28, key);
            event.0[36] = 1;
            handle_event(&mut cpu, &event);
            typed(&cpu)
        };
        assert_eq!(key_down('a' as u32, 4), Vec::<u32>::new());
        assert_eq!(key_down('-' as u32, 45), Vec::<u32>::new());
        assert_eq!(key_down(13, 40), [13]);
        assert_eq!(key_down(8, 42), [8]);
        assert_eq!(key_down(27, 41), [27]);
    }

    #[test]
    fn the_windows_code_page_gives_umlauts_and_refuses_what_it_has_not() {
        for character in ['A', 'z', '0', '-', '_', ' ', '~'] {
            assert_eq!(windows_character(character), Some(character as u32));
        }
        assert_eq!(windows_character('ä'), Some(0xe4));
        assert_eq!(windows_character('ß'), Some(0xdf));
        assert_eq!(windows_character('€'), Some(0x80));
        assert_eq!(windows_character('Ж'), None);
        assert_eq!(windows_character('\u{7f}'), None);
    }

    #[test]
    fn text_input_never_shows_the_screen_keyboard() {
        // Text input is on for the whole game; on a Steam Deck in game mode SDL
        // would show Steam's keyboard over the game when the window opens.
        let hint = SDL_HINTS.iter().find(|(name, _)| name.to_bytes() == b"SDL_ENABLE_SCREEN_KEYBOARD");
        assert_eq!(hint.map(|(_, value)| value.to_bytes()), Some(&b"0"[..]));
    }

    #[test]
    fn keys_carry_windows_lparam_so_escape_reaches_noir() {
        // Discworld Noir's WM_CHAR handler (0x4485d1) needs a repeat count of 1.
        let mut cpu = crate::cpu::test_cpu();
        post_key(&mut cpu, 27, true, None);
        post_key(&mut cpu, 27, false, None);
        let messages: Vec<_> = cpu.host.messages.iter().copied().collect();
        assert_eq!(
            messages,
            [(WM_KEYDOWN, 27, 0x0001_0001), (WM_CHAR, 27, 0x0001_0001), (WM_KEYUP, 27, 0xc001_0001)]
        );
        // Extended keys set bit 24; a typed letter carries its own character.
        assert_eq!(key_lparam(0x26, true), 0x0148_0001);
        let mut cpu = crate::cpu::test_cpu();
        post_key(&mut cpu, 0x41, true, Some('a' as u32));
        assert_eq!(cpu.host.messages.back(), Some(&(WM_CHAR, 'a' as u32, 0x001e_0001)));
    }

    /// The messages of a scripted Alt combination, without their lParams.
    fn alt_messages(name: &str) -> Vec<(u32, u32)> {
        let mut cpu = crate::cpu::test_cpu();
        cpu.host.messages.clear();
        script_alt(&mut cpu, name);
        cpu.host.messages.iter().map(|&(message, wparam, _)| (message, wparam)).collect()
    }

    #[test]
    fn alt_x_and_alt_f4_reach_the_game_as_windows_sends_them() {
        // The game quits on WM_SYSCHAR 'x' and on WM_SYSKEYDOWN of F4 (0x73).
        assert_eq!(
            alt_messages("x"),
            [(WM_SYSKEYDOWN, VK_MENU), (WM_SYSKEYDOWN, 'X' as u32), (WM_SYSCHAR, 'x' as u32), (WM_SYSKEYUP, 'X' as u32), (WM_KEYUP, VK_MENU)]
        );
        assert_eq!(
            alt_messages("f4"),
            [(WM_SYSKEYDOWN, VK_MENU), (WM_SYSKEYDOWN, 0x73), (WM_SYSKEYUP, 0x73), (WM_KEYUP, VK_MENU)]
        );
    }

    #[test]
    fn alt_enter_is_the_ports_and_never_reaches_the_game() {
        assert_eq!(alt_messages("enter"), [(WM_SYSKEYDOWN, VK_MENU), (WM_KEYUP, VK_MENU)]);
    }

    #[test]
    fn altgr_and_ctrl_alt_keep_their_plain_keys() {
        assert!(with_alt(MOD_LEFT_ALT));
        assert!(!with_alt(MOD_LEFT_ALT | 0x40), "left Ctrl");
        assert!(!with_alt(MOD_ALTGR));
        assert!(!with_alt(0x200), "right Alt");
        assert!(!with_alt(0));
    }

    #[test]
    fn a_smooth_wheel_adds_up_to_notches() {
        assert_eq!(wheel_notches(0.0, 1.0), (1, 0.0));
        assert_eq!(wheel_notches(0.0, -2.0), (-2, 0.0));
        let (notches, rest) = wheel_notches(0.0, 0.5);
        assert_eq!((notches, rest), (0, 60.0));
        assert_eq!(wheel_notches(rest, 0.5), (1, 0.0));
    }
}
