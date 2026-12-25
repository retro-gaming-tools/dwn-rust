//! A settings screen before the game starts: the game folder, how sharp 3D is,
//! window or fullscreen, the game's own switches, and the mods that can be
//! turned off, on tabs (Main, Graphics, Sound, Hotkeys, Advanced). It writes in the
//! shared host crate's bitmap fonts (`recomp_host::font`), works with the mouse, the keyboard
//! and a controller (LB and RB change tabs), and keeps the choices for next time.

use crate::host::video::{symbol, Event};
use crate::host::{disc, hotkeys, scaling};
use crate::loader::{self, Game, Settings};
use crate::sys;
use recomp_host::folder_names;
use recomp_host::font;
// The launcher's logical screen, the same in every runtime.
use recomp_host::screen::{HEIGHT, MARGIN, WIDTH};
use recomp_host::tabs::{self, Tab};
// Where settings and files go is the host crate's, the same code in every runtime.
pub(crate) use recomp_host::settings::{files_folder, program_folder, program_name, xdg_on};
use recomp_host::settings::{settings_beside_program, settings_file, with_setting, OLD_SETTINGS_FILE, SETTINGS_HEADER, SETTINGS_OWNER, USER_SETTINGS_FILE, XDG_OFFERED};
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::Mutex;

mod message;

type Pointer = *mut c_void;

const INIT_VIDEO: u32 = 0x20;
const INIT_GAMEPAD: u32 = 0x2000;
const WINDOW_RESIZABLE: u64 = 0x20;
const LOGICAL_LETTERBOX: c_int = 2;
const PIXELFORMAT_RGBA32: u32 = 0x1676_2004;
const ICON_SIZE: c_int = 64;
const EVENT_QUIT: u32 = 0x100;
const EVENT_KEY_DOWN: u32 = 0x300;
const EVENT_MOUSE_MOTION: u32 = 0x400;
const EVENT_MOUSE_BUTTON_DOWN: u32 = 0x401;
const EVENT_GAMEPAD_BUTTON_DOWN: u32 = 0x651;
const EVENT_GAMEPAD_ADDED: u32 = 0x653;
const EVENT_DROP_FILE: u32 = 0x1000;
const KEY_RETURN: u32 = 13;
const KEY_ESCAPE: u32 = 27;
const KEY_SPACE: u32 = 32;
const KEY_RIGHT: u32 = 0x4000_004f;
const KEY_LEFT: u32 = 0x4000_0050;
const KEY_DOWN: u32 = 0x4000_0051;
const KEY_UP: u32 = 0x4000_0052;
const BUTTON_SOUTH: u8 = 0;
const BUTTON_EAST: u8 = 1;
const BUTTON_WEST: u8 = 2;
const KEY_BACKSPACE: u32 = 8;
const KEY_DELETE: u32 = 0x7f;
const BUTTON_START: u8 = 6;
const BUTTON_UP: u8 = 11;
const BUTTON_DOWN: u8 = 12;
const BUTTON_LEFT: u8 = 13;
const BUTTON_RIGHT: u8 = 14;

/// The screen is laid out at 320x240 (`recomp_host::screen`), and scaled up to the window.
/// How many characters of the usual font fit a row's line.
const LONGEST_TEXT: usize = ((WIDTH - 2.0 * MARGIN - 8.0) / 8.0) as usize;
/// The window opens at the largest whole scale of 320x240 that fits the screen's usable area
/// with room for a title bar, up to this.
const WINDOW_SCALE: c_int = 4;
/// When the screen's size isn't known: 640x480, which fits a 1024x768 screen.
const FALLBACK_WINDOW_SCALE: c_int = 2;
/// Room for the window's title bar and frame, which the usable area doesn't take off.
const WINDOW_FRAME: c_int = 48;

/// The window's scale for a usable screen area of `usable` (width, height), if known.
fn window_scale(usable: Option<(c_int, c_int)>) -> c_int {
    match usable {
        Some((width, height)) if width > 0 && height > 0 => {
            let fits = (width / WIDTH as c_int).min((height - WINDOW_FRAME) / HEIGHT as c_int);
            fits.clamp(1, WINDOW_SCALE)
        }
        _ => FALLBACK_WINDOW_SCALE,
    }
}
/// How many characters of the small font (6 pixels wide) fit a line, such as the game folder's
/// path, which is written small so a long one fits on two lines.
const SMALL_LONGEST: usize = ((WIDTH - 2.0 * MARGIN - 8.0) / 6.0) as usize;
/// The header line `TITLE - RUST - version` gets the window's width less 4
/// pixels at each side. The recompiler refuses a title too long for it even in
/// the small font (`HEADER_LONGEST` in its `main.rs`), so it's never cut off.
const HEADER_ROOM: f32 = WIDTH - 8.0;
/// The height of the header's text line for the plain look; the leather plaque and the metal
/// bar have their own middles.
const HEADER_MIDDLE: f32 = 16.0;
/// The leather plaque's place: its top and height, so that its frame clears the window's metal
/// frame (`LEATHER_FRAME`, user 2026-12-12: it overlapped it) and the tab bar (`BAR_TOP`) starts
/// a few pixels below (user, 2026-12-11: it was too big and touched the tabs). It is as wide as
/// the rows below it (user, 2026-12-12, as Z's header bar).
const PLAQUE_TOP: f32 = 8.0;
const PLAQUE_HEIGHT: f32 = 20.0;
const PLAQUE: [f32; 4] = [MARGIN, PLAQUE_TOP, WIDTH - 2.0 * MARGIN, PLAQUE_HEIGHT];
/// The width of the leather look's metal frame around the window.
const LEATHER_FRAME: f32 = 6.0;

/// The font the header is written in: the usual one, or the small one when that doesn't fit.
fn header_font(title: &str, rest: &str) -> &'static font::Font {
    let characters = title.chars().count() + rest.chars().count();
    if characters as f32 * font::NORMAL.width <= HEADER_ROOM { &font::NORMAL } else { &font::SMALL }
}

/// What follows the title in the header: ` - RUST - version`, but ` - RUST` alone in the pictures
/// of the README (`snapshot`), so that a release doesn't make them stale (user, 2026-12-20).
fn header_rest(version: &str, picture: bool) -> String {
    if picture { " - RUST".to_string() } else { format!(" - RUST - {version}") }
}
const FRAME_MILLISECONDS: u32 = 16;
const FIRST_SCALE: u32 = 1;
const LAST_SCALE: u32 = 6;

pub enum Outcome {
    Start(Settings),
    Quit,
    /// SDL couldn't open a window, so the game goes on with what it had.
    Unavailable(Settings),
}

/// The launcher shows unless `--play` is given, or a run is scripted or headless.
pub fn wanted(arguments: &[String]) -> bool {
    let scripted = std::env::var("RECOMP_SCRIPT").is_ok_and(|script| !script.trim().is_empty());
    let play = arguments.iter().any(|argument| argument.eq_ignore_ascii_case("--play"));
    !play && !scripted && std::env::var_os("RECOMP_HEADLESS").is_none()
}

/// Whether this start skips the launcher, as its "Skip launcher next time" row chose, and if so
/// fills `settings` with what was saved. The launcher still opens with `--launcher`, with Shift
/// held as the program starts, and when the saved game folder no longer checks out.
pub fn skipped(game: &Game, arguments: &[String], settings: &mut Settings) -> bool {
    if arguments.iter().any(|argument| argument.eq_ignore_ascii_case("--launcher")) {
        return false;
    }
    let gave_folder = arguments.iter().any(|argument| !argument.starts_with("--"));
    load(game, settings, gave_folder);
    if !settings.skip_launcher {
        return false;
    }
    if shift_held() {
        note("Shift held: showing the launcher");
        return false;
    }
    let (status, ok) = folder_status(game, &settings.folder);
    if !ok {
        note(&format!("launcher skipping is on, but the game folder no longer checks out ({status}): showing it"));
        return false;
    }
    // A disc image or a read-only folder that isn't unpacked or copied yet needs the
    // launcher, which shows how far that is.
    if !loader::prepared(game, &settings.folder) {
        return false;
    }
    note("skipped, as chosen; --launcher or Shift at start brings it back");
    note_settings(game, settings);
    true
}

/// Whether a Shift key is held now, before any window of ours is open.
fn shift_held() -> bool {
    #[cfg(windows)]
    {
        extern "system" {
            fn GetAsyncKeyState(key: i32) -> i16;
        }
        const VK_SHIFT: i32 = 0x10;
        unsafe { GetAsyncKeyState(VK_SHIFT) < 0 }
    }
    #[cfg(not(windows))]
    unsafe {
        // SDL knows the keyboard only for a window that has the focus, so on Linux this
        // finds Shift only where the system tells SDL at once; `--launcher` always works.
        let library = sys::open_sdl();
        if library.is_null() {
            return false;
        }
        let init: unsafe extern "C" fn(u32) -> bool = symbol(library, "SDL_Init");
        if !init(INIT_VIDEO) {
            return false;
        }
        let pump: unsafe extern "C" fn() = symbol(library, "SDL_PumpEvents");
        let modifiers: unsafe extern "C" fn() -> u16 = symbol(library, "SDL_GetModState");
        pump();
        const SHIFT: u16 = 0x0003;
        modifiers() & SHIFT != 0
    }
}

/// Reads the hotkeys from the saved settings, for every start, the launcher's or not.
pub fn load_hotkeys(game: &Game) {
    let beside = read_beside_program(game);
    let Some(text) = beside.or_else(|| settings_path(game).and_then(|path| std::fs::read_to_string(path).ok())) else { return };
    for line in text.lines() {
        if let Some((key, value)) = line.split_once('=') {
            hotkeys::read_setting(key.trim(), value);
        }
    }
}

/// A step of the launcher in `<program>.log`, written at once in case the next one crashes.
pub(crate) fn note(text: &str) {
    crate::runlog::line(&format!("launcher: {text}"));
}

fn note_settings(game: &Game, settings: &Settings) {
    let renderer = game.renderers.get(settings.renderer).map_or("the game's only one", |(_, label)| *label);
    note(&format!("game {:?}, renderer {renderer}, scale {}, fullscreen {}, vsync {}, 3D on the processor {}", settings.folder, settings.scale, settings.fullscreen, settings.vsync, settings.processor));
}

/// Why SDL couldn't do what was asked.
fn sdl_error() -> String {
    unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            return "SDL3 couldn't be loaded".to_string();
        }
        let error: unsafe extern "C" fn() -> *const c_char = symbol(library, "SDL_GetError");
        CStr::from_ptr(error()).to_string_lossy().into_owned()
    }
}

/// The folder `settings_path` is in, for `recomp.log` when the program's folder is read-only.
pub(crate) fn settings_folder(game: &Game) -> Option<std::path::PathBuf> {
    Some(settings_path(game)?.parent()?.to_path_buf())
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Row {
    /// Picks a folder in a folder dialog. The folder itself is shown above the rows, as
    /// information.
    Folder,
    /// Picks a disc image, or the game folder by a file in it such as the program.
    File,
    /// Picks the folder of a release without SafeDisc (the game's program and its DLL), for
    /// discs and installs that only have the protected one (`loader::add_program`).
    Program,
    /// The same from a zip or rar of such a release (`loader::add_program` tells it by its
    /// first bytes): a file dialog, where the row above has a folder dialog.
    ProgramArchive,
    Scale,
    /// Anti-aliasing of Glide on the graphics card (`recomp_msaa`): Off, 2x, 4x, 8x.
    Msaa,
    Display,
    Renderer,
    /// Whether each picture waits for the display's refresh. Off by default (user, 2026-12-11).
    Vsync,
    /// How the picture is put in the window: enhanced, smooth, sharp or pixel-perfect
    /// (`host::scaling`).
    Scaling,
    /// How much the colours are pushed: Off, Light or Strong (`host::scaling::Vivid`).
    Vivid,
    Language,
    Switch(usize),
    Mod(usize),
    /// Where settings, `recomp.log` and unpacked discs go: beside the program or in the XDG
    /// folders (Linux only).
    Files,
    /// Whether later starts go straight into the game. Offered once the game folder checks out.
    SkipLauncher,
    /// A key the port adds, on the Hotkeys tab: Enter waits for its new key.
    Hotkey(usize),
    /// Puts every hotkey back to its default.
    HotkeysReset,
    Start,
    Quit,
}

/// Where a folder chosen in SDL's dialog arrives, from its callback.
static PICKED: Mutex<Option<String>> = Mutex::new(None);

unsafe extern "C" fn folder_picked(_: *mut c_void, list: *const *const c_char, _: c_int) {
    if list.is_null() || (*list).is_null() {
        return; // Cancelled, or the system has no folder dialog.
    }
    let folder = CStr::from_ptr(*list).to_string_lossy().into_owned();
    *PICKED.lock().unwrap() = Some(folder);
}

/// Where a folder chosen in the dialog of the "Add DRM-free program files" row arrives. It is
/// its own place, since the folder isn't the game's place but an addition to it.
static PICKED_PROGRAM: Mutex<Option<String>> = Mutex::new(None);

unsafe extern "C" fn program_picked(_: *mut c_void, list: *const *const c_char, _: c_int) {
    if list.is_null() || (*list).is_null() {
        return; // Cancelled, or the system has no folder dialog.
    }
    *PICKED_PROGRAM.lock().unwrap() = Some(CStr::from_ptr(*list).to_string_lossy().into_owned());
}

/// The program row's texts, which share its one line (a test checks they fit).
const PROGRAM_LABEL: &str = loader::ADD_ROW;
const PROGRAM_ACTION: &str = "Choose folder...";
const PROGRAM_ADDED: &str = "Added";
/// The row for a zip or rar of the release, beside it.
const ARCHIVE_LABEL: &str = "Add DRM-free program archive";
const ARCHIVE_ACTION: &str = "Choose zip/rar...";
/// The page's title when the files can't be added.
const PROGRAM_FAILED: &str = "Adding the program files";

/// What the player picked or dropped, as the game's place: a disc image stays as it is, unless
/// it's one of the game's discs with the others beside it, which stands for their folder. A
/// folder that holds only a disc image (a `.bin` and its `.cue`) stands for that image, and
/// any other file, such as the game's program, stands for the folder it's in.
fn game_place(game: &Game, picked: &str) -> String {
    let path = std::path::Path::new(picked);
    if path.is_dir() {
        if loader::check_files(game, picked).is_err() {
            // A mounted CD or DVD whose game is somewhere on it stands for its drive.
            // Any disc of a game on numbered discs does: the status line says which one to put in.
            if let Some(drive) = loader::disc_drive(path).filter(|drive| loader::check_image(game, drive).is_ok() || loader::numbered_disc(drive).is_some()) {
                return drive.display().to_string();
            }
            if loader::disc_set(game, path).is_none() {
                if let Some(image) = disc::image_in(path).filter(|image| disc::Disc::open(image).is_ok()) {
                    return image.display().to_string();
                }
            }
        }
        return picked.to_string();
    }
    if let Some(folder) = loader::set_folder(game, path) {
        return folder.display().to_string();
    }
    if disc::is_image(path) && disc::Disc::open(path).is_ok() {
        return picked.to_string();
    }
    path.parent().map_or(picked.to_string(), |folder| folder.display().to_string())
}

/// What Start does before the launcher closes: unpacks a chosen disc image, or copies a
/// folder that can't be written to, such as a mounted disc, since the game saves beside its
/// files. What was chosen stays the choice that's saved, and `loader::run` finds the copy
/// again. A failure comes with the title of its message.
fn prepare_start(game: &Game, chosen: &str, progress: &mut dyn FnMut(u64, u64), ask: &mut dyn FnMut(u32) -> bool) -> Result<(), (&'static str, String)> {
    let path = std::path::Path::new(chosen);
    let title = if disc::is_image(path) || loader::disc_set(game, path).is_some() { message::UNPACK_FAILED } else { message::COPY_FAILED };
    loader::playable_folder(game, chosen, progress, ask).map(drop).map_err(|problem| (title, problem))
}

fn progress_screen<'a>(sdl: &'a Sdl, game: &'a Game, label: &'a str) -> impl FnMut(u64, u64) + 'a {
    let mut shown = u64::MAX;
    let mut event = Event([0; 128]);
    move |written, total| {
        let percent = written * 100 / total.max(1);
        if percent == shown {
            return;
        }
        shown = percent;
        // Reading the events keeps the system from calling the window frozen.
        while unsafe { (sdl.poll)(&mut event) } {}
        sdl.background();
        sdl.header(&game.title.to_uppercase(), game.version);
        let text = format!("{label}: {percent}%");
        sdl.write((WIDTH - font::NORMAL.text_width(&text)) / 2.0, HEIGHT / 2.0 - 22.0, &text, theme().text);
        let bar = [MARGIN, HEIGHT / 2.0 + 4.0, WIDTH - 2.0 * MARGIN, 10.0];
        sdl.rect(bar, theme().panel, true);
        sdl.rect([bar[0], bar[1], bar[2] * percent as f32 / 100.0, bar[3]], theme().border, true);
        unsafe { (sdl.present)(sdl.renderer) };
    }
}

/// What the page that waits for a disc says under "Put disc N in a drive" (a test checks they fit).
const DISC_REQUEST_LINES: [&str; 3] = ["or mount its image", "The install goes on by itself", "Esc stops the install"];

/// The page the install shows while it waits for a disc. It is called again after each look at
/// the drives, so it also watches for the player closing the window or pressing Escape (or B on
/// a controller): then it gives false and the install stops.
fn disc_request<'a>(sdl: &'a Sdl, game: &'a Game) -> impl FnMut(u32) -> bool + 'a {
    let mut event = Event([0; 128]);
    move |number| {
        sdl.background();
        sdl.header(&game.title.to_uppercase(), game.version);
        let first = format!("Put disc {number} in a drive");
        sdl.write((WIDTH - font::NORMAL.text_width(&first)) / 2.0, HEIGHT / 2.0 - 40.0, &first, theme().text);
        for (at, line) in DISC_REQUEST_LINES.iter().enumerate() {
            let colour = if at == 0 { theme().value } else { theme().dim };
            sdl.write((WIDTH - font::NORMAL.text_width(line)) / 2.0, HEIGHT / 2.0 - 6.0 + 30.0 * at as f32, line, colour);
        }
        unsafe { (sdl.present)(sdl.renderer) };
        // About half a second of watching before the drives are looked at again.
        for _ in 0..30 {
            while unsafe { (sdl.poll)(&mut event) } {
                let kind = event.u32_at(0);
                if kind == EVENT_QUIT || (kind == EVENT_KEY_DOWN && event.u32_at(28) == KEY_ESCAPE) || (kind == EVENT_GAMEPAD_BUTTON_DOWN && event.0[20] == 1) {
                    return false;
                }
            }
            unsafe { (sdl.delay)(FRAME_MILLISECONDS) };
        }
        true
    }
}

/// Where a dialog opens: the chosen folder, or the folder of the chosen file, if it's there,
/// else the program's folder. A folder that doesn't exist, such as the default `game`, makes
/// some dialogs fail to open.
fn dialog_start(chosen: &str) -> CString {
    let path = std::path::Path::new(chosen);
    let folder = if path.is_dir() { Some(path.to_path_buf()) } else if path.is_file() { path.parent().map(|p| p.to_path_buf()) } else { None };
    let start = match folder {
        Some(folder) => absolute(&folder.display().to_string()),
        None => program_folder().map(|p| p.display().to_string()).unwrap_or_default(),
    };
    let start = if start.ends_with(std::path::MAIN_SEPARATOR) { start } else { format!("{start}{}", std::path::MAIN_SEPARATOR) };
    CString::new(start).unwrap_or_default()
}

struct Sdl {
    window: Pointer,
    renderer: Pointer,
    set_color: unsafe extern "C" fn(Pointer, u8, u8, u8, u8) -> bool,
    clear: unsafe extern "C" fn(Pointer) -> bool,
    fill_rect: unsafe extern "C" fn(Pointer, *const f32) -> bool,
    outline: unsafe extern "C" fn(Pointer, *const f32) -> bool,
    /// Fills many rectangles at once: how the bitmap fonts' letters are drawn.
    fill_rects: unsafe extern "C" fn(Pointer, *const [f32; 4], c_int) -> bool,
    present: unsafe extern "C" fn(Pointer) -> bool,
    poll: unsafe extern "C" fn(*mut Event) -> bool,
    convert: unsafe extern "C" fn(Pointer, *mut Event) -> bool,
    pick_folder: unsafe extern "C" fn(unsafe extern "C" fn(*mut c_void, *const *const c_char, c_int), *mut c_void, Pointer, *const c_char, bool),
    pick_file: unsafe extern "C" fn(unsafe extern "C" fn(*mut c_void, *const *const c_char, c_int), *mut c_void, Pointer, *const c_void, c_int, *const c_char, bool),
    open_gamepad: unsafe extern "C" fn(u32) -> Pointer,
    delay: unsafe extern "C" fn(u32),
    destroy_renderer: unsafe extern "C" fn(Pointer),
    destroy_window: unsafe extern "C" fn(Pointer),
    /// For the `launcher:NAME` script step: the drawn screen as a surface,
    /// turned into RGB.
    read_pixels: unsafe extern "C" fn(Pointer, *const c_void) -> Pointer,
    convert_surface: unsafe extern "C" fn(Pointer, u32) -> Pointer,
    destroy_surface: unsafe extern "C" fn(Pointer),
}

impl Sdl {
    fn open(game: &Game) -> Option<Sdl> {
        unsafe {
            let library = sys::open_sdl();
            if library.is_null() {
                return None;
            }
            let init: unsafe extern "C" fn(u32) -> bool = symbol(library, "SDL_Init");
            if !init(INIT_VIDEO) {
                return None;
            }
            init(INIT_GAMEPAD);
            let create_window: unsafe extern "C" fn(*const c_char, c_int, c_int, u64) -> Pointer = symbol(library, "SDL_CreateWindow");
            let title = CString::new(format!("{} - Rust - {} - Launcher", game.title, game.version)).unwrap();
            let primary: unsafe extern "C" fn() -> u32 = symbol(library, "SDL_GetPrimaryDisplay");
            let usable_bounds: unsafe extern "C" fn(u32, *mut [c_int; 4]) -> bool = symbol(library, "SDL_GetDisplayUsableBounds");
            let mut bounds = [0; 4];
            let usable = usable_bounds(primary(), &mut bounds).then_some((bounds[2], bounds[3]));
            let scale = window_scale(usable);
            let window = create_window(title.as_ptr(), WIDTH as c_int * scale, HEIGHT as c_int * scale, WINDOW_RESIZABLE);
            if window.is_null() {
                return None;
            }
            if game.icon.len() == (ICON_SIZE * ICON_SIZE * 4) as usize {
                let create_surface: unsafe extern "C" fn(c_int, c_int, u32, *const u8, c_int) -> Pointer = symbol(library, "SDL_CreateSurfaceFrom");
                let set_icon: unsafe extern "C" fn(Pointer, Pointer) -> bool = symbol(library, "SDL_SetWindowIcon");
                let surface = create_surface(ICON_SIZE, ICON_SIZE, PIXELFORMAT_RGBA32, game.icon.as_ptr(), ICON_SIZE * 4);
                if !surface.is_null() {
                    set_icon(window, surface);
                }
            }
            let create_renderer: unsafe extern "C" fn(Pointer, *const c_char) -> Pointer = symbol(library, "SDL_CreateRenderer");
            let renderer = create_renderer(window, std::ptr::null());
            if renderer.is_null() {
                return None;
            }
            let set_logical: unsafe extern "C" fn(Pointer, c_int, c_int, c_int) -> bool = symbol(library, "SDL_SetRenderLogicalPresentation");
            set_logical(renderer, WIDTH as c_int, HEIGHT as c_int, LOGICAL_LETTERBOX);
            Some(Sdl {
                window,
                renderer,
                set_color: symbol(library, "SDL_SetRenderDrawColor"),
                clear: symbol(library, "SDL_RenderClear"),
                fill_rect: symbol(library, "SDL_RenderFillRect"),
                outline: symbol(library, "SDL_RenderRect"),
                fill_rects: symbol(library, "SDL_RenderFillRects"),
                present: symbol(library, "SDL_RenderPresent"),
                poll: symbol(library, "SDL_PollEvent"),
                convert: symbol(library, "SDL_ConvertEventToRenderCoordinates"),
                pick_folder: symbol(library, "SDL_ShowOpenFolderDialog"),
                pick_file: symbol(library, "SDL_ShowOpenFileDialog"),
                open_gamepad: symbol(library, "SDL_OpenGamepad"),
                delay: symbol(library, "SDL_Delay"),
                destroy_renderer: symbol(library, "SDL_DestroyRenderer"),
                destroy_window: symbol(library, "SDL_DestroyWindow"),
                read_pixels: symbol(library, "SDL_RenderReadPixels"),
                convert_surface: symbol(library, "SDL_ConvertSurface"),
                destroy_surface: symbol(library, "SDL_DestroySurface"),
            })
        }
    }

    fn color(&self, (red, green, blue): (u8, u8, u8)) {
        unsafe { (self.set_color)(self.renderer, red, green, blue, 255) };
    }

    fn rect(&self, area: [f32; 4], colour: (u8, u8, u8), filled: bool) {
        self.color(colour);
        unsafe {
            if filled {
                (self.fill_rect)(self.renderer, area.as_ptr());
            } else {
                (self.outline)(self.renderer, area.as_ptr());
            }
        }
    }

    /// Draws `text` in `font`, its top left at (`x`, `y`): one filled rectangle for each run of
    /// lit pixels (`recomp_host::font`), which has Latin-1, so accents show.
    fn write_in(&self, font: &font::Font, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        let fill = |rectangles: &[[f32; 4]], colour: (u8, u8, u8)| {
            if !rectangles.is_empty() {
                self.color(colour);
                unsafe { (self.fill_rects)(self.renderer, rectangles.as_ptr(), rectangles.len() as c_int) };
            }
        };
        // In the noir look every text has a dark shadow a pixel down and to the right: the
        // letters keep clear of the cards, the bricks and the lamps' glow (user, 2026-12-18:
        // the yellow text was hard to read).
        if theme().style == Style::Noir {
            fill(&font.rectangles(x + 1.0, y + 1.0, text), NOIR_SHADOW);
        }
        fill(&font.rectangles(x, y, text), colour);
    }

    /// Writes in the usual font, 8 by 16: the title and the Start and Quit buttons.
    fn write(&self, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_in(&font::NORMAL, x, y, text, colour);
    }

    /// Writes in the small font, 6 by 12.
    fn write_small(&self, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_in(&font::SMALL, x, y, text, colour);
    }

    /// A line of the folder's state, in the small font; of one longer than fits, its end.
    fn write_whole(&self, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_small(x, y, &shorten_to(text, SMALL_LONGEST), colour);
    }

    /// A row's text, which is smaller than the title's and the buttons'.
    fn write_row(&self, x: f32, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_in(&font::ROW, x, y, text, colour);
    }

    /// A row's value, against its right edge.
    fn write_right(&self, y: f32, text: &str, colour: (u8, u8, u8)) {
        self.write_row(WIDTH - MARGIN - 4.0 - font::ROW.text_width(text), y, text, colour);
    }

    fn close(self) {
        unsafe {
            (self.destroy_renderer)(self.renderer);
            (self.destroy_window)(self.window);
        }
    }
}


/// How the launcher looks, from the game's `launcherTheme` (port.json): every
/// port gets one in the look of its game, drawn here in code, with no art of
/// the game's. `style=plain` is flat panels; `style=metal` is riveted metal
/// plates with bevelled edges and a striped header, for games with metal
/// menus such as Z; `style=leather` is dark crackled leather in a bevelled
/// metal frame, the title on a metal plaque and the rows as rimmed buttons
/// with a light at their left, lit on the chosen one, as in Incubation's
/// menus; `style=noir` is a dark blue-black brick wall in the rain under two gas street lamps,
/// in a thin art-deco frame, the title over a film card's double rule and the rows as dark olive
/// cards with clipped corners and a bar at their left, lamp yellow on the chosen one, as
/// Discworld Noir's title menu (its brick wall, its lamp, its olive buttons with yellow text). Colours are six hex digits: `background`, `panel`, `selected`,
/// `border` (also the accent: the header stripes, the frame and the chosen
/// row's rim), `text`, `value`, `good` (also the lit light), `bad`, `dim` and
/// `warning` (the warning lines at the bottom; yellow unless set).
#[derive(Clone, Copy)]
pub struct Theme {
    pub style: Style,
    pub background: (u8, u8, u8),
    pub panel: (u8, u8, u8),
    pub selected: (u8, u8, u8),
    pub border: (u8, u8, u8),
    pub text: (u8, u8, u8),
    pub value: (u8, u8, u8),
    pub good: (u8, u8, u8),
    pub bad: (u8, u8, u8),
    pub dim: (u8, u8, u8),
    /// The warning lines at the bottom, such as files there twice.
    pub warning: (u8, u8, u8),
}

/// The launcher's drawing styles (see `Theme`).
#[derive(Clone, Copy, PartialEq)]
pub enum Style {
    Plain,
    Metal,
    Leather,
    Noir,
}

impl Theme {
    const PLAIN: Theme = Theme {
        style: Style::Plain,
        background: (14, 18, 16),
        panel: (26, 34, 30),
        selected: (46, 92, 64),
        border: (90, 150, 110),
        text: (225, 230, 220),
        value: (235, 205, 110),
        good: (110, 225, 120),
        bad: (245, 105, 90),
        dim: (120, 130, 125),
        warning: (240, 200, 70),
    };

    /// `name=value` pairs split by `;`; what's missing keeps the plain look.
    pub fn parse(text: &str) -> Theme {
        let mut theme = Theme::PLAIN;
        for pair in text.split(';') {
            let Some((name, value)) = pair.split_once('=') else { continue };
            let value = value.trim().trim_start_matches('#');
            let colour = (value.len() == 6)
                .then(|| u32::from_str_radix(value, 16).ok())
                .flatten()
                .map(|rgb| ((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8));
            match (name.trim(), colour) {
                ("style", _) => {
                    theme.style = match value.to_ascii_lowercase().as_str() {
                        "metal" => Style::Metal,
                        "leather" => Style::Leather,
                        "noir" => Style::Noir,
                        _ => Style::Plain,
                    }
                }
                ("background", Some(c)) => theme.background = c,
                ("panel", Some(c)) => theme.panel = c,
                ("selected", Some(c)) => theme.selected = c,
                ("border", Some(c)) => theme.border = c,
                ("text", Some(c)) => theme.text = c,
                ("value", Some(c)) => theme.value = c,
                ("good", Some(c)) => theme.good = c,
                ("bad", Some(c)) => theme.bad = c,
                ("dim", Some(c)) => theme.dim = c,
                ("warning", Some(c)) => theme.warning = c,
                _ => {}
            }
        }
        theme
    }
}

static THEME: std::sync::OnceLock<Theme> = std::sync::OnceLock::new();

/// The game's theme, set when the launcher opens.
fn theme() -> Theme {
    *THEME.get().unwrap_or(&Theme::PLAIN)
}

/// A colour made lighter (`by` > 0) or darker, for bevelled edges.
fn shade((red, green, blue): (u8, u8, u8), by: i32) -> (u8, u8, u8) {
    let step = |c: u8| (c as i32 + by).clamp(0, 255) as u8;
    (step(red), step(green), step(blue))
}

/// `from` moved towards `to` by `by` (0 to 1).
fn mix(from: (u8, u8, u8), to: (u8, u8, u8), by: f32) -> (u8, u8, u8) {
    let by = by.clamp(0.0, 1.0);
    let step = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * by).round() as u8;
    (step(from.0, to.0), step(from.1, to.1), step(from.2, to.2))
}

/// The shadow of every text in the noir look: near black, under any card or brick.
const NOIR_SHADOW: (u8, u8, u8) = (2, 3, 6);

/// The noir look's brick: its size, with the mortar a pixel at its top and left.
const BRICK_WIDTH: f32 = 20.0;
const BRICK_HEIGHT: f32 = 8.0;
/// Where the two street lamps hang, at the top of the screen beside the title.
const LAMPS: [f32; 2] = [14.0, WIDTH - 14.0];
/// How far a lamp's light reaches across and down the wall.
const LAMP_REACH: (f32, f32) = (70.0, 60.0);
/// The most the wall takes of the lamps' colour, so that text over it stays clear.
const LAMP_STRENGTH: f32 = 0.22;

/// How lit the wall is at a point by the street lamps: 1 at a lamp, 0 beyond its reach.
fn lamp_light(x: f32, y: f32) -> f32 {
    LAMPS
        .iter()
        .map(|lamp| {
            let (dx, dy) = ((x - lamp) / LAMP_REACH.0, (y - 6.0) / LAMP_REACH.1);
            let near = (1.0 - (dx * dx + dy * dy)).max(0.0);
            near * near
        })
        .fold(0.0, f32::max)
}

/// A brick's face: a little lighter than the mortar between the bricks, varied from brick to
/// brick (`variation`, -3 to 3), and warmed by the lamps' light where it falls.
fn brick_face(background: (u8, u8, u8), lamp: (u8, u8, u8), x: f32, y: f32, variation: i32) -> (u8, u8, u8) {
    mix(shade(background, 7 + variation), lamp, lamp_light(x, y) * LAMP_STRENGTH)
}

/// The next number below `range` of a fixed sequence, so the wall and the rain look the same
/// in every frame.
fn next_of(seed: &mut u32, range: u32) -> u32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*seed >> 8) % range.max(1)
}

impl Sdl {
    fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, colour: (u8, u8, u8)) {
        self.rect([x1.min(x2), y1.min(y2), (x2 - x1).abs() + 1.0, (y2 - y1).abs() + 1.0], colour, true);
    }

    /// A rivet: a bright dot with a shadow, at its top left.
    fn rivet(&self, x: f32, y: f32) {
        let base = theme().panel;
        self.rect([x + 1.0, y + 1.0, 2.0, 2.0], shade(base, -40), true);
        self.rect([x, y, 2.0, 2.0], shade(base, 70), true);
    }

    /// The screen behind everything: flat, or metal plates with seams and rivets.
    fn background(&self) {
        let theme = theme();
        self.rect([0.0, 0.0, WIDTH, HEIGHT], theme.background, true);
        if theme.style == Style::Leather {
            self.leather();
            return;
        }
        if theme.style == Style::Noir {
            self.noir();
            return;
        }
        if theme.style != Style::Metal {
            return;
        }
        // Plates 80 pixels square, their seams a dark line over a light one.
        let mut y = 0.0;
        while y < HEIGHT {
            self.line(0.0, y, WIDTH, y, shade(theme.background, -12));
            self.line(0.0, y + 1.0, WIDTH, y + 1.0, shade(theme.background, 14));
            y += 80.0;
        }
        let mut x = 0.0;
        while x < WIDTH {
            self.line(x, 0.0, x, HEIGHT, shade(theme.background, -12));
            self.line(x + 1.0, 0.0, x + 1.0, HEIGHT, shade(theme.background, 14));
            x += 80.0;
        }
    }

    /// Dark crackled leather in a bevelled metal frame with rivets, as behind
    /// Incubation's menus. The cracks are short dark lines with a lighter edge
    /// beside them, from a fixed sequence, so every frame looks the same.
    fn leather(&self) {
        let theme = theme();
        let mut seed: u32 = 0x1234_5678;
        let mut next = |range: u32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) % range.max(1)
        };
        for _ in 0..1500 {
            let (mut x, mut y) = (next(WIDTH as u32) as f32, next(HEIGHT as u32) as f32);
            // A crack wanders a few pixels in one general direction.
            let (dx, dy) = ([-1.0, 1.0][next(2) as usize], [-1.0, 0.0, 1.0][next(3) as usize]);
            for _ in 0..(3 + next(7)) {
                self.rect([x, y, 1.0, 1.0], shade(theme.background, -14), true);
                self.rect([x, y + 1.0, 1.0, 1.0], shade(theme.background, 11), true);
                x += dx;
                y += if next(3) == 0 { dy } else { 0.0 };
            }
        }
        // The frame: four bevelled metal bars, lit at the top and left.
        const FRAME: f32 = LEATHER_FRAME;
        let metal = shade(theme.border, -75);
        for bar in [[0.0, 0.0, WIDTH, FRAME], [0.0, HEIGHT - FRAME, WIDTH, FRAME], [0.0, 0.0, FRAME, HEIGHT], [WIDTH - FRAME, 0.0, FRAME, HEIGHT]] {
            self.rect(bar, metal, true);
        }
        self.line(0.0, 0.0, WIDTH - 1.0, 0.0, shade(metal, 50));
        self.line(0.0, 0.0, 0.0, HEIGHT - 1.0, shade(metal, 35));
        self.line(FRAME, HEIGHT - FRAME, WIDTH - FRAME, HEIGHT - FRAME, shade(metal, 35));
        self.line(WIDTH - FRAME, FRAME, WIDTH - FRAME, HEIGHT - FRAME, shade(metal, 35));
        self.line(0.0, HEIGHT - 1.0, WIDTH - 1.0, HEIGHT - 1.0, shade(metal, -40));
        self.line(WIDTH - 1.0, 0.0, WIDTH - 1.0, HEIGHT - 1.0, shade(metal, -40));
        self.line(FRAME - 1.0, FRAME - 1.0, WIDTH - FRAME, FRAME - 1.0, shade(metal, -45));
        self.line(FRAME - 1.0, FRAME - 1.0, FRAME - 1.0, HEIGHT - FRAME, shade(metal, -45));
        for (x, y) in [(2.0, 2.0), (WIDTH - 4.0, 2.0), (2.0, HEIGHT - 4.0), (WIDTH - 4.0, HEIGHT - 4.0), (WIDTH / 2.0 - 1.0, HEIGHT - 4.0), (2.0, HEIGHT / 2.0), (WIDTH - 4.0, HEIGHT / 2.0)] {
            self.rect([x + 1.0, y + 1.0, 2.0, 2.0], shade(metal, -50), true);
            self.rect([x, y, 2.0, 2.0], shade(metal, 70), true);
        }
    }

    /// A brick wall at night in the rain, as the streets of the game: dark purple bricks with
    /// the mortar between them, two sodium lamps at the top that warm the wall around them, rain
    /// slanting down (brighter in the lamps' light, and most of it where the header shows the
    /// wall), and a thin art-deco frame. Everything is from a fixed sequence.
    fn noir(&self) {
        let theme = theme();
        let mut seed: u32 = 0x00c0_ffee;
        let mut course = 0;
        let mut y = 0.0;
        while y < HEIGHT {
            // Every other course starts half a brick in.
            let mut x = if course % 2 == 0 { 0.0 } else { -BRICK_WIDTH / 2.0 };
            while x < WIDTH {
                let variation = next_of(&mut seed, 7) as i32 - 3;
                let face = brick_face(theme.background, theme.border, x + BRICK_WIDTH / 2.0, y + BRICK_HEIGHT / 2.0, variation);
                let (left, right) = ((x + 1.0).max(0.0), (x + BRICK_WIDTH).min(WIDTH));
                if right > left {
                    self.rect([left, y + 1.0, right - left, BRICK_HEIGHT - 1.0], face, true);
                }
                x += BRICK_WIDTH;
            }
            y += BRICK_HEIGHT;
            course += 1;
        }
        // Rain: a short streak slanting down to the left, steel blue, and nearly white in the
        // light of a lamp. The second batch keeps to the header, where the wall shows.
        let rain = (theme.background.0.saturating_add(16), theme.background.1.saturating_add(24), theme.background.2.saturating_add(44));
        for batch in [(110, HEIGHT), (60, 34.0)] {
            for _ in 0..batch.0 {
                let x = next_of(&mut seed, WIDTH as u32) as f32;
                let y = next_of(&mut seed, batch.1 as u32) as f32;
                let colour = mix(rain, (205, 218, 235), lamp_light(x, y) * 0.8);
                for step in 0..3 + next_of(&mut seed, 4) {
                    self.rect([x - (step as f32 * 0.4).floor(), y + step as f32, 1.0, 1.0], colour, true);
                }
            }
        }
        for lamp in LAMPS {
            self.lamp(lamp);
        }
        // The frame: two hairlines of dim sodium yellow, with a small diamond at each corner.
        let gold = theme.border;
        self.rect([1.0, 1.0, WIDTH - 2.0, HEIGHT - 2.0], shade(gold, -120), false);
        self.rect([3.0, 3.0, WIDTH - 6.0, HEIGHT - 6.0], shade(gold, -80), false);
        for (x, y) in [(3.0, 3.0), (WIDTH - 4.0, 3.0), (3.0, HEIGHT - 4.0), (WIDTH - 4.0, HEIGHT - 4.0)] {
            self.rect([x - 1.0, y - 1.0, 3.0, 3.0], shade(gold, -50), true);
            self.rect([x, y, 1.0, 1.0], gold, true);
        }
    }

    /// A street lamp at the top of the screen: a bracket, a glow round the lantern, and the
    /// lantern itself with a bright core.
    fn lamp(&self, x: f32) {
        let theme = theme();
        let iron = shade(theme.dim, -85);
        self.rect([x - 1.0, 0.0, 2.0, 4.0], iron, true);
        for (grow, by) in [(5.0, 0.10), (3.0, 0.18), (1.0, 0.32)] {
            self.rect([x - 3.0 - grow, 3.0 - grow, 6.0 + 2.0 * grow, 9.0 + 2.0 * grow], mix(theme.background, theme.border, by), true);
        }
        self.rect([x - 4.0, 2.0, 8.0, 1.0], iron, true);
        self.rect([x - 3.0, 3.0, 6.0, 8.0], theme.border, true);
        self.rect([x - 2.0, 4.0, 4.0, 6.0], mix(theme.border, (255, 255, 235), 0.75), true);
        self.rect([x - 3.0, 11.0, 6.0, 1.0], iron, true);
    }

    /// A row's light, left of it in the margin: lit on the chosen row, as the
    /// lights on Incubation's menu buttons.
    fn light(&self, x: f32, y: f32, lit: bool) {
        let theme = theme();
        let colour = if lit { theme.good } else { shade(theme.good, -130) };
        // A round light in a dark metal socket, 4 pixels across.
        self.rect([x, y - 1.0, 4.0, 6.0], shade(theme.border, -95), true);
        self.rect([x - 1.0, y, 6.0, 4.0], shade(theme.border, -95), true);
        self.rect([x + 1.0, y, 2.0, 4.0], colour, true);
        self.rect([x, y + 1.0, 4.0, 2.0], colour, true);
        if lit {
            self.rect([x + 1.0, y + 1.0, 1.0, 1.0], shade(colour, 90), true);
        }
    }

    /// The title's band at the top: plain text, or a metal bar with hazard
    /// stripes at both ends and the accent along its bottom.
    /// The line reads `TITLE - RUST - version` in every port.
    fn header(&self, title: &str, version: &str) {
        let theme = theme();
        let rest = header_rest(version, TAKING_PICTURE.load(std::sync::atomic::Ordering::Relaxed));
        let header_font = header_font(title, &rest);
        let width = header_font.text_width(title) + header_font.text_width(&rest);
        let left = (WIDTH - width) / 2.0;
        if theme.style == Style::Leather {
            // A dark metal plaque as wide as the rows, as "Main Menu" sits on.
            let plaque = PLAQUE;
            self.plate(plaque, shade(theme.panel, -6));
            self.rect([plaque[0] - 1.0, plaque[1] - 1.0, plaque[2] + 2.0, plaque[3] + 2.0], shade(theme.border, -20), false);
        }
        if theme.style == Style::Metal {
            let bar = [0.0, 4.0, WIDTH, 22.0];
            self.plate(bar, theme.panel);
            self.line(0.0, 25.0, WIDTH, 25.0, theme.border);
            // Diagonal stripes in the accent colour, up to 30 pixels at each
            // end, shorter when a long title needs the room.
            let reach = (left - 6.0).clamp(0.0, 30.0);
            for (left, right) in [(2.0f32, 2.0 + reach), (WIDTH - 2.0 - reach, WIDTH - 2.0)] {
                let mut x = left;
                while x < right {
                    for step in 0..18 {
                        let (px, py) = (x + step as f32 * 0.5, 23.0 - step as f32);
                        if px < right {
                            self.rect([px, py, 3.0, 1.0], theme.border, true);
                        }
                    }
                    x += 8.0;
                }
            }
        }
        if theme.style == Style::Noir {
            // A film's title card: a double rule under the title, a diamond at its middle.
            self.line(MARGIN, 26.0, WIDTH - MARGIN, 26.0, shade(theme.border, -30));
            self.line(MARGIN, 28.0, WIDTH - MARGIN, 28.0, shade(theme.border, -100));
            for (row, width) in [1.0, 3.0, 5.0, 3.0, 1.0].into_iter().enumerate() {
                self.rect([WIDTH / 2.0 - (width - 1.0) / 2.0, 24.0 + row as f32, width, 1.0], theme.border, true);
            }
        }
        // Centred on the line the plaques share, whichever size.
        let middle = match theme.style {
            Style::Leather => PLAQUE_TOP + PLAQUE_HEIGHT / 2.0,
            Style::Metal => 15.0,
            Style::Plain | Style::Noir => HEADER_MIDDLE,
        };
        let top = middle - header_font.height / 2.0;
        self.write_in(header_font, left, top, title, theme.value);
        self.write_in(header_font, left + header_font.text_width(title), top, &rest, theme.dim);
    }

    /// A raised metal plate: lit at the top and left, shadowed at the other
    /// sides, with a rivet in each corner when it's tall enough.
    fn plate(&self, [x, y, w, h]: [f32; 4], colour: (u8, u8, u8)) {
        self.rect([x, y, w, h], colour, true);
        self.line(x, y, x + w - 1.0, y, shade(colour, 45));
        self.line(x, y, x, y + h - 1.0, shade(colour, 30));
        self.line(x, y + h - 1.0, x + w - 1.0, y + h - 1.0, shade(colour, -35));
        self.line(x + w - 1.0, y, x + w - 1.0, y + h - 1.0, shade(colour, -35));
        // Rows are too low for rivets beside their text.
        if h >= 20.0 {
            for (rx, ry) in [(x + 3.0, y + 3.0), (x + w - 5.0, y + 3.0), (x + 3.0, y + h - 5.0), (x + w - 5.0, y + h - 5.0)] {
                self.rivet(rx, ry);
            }
        }
    }

    /// A row's panel, the chosen one in the chosen colour and framed.
    fn panel(&self, area: [f32; 4], chosen: bool) {
        self.panel_with(area, chosen, true);
    }

    /// `panel`, with or without the light left of a leather row: the tabs and the folder's
    /// information aren't rows.
    fn panel_with(&self, area: [f32; 4], chosen: bool, lit_light: bool) {
        let theme = theme();
        let colour = if chosen { theme.selected } else { theme.panel };
        if theme.style == Style::Leather {
            // A dark button with a metal rim, lit at the top, and a light at its left.
            let [x, y, w, h] = area;
            self.rect(area, colour, true);
            let rim = if chosen { theme.border } else { shade(theme.border, -60) };
            self.rect(area, rim, false);
            self.line(x + 1.0, y + 1.0, x + w - 2.0, y + 1.0, shade(colour, 22));
            self.line(x + 1.0, y + h - 2.0, x + w - 2.0, y + h - 2.0, shade(colour, -14));
            // Rounded ends: the corner pixels show the leather behind.
            for (cx, cy) in [(x, y), (x + w - 1.0, y), (x, y + h - 1.0), (x + w - 1.0, y + h - 1.0)] {
                self.rect([cx, cy, 1.0, 1.0], theme.background, true);
            }
            if lit_light {
                self.light(x - 7.0, y + (h - 4.0) / 2.0, chosen);
            }
            return;
        }
        if theme.style == Style::Noir {
            // A dark card under a lamp: a light line along its top, a shade along its bottom,
            // two corners clipped, and a bar at the left that is sodium yellow on the chosen
            // row and burnt brown on the others.
            let [x, y, w, h] = area;
            self.rect(area, colour, true);
            self.line(x + 1.0, y, x + w - 2.0, y, shade(colour, if chosen { 30 } else { 14 }));
            self.line(x, y + h - 1.0, x + w - 1.0, y + h - 1.0, shade(colour, -16));
            if chosen {
                self.rect(area, shade(theme.border, -45), false);
            }
            self.rect([x, y, 3.0, h], if chosen { theme.border } else { shade(theme.border, -115) }, true);
            for (cx, cy) in [(x + w - 1.0, y), (x + w - 2.0, y), (x + w - 1.0, y + 1.0), (x, y + h - 1.0), (x + 1.0, y + h - 1.0), (x, y + h - 2.0)] {
                self.rect([cx, cy, 1.0, 1.0], theme.background, true);
            }
            return;
        }
        if theme.style == Style::Metal {
            self.plate(area, colour);
            if chosen {
                self.rect([area[0] - 1.0, area[1] - 1.0, area[2] + 2.0, area[3] + 2.0], theme.border, false);
            }
        } else {
            self.rect(area, colour, true);
            if chosen {
                self.rect(area, theme.border, false);
            }
        }
    }
}

/// The folder's state, in a line short enough for the screen.
fn folder_status(game: &Game, folder: &str) -> (String, bool) {
    // A deleted image or an ejected disc whose copy is there: the copy runs.
    if loader::stand_in(game, folder).is_some() {
        // A later disc left in the drive after the install, or a disc that's gone.
        let text = if loader::numbered_disc(std::path::Path::new(folder)).is_some() { "Installed from the discs: using that" } else { "Not there: using its copy" };
        return (text.to_string(), true);
    }
    // The discs of a drive: disc 1 is in it, and the install asks for the others.
    if loader::numbered_disc(std::path::Path::new(folder)).is_some() {
        return match loader::check_drive_set(game, std::path::Path::new(folder)) {
            Ok(count) => match loader::version_in(game) {
                Some(name) => (format!("Found: {name}, disc 1 of {count}"), true),
                None => (format!("Disc 1 of {count} found, installed at start"), true),
            },
            Err(problem) => {
                note(&format!("the disc can't be used: {problem}"));
                let line = if problem.starts_with("This is disc") { "Put disc 1 in the drive".to_string() } else { message::IMAGE_PROBLEM.to_string() };
                (line, false)
            }
        };
    }
    if disc::is_image(std::path::Path::new(folder)) {
        return match loader::check_image(game, std::path::Path::new(folder)) {
            Ok(_) => match loader::version_in(game) {
                Some(name) => (format!("Found: {name}, disc image"), true),
                None => ("Disc image found, unpacked at start".to_string(), true),
            },
            Err(problem) => {
                note(&format!("the disc image can't be used: {problem}"));
                (message::IMAGE_PROBLEM.to_string(), false)
            }
        };
    }
    // A folder of the game's disc images: the game folder is made from them at start.
    if loader::disc_set(game, std::path::Path::new(folder)).is_some() {
        return match loader::check_set(game, std::path::Path::new(folder)) {
            Ok(count) => match loader::version_in(game) {
                Some(name) => (format!("Found: {name}, {count} disc images"), true),
                None => (format!("{count} disc images found, installed at start"), true),
            },
            Err(problem) => {
                note(&format!("the disc images can't be used: {problem}"));
                (message::IMAGE_PROBLEM.to_string(), false)
            }
        };
    }
    match loader::check_files(game, folder) {
        Ok(()) => {
            let disc = if disc::is_writable(std::path::Path::new(folder)) { "" } else { ", on disc" };
            match loader::version_in(game) {
                Some(name) => (format!("Found: {name}{}{disc}", crate::host::noir::languages_in(std::path::Path::new(folder))), true),
                None if disc.is_empty() => ("Game files found".to_string(), true),
                None => ("Game found on disc, copied at start".to_string(), true),
            }
        }
        Err(text) => {
            let problem = text.lines().find(|line| line.starts_with("Missing") || line.starts_with("Protected") || line.starts_with("From a different")).unwrap_or("Game files not found");
            // A long list doesn't fit, and names a wrong folder better than any file does.
            let files = problem.split_once(": ").map_or(0, |(_, list)| list.split(", ").count());
            let short = match problem {
                // Not the file's name: the player needs to know what's wrong with it. The
                // message the start refuses with says what to supply.
                _ if problem.starts_with("Protected") => "Program is SafeDisc-protected",
                _ if files <= 2 && problem.len() <= LONGEST_TEXT => problem,
                _ if problem.starts_with("Missing") => "Game files are missing",
                _ => "Game files are from a different version",
            };
            (short.to_string(), false)
        }
    }
}

/// What the message page (`message.rs`) takes from this launcher's look: the colours of a
/// problem's title, of its text and of the hint under it,
fn message_colours() -> ((u8, u8, u8), (u8, u8, u8), (u8, u8, u8)) {
    (theme().bad, theme().text, theme().dim)
}

/// the screen behind it,
fn message_backdrop(sdl: &Sdl, game: &Game) {
    sdl.background();
    sdl.header(&game.title.to_uppercase(), game.version);
}

/// and its panel and buttons.
fn message_panel(sdl: &Sdl, area: [f32; 4], chosen: bool) {
    sdl.panel(area, chosen);
}

/// Remembers a file or folder dropped onto the window.
fn take_drop(event: &Event) {
    let pointer = usize::from_le_bytes(event.0[40..48].try_into().unwrap()) as *const c_char;
    if !pointer.is_null() {
        let dropped = unsafe { CStr::from_ptr(pointer) }.to_string_lossy().into_owned();
        *PICKED.lock().unwrap() = Some(dropped);
    }
}

/// Everything there is to say about game files that can't be used, which the folder row's
/// one line only sums up. Read when it's shown, since it reads a disc image again.
fn problem_text(game: &Game, folder: &str) -> Option<String> {
    if loader::stand_in(game, folder).is_some() {
        return None;
    }
    let files = loader::check_files(game, folder).err()?;
    let path = std::path::Path::new(folder);
    if loader::disc_set(game, path).is_some() {
        return loader::check_set(game, path).err().map(|problem| format!("{folder}\n\n{problem}"));
    }
    if loader::numbered_disc(path).is_some() {
        return loader::check_drive_set(game, path).err().map(|problem| format!("{folder}\n\n{problem}"));
    }
    if disc::is_image(path) {
        return loader::check_image(game, path).err().map(|problem| format!("{folder}\n\n{problem}"));
    }
    Some(files)
}

/// Counts names in the game folder that another name in the same folder matches when case is
/// ignored. Windows can't hold both, so copying a patch over the game there replaces the old file,
/// but on Linux both stay, such as a translation's speech beside the original's, and the game
/// gets either one.
fn case_duplicates(folder: &str) -> usize {
    let mut count = 0;
    let mut folders = vec![std::path::PathBuf::from(folder)];
    while let Some(path) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&path) else { continue };
        let mut names = Vec::new();
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                folders.push(entry.path());
            }
            names.push(entry.file_name().to_string_lossy().to_lowercase());
        }
        names.sort();
        let all = names.len();
        names.dedup();
        if names.len() < all {
            eprintln!("launcher: {} has names that differ only in case", path.display());
        }
        count += all - names.len();
    }
    count
}

/// A warning about what was chosen (the files the game would run from), in two short lines: a
/// release nobody tried, or else files of a patch beside the ones it was meant to replace.
fn folder_warning(game: &Game, chosen: &str) -> Option<[String; 2]> {
    let folder = loader::files_of(game, chosen);
    if loader::untested_in(game, &folder) {
        return Some(["Untested release: it may not work".to_string(), "Please report how it goes on GitHub".to_string()]);
    }
    match case_duplicates(&folder) {
        0 => None,
        1 => Some(["Warning: 1 file is there twice".to_string(), "Patch not copied over the old one?".to_string()]),
        count => Some([format!("Warning: {count} files are there twice"), "Patch not copied over the old ones?".to_string()]),
    }
}

/// The end of a text, at most `longest` characters, with "..." for the rest.
fn shorten_to(text: &str, longest: usize) -> String {
    let count = text.chars().count();
    if count <= longest {
        return text.to_string();
    }
    let tail: String = text.chars().skip(count - (longest - 3)).collect();
    format!("...{tail}")
}

/// A path in two lines of the small font, broken after a separator. A path too long even for
/// that loses its start, which is the least telling part.
fn path_lines(path: &str) -> [String; 2] {
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= SMALL_LONGEST {
        return [path.to_string(), String::new()];
    }
    let chars = if chars.len() > 2 * SMALL_LONGEST {
        let mut short: Vec<char> = "...".chars().collect();
        short.extend(&chars[chars.len() - (2 * SMALL_LONGEST - 3)..]);
        short
    } else {
        chars
    };
    // The second line takes at most a line's worth; the break goes after the last separator
    // that leaves the first line short enough.
    let earliest = chars.len().saturating_sub(SMALL_LONGEST);
    let split = (earliest..=SMALL_LONGEST.min(chars.len())).rev().find(|&at| at > 0 && matches!(chars[at - 1], '/' | '\\')).unwrap_or(SMALL_LONGEST.min(chars.len()));
    [chars[..split].iter().collect(), chars[split..].iter().collect()]
}

pub(crate) fn absolute(folder: &str) -> String {
    let full = std::fs::canonicalize(folder).map_or(folder.to_string(), |path| path.display().to_string());
    // Windows gives the long-path form, which nobody types.
    full.strip_prefix(r"\\?\").map(str::to_string).unwrap_or(full)
}

/// Where settings and files go is the host crate's (`recomp_host::settings`); these two only
/// log what it says. Called once at the start, before anything is written.
pub(crate) fn choose_folders(game: &Game, arguments: &[String]) {
    if let Err(problem) = recomp_host::settings::choose_folders(game.title, arguments) {
        note(&problem);
    }
}

/// Switches between the XDG folders and the program's (see `recomp_host::settings::set_xdg`).
fn set_xdg(game: &Game, on: bool) {
    if let Err(problem) = recomp_host::settings::set_xdg(game.title, on) {
        note(&problem);
    }
}

/// The saved settings beside the program (or in the XDG settings folder): the program's own
/// file, else the `settings.ini` of earlier builds when it's the launcher's and this game's.
fn read_beside_program(game: &Game) -> Option<String> {
    let path = settings_beside_program()?;
    std::fs::read_to_string(&path).ok().or_else(|| {
        let old = std::fs::read_to_string(path.with_file_name(OLD_SETTINGS_FILE)).ok()?;
        // Every port's launcher wrote that name with that first line. The XDG folder is
        // this game's own; beside the program, the game folder it names tells whose it is.
        let ours = |folder: &str| xdg_on() || folder_status(game, folder).1;
        (old.starts_with(SETTINGS_HEADER) && names_folder(&old, ours)).then_some(old)
    })
}

/// Whether saved settings name a game folder that `ours` takes.
fn names_folder(settings: &str, ours: impl Fn(&str) -> bool) -> bool {
    let folder = settings.lines().filter_map(|line| line.split_once('=')).find(|(key, _)| key.trim() == "folder");
    folder.is_some_and(|(_, value)| !value.trim().is_empty() && ours(&saved_folder(value.trim())))
}

/// The game's place as a saved `folder=` means it. Earlier releases, such as Incubation's,
/// wrote the same key, always a folder: a file there means the folder it's in.
fn saved_folder(value: &str) -> String {
    let path = std::path::Path::new(value);
    match path.parent() {
        Some(parent) if path.is_file() && !disc::is_image(path) => parent.display().to_string(),
        _ => value.to_string(),
    }
}

/// SDL's settings folder for the game, used when the program's folder can't be written, and
/// where earlier builds kept their settings.
fn settings_path(game: &Game) -> Option<std::path::PathBuf> {
    settings_path_for(game.title)
}

fn settings_path_for(title: &str) -> Option<std::path::PathBuf> {
    unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            return None;
        }
        let pref_path: unsafe extern "C" fn(*const c_char, *const c_char) -> *mut c_char = symbol(library, "SDL_GetPrefPath");
        let (owner, name) = (CString::new(SETTINGS_OWNER).unwrap(), CString::new(folder_names::without_marks(title)).unwrap_or_default());
        let folder = pref_path(owner.as_ptr(), name.as_ptr());
        if folder.is_null() {
            return None;
        }
        let path = std::path::PathBuf::from(CStr::from_ptr(folder).to_string_lossy().into_owned()).join(USER_SETTINGS_FILE);
        Some(folder_names::settings_file_in_use(path, title))
    }
}

/// Keeps a choice made in the game for the next start: in the settings file
/// the launcher reads, beside the program or in SDL's settings folder,
/// wherever the last start's settings are.
pub(crate) fn save_setting(title: &str, key: &str, value: &str) {
    let beside = settings_beside_program().filter(|path| path.exists());
    let Some(path) = beside.or_else(|| settings_path_for(title)) else { return };
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| SETTINGS_HEADER.to_string());
    let _ = std::fs::write(&path, with_setting(&text, key, value));
}

/// Fills in what the last run chose, where the command line didn't say.
fn load(game: &Game, settings: &mut Settings, arguments_gave_folder: bool) {
    let arguments_gave_renderer = std::env::args().any(|argument| argument.starts_with("--renderer="));
    let arguments_gave_language = std::env::args().any(|argument| argument.starts_with("--language="));
    let arguments_gave_vsync = std::env::args().any(|argument| argument.starts_with("--vsync="));
    let arguments_gave_msaa = std::env::args().any(|argument| argument.starts_with("--msaa="));
    let arguments_gave_scaling = std::env::args().any(|argument| argument.starts_with("--scaling="));
    let arguments_gave_vivid = std::env::args().any(|argument| argument.starts_with("--vivid="));
    let beside = read_beside_program(game);
    let Some(text) = beside.or_else(|| settings_path(game).and_then(|path| std::fs::read_to_string(path).ok())) else { return };
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        match key.trim() {
            "folder" if !arguments_gave_folder && !value.trim().is_empty() => {
                let saved = saved_folder(value.trim());
                // Builds up to 0.6-beta saved one of the game's images as it was picked.
                settings.folder = loader::set_folder(game, std::path::Path::new(&saved)).map_or(saved, |folder| folder.display().to_string());
            }
            "scale" => settings.scale = value.trim().parse().unwrap_or(settings.scale).clamp(FIRST_SCALE, LAST_SCALE),
            "fullscreen" => settings.fullscreen = value.trim() == "1",
            "vsync" if !arguments_gave_vsync => settings.vsync = value.trim() != "0",
            "msaa" if !arguments_gave_msaa => settings.msaa = recomp_msaa::step(value.trim().parse().unwrap_or(settings.msaa)),
            "scaling" if !arguments_gave_scaling => settings.scaling = scaling::Mode::from_name(value).unwrap_or(settings.scaling),
            "vivid" if !arguments_gave_vivid => settings.vivid = scaling::Vivid::from_name(value).unwrap_or(settings.vivid),
            "skip_launcher" => settings.skip_launcher = value.trim() == "1",
            name if hotkeys::read_setting(name, value) => {}
            "renderer" if !arguments_gave_renderer => settings.renderer = loader::find_choice(game.renderers, value.trim()).unwrap_or(settings.renderer),
            "language" if !arguments_gave_language => settings.language = loader::find_choice(game.languages, value.trim()).unwrap_or(settings.language),
            name => {
                if let Some(index) = game.switches.iter().position(|(switch, _, _)| *switch == name) {
                    settings.switches[index] = value.trim() == "1";
                }
                // `mod.FILE=N` is the value's index; an On/Off row's 0 and 1
                // read as before.
                let file = name.strip_prefix("mod.").unwrap_or_default();
                let arguments: Vec<String> = std::env::args().collect();
                if let Some(index) = game.mods.iter().position(|row| row.file == file) {
                    let row = &game.mods[index];
                    if loader::mod_from_arguments(row, &arguments).is_none() {
                        settings.mods[index] = row.find(value).unwrap_or(row.default);
                    }
                }
            }
        }
    }
}

fn save(game: &Game, settings: &Settings) {
    let mut text = format!("{SETTINGS_HEADER}folder={}\nscale={}\nfullscreen={}\nvsync={}\nmsaa={}\n", absolute(&settings.folder), settings.scale, settings.fullscreen as u8, settings.vsync as u8, settings.msaa);
    text.push_str(&format!("scaling={}\nvivid={}\n", settings.scaling.name(), settings.vivid.name()));
    if let Some((_, label)) = game.renderers.get(settings.renderer) {
        text.push_str(&format!("renderer={label}\n"));
    }
    if let Some((_, label)) = game.languages.get(settings.language) {
        text.push_str(&format!("language={label}\n"));
    }
    for ((name, _, _), on) in game.switches.iter().zip(&settings.switches) {
        text.push_str(&format!("{name}={}\n", *on as u8));
    }
    for (row, chosen) in game.mods.iter().zip(&settings.mods) {
        text.push_str(&format!("mod.{}={chosen}\n", row.file));
    }
    text.push_str(&format!("skip_launcher={}\n", settings.skip_launcher as u8));
    text.push_str(&hotkeys::setting_lines());
    // The "Files kept" row moves the settings, and later logs and unpacked discs; this run's
    // log stays where it was opened.
    if settings.xdg != xdg_on() {
        note(&format!("files kept {}", if settings.xdg { "in the XDG folders" } else { "beside the program" }));
        set_xdg(game, settings.xdg);
    }
    // A folder such as Program Files can refuse the write.
    let written = settings_beside_program().is_some_and(|path| std::fs::write(path, &text).is_ok());
    if !written {
        if let Some(path) = settings_path(game) {
            let _ = std::fs::write(path, text);
        }
    }
}

/// Where the tab bar sits: under the header's plaque, with a gap of at least 4 pixels.
const BAR_TOP: f32 = PLAQUE_TOP + PLAQUE_HEIGHT + 1.0 + 4.0;
/// The folder's information, at the top of the main tab: a caption, the path on two lines, and
/// what was found. It's information, not a row.
const INFO_TOP: f32 = BAR_TOP + tabs::BAR_HEIGHT + 4.0;
const INFO_HEIGHT: f32 = 54.0;
const ROW_HEIGHT: f32 = 18.0;
const ROW_GAP: f32 = 2.0;
/// Where a tab's rows start under the bar, and on the main tab under the folder's information.
const ROWS_TOP: f32 = BAR_TOP + tabs::BAR_HEIGHT + 4.0;
const MAIN_ROWS_TOP: f32 = INFO_TOP + INFO_HEIGHT + 4.0;
/// Start and Quit sit in a footer of their own on every tab.
const FOOTER_TOP: f32 = 190.0;
const FOOTER_HEIGHT: f32 = 16.0;
const START_WIDTH: f32 = 188.0;
const FOOTER_GAP: f32 = 8.0;
/// Where the rows must end, above the footer.
const ROWS_BOTTOM: f32 = FOOTER_TOP - 4.0;

/// The mods (files in `mods/`) of the Sound tab, in the order they are shown: the
/// original's sound options under the names of its dialog, then the speakers.
const SOUND_PAGE: [&str; 4] = ["sound", "eax", "a3d", "speakers"];

/// The tabs this game has, in the bar's order. A tab with no rows isn't shown: the main one
/// always has some, and so do Graphics, Hotkeys and Advanced (skipping the launcher); Sound only
/// for a game whose mods put rows there.
fn tabs(game: &Game) -> Vec<Tab> {
    let mut shown = vec![Tab::Main];
    shown.extend([Tab::Graphics, Tab::Sound, Tab::Hotkeys, Tab::Advanced].into_iter().filter(|tab| rows(game, *tab).len() > FOOTER_ROWS));
    shown
}

/// Start and Quit, the last rows of every tab.
const FOOTER_ROWS: usize = 2;

/// The rows of a tab, ending with Start and Quit. The Advanced tab holds what the defaults get
/// right for nearly everyone: the mods marked `launcher-advanced`, skipping the launcher, and
/// where files are kept.
/// The 3D resolution, the renderer and VSync are on Graphics, the original's sound options on
/// Sound.
fn rows(game: &Game, tab: Tab) -> Vec<Row> {
    let mods = |on: Tab| {
        let mut shown: Vec<usize> = (0..game.mods.len()).filter(|index| mod_label(game, *index).1 == on).collect();
        // The Sound tab's mods in the order of `SOUND_PAGE`.
        shown.sort_by_key(|index| SOUND_PAGE.iter().position(|file| *file == game.mods[*index].file));
        shown.into_iter().map(Row::Mod)
    };
    let switches = |on: Tab| (0..game.switches.len()).filter(move |index| switch_label(game, *index).1 == on).map(Row::Switch);
    // Only rows that change something: the 3D resolution is Glide's, so only a game that draws
    // with it gets the row.
    let glide = game.renderers.iter().any(|(_, label)| label.eq_ignore_ascii_case("Glide"));
    let mut rows = Vec::new();
    match tab {
        Tab::Main => {
            rows.extend([Row::Folder, Row::File, Row::Program, Row::ProgramArchive]);
            if game.languages.len() > 1 {
                rows.push(Row::Language);
            }
            rows.extend(switches(tab));
            rows.extend(mods(tab));
        }
        Tab::Graphics => {
            if glide {
                rows.extend([Row::Scale, Row::Msaa]);
            }
            rows.push(Row::Display);
            if game.renderers.len() > 1 {
                rows.push(Row::Renderer);
            }
            rows.push(Row::Vsync);
            rows.extend([Row::Scaling, Row::Vivid]);
            rows.extend(switches(tab));
            rows.extend(mods(tab));
        }
        Tab::Sound => {
            rows.extend(switches(tab));
            rows.extend(mods(tab));
        }
        Tab::Hotkeys => {
            rows.extend((0..hotkeys::HOTKEYS.len()).map(Row::Hotkey));
            rows.push(Row::HotkeysReset);
        }
        Tab::Advanced => {
            rows.extend(switches(tab));
            rows.extend(mods(tab));
            rows.push(Row::SkipLauncher);
            if XDG_OFFERED {
                rows.push(Row::Files);
            }
        }
    }
    rows.extend([Row::Start, Row::Quit]);
    rows
}

/// A switch's label and its tab: a label that starts `advanced:`, `graphics:` or `sound:` in
/// `recompSwitches` sits on that tab.
fn switch_label(game: &Game, index: usize) -> (&'static str, Tab) {
    Tab::split_label(game.switches[index].2)
}

/// A mod's label and its tab: the original's sound options (`SOUND_PAGE`) are on Sound, a
/// `//! launcher-advanced:` mod on Advanced, and a label may start `graphics:` or `sound:` as a
/// switch's does.
fn mod_label(game: &Game, index: usize) -> (&'static str, Tab) {
    let row = &game.mods[index];
    let (label, tab) = Tab::split_label(row.label);
    let tab = match tab {
        Tab::Main if SOUND_PAGE.contains(&row.file) => Tab::Sound,
        Tab::Main if row.advanced => Tab::Advanced,
        other => other,
    };
    (label, tab)
}

/// A row's rectangle. A tab's rows get shorter when there are too many to fit at the usual
/// height, down to a little more than the font; Start and Quit have the footer.
fn row_area(rows: &[Row], index: usize, tab: Tab) -> [f32; 4] {
    match rows[index] {
        Row::Start => return [MARGIN, FOOTER_TOP, START_WIDTH, FOOTER_HEIGHT],
        Row::Quit => {
            let left = MARGIN + START_WIDTH + FOOTER_GAP;
            return [left, FOOTER_TOP, WIDTH - MARGIN - left, FOOTER_HEIGHT];
        }
        _ => {}
    }
    let top = if tab == Tab::Main { MAIN_ROWS_TOP } else { ROWS_TOP };
    let count = rows.len().saturating_sub(FOOTER_ROWS).max(1);
    let pitch = ((ROWS_BOTTOM - top) / count as f32).min(ROW_HEIGHT + ROW_GAP);
    let gap = (pitch * ROW_GAP / (ROW_HEIGHT + ROW_GAP)).max(1.0);
    [MARGIN, top + index as f32 * pitch, WIDTH - 2.0 * MARGIN, pitch - gap]
}

/// A row's label.
fn label_of(game: &Game, row: Row) -> &'static str {
    match row {
        Row::Folder => "Choose folder...",
        Row::File => "Choose a disc image or game file",
        Row::Program => PROGRAM_LABEL,
        Row::ProgramArchive => ARCHIVE_LABEL,
        Row::Scale => "3D resolution",
        Row::Msaa => "Anti-aliasing",
        Row::Display => "Display",
        Row::Renderer => "Renderer",
        Row::Vsync => "VSync",
        Row::Scaling => "Scaling",
        Row::Vivid => "Vivid colours",
        Row::Language => "Text language",
        Row::Switch(switch) => switch_label(game, switch).0,
        Row::Mod(index) => mod_label(game, index).0,
        Row::Files => "Files kept",
        Row::SkipLauncher => "Skip launcher next time",
        Row::Hotkey(index) => hotkeys::HOTKEYS[index].label,
        Row::HotkeysReset => "Reset to defaults",
        Row::Start => "Start game",
        Row::Quit => "Quit",
    }
}

/// The tab bar: the tabs, the open one in the chosen colour, and the marks that say LB and RB
/// change tabs.
fn draw_tab_bar(sdl: &Sdl, tabs: &[Tab], open: Tab) {
    for (area, tab) in tabs::areas(tabs, BAR_TOP).into_iter().zip(tabs) {
        let [x, y, width, _] = area;
        let is_open = *tab == open;
        sdl.panel_with(area, is_open, false);
        let label = tab.label();
        sdl.write_small(x + (width - font::SMALL.text_width(label)) / 2.0, y + 1.0, label, if is_open { theme().value } else { theme().dim });
    }
    for (area, label) in tabs::badges(BAR_TOP).into_iter().zip(["LB", "RB"]) {
        sdl.rect(area, theme().dim, false);
        sdl.write_small(area[0] + (area[2] - font::SMALL.text_width(label)) / 2.0, area[1] + 1.0, label, theme().dim);
    }
}

/// The game's folder and what was found in it, at the top of the main tab: information, not a
/// row.
fn draw_info(sdl: &Sdl, settings: &Settings, status: &(String, bool)) {
    let theme = theme();
    sdl.panel_with([MARGIN, INFO_TOP, WIDTH - 2.0 * MARGIN, INFO_HEIGHT], false, false);
    let left = MARGIN + 4.0;
    sdl.write_small(left, INFO_TOP + 3.0, "Game files", theme.text);
    let [first, second] = path_lines(&absolute(&settings.folder));
    sdl.write_small(left, INFO_TOP + 15.0, &first, theme.value);
    sdl.write_small(left, INFO_TOP + 26.0, &second, theme.value);
    sdl.write_whole(left, INFO_TOP + 38.0, &status.0, if status.1 { theme.good } else { theme.bad });
}

/// The hint under the footer on tabs without a line of their own.
const TAB_HINT: [&str; 2] = ["LB/RB or Q/E: change tab", "Arrows/d-pad, Enter/A, Esc: back"];

fn draw(sdl: &Sdl, game: &Game, settings: &Settings, status: &(String, bool), warning: &Option<[String; 2]>, selected: usize, tab: Tab, tabs: &[Tab], waiting: bool) {
    sdl.background();
    sdl.header(&game.title.to_uppercase(), game.version);
    draw_tab_bar(sdl, tabs, tab);
    let all = rows(game, tab);
    if tab == Tab::Main {
        draw_info(sdl, settings, status);
    }
    for (index, row) in all.iter().enumerate() {
        let area = row_area(&all, index, tab);
        let [x, top, width, height] = area;
        sdl.panel(area, index == selected);
        // Start and Quit are the buttons of the footer, in the usual size; the rows' text is
        // smaller.
        let text_font = if matches!(row, Row::Start | Row::Quit) { &font::NORMAL } else { &font::ROW };
        let line = top + (height - text_font.height) / 2.0;
        let left = MARGIN + 4.0;
        let label = label_of(game, *row);
        let centred = x + (width - text_font.text_width(label)) / 2.0;
        // What is greyed out has nothing to choose: its label and value are dim.
        let greyed = match row {
            Row::SkipLauncher => !status.1,
            Row::Scale => fixed_resolution(game, settings),
            Row::Msaa => !card_draws(game, settings),
            _ => false,
        };
        let right = right_text(game, settings, status, *row, waiting && index == selected);
        match row {
            Row::HotkeysReset => sdl.write_row(centred, line, label, theme().text),
            Row::Quit => sdl.write(centred, line, label, theme().text),
            Row::Start => sdl.write(centred, line, label, if status.1 { theme().good } else { theme().dim }),
            _ => {
                sdl.write_row(left, line, label, if greyed { theme().dim } else { theme().text });
                if let Some(right) = right {
                    // A program that was added shows in the good colour, the action to add one dim.
                    let colour = match row {
                        Row::Program | Row::ProgramArchive if loader::added_program().is_some() => theme().good,
                        Row::Program | Row::ProgramArchive => theme().dim,
                        _ if greyed => theme().dim,
                        _ => theme().value,
                    };
                    sdl.write_right(line, &right, colour);
                }
            }
        }
    }
    for (index, (text, colour)) in footer_lines(game, settings, status, warning, tab, waiting).iter().enumerate() {
        // Between the last row and the frame's inner edge, clear of the gold (user, 2026-11-30).
        sdl.write_small((WIDTH - font::SMALL.text_width(text)) / 2.0, HEIGHT - 33.0 + index as f32 * 10.0, text, *colour);
    }
    if !TAKING_PICTURE.load(std::sync::atomic::Ordering::Relaxed) {
        unsafe { (sdl.present)(sdl.renderer) };
    }
}

/// What a row shows at its right, between its arrows or as its action: what `draw` writes there,
/// and what `fingerprint` lists. `waiting_here` is a hotkey row that awaits its new key.
fn right_text(game: &Game, settings: &Settings, status: &(String, bool), row: Row, waiting_here: bool) -> Option<String> {
    match row {
        Row::Program | Row::ProgramArchive => {
            let action = if row == Row::Program { PROGRAM_ACTION } else { ARCHIVE_ACTION };
            Some((if loader::added_program().is_some() { PROGRAM_ADDED } else { action }).to_string())
        }
        // Offered only once the game folder checks out.
        Row::SkipLauncher if !status.1 => Some("Off".to_string()),
        Row::Hotkey(_) if waiting_here => Some(HOTKEY_WAITING.to_string()),
        Row::Hotkey(hotkey) => Some(hotkeys::display_name(hotkeys::all()[hotkey])),
        // Greyed out, with no arrows: there's nothing to choose.
        Row::Scale if fixed_resolution(game, settings) => Some("640 x 480".to_string()),
        Row::Msaa if !card_draws(game, settings) => Some("Off".to_string()),
        _ => value_text(game, row, settings),
    }
}

/// The two lines under the footer. A warning takes the place of the hints, which are the least
/// needed.
fn footer_lines(game: &Game, settings: &Settings, status: &(String, bool), warning: &Option<[String; 2]>, tab: Tab, waiting: bool) -> [(String, (u8, u8, u8)); 2] {
    let theme = theme();
    let (first, second) = match warning {
        Some([first, second]) => ((first.clone(), theme.warning), (second.clone(), theme.warning)),
        None if tab == Tab::Hotkeys && waiting => ((HOTKEY_WAITING_HINT[0].to_string(), theme.value), (HOTKEY_WAITING_HINT[1].to_string(), theme.dim)),
        None if tab == Tab::Hotkeys => ((HOTKEY_HINT[0].to_string(), theme.dim), (HOTKEY_HINT[1].to_string(), theme.dim)),
        None if tab == Tab::Main => {
            let keys = if !status.1 { message::PROBLEM_HINT } else { "Arrows/d-pad, Enter/A, Esc to quit" };
            (("Drop a disc image or folder here".to_string(), theme.dim), (keys.to_string(), theme.dim))
        }
        None => {
            let hint = if tab == Tab::Graphics && fixed_resolution(game, settings) {
                "Software draws 3D at 640 x 480".to_string()
            } else if tab == Tab::Graphics && settings.processor && settings.scale >= 4 {
                "Higher 3D resolutions need a fast CPU".to_string()
            } else if tab == Tab::Graphics {
                // The Graphics tab says which keys change the colours and the scaling in the game.
                graphics_hint(&hotkeys::all())
            } else if tab == Tab::Sound {
                "Kept when you start or quit".to_string()
            } else {
                TAB_HINT[0].to_string()
            };
            ((hint, theme.dim), (TAB_HINT[1].to_string(), theme.dim))
        }
    };
    [first, second]
}

/// A text of what a tab's picture shows, saved beside it as `NAME.txt` and kept in the README's
/// `release/launcher-rows/` folder: one line per row (label, then its right side) and per
/// footer line, and for the main tab the tabs, the status and the theme. It has no version: the
/// picture doesn't either. `./port check` compares it with a fresh one, so a picture that no
/// longer shows the launcher is found (`tools/check-launcher-pictures.py`). The game folder's
/// path is left out, as it differs from run to run.
fn fingerprint(game: &Game, settings: &Settings, status: &(String, bool), warning: &Option<[String; 2]>, tab: Tab, tabs: &[Tab], selected: usize, waiting: bool) -> String {
    let mut text = format!("tab: {}\n", tab.label());
    if tab == Tab::Main {
        text += &format!("title: {}\ntabs: {}\nstatus: {}\ntheme: {}\n", game.title.to_uppercase(), tabs.iter().map(|tab| tab.label()).collect::<Vec<_>>().join(", "), status.0, game.theme);
    }
    for (index, row) in rows(game, tab).iter().enumerate() {
        let right = right_text(game, settings, status, *row, waiting && index == selected).unwrap_or_default();
        text += &format!("row: {} | {}\n", label_of(game, *row), right);
    }
    for (line, _) in footer_lines(game, settings, status, warning, tab, waiting) {
        text += &format!("footer: {line}\n");
    }
    text
}

/// Set while `snapshot` draws, so the drawing stays in the renderer to be read.
static TAKING_PICTURE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The `launcher:NAME` script step, for the README's picture of the launcher
/// (`release/launcher.png`): with a display (`./port recomp NAME "display
/// launcher:launcher"`), the launcher is drawn once and saved as NAME.png
/// beside the run's other pictures, and the scripted run goes on without it.
pub fn snapshot(game: &Game, settings: &Settings) {
    let Ok(script) = std::env::var("RECOMP_SCRIPT") else { return };
    let Some(name) = script.split_whitespace().find_map(|step| step.strip_prefix("launcher:")) else { return };
    // The texts of an earlier run go, so that a tab the launcher no longer has leaves none.
    let out = std::env::var("RECOMP_OUT").unwrap_or_else(|_| ".".to_string());
    for entry in std::fs::read_dir(&out).into_iter().flatten().flatten() {
        let file = entry.file_name().to_string_lossy().to_string();
        if file.starts_with(name) && file.ends_with(".txt") && file.get(name.len()..name.len() + 1).is_none_or(|next| next == "." || next == "-") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    // Printed first, so that a run without a window can test the checks.
    let warning = loader::check_choices(game, settings).or_else(|| folder_warning(game, &settings.folder));
    if let Some([first, second]) = &warning {
        println!("launcher warning: {first} / {second}");
    }
    let _ = THEME.set(Theme::parse(game.theme));
    let Some(sdl) = Sdl::open(game) else {
        println!("no window for the launcher's picture");
        return;
    };
    let tab_list = tabs(game);
    // `waiting` draws the Hotkeys tab as it is while a key is awaited, which has the longest texts.
    let picture_of = |name: &str, tab: Tab, waiting: bool| {
        let all = rows(game, tab);
        let start = all.iter().position(|row| *row == Row::Start).unwrap_or(0);
        let status = folder_status(game, &settings.folder);
        TAKING_PICTURE.store(true, std::sync::atomic::Ordering::Relaxed);
        draw(&sdl, game, settings, &status, &warning, start, tab, &tab_list, waiting);
        TAKING_PICTURE.store(false, std::sync::atomic::Ordering::Relaxed);
        save_picture(&sdl, name);
        let text = fingerprint(game, settings, &status, &warning, tab, &tab_list, start, waiting);
        let _ = std::fs::write(format!("{out}/{name}.txt"), text);
    };
    picture_of(name, Tab::Main, false);
    // Each other tab too, as NAME-graphics.png and so on.
    for tab in tab_list.iter().skip(1) {
        picture_of(&format!("{name}-{}", tab.label().to_lowercase()), *tab, *tab == Tab::Hotkeys);
    }
    if let Some(text) = problem_text(game, &settings.folder) {
        println!("launcher message: {text}");
        message::draw(&sdl, game, "Game files", &message::lines(&text), 0, message::BACK, None);
        save_picture(&sdl, &format!("{name}-message"));
    }
    sdl.close();
}

/// Saves what's drawn as NAME.png beside the run's other pictures.
fn save_picture(sdl: &Sdl, name: &str) {
    const PIXELFORMAT_RGB24: u32 = 0x1710_1803;
    unsafe {
        let read = (sdl.read_pixels)(sdl.renderer, std::ptr::null());
        let rgb = if read.is_null() { read } else { (sdl.convert_surface)(read, PIXELFORMAT_RGB24) };
        if !rgb.is_null() {
            let base = rgb as *const u8;
            let (width, height, pitch) = (*(base.add(8) as *const i32), *(base.add(12) as *const i32), *(base.add(16) as *const i32));
            let pixels = *(base.add(24) as *const *const u8);
            let mut rows = Vec::with_capacity((width * height * 3) as usize);
            for y in 0..height {
                rows.extend_from_slice(std::slice::from_raw_parts(pixels.add((y * pitch) as usize), (width * 3) as usize));
            }
            let out = std::env::var("RECOMP_OUT").unwrap_or_else(|_| ".".to_string());
            crate::host::script::write_png(&format!("{out}/{name}.png"), width as u32, height as u32, &rows);
            println!("launcher saved as {name}.png");
            (sdl.destroy_surface)(rgb);
        }
        if !read.is_null() {
            (sdl.destroy_surface)(read);
        }
    }
}

/// Whether the chosen renderer draws 3D at 640x480 whatever the resolution row says. Only Glide
/// is drawn by the runtime, at any size. The chosen resolution is kept for when Glide is chosen
/// again.
fn fixed_resolution(game: &Game, settings: &Settings) -> bool {
    game.renderers.get(settings.renderer).is_some_and(|(_, label)| label.eq_ignore_ascii_case("Software"))
}

/// Whether the graphics card draws the game's 3D, which anti-aliasing needs: Glide, unless
/// `--drawing=processor` asked for the processor. The chosen level is kept for when it does.
fn card_draws(game: &Game, settings: &Settings) -> bool {
    !fixed_resolution(game, settings) && !settings.processor
}

/// The next anti-aliasing level on the launcher's row, `step` 0 or 1 up, -1 down, round.
fn msaa_after(level: i32, step: i32) -> i32 {
    let count = recomp_msaa::LEVELS.len() as i32;
    let at = recomp_msaa::choice_of(level) as i32 + if step == 0 { 1 } else { step };
    recomp_msaa::LEVELS[at.rem_euclid(count) as usize]
}

/// The value a setting row shows on its right, between its arrows.
fn value_text(game: &Game, row: Row, settings: &Settings) -> Option<String> {
    let value = match row {
        Row::Scale if fixed_resolution(game, settings) => return None,
        Row::Scale => format!("{} x {}", 640 * settings.scale, 480 * settings.scale),
        Row::Msaa if !card_draws(game, settings) => return None,
        Row::Msaa => recomp_msaa::LABELS[recomp_msaa::choice_of(settings.msaa)].to_string(),
        Row::Display => (if settings.fullscreen { "Fullscreen" } else { "Window" }).to_string(),
        Row::Vsync => (if settings.vsync { "On" } else { "Off" }).to_string(),
        Row::Scaling => settings.scaling.label().to_string(),
        Row::Vivid => settings.vivid.label().to_string(),
        Row::Renderer => game.renderers.get(settings.renderer)?.1.to_string(),
        Row::Language => game.languages.get(settings.language)?.1.to_string(),
        Row::Switch(switch) => (if settings.switches[switch] { "On" } else { "Off" }).to_string(),
        Row::Mod(index) => game.mods[index].values.get(settings.mods[index])?.to_string(),
        Row::Files => (if settings.xdg { "Home (XDG)" } else { "Beside program" }).to_string(),
        Row::SkipLauncher => (if settings.skip_launcher { "On" } else { "Off" }).to_string(),
        _ => return None,
    };
    Some(format!("< {value} >"))
}

/// The step a click at `x` on a row means: down on its `<`, up on its `>`, and
/// otherwise what Enter does.
fn click_step(game: &Game, row: Row, settings: &Settings, x: f32) -> i32 {
    let Some(text) = value_text(game, row, settings) else { return 0 };
    let right = WIDTH - MARGIN - 4.0;
    let character = font::ROW.width;
    let left = right - font::ROW.text_width(&text);
    // A little wider than the arrow itself, which is one character.
    if (left - character..left + 1.5 * character).contains(&x) {
        -1
    } else if (right - 1.5 * character..right + character).contains(&x) {
        1
    } else {
        0
    }
}

/// Changes a setting by one step, or does what a button row does. Returns the
/// outcome when the launcher is done.
fn change(sdl: &Sdl, game: &Game, row: Row, step: i32, settings: &mut Settings, ready: bool) -> Option<bool> {
    note(&format!("pressed {row:?}, step {step}"));
    match row {
        Row::Folder => {
            let start = dialog_start(&settings.folder);
            unsafe { (sdl.pick_folder)(folder_picked, std::ptr::null_mut(), sdl.window, start.as_ptr(), false) };
        }
        Row::File => {
            let start = dialog_start(&settings.folder);
            unsafe { (sdl.pick_file)(folder_picked, std::ptr::null_mut(), sdl.window, std::ptr::null(), 0, start.as_ptr(), false) };
        }
        Row::Program => {
            let start = dialog_start(&settings.folder);
            unsafe { (sdl.pick_folder)(program_picked, std::ptr::null_mut(), sdl.window, start.as_ptr(), false) };
        }
        Row::ProgramArchive => {
            let start = dialog_start(&settings.folder);
            unsafe { (sdl.pick_file)(program_picked, std::ptr::null_mut(), sdl.window, std::ptr::null(), 0, start.as_ptr(), false) };
        }
        Row::Scale if fixed_resolution(game, settings) => {}
        Row::Scale => {
            let next = settings.scale as i32 + if step == 0 { 1 } else { step };
            settings.scale = if next > LAST_SCALE as i32 { FIRST_SCALE } else if next < FIRST_SCALE as i32 { LAST_SCALE } else { next as u32 };
        }
        Row::Msaa if !card_draws(game, settings) => {}
        Row::Msaa => settings.msaa = msaa_after(settings.msaa, step),
        Row::Display => settings.fullscreen = !settings.fullscreen,
        Row::Vsync => settings.vsync = !settings.vsync,
        Row::Scaling => settings.scaling = settings.scaling.after(step),
        Row::Vivid => settings.vivid = settings.vivid.after(step),
        Row::Renderer => {
            let count = game.renderers.len() as i32;
            settings.renderer = (settings.renderer as i32 + if step == 0 { 1 } else { step }).rem_euclid(count) as usize;
        }
        Row::Language => {
            let count = game.languages.len() as i32;
            settings.language = (settings.language as i32 + if step == 0 { 1 } else { step }).rem_euclid(count) as usize;
        }
        Row::Switch(index) => settings.switches[index] = !settings.switches[index],
        Row::Mod(index) => {
            let count = game.mods[index].values.len() as i32;
            settings.mods[index] = (settings.mods[index] as i32 + if step == 0 { 1 } else { step }).rem_euclid(count) as usize;
        }
        Row::Files => settings.xdg = !settings.xdg,
        Row::SkipLauncher if ready => settings.skip_launcher = !settings.skip_launcher,
        Row::HotkeysReset if step == 0 => hotkeys::reset(),
        Row::Start if step == 0 && ready => return Some(true),
        Row::Quit if step == 0 => return Some(false),
        _ => {}
    }
    None
}

/// The Graphics tab's hint: the keys that change the colours and the scaling in the game,
/// or, when the player gave them long names, a line that sends them to the Hotkeys tab.
fn graphics_hint(keys: &[u32]) -> String {
    let name = |index: usize| hotkeys::display_name(keys.get(index).copied().unwrap_or(hotkeys::NONE));
    let line = format!("{} colours, {} scaling", name(hotkeys::VIVID), name(hotkeys::SCALING));
    if font::SMALL.text_width(&line) <= WIDTH - 2.0 * MARGIN {
        line
    } else {
        GRAPHICS_HINT_SHORT.to_string()
    }
}

/// Used when the keys' names don't fit.
const GRAPHICS_HINT_SHORT: &str = "Colour and scaling keys: Hotkeys tab";

/// The Hotkeys tab's texts, each short enough for its line in the small font
/// (`hotkey_texts_fit_the_screen`).
const HOTKEY_WAITING: &str = "Press a key or button";
const HOTKEY_WAITING_HINT: [&str; 2] = ["Press a key or button", "Esc/B: cancel"];
const HOTKEY_HINT: [&str; 2] = ["Enter/A: change   Del/X: none", "LB/RB or Q/E: tab, Esc/B: back"];

/// What a key or button does on the Hotkeys tab while a hotkey waits for its new key: the
/// next key or button becomes the hotkey's, and Escape or B cancels. Returns the new key, if one
/// was set.
fn hotkey_answer(index: usize, kind: u32, key: u32, button: u8) -> Option<u32> {
    match kind {
        EVENT_KEY_DOWN if key != KEY_ESCAPE => {
            hotkeys::set(index, key);
            Some(key)
        }
        EVENT_GAMEPAD_BUTTON_DOWN if button != BUTTON_EAST => {
            hotkeys::set(index, hotkeys::pad(button));
            Some(hotkeys::pad(button))
        }
        _ => None,
    }
}

pub fn show(game: &Game, mut settings: Settings) -> Outcome {
    let gave_folder = std::env::args().skip(1).any(|argument| !argument.starts_with("--"));
    load(game, &mut settings, gave_folder);
    let _ = THEME.set(Theme::parse(game.theme));
    note_settings(game, &settings);
    note("opening the window");
    let Some(sdl) = Sdl::open(game) else {
        note(&format!("no window: {}", sdl_error()));
        return Outcome::Unavailable(settings);
    };
    note("window open, checking the game");
    let mut tab = Tab::Main;
    let tabs = tabs(game);
    let mut all = rows(game, tab);
    let start_row = all.iter().position(|row| *row == Row::Start).unwrap_or(0);
    let mut status = folder_status(game, &settings.folder);
    note(&status.0);
    // Whether the chosen hotkey waits for its key.
    let mut waiting = false;
    // Files there twice, which walks the folder, and the mods' checks of the
    // choices, which are quick and follow every change.
    let mut warning = folder_warning(game, &settings.folder);
    let mut checked = loader::check_choices(game, &settings);
    // Why starting failed, with the row's line for it, until other files are picked.
    let mut failure: Option<(&str, String)> = None;
    // Start is ready to press, unless the folder needs choosing first.
    let mut selected = if status.1 { start_row } else { 0 };
    let mut event = Event([0; 128]);
    let finished = loop {
        let mut result = None;
        let mut show_problem = false;
        while unsafe { (sdl.poll)(&mut event) } {
            unsafe { (sdl.convert)(sdl.renderer, &mut event) };
            let kind = event.u32_at(0);
            // A hotkey waits for its key: every key and button is the answer, the ones that
            // change tabs and rows too, and only Escape and B cancel.
            if waiting {
                if kind == EVENT_QUIT {
                    result = Some(false);
                    break;
                }
                if let Row::Hotkey(hotkey) = all[selected] {
                    let answer = hotkey_answer(hotkey, kind, event.u32_at(28), event.0[20]);
                    if let Some(key) = answer {
                        note(&format!("hotkey {} set to {}", hotkeys::HOTKEYS[hotkey].name, hotkeys::display_name(key)));
                    }
                    if answer.is_some() || matches!(kind, EVENT_KEY_DOWN | EVENT_GAMEPAD_BUTTON_DOWN) {
                        waiting = false;
                    }
                }
                continue;
            }
            // Delete, Backspace or X turns the chosen hotkey off: no key triggers it.
            let clear = match kind {
                EVENT_KEY_DOWN => matches!(event.u32_at(28), KEY_DELETE | KEY_BACKSPACE),
                EVENT_GAMEPAD_BUTTON_DOWN => event.0[20] == BUTTON_WEST,
                _ => false,
            };
            if clear {
                if let Row::Hotkey(hotkey) = all[selected] {
                    hotkeys::set(hotkey, hotkeys::NONE);
                    note(&format!("hotkey {} turned off", hotkeys::HOTKEYS[hotkey].name));
                }
                continue;
            }
            // LB and RB, Q and E, Page Up and Page Down, Ctrl+Tab, or a click on a tab.
            let tab_step = match kind {
                EVENT_KEY_DOWN => tabs::key_step(event.u32_at(28), event.0[32]),
                EVENT_GAMEPAD_BUTTON_DOWN => tabs::button_step(event.0[20]),
                _ => None,
            };
            let clicked = if kind == EVENT_MOUSE_BUTTON_DOWN { tabs::at(&tabs, BAR_TOP, event.f32_at(28), event.f32_at(32)).map(|index| tabs[index]) } else { None };
            if let Some(next) = clicked.or_else(|| tab_step.map(|step| tabs::stepped(&tabs, tab, step))) {
                if next != tab {
                    tab = next;
                    all = rows(game, tab);
                    selected = 0;
                    note(&format!("tab {}", tab.label()));
                }
                continue;
            }
            let action = match kind {
                EVENT_QUIT => Some((None, 0, true)),
                EVENT_KEY_DOWN => match event.u32_at(28) {
                    KEY_UP => Some((Some(-1), 0, false)),
                    KEY_DOWN => Some((Some(1), 0, false)),
                    KEY_LEFT => Some((None, -1, false)),
                    KEY_RIGHT => Some((None, 1, false)),
                    KEY_RETURN | KEY_SPACE => Some((None, 0, false)),
                    KEY_ESCAPE => Some((None, 0, true)),
                    _ => None,
                },
                EVENT_GAMEPAD_ADDED => {
                    unsafe { (sdl.open_gamepad)(event.u32_at(16)) };
                    None
                }
                EVENT_GAMEPAD_BUTTON_DOWN => match event.0[20] {
                    BUTTON_UP => Some((Some(-1), 0, false)),
                    BUTTON_DOWN => Some((Some(1), 0, false)),
                    BUTTON_LEFT => Some((None, -1, false)),
                    BUTTON_RIGHT => Some((None, 1, false)),
                    BUTTON_SOUTH => Some((None, 0, false)),
                    BUTTON_START => {
                        // Start game, from any tab.
                        selected = all.iter().position(|row| *row == Row::Start).unwrap_or(0);
                        Some((None, 0, false))
                    }
                    BUTTON_EAST => Some((None, 0, true)),
                    _ => None,
                },
                kind @ (EVENT_MOUSE_MOTION | EVENT_MOUSE_BUTTON_DOWN) => {
                    let (x, y) = (event.f32_at(28), event.f32_at(32));
                    let hit = (0..all.len()).find(|index| {
                        let [left, top, width, height] = row_area(&all, *index, tab);
                        (left..left + width).contains(&x) && (top..top + height).contains(&y)
                    });
                    match hit {
                        Some(index) => {
                            selected = index;
                            (kind == EVENT_MOUSE_BUTTON_DOWN).then(|| (None, click_step(game, all[index], &settings, x), false))
                        }
                        None => None,
                    }
                }
                EVENT_DROP_FILE => {
                    take_drop(&event);
                    None
                }
                _ => None,
            };
            let Some((movement, step, quit)) = action else { continue };
            // Escape and B go back to the main tab before they leave the launcher, and
            // closing the window always quits.
            if quit && kind != EVENT_QUIT && tab != Tab::Main {
                tab = Tab::Main;
                all = rows(game, tab);
                selected = 0;
                continue;
            }
            if quit {
                result = Some(false);
                break;
            }
            if let Some(movement) = movement {
                selected = (selected as i32 + movement).rem_euclid(all.len() as i32) as usize;
                continue;
            }
            let row = all[selected];
            // Left and right move between the two buttons of the footer.
            if step != 0 && matches!(row, Row::Start | Row::Quit) {
                if (row == Row::Start) == (step > 0) {
                    selected = all.iter().position(|other| *other != row && matches!(other, Row::Start | Row::Quit)).unwrap_or(selected);
                }
                continue;
            }
            // A hotkey's row waits for its new key.
            if step == 0 && matches!(row, Row::Hotkey(_)) {
                waiting = true;
                continue;
            }
            // Start with files that can't be used says why.
            if row == Row::Start && step == 0 && !status.1 {
                show_problem = true;
                break;
            }
            let done = change(&sdl, game, row, step, &mut settings, status.1);
            // Where files are kept holds from the moment it's picked, not only from the
            // start: unpacking and copying write there. Saving takes it up.
            if row == Row::Files {
                save(game, &settings);
                // The folders couldn't be made: the row says what's so.
                settings.xdg = xdg_on();
                status = folder_status(game, &settings.folder);
                note(&status.0);
                failure = None;
                all = rows(game, tab);
                selected = all.iter().position(|row| *row == Row::Files).unwrap_or(0);
            }
            checked = loader::check_choices(game, &settings);
            if let Some(done) = done {
                result = Some(done);
                break;
            }
        }
        if let Some(picked) = PICKED.lock().unwrap().take() {
            note(&format!("picked {picked:?}"));
            settings.folder = game_place(game, &picked);
            status = folder_status(game, &settings.folder);
            note(&status.0);
            failure = None;
            show_problem = !status.1;
            warning = folder_warning(game, &settings.folder);
            checked = loader::check_choices(game, &settings);
            // The folder's rows are on the main tab.
            tab = Tab::Main;
            waiting = false;
            all = rows(game, tab);
            selected = if status.1 { start_row } else { 0 };
        }
        // The folder of a release without SafeDisc, for a game whose own program is protected:
        // its files are kept if they fit, and the folder or disc image is checked again with them.
        if let Some(picked) = PICKED_PROGRAM.lock().unwrap().take() {
            note(&format!("program file picked {picked:?}"));
            match loader::add_program(game, std::path::Path::new(&picked)) {
                Ok(()) => {
                    status = folder_status(game, &settings.folder);
                    note(&format!("program file added: {}", status.0));
                    failure = None;
                    warning = folder_warning(game, &settings.folder);
                    checked = loader::check_choices(game, &settings);
                    selected = if status.1 { start_row } else { all.iter().position(|row| *row == Row::Program).unwrap_or(0) };
                }
                Err(problem) => {
                    note(&problem);
                    if message::show(&sdl, game, PROGRAM_FAILED, &problem) {
                        result = Some(false);
                    }
                }
            }
        }
        // A disc is unpacked or copied before the game starts. If that fails the launcher
        // stays, with the reason where the folder's state is shown.
        if result == Some(true) {
            let path = std::path::Path::new(&settings.folder);
            let label = if loader::numbered_disc(path).is_some() || loader::disc_set(game, path).is_some() {
                "Installing from the discs"
            } else if disc::is_image(path) {
                "Unpacking the disc"
            } else {
                "Copying the game from the disc"
            };
            if let Err((title, problem)) = prepare_start(game, &settings.folder, &mut progress_screen(&sdl, game, label), &mut disc_request(&sdl, game)) {
                note(&problem);
                status = (title.to_string(), false);
                failure = Some((title, problem));
                show_problem = true;
                tab = Tab::Main;
                all = rows(game, tab);
                selected = 0;
                result = None;
            }
        }
        if show_problem && result.is_none() {
            let told = match &failure {
                Some((title, problem)) => Some((*title, problem.clone())),
                None => problem_text(game, &settings.folder).map(|problem| ("Game files", problem)),
            };
            if let Some((title, text)) = told {
                if message::show(&sdl, game, title, &text) {
                    result = Some(false);
                }
            }
        }
        if let Some(done) = result {
            break done;
        }
        // A mod's check knows the game, so it says more than files there twice.
        draw(&sdl, game, &settings, &status, &checked.clone().or_else(|| warning.clone()), selected, tab, &tabs, waiting);
        unsafe { (sdl.delay)(FRAME_MILLISECONDS) };
    };
    note(if finished { "closing to start the game" } else { "closing, the player quit" });
    note_settings(game, &settings);
    sdl.close();
    // Kept on Quit too: a row changed and then left with Quit (or Esc) stays
    // changed at the next start.
    save(game, &settings);
    if finished {
        Outcome::Start(settings)
    } else {
        Outcome::Quit
    }
}

#[cfg(test)]
mod image_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_noir_style_is_taken_by_name() {
        let theme = Theme::parse("style=noir;background=0e121a;border=c8b838");
        assert!(theme.style == Style::Noir);
        assert_eq!(theme.background, (0x0e, 0x12, 0x1a));
        // Any other name is the plain look.
        assert!(Theme::parse("style=nowhere").style == Style::Plain);
    }

    #[test]
    fn the_lamps_light_the_wall_near_them_and_not_far_from_them() {
        let [left, right] = LAMPS;
        assert!(lamp_light(left, 6.0) > 0.99 && lamp_light(right, 6.0) > 0.99);
        assert!(lamp_light(left, 40.0) < lamp_light(left, 20.0));
        assert_eq!(lamp_light(WIDTH / 2.0, HEIGHT - 20.0), 0.0);
        assert_eq!(mix((10, 20, 30), (110, 220, 130), 0.0), (10, 20, 30));
        assert_eq!(mix((10, 20, 30), (110, 220, 130), 1.0), (110, 220, 130));
        assert_eq!(mix((10, 20, 30), (110, 220, 130), 0.5), (60, 120, 80));
    }

    /// The text goes over the wall in places (the header, the margins): every brick stays dark
    /// enough for the text's colours, and lighter than the mortar between the bricks.
    #[test]
    fn a_brick_is_lighter_than_its_mortar_and_dark_enough_for_text() {
        let theme = Theme::parse("style=noir;background=0e121a;border=c8b838");
        for y in (0..HEIGHT as i32).step_by(8) {
            for x in (0..WIDTH as i32).step_by(10) {
                for variation in -3..=3 {
                    let face = brick_face(theme.background, theme.border, x as f32, y as f32, variation);
                    assert!(face.0 > theme.background.0 && face.1 >= theme.background.1 && face.2 >= theme.background.2, "{face:?} at {x},{y}");
                    assert!(face.0 <= 90 && face.1 <= 90 && face.2 <= 90, "{face:?} at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn the_program_rows_texts_share_one_line() {
        let line = WIDTH - 2.0 * MARGIN - 8.0;
        for (label, action) in [(PROGRAM_LABEL, PROGRAM_ACTION), (PROGRAM_LABEL, PROGRAM_ADDED), (ARCHIVE_LABEL, ARCHIVE_ACTION), (ARCHIVE_LABEL, PROGRAM_ADDED)] {
            assert!(font::ROW.text_width(label) + font::ROW.text_width(action) + 2.0 * font::ROW.width <= line, "{label:?} {action:?}");
        }
    }

    #[test]
    fn the_noirs_sequence_never_changes() {
        let mut seed = 0x00c0_ffee;
        let first: Vec<u32> = (0..4).map(|_| next_of(&mut seed, 100)).collect();
        let mut again = 0x00c0_ffee;
        assert_eq!(first, (0..4).map(|_| next_of(&mut again, 100)).collect::<Vec<_>>());
        assert!(first.iter().all(|number| *number < 100));
        assert_eq!(next_of(&mut seed, 0), 0);
    }

    #[test]
    fn the_main_tab_offers_the_program_rows_after_the_files_rows() {
        let game = game_with(&[], &[]);
        let main = rows(&game, Tab::Main);
        assert_eq!(&main[..4], &[Row::Folder, Row::File, Row::Program, Row::ProgramArchive]);
        assert!(!rows(&game, Tab::Graphics).contains(&Row::Program));
        assert!(!rows(&game, Tab::Graphics).contains(&Row::ProgramArchive));
    }

    #[test]
    fn the_disc_request_fits_the_screen() {
        for line in DISC_REQUEST_LINES {
            assert!(font::NORMAL.text_width(line) <= WIDTH - 2.0 * MARGIN, "{line:?}");
        }
        assert!(font::NORMAL.text_width("Put disc 3 in a drive") <= WIDTH - 2.0 * MARGIN);
    }

    #[test]
    fn hotkey_texts_fit_the_screen() {
        // A line centred stays inside the frame.
        for line in HOTKEY_WAITING_HINT.into_iter().chain(HOTKEY_HINT).chain(TAB_HINT) {
            assert!(font::SMALL.text_width(line) <= WIDTH - 2.0 * MARGIN, "{line:?}");
        }
        // A hotkey's name shares its row with the wait for its key.
        for hotkey in hotkeys::HOTKEYS.iter() {
            assert!(font::ROW.text_width(hotkey.label) + font::ROW.width + font::ROW.text_width(HOTKEY_WAITING) <= WIDTH - 2.0 * MARGIN - 8.0, "{}", hotkey.label);
        }
    }

    #[test]
    fn window_fits_the_screen() {
        // 1024x768 with a taskbar: 640x480.
        assert_eq!(window_scale(Some((1024, 728))), 2);
        // With no taskbar, 960x720 and its title bar just fit.
        assert_eq!(window_scale(Some((1024, 768))), 3);
        assert_eq!(window_scale(Some((1920, 1040))), 4);
        assert_eq!(window_scale(Some((3840, 2100))), 4);
        assert_eq!(window_scale(Some((800, 560))), 2);
        assert_eq!(window_scale(Some((640, 400))), 1);
        assert_eq!(window_scale(None), FALLBACK_WINDOW_SCALE);
        assert_eq!(window_scale(Some((0, 0))), FALLBACK_WINDOW_SCALE);
    }

    const FRAME_RATE: loader::ModRow = loader::ModRow { file: "frame_limiter", label: "Frame rate", values: &["Original", "30", "60"], default: 1, advanced: false };
    const ON_OFF: loader::ModRow = loader::ModRow { file: "give_up", label: "Ask", values: &["Off", "On"], default: 1, advanced: false };

    #[test]
    fn mod_values_by_name_or_number() {
        assert_eq!(FRAME_RATE.find("60"), Some(2));
        assert_eq!(FRAME_RATE.find("original"), Some(0));
        // A settings.ini from before choice rows: 1 was "on".
        assert_eq!(FRAME_RATE.find("1"), Some(1));
        assert_eq!(FRAME_RATE.find("3"), None);
        assert_eq!(ON_OFF.find("0"), Some(0));
        assert_eq!(ON_OFF.find("on"), Some(1));
    }

    #[test]
    fn mod_values_from_the_command_line() {
        let arguments = |list: &[&str]| list.iter().map(|argument| argument.to_string()).collect::<Vec<_>>();
        assert_eq!(loader::mod_from_arguments(&FRAME_RATE, &arguments(&["--mod=frame_limiter:60"])), Some(2));
        assert_eq!(loader::mod_from_arguments(&FRAME_RATE, &arguments(&["--mod-off=frame_limiter"])), Some(0));
        assert_eq!(loader::mod_from_arguments(&FRAME_RATE, &arguments(&["--mod=give_up:off"])), None);
        assert_eq!(loader::mod_from_arguments(&ON_OFF, &arguments(&["--mod=give_up:off"])), Some(0));
        assert_eq!(loader::mod_from_arguments(&ON_OFF, &arguments(&["--play"])), None);
    }

    #[test]
    fn an_old_settings_file_is_taken_only_for_this_games_folder() {
        let ours = |folder: &str| folder == "/games/ours";
        assert!(names_folder("; header\nfolder=/games/ours\nscale=4\n", ours));
        // Another port's settings.ini beside the program, or one that names no folder.
        assert!(!names_folder("; header\nfolder=/games/theirs\n", ours));
        assert!(!names_folder("; header\nfolder=\n", ours));
        assert!(!names_folder("; header\nscale=4\n", ours));
    }

    #[test]
    fn header_is_never_cut_off() {
        let rest = |version| header_rest(version, false);
        assert_eq!(header_font("INCUBATION", &rest("0.6-beta")).width, font::NORMAL.width);
        // 45 characters: too many for the usual font, so the small one.
        assert_eq!(header_font("DRAKAN: ORDER OF THE FLAME", &rest("0.1-alpha")).width, font::SMALL.width);
        // The longest line the recompiler lets through still fits in the small font.
        let longest = "X".repeat(52 - " - RUST - ".len());
        let font = header_font(&longest, &rest(""));
        assert!(font.text_width(&longest) + font.text_width(&rest("")) <= HEADER_ROOM);
    }

    #[test]
    fn picture_header_has_no_version() {
        assert_eq!(header_rest("0.70-beta", false), " - RUST - 0.70-beta");
        assert_eq!(header_rest("0.70-beta", true), " - RUST");
        // Whatever the version, the picture's header is the same, so a release doesn't change it.
        assert_eq!(header_rest("0.60-beta", true), header_rest("0.70-beta", true));
        // The picture's header is shorter than the real one, so its font is never the smaller one.
        let title = "DRAKAN: ORDER OF THE FLAME";
        assert!(header_font(title, &header_rest("0.1", true)).width >= header_font(title, &header_rest("0.1", false)).width);
    }

    #[test]
    fn the_leather_plaque_leaves_room_above_the_tabs_and_holds_the_title() {
        // Its frame is one pixel outside it; the tab bar starts at least 4 pixels below that.
        let frame_bottom = PLAQUE_TOP + PLAQUE_HEIGHT + 1.0;
        assert!(BAR_TOP - frame_bottom >= 4.0);
        // The title in the usual font fits inside the plaque with a pixel at each side.
        assert!(PLAQUE_HEIGHT >= font::NORMAL.height + 2.0);
        // Its frame stays clear of the window's metal frame, with a pixel between.
        assert!(PLAQUE_TOP - 1.0 > LEATHER_FRAME);
        // As wide as the rows, and the title (with the rivets 3 pixels in) fits inside it.
        let row = row_area(&[Row::Folder], 0, Tab::Main);
        assert_eq!((PLAQUE[0], PLAQUE[2]), (row[0], row[2]));
        let font = header_font("INCUBATION", &header_rest("0.7-beta", false));
        let width = font.text_width("INCUBATION - RUST - 0.7-beta");
        assert!((WIDTH - width) / 2.0 > PLAQUE[0] + 6.0);
    }

    /// A game with the rows the tabs sort: a renderer choice, a switch on each tab, a mod on
    /// each tab and the sound options.
    fn game_with(switches: &'static [(&'static str, u32, &'static str)], mods: &'static [loader::ModRow]) -> Game {
        Game {
            title: "Test",
            version: "0",
            needs: "",
            command: "",
            switches,
            renderers: &[("glide", "Glide"), ("software", "Software")],
            languages: &[],
            mods,
            checks: &[],
            // The settings read the first program's name to look for the game.
            modules: &[loader::Module { file: "Game.exe", base: 0, sha256: "", code: "", pointers: "", name: "" }],
            table: &[],
            icon: &[],
            music: &[],
            registry: &[],
            cd: "",
            theme: "",
        }
    }

    const THREE_D: loader::ModRow = loader::ModRow { file: "sound", label: "3D sound", values: &["Off", "On"], default: 1, advanced: false };
    const SPEAKERS: loader::ModRow = loader::ModRow { file: "speakers", label: "Speakers", values: &["Stereo", "Headphones"], default: 0, advanced: false };
    const VIOLENCE: loader::ModRow = loader::ModRow { file: "violence", label: "Violence", values: &["No blood", "Blood"], default: 1, advanced: false };
    const WIDE_VIEW: loader::ModRow = loader::ModRow { file: "wide_view", label: "Wide view", values: &["Off", "On"], default: 1, advanced: true };
    const SHARPER: loader::ModRow = loader::ModRow { file: "sharper", label: "graphics: Sharper edges", values: &["Off", "On"], default: 1, advanced: false };

    #[test]
    fn a_mod_is_on_the_tab_its_row_names() {
        let game = game_with(&[], &[THREE_D, SPEAKERS, VIOLENCE, WIDE_VIEW, SHARPER]);
        let tab_of = |index: usize| mod_label(&game, index).1;
        // The sound options are on Sound whatever their other marks, `launcher-advanced` on
        // Advanced, a `graphics:` label on Graphics, and the rest on Main.
        assert_eq!([tab_of(0), tab_of(1), tab_of(2), tab_of(3), tab_of(4)], [Tab::Sound, Tab::Sound, Tab::Main, Tab::Advanced, Tab::Graphics]);
        assert_eq!(mod_label(&game, 4).0, "Sharper edges");
    }

    #[test]
    fn every_tab_ends_with_start_and_quit_in_the_footer() {
        let game = game_with(&[], &[THREE_D, SPEAKERS, VIOLENCE, WIDE_VIEW, SHARPER]);
        let shown = tabs(&game);
        assert_eq!(shown, [Tab::Main, Tab::Graphics, Tab::Sound, Tab::Hotkeys, Tab::Advanced]);
        for tab in shown {
            let all = rows(&game, tab);
            assert!(all.len() > FOOTER_ROWS, "{tab:?} has rows");
            assert_eq!(all[all.len() - FOOTER_ROWS..], [Row::Start, Row::Quit], "{tab:?}");
            // Every row fits above the footer, and is tall enough for the small font.
            let mut bottom = if tab == Tab::Main { INFO_TOP + INFO_HEIGHT } else { BAR_TOP + tabs::BAR_HEIGHT };
            for index in 0..all.len() - FOOTER_ROWS {
                let [_, top, _, height] = row_area(&all, index, tab);
                assert!(top >= bottom && height >= font::ROW.height, "{tab:?} row {index}");
                bottom = top + height;
            }
            assert!(bottom <= FOOTER_TOP, "{tab:?}");
        }
    }

    #[test]
    fn graphics_has_the_renderer_and_vsync_and_sound_has_the_sound_options() {
        let game = game_with(&[], &[THREE_D, SPEAKERS]);
        let graphics = rows(&game, Tab::Graphics);
        assert_eq!(graphics[..5], [Row::Scale, Row::Msaa, Row::Display, Row::Renderer, Row::Vsync]);
        // The original's sound options in the order of `SOUND_PAGE`.
        let sound = rows(&game, Tab::Sound);
        assert_eq!(sound[..2], [Row::Mod(0), Row::Mod(1)]);
        // No mod puts a row on Advanced, but skipping the launcher is always there.
        let advanced = rows(&game, Tab::Advanced);
        assert_eq!(advanced[..1], [Row::SkipLauncher]);
        assert_eq!(advanced.contains(&Row::Files), XDG_OFFERED);
        assert!(tabs(&game).contains(&Tab::Advanced));
    }

    #[test]
    fn skip_launcher_is_on_the_advanced_tab_not_the_main_one() {
        let game = game_with(&[], &[VIOLENCE]);
        assert!(!rows(&game, Tab::Main).contains(&Row::SkipLauncher));
        assert!(rows(&game, Tab::Advanced).contains(&Row::SkipLauncher));
        assert_eq!(label_of(&game, Row::SkipLauncher), "Skip launcher next time");
    }

    #[test]
    fn vsync_starts_off_and_the_row_toggles_it() {
        let game = game_with(&[], &[]);
        let mut settings = loader::settings_from_arguments(&game, &[]);
        assert!(!settings.vsync);
        assert_eq!(value_text(&game, Row::Vsync, &settings).as_deref(), Some("< Off >"));
        settings.vsync = !settings.vsync;
        assert_eq!(value_text(&game, Row::Vsync, &settings).as_deref(), Some("< On >"));
        assert!(loader::settings_from_arguments(&game, &["--vsync=on".to_string()]).vsync);
    }

    #[test]
    fn graphics_has_the_scaling_and_the_colours_after_vsync() {
        let game = game_with(&[], &[]);
        let graphics = rows(&game, Tab::Graphics);
        let at = graphics.iter().position(|row| *row == Row::Vsync).unwrap();
        assert_eq!(graphics[at + 1..at + 3], [Row::Scaling, Row::Vivid]);
        assert_eq!((label_of(&game, Row::Scaling), label_of(&game, Row::Vivid)), ("Scaling", "Vivid colours"));
    }

    /// Off unless asked for; the row goes Off, Light, Strong round in both directions, and the
    /// command line names a level.
    #[test]
    fn the_vivid_colours_start_off_and_the_row_steps_through_three_levels() {
        let game = game_with(&[], &[]);
        let arguments = |list: &[&str]| list.iter().map(|argument| argument.to_string()).collect::<Vec<_>>();
        let mut settings = loader::settings_from_arguments(&game, &[]);
        assert_eq!(settings.vivid, scaling::Vivid::Off);
        assert_eq!(value_text(&game, Row::Vivid, &settings).as_deref(), Some("< Off >"));
        let mut shown = Vec::new();
        for _ in 0..3 {
            settings.vivid = settings.vivid.after(0);
            shown.push(value_text(&game, Row::Vivid, &settings).unwrap());
        }
        assert_eq!(shown, ["< Light >", "< Strong >", "< Off >"]);
        assert_eq!(settings.vivid.after(-1), scaling::Vivid::Strong);
        assert_eq!(loader::settings_from_arguments(&game, &arguments(&["--vivid=strong"])).vivid, scaling::Vivid::Strong);
        assert_eq!(loader::settings_from_arguments(&game, &arguments(&["--vivid=light"])).vivid, scaling::Vivid::Light);
        assert_eq!(loader::settings_from_arguments(&game, &arguments(&["--vivid=loud"])).vivid, scaling::Vivid::Off);
    }

    /// Enhanced (user, 2026-12-23) unless another is asked for; Enter and `>` go on round, `<`
    /// back, and the command line names a mode.
    #[test]
    fn scaling_starts_enhanced_and_the_row_steps_round() {
        let game = game_with(&[], &[]);
        let arguments = |list: &[&str]| list.iter().map(|argument| argument.to_string()).collect::<Vec<_>>();
        let mut settings = loader::settings_from_arguments(&game, &[]);
        assert_eq!(settings.scaling, scaling::Mode::Enhanced);
        assert_eq!(value_text(&game, Row::Scaling, &settings).as_deref(), Some("< Enhanced >"));
        let mut shown = Vec::new();
        for _ in 0..4 {
            settings.scaling = settings.scaling.after(0);
            shown.push(value_text(&game, Row::Scaling, &settings).unwrap());
        }
        assert_eq!(shown, ["< Smooth >", "< Sharp >", "< Pixel-perfect >", "< Enhanced >"]);
        assert_eq!(settings.scaling.after(-1), scaling::Mode::Pixel);
        assert_eq!(loader::settings_from_arguments(&game, &arguments(&["--scaling=smooth"])).scaling, scaling::Mode::Smooth);
        assert_eq!(loader::settings_from_arguments(&game, &arguments(&["--scaling=pixel"])).scaling, scaling::Mode::Pixel);
        assert_eq!(loader::settings_from_arguments(&game, &arguments(&["--scaling=blurry"])).scaling, scaling::Mode::Enhanced);
        // The longest value fits its row beside the label.
        assert!(font::ROW.text_width("Scaling") + font::ROW.text_width("< Pixel-perfect >") <= WIDTH - 2.0 * MARGIN - 8.0);
    }

    #[test]
    fn debanding_and_the_crt_look_are_gone() {
        // Removed 2026-12-20 (user: "remove debanding and crt filter"): no row for them. An old
        // settings.ini's `deband=` and `crt=` lines fall to the game's-own-switch lookup, find
        // none, and are dropped at the next save.
        let game = game_with(&[], &[]);
        let labels: Vec<&str> = rows(&game, Tab::Graphics).iter().map(|row| label_of(&game, *row)).collect();
        assert!(!labels.iter().any(|label| label.contains("anding") || label.contains("CRT")), "{labels:?}");
    }

    #[test]
    fn the_graphics_hint_names_the_keys_and_fits_the_screen() {
        let mut keys: Vec<u32> = hotkeys::HOTKEYS.iter().map(|hotkey| hotkey.default).collect();
        let line = graphics_hint(&keys);
        assert_eq!(line, "F6 colours, F8 scaling");
        assert!(font::SMALL.text_width(&line) <= WIDTH - 2.0 * MARGIN);
        // The longest names (a controller button each) still fit, or fall back to a line that
        // sends to the tab, which fits too.
        keys[hotkeys::VIVID] = hotkeys::pad(14);
        keys[hotkeys::SCALING] = hotkeys::pad(13);
        let line = graphics_hint(&keys);
        assert!(font::SMALL.text_width(&line) <= WIDTH - 2.0 * MARGIN, "{line}");
        assert!(font::SMALL.text_width(GRAPHICS_HINT_SHORT) <= WIDTH - 2.0 * MARGIN);
    }

    /// Off unless asked for; the row steps Off, 2x, 4x, 8x both ways, and is greyed out (with
    /// the choice kept) when the processor draws.
    #[test]
    fn anti_aliasing_starts_off_and_the_row_steps_through_the_levels() {
        let game = game_with(&[], &[]);
        let mut settings = loader::settings_from_arguments(&game, &[]);
        assert_eq!(settings.msaa, 1);
        assert_eq!(label_of(&game, Row::Msaa), "Anti-aliasing");
        assert_eq!(value_text(&game, Row::Msaa, &settings).as_deref(), Some("< Off >"));
        let mut shown = Vec::new();
        for _ in 0..4 {
            settings.msaa = msaa_after(settings.msaa, 0);
            shown.push(value_text(&game, Row::Msaa, &settings).unwrap());
        }
        assert_eq!(shown, ["< 2x >", "< 4x >", "< 8x >", "< Off >"]);
        assert_eq!(msaa_after(1, -1), 8);
        assert_eq!(msaa_after(4, -1), 2);
        assert_eq!(loader::settings_from_arguments(&game, &["--msaa=4".to_string()]).msaa, 4);
        assert_eq!(loader::settings_from_arguments(&game, &["--msaa=3".to_string()]).msaa, 2);
        settings.msaa = 4;
        settings.processor = true;
        assert_eq!(value_text(&game, Row::Msaa, &settings), None);
        assert_eq!(settings.msaa, 4);
    }

    #[test]
    fn the_hotkeys_tab_has_a_row_for_each_key() {
        let game = game_with(&[], &[]);
        let all = rows(&game, Tab::Hotkeys);
        assert_eq!(all.len(), hotkeys::HOTKEYS.len() + 1 + FOOTER_ROWS);
        assert_eq!(all[hotkeys::HOTKEYS.len()], Row::HotkeysReset);
        assert_eq!(label_of(&game, Row::Hotkey(0)), hotkeys::HOTKEYS[0].label);
    }

    fn found() -> (String, bool) {
        (String::from("Found: test"), true)
    }

    fn fingerprint_of(game: &Game, settings: &Settings, tab: Tab) -> String {
        fingerprint(game, settings, &found(), &None, tab, &tabs(game), 0, false)
    }

    #[test]
    fn the_fingerprint_lists_every_row_of_every_tab_and_no_version() {
        let game = Game { version: "9.87-beta", ..game_with(&[], &[THREE_D, SPEAKERS, VIOLENCE, WIDE_VIEW, SHARPER]) };
        let settings = loader::settings_from_arguments(&game, &[]);
        for tab in tabs(&game) {
            let text = fingerprint_of(&game, &settings, tab);
            let all = rows(&game, tab);
            let listed: Vec<&str> = text.lines().filter_map(|line| line.strip_prefix("row: ")).collect();
            assert_eq!(listed.len(), all.len(), "{tab:?}");
            for (line, row) in listed.iter().zip(&all) {
                assert!(line.starts_with(label_of(&game, *row)), "{tab:?} {line}");
            }
            assert!(text.starts_with(&format!("tab: {}\n", tab.label())), "{tab:?}");
            assert_eq!(text.lines().filter(|line| line.starts_with("footer: ")).count(), 2, "{tab:?}");
            assert!(!text.contains("9.87"), "{tab:?} has the version");
        }
        // The main tab also has what decides the look: the tabs, the status and the theme.
        let main = fingerprint_of(&game, &settings, Tab::Main);
        assert!(main.contains("tabs: Main, ") && main.contains("status: Found: test\n") && main.contains("theme: ") && main.contains("title: TEST\n"));
    }

    #[test]
    fn the_fingerprint_changes_with_a_value_or_the_hint() {
        let game = game_with(&[], &[VIOLENCE]);
        let mut settings = loader::settings_from_arguments(&game, &[]);
        let before = fingerprint_of(&game, &settings, Tab::Graphics);
        assert!(before.contains("row: VSync | < Off >\n"));
        settings.vsync = !settings.vsync;
        let after = fingerprint_of(&game, &settings, Tab::Graphics);
        assert!(after.contains("row: VSync | < On >\n"));
        assert_ne!(before, after);
        // A mod's value shows too.
        settings.mods[0] = 0;
        assert!(fingerprint_of(&game, &settings, Tab::Main).contains("row: Violence | < No blood >\n"));
        // The row with a hotkey's key waiting differs from the one that doesn't.
        let waiting = fingerprint(&game, &settings, &found(), &None, Tab::Hotkeys, &tabs(&game), 0, true);
        let idle = fingerprint(&game, &settings, &found(), &None, Tab::Hotkeys, &tabs(&game), 0, false);
        assert!(waiting.contains(HOTKEY_WAITING) && !idle.contains(HOTKEY_WAITING));
    }
}
