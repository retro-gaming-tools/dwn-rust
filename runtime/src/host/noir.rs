//! Imports Discworld Noir and Borland's runtime (`cw3220.dll`) need beyond the
//! shared runtime. Borland's start-up asks for the console, which a window
//! program doesn't have; Windows answers those calls with an error, and so
//! does this. The resource reading is the same as Dungeon Keeper 2's copy.

use super::table;
use crate::cpu::{Cpu, GuestFn};

const RT_STRING: u32 = 6;
const ERROR_INVALID_HANDLE: u32 = 6;
const ERROR_ENVVAR_NOT_FOUND: u32 = 203;
const LMEM_ZEROINIT: u32 = 0x40;
const DS_OK: u32 = 0;
const DD_OK: u32 = 0;

/// The resource directory of the module at `base`: its address, or 0.
fn resource_root(cpu: &Cpu, base: u32) -> u32 {
    if base == 0 || cpu.r16(base) != 0x5a4d {
        return 0;
    }
    let header = base + cpu.r32(base + 0x3c);
    let rva = cpu.r32(header + 24 + 96 + 2 * 8);
    if rva == 0 { 0 } else { base + rva }
}

/// The entry of a resource directory with this number: its offset from the
/// root, high bit kept.
fn directory_entry(cpu: &Cpu, directory: u32, id: u32) -> Option<u32> {
    let named = cpu.r16(directory + 12) as u32;
    let numbered = cpu.r16(directory + 14) as u32;
    (named..named + numbered).map(|index| directory + 16 + index * 8).find(|&entry| cpu.r32(entry) == id).map(|entry| cpu.r32(entry + 4))
}

/// The data entry (offset to data, size) of a numbered resource, in any language.
fn find_resource(cpu: &Cpu, base: u32, name: u32, kind: u32) -> u32 {
    let root = resource_root(cpu, base);
    if root == 0 {
        return 0;
    }
    let Some(types) = directory_entry(cpu, root, kind) else { return 0 };
    let Some(names) = directory_entry(cpu, root + (types & 0x7fff_ffff), name) else { return 0 };
    if names & 0x8000_0000 == 0 {
        return root + names;
    }
    let languages = root + (names & 0x7fff_ffff);
    if cpu.r16(languages + 12) as u32 + cpu.r16(languages + 14) as u32 == 0 {
        return 0;
    }
    root + (cpu.r32(languages + 16 + 4) & 0x7fff_ffff)
}

/// `LoadStringA`: string `id` of the module's string table, in Windows-1252.
fn load_string(cpu: &mut Cpu, module: u32, id: u32, target: u32, capacity: u32) -> u32 {
    let base = if module == 0 { cpu.host.modules.first().map_or(0, |m| m.base) } else { module };
    let entry = find_resource(cpu, base, id / 16 + 1, RT_STRING);
    if entry == 0 || capacity == 0 {
        return 0;
    }
    let mut at = base + cpu.r32(entry);
    for _ in 0..id % 16 {
        at += 2 + cpu.r16(at) as u32 * 2;
    }
    let length = cpu.r16(at) as u32;
    let count = length.min(capacity - 1);
    for index in 0..count {
        let unit = cpu.r16(at + 2 + index * 2);
        cpu.w8(target + index, if unit < 256 { unit as u8 } else { b'?' });
    }
    cpu.w8(target + count, 0);
    if cpu.trace {
        println!("  string {id}: {}", cpu.string(target));
    }
    count
}

const MEMORY_INFORMATION_SIZE: u32 = 28;
const PAGE_READWRITE: u32 = 4;
const MEM_COMMIT: u32 = 0x1000;
const MEM_PRIVATE: u32 = 0x2_0000;
const MEM_IMAGE: u32 = 0x100_0000;
const PAGE: u32 = 0x1000;
/// Larger than any of the game's modules in memory (the program takes 1.9 MB).
const LARGEST_IMAGE: u32 = 0x100_0000;

/// What `VirtualQuery` tells of the memory around an address.
#[derive(Debug, PartialEq, Eq)]
struct Region {
    /// The page holding the address.
    base: u32,
    /// Where the reservation it belongs to starts.
    allocation: u32,
    /// Bytes from `base` to the region's end.
    size: u32,
    kind: u32,
}

/// The region around `address`. Borland's start-up asks about its own stack, for the
/// stack's lowest address: that is the reservation of the calling thread's stack, from
/// its thread block (`fs:4` the top, `fs:8` the limit). A module's address belongs to
/// its image; anything else is taken as one page of private memory.
fn memory_region(cpu: &Cpu, address: u32) -> Region {
    let base = address & !(PAGE - 1);
    let (top, limit) = (cpu.r32(cpu.fs_base + 4), cpu.r32(cpu.fs_base + 8));
    if (limit..top).contains(&address) {
        return Region { base, allocation: limit, size: top - base, kind: MEM_PRIVATE };
    }
    let image = cpu.host.modules.iter().filter(|module| module.base <= address).map(|module| module.base).max();
    match image {
        Some(start) if address - start < LARGEST_IMAGE => Region { base, allocation: start, size: PAGE, kind: MEM_IMAGE },
        _ => Region { base, allocation: base, size: PAGE, kind: MEM_PRIVATE },
    }
}

/// 1 January 1970 in a FILETIME's 100 ns steps since 1601.
const FILETIME_1970: u64 = 116_444_736_000_000_000;

/// Days since 1 January 1970 of a date in the Gregorian calendar.
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let month = month as i64;
    let of_year = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day as i64 - 1;
    let of_era_days = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    era * 146_097 + of_era_days - 719_468
}

/// The date (year, month, day) of a day counted from 1 January 1970.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let of_era = days - era * 146_097;
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * of_year + 2) / 153;
    let day = (of_year - (153 * shifted + 2) / 5 + 1) as u32;
    let month = if shifted < 10 { shifted + 3 } else { shifted - 9 } as u32;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// A FILETIME as MS-DOS date and time words (2-second steps, years from 1980).
fn file_time_to_dos(time: u64) -> (u16, u16) {
    let seconds = (time.saturating_sub(FILETIME_1970) / 10_000_000) as i64;
    let (year, month, day) = civil_from_days(seconds.div_euclid(86_400));
    let of_day = seconds.rem_euclid(86_400);
    let date = (((year - 1980).clamp(0, 127) as u16) << 9) | ((month as u16) << 5) | day as u16;
    let clock = (((of_day / 3600) as u16) << 11) | ((((of_day / 60) % 60) as u16) << 5) | ((of_day % 60) / 2) as u16;
    (date, clock)
}

/// MS-DOS date and time words as a FILETIME.
fn dos_to_file_time(date: u16, clock: u16) -> u64 {
    let days = days_from_civil(1980 + (date >> 9) as i64, ((date >> 5) & 15) as u32, (date & 31) as u32);
    let seconds = days * 86_400 + (clock >> 11) as i64 * 3600 + ((clock >> 5) & 63) as i64 * 60 + (clock & 31) as i64 * 2;
    seconds.max(0) as u64 * 10_000_000 + FILETIME_1970
}

/// The program's DATA section, where the movie decoder keeps code it writes.
const DATA: std::ops::Range<u32> = 0x46_5000..0x48_0000;

/// Runs a stub of the BMV movie decoder that lives in the DATA section and is
/// rewritten while the game runs, so no translation can hold it. The decoder
/// writes their values (0x4175b6 writes `IMM`) and tables of pointers to them
/// (0x4175ea), and calls them through those tables (`call [eax*4+0x473564]`,
/// `call [ecx*4+0x473964]`) for each pixel. Two shapes, read from the bytes as
/// they are now:
///
/// - `inc esi; mov edx, IMM; ret` (46 ba IMM c3)
/// - `mov al, [esi+1]; add esi, 2; mov edx, [eax*4+TABLE]; ret`
///   (8a 46 01 83 c6 02 8b 14 85 TABLE c3), and the same with cl and ecx
/// - `mov edx, [esi-1]; add esi, 3; mov dx, [esi-2]; ret`
///
/// These are all the shapes in the area (0x473500 to 0x477000, checked by
/// listing every run of bytes there that ends in `ret`).
///
/// The caller has pushed the return address, which `ret` takes. False for any
/// other address or bytes, which the caller reports.
pub(crate) fn run_data_stub(cpu: &mut Cpu, at: u32) -> bool {
    if !DATA.contains(&at) {
        return false;
    }
    let bytes: [u8; 14] = std::array::from_fn(|index| cpu.r8(at + index as u32));
    match bytes {
        [0x46, 0xba, _, _, _, _, 0xc3, ..] => {
            cpu.esi = cpu.esi.wrapping_add(1);
            cpu.edx = cpu.r32(at + 2);
        }
        [0x8a, 0x46, 0x01, 0x83, 0xc6, 0x02, 0x8b, 0x14, 0x85, _, _, _, _, 0xc3] => {
            let value = cpu.r8(cpu.esi.wrapping_add(1));
            cpu.eax = (cpu.eax & !0xff) | value as u32;
            cpu.esi = cpu.esi.wrapping_add(2);
            cpu.edx = cpu.r32(cpu.r32(at + 9).wrapping_add(cpu.eax.wrapping_mul(4)));
        }
        // The same through cl and ecx (0x476124 on).
        [0x8a, 0x4e, 0x01, 0x83, 0xc6, 0x02, 0x8b, 0x14, 0x8d, _, _, _, _, 0xc3] => {
            let value = cpu.r8(cpu.esi.wrapping_add(1));
            cpu.ecx = (cpu.ecx & !0xff) | value as u32;
            cpu.esi = cpu.esi.wrapping_add(2);
            cpu.edx = cpu.r32(cpu.r32(at + 9).wrapping_add(cpu.ecx.wrapping_mul(4)));
        }
        // mov edx, [esi-1]; add esi, 3; mov dx, [esi-2]; ret (0x476194).
        [0x8b, 0x56, 0xff, 0x83, 0xc6, 0x03, 0x66, 0x8b, 0x56, 0xfe, 0xc3, ..] => {
            let high = cpu.r32(cpu.esi.wrapping_sub(1));
            cpu.esi = cpu.esi.wrapping_add(3);
            let low = cpu.r16(cpu.esi.wrapping_sub(2));
            cpu.edx = (high & 0xffff_0000) | low as u32;
        }
        _ => {
            println!("noir: code in data at {at:#x} has unknown bytes {bytes:02x?}");
            return false;
        }
    }
    cpu.esp = cpu.esp.wrapping_add(4);
    true
}

fn no_console(cpu: &mut Cpu) -> u32 {
    cpu.host.last_error = ERROR_INVALID_HANDLE;
    0
}

pub fn find_kernel32(name: &str) -> Option<GuestFn> {
    table! { name;
        "GetConsoleScreenBufferInfo" 2 |cpu| { no_console(cpu) }
        "GetConsoleMode" 2 |cpu| { no_console(cpu) }
        "SetConsoleMode" 2 |cpu| { no_console(cpu) }
        "GetNumberOfConsoleInputEvents" 2 |cpu| { no_console(cpu) }
        "GetLargestConsoleWindowSize" 1 |cpu| { no_console(cpu) }
        "SetConsoleCursorInfo" 2 |cpu| { no_console(cpu) }
        "SetConsoleCursorPosition" 2 |cpu| { no_console(cpu) }
        "SetConsoleScreenBufferSize" 2 |cpu| { no_console(cpu) }
        "SetConsoleWindowInfo" 3 |cpu| { no_console(cpu) }
        "FillConsoleOutputAttribute" 5 |cpu| { no_console(cpu) }
        "FillConsoleOutputCharacterA" 5 |cpu| { no_console(cpu) }
        "ScrollConsoleScreenBufferA" 5 |cpu| { no_console(cpu) }
        "ReadConsoleInputA" 4 |cpu| { no_console(cpu) }
        "PeekConsoleInputA" 4 |cpu| { no_console(cpu) }
        "ReadConsoleOutputA" 5 |cpu| { no_console(cpu) }
        "WriteConsoleOutputA" 5 |cpu| { no_console(cpu) }
        "GetEnvironmentVariableA" 3 |cpu| { cpu.host.last_error = ERROR_ENVVAR_NOT_FOUND; 0 }
        "LocalAlloc" 2 |cpu| {
            let (flags, size) = (cpu.arg(0), cpu.arg(1));
            let block = cpu.allocate(size.max(1));
            if block == 0 { return 0; }
            if flags & LMEM_ZEROINIT != 0 { cpu.fill(block, size, 0); }
            block
        }
        "LocalFree" 1 |cpu| { let block = cpu.arg(0); if block != 0 { cpu.release(block); } 0 }
        "GlobalCompact" 1 |_cpu| { 64 << 20 }
        "GetProfileIntA" 3 |cpu| { cpu.arg(2) }
        "lstrcpynA" 3 |cpu| {
            let (target, source, count) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
            if count == 0 { return target; }
            let text: String = cpu.string(source).chars().take(count as usize - 1).collect();
            cpu.write_string(target, &text);
            target
        }
        "LockFile" 5 |_cpu| { 1 }
        "UnlockFile" 5 |_cpu| { 1 }
        // The creation, last access and last write times of the open file: the game lists its
        // saves by them, newest first.
        "GetFileTime" 4 |cpu| {
            let handle = cpu.arg(0);
            let times = cpu.host.files.get(&handle).map_or([0; 3], |open| super::kernel32::file_times_of(&open.path));
            for (index, at) in [cpu.arg(1), cpu.arg(2), cpu.arg(3)].into_iter().enumerate() {
                if at != 0 { cpu.w64(at, times[index]); }
            }
            1
        }
        "SetFileTime" 4 |_cpu| { 1 }
        // Local time is UTC here.
        "LocalFileTimeToFileTime" 2 |cpu| { let (from, to) = (cpu.arg(0), cpu.arg(1)); let time = cpu.r64(from); cpu.w64(to, time); 1 }
        "FileTimeToDosDateTime" 3 |cpu| {
            let (from, date, time) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
            let (day, clock) = file_time_to_dos(cpu.r64(from));
            cpu.w16(date, day);
            cpu.w16(time, clock);
            1
        }
        "DosDateTimeToFileTime" 3 |cpu| {
            let (day, clock, to) = (cpu.arg(0) as u16, cpu.arg(1) as u16, cpu.arg(2));
            cpu.w64(to, dos_to_file_time(day, clock));
            1
        }
        "SystemTimeToFileTime" 2 |cpu| {
            let (from, to) = (cpu.arg(0), cpu.arg(1));
            let field = |cpu: &Cpu, index: u32| cpu.r16(from + index * 2) as u64;
            // SYSTEMTIME: year, month, day of week, day, hour, minute, second, milliseconds.
            let days = days_from_civil(field(cpu, 0) as i64, field(cpu, 1) as u32, field(cpu, 3) as u32);
            let seconds = days as u64 * 86_400 + field(cpu, 4) * 3600 + field(cpu, 5) * 60 + field(cpu, 6);
            cpu.w64(to, (seconds * 1000 + field(cpu, 7)) * 10_000 + FILETIME_1970);
            1
        }
        "DuplicateHandle" 7 |cpu| { let (source, out) = (cpu.arg(1), cpu.arg(3)); if out != 0 { cpu.w32(out, source); } 1 }
        "CreatePipe" 4 |_cpu| { 0 }
        "CreateProcessA" 10 |cpu| { println!("CreateProcessA refused: {}", cpu.string(cpu.arg(1))); 0 }
        "GetExitCodeProcess" 2 |_cpu| { 0 }
        "ReadProcessMemory" 5 |_cpu| { 0 }
        "SetLocalTime" 1 |_cpu| { 0 }
        "VirtualQuery" 3 |cpu| {
            let (address, at, size) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
            if size < MEMORY_INFORMATION_SIZE { return 0; }
            let region = memory_region(cpu, address);
            if cpu.trace {
                println!("  VirtualQuery {address:#x}: base {:#x}, allocation {:#x}, {} bytes", region.base, region.allocation, region.size);
            }
            let values = [region.base, region.allocation, PAGE_READWRITE, region.size, MEM_COMMIT, PAGE_READWRITE, region.kind];
            for (index, value) in values.into_iter().enumerate() {
                cpu.w32(at + index as u32 * 4, value);
            }
            MEMORY_INFORMATION_SIZE
        }
        "RaiseException" 4 |cpu| { panic!("the game raised exception {:#x}", cpu.arg(0)) }
        "RtlUnwind" 4 |_cpu| { 0 }
        "UnhandledExceptionFilter" 1 |_cpu| { 1 }
    }
}

pub fn find_user32(name: &str) -> Option<GuestFn> {
    table! { name;
        "LoadStringA" 4 |cpu| { let (module, id, target, capacity) = (cpu.arg(0), cpu.arg(1), cpu.arg(2), cpu.arg(3)); load_string(cpu, module, id, target, capacity) }
        // Only Alt's state is kept, the one key the game asks for (0x4485fd). The top bit
        // of the 16-bit result says it is held.
        "GetKeyState" 1 |cpu| { if cpu.arg(0) == super::video::VK_MENU && cpu.host.alt.held { 0xffff_8000 } else { 0 } }
        "GetClientRect" 2 |cpu| {
            let at = cpu.arg(1);
            cpu.w32(at, 0); cpu.w32(at + 4, 0); cpu.w32(at + 8, super::GAME_WIDTH as u32); cpu.w32(at + 12, super::GAME_HEIGHT as u32);
            1
        }
        "GetDesktopWindow" 0 |_cpu| { 0x48 }
        "GetParent" 1 |_cpu| { 0 }
        "GetFocus" 0 |cpu| { cpu.host.window }
        "GetSystemMenu" 2 |cpu| { cpu.host.handle() }
        "ChangeMenuA" 5 |_cpu| { 1 }
        "GetDoubleClickTime" 0 |_cpu| { 500 }
        "AdjustWindowRectEx" 4 |_cpu| { 1 }
        "MoveWindow" 6 |_cpu| { 1 }
        "SetWindowLongA" 3 |_cpu| { 0 }
        "SetCapture" 1 |cpu| { cpu.host.window }
        "ReleaseCapture" 0 |_cpu| { 1 }
        "ScreenToClient" 2 |_cpu| { 1 }
        "MessageBeep" 1 |_cpu| { 1 }
        "PostMessageA" 4 |cpu| {
            let (message, wparam, lparam) = (cpu.arg(1), cpu.arg(2), cpu.arg(3));
            cpu.host.messages.push_back((message, wparam, lparam));
            1
        }
        // Dialogs (the debug ones) don't open.
        "DialogBoxParamA" 5 |cpu| { println!("DialogBoxParamA refused: template {:#x}", cpu.arg(1)); 0xffff_ffff }
        "EndDialog" 2 |_cpu| { 1 }
        "GetDlgItem" 2 |cpu| { cpu.host.handle() }
        "EnumThreadWindows" 3 |_cpu| { 1 }
    }
}

pub fn find_winmm(name: &str) -> Option<GuestFn> {
    table! { name;
        "timeGetTime" 0 |cpu| { super::kernel32::tick_count(cpu) }
    }
}

pub fn find_ddraw(name: &str) -> Option<GuestFn> {
    table! { name;
        // One driver: the primary display.
        "DirectDrawEnumerateA" 2 |cpu| {
            let (callback, context) = (cpu.arg(0), cpu.arg(1));
            let description = cpu.allocate(64);
            cpu.write_string(description, "Primary Display Driver");
            let name = cpu.allocate(16);
            cpu.write_string(name, "display");
            super::call_guest(cpu, callback, &[0, description, name, context]);
            DD_OK
        }
    }
}

pub fn find_dsound(name: &str) -> Option<GuestFn> {
    table! { name;
        // One device: the primary sound driver.
        "DirectSoundEnumerateA" 2 |cpu| {
            let (callback, context) = (cpu.arg(0), cpu.arg(1));
            let description = cpu.allocate(64);
            cpu.write_string(description, "Primary Sound Driver");
            let module = cpu.allocate(16);
            cpu.write_string(module, "");
            super::call_guest(cpu, callback, &[0, description, module, context]);
            DS_OK
        }
    }
}

pub fn find_comdlg(name: &str) -> Option<GuestFn> {
    table! { name;
        // Only the debug movie player asks for a file.
        "GetOpenFileNameA" 1 |_cpu| { 0 }
    }
}

/// The game's text files, one per language, and the short name the launcher shows for each.
/// These are all the languages its program knows (the names at 0x47ce6c; it adds `.txt`,
/// `.idx`, `.smp` and `.scn`), so no copy can have another. No release in the last four is
/// known.
const TEXTS: &[(&str, &str)] = &[
    ("english.txt", "EN"),
    ("german.txt", "DE"),
    ("french.txt", "FR"),
    ("italian.txt", "IT"),
    ("spanish.txt", "ES"),
    ("hebrew.txt", "HE"),
    ("magyar.txt", "HU"),
    ("japanese.txt", "JA"),
    ("us.txt", "US"),
];

/// How many languages the launcher's line has room for.
const MOST_NAMED: usize = 5;

/// The folder of disc 1's files, which an installed copy and the disc both have.
const FIRST_DISC: &str = "cd1";

/// The short names of the languages whose texts are among these file names.
fn language_codes(files: &[String]) -> Vec<&'static str> {
    let has = |wanted: &str| files.iter().any(|file| file.eq_ignore_ascii_case(wanted));
    TEXTS.iter().filter(|(file, _)| has(file)).map(|(_, short)| *short).collect()
}

/// The languages of a disc, from the paths of its files (or of the files its installer puts
/// in the game folder), lower case with `/`: those whose texts are in a `cd1` folder.
pub(crate) fn codes_among(paths: &[String]) -> Vec<&'static str> {
    let names: Vec<String> = paths
        .iter()
        .filter_map(|path| {
            let (folder, name) = path.rsplit_once('/')?;
            (folder.rsplit('/').next() == Some(FIRST_DISC)).then(|| name.to_string())
        })
        .collect();
    language_codes(&names)
}

/// The short names of the languages a game folder has texts for.
pub(crate) fn codes_in(folder: &std::path::Path) -> Vec<&'static str> {
    language_codes(&first_disc_files(folder))
}

/// The languages among these file names, such as ` (EN, DE)`, or "" for none.
fn languages(files: &[String]) -> String {
    let found = language_codes(files);
    match found.len() {
        0 => String::new(),
        count if count > MOST_NAMED => format!(" ({}, +{})", found[..MOST_NAMED - 1].join(", "), count + 1 - MOST_NAMED),
        _ => format!(" ({})", found.join(", ")),
    }
}

/// The names of the files in a game folder's `cd1`, where each language's texts are.
fn first_disc_files(folder: &std::path::Path) -> Vec<String> {
    let names = |place: &std::path::Path| -> Vec<std::fs::DirEntry> { std::fs::read_dir(place).map(|files| files.flatten().collect()).unwrap_or_default() };
    let Some(disc) = names(folder).into_iter().find(|entry| entry.file_name().eq_ignore_ascii_case(FIRST_DISC)) else { return Vec::new() };
    names(&disc.path()).iter().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect()
}

/// The languages a game folder has texts for, for the launcher's "Found:" line. One program
/// serves every release, so its version says nothing about the language.
pub(crate) fn languages_in(folder: &std::path::Path) -> String {
    languages(&first_disc_files(folder))
}

/// The end of the registry value that picks the game's language by its name, such as `French`.
const LANGUAGE_VALUE: &str = "\\language";

/// The language a copy with these files starts in: `chosen` when it has that language's texts
/// or none at all, else the first it has. As the registry names it, which is any case.
fn start_language<'a>(chosen: &'a str, files: &[String]) -> &'a str {
    let has = |wanted: &str| files.iter().any(|file| file.eq_ignore_ascii_case(wanted));
    if has(&format!("{chosen}.txt")) {
        return chosen;
    }
    TEXTS.iter().find(|(file, _)| has(file)).and_then(|(file, _)| file.strip_suffix(".txt")).unwrap_or(chosen)
}

/// The registry values the game starts with in `folder`. The game's installer wrote the
/// disc's language there. Without the right one, the game finds the texts and the speech of
/// the language it has by itself, but takes the pictures with writing on them (the loading
/// screens, the notebook's clues) in English, which every release installs.
pub(crate) fn start_registry(values: &'static [(&'static str, &'static str)], folder: &std::path::Path) -> Vec<(&'static str, &'static str)> {
    let files = first_disc_files(folder);
    values.iter().map(|&(name, value)| if name.to_lowercase().ends_with(LANGUAGE_VALUE) { (name, start_language(value, &files)) } else { (name, value) }).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_found_line_names_the_languages_of_the_copy() {
        let files = |names: &[&str]| names.iter().map(|name| name.to_string()).collect::<Vec<_>>();
        assert_eq!(super::languages(&files(&["SPANISH.TXT", "english.txt", "Italian.txt", "english.smp"])), " (EN, IT, ES)");
        assert_eq!(super::languages(&files(&["german.idx", "GERMAN.TXT"])), " (DE)");
        assert_eq!(super::languages(&files(&["lewton.h"])), "");
        // The longest line fits the launcher's 36 characters.
        let all = super::languages(&super::TEXTS.iter().map(|(file, _)| file.to_string()).collect::<Vec<_>>());
        assert_eq!(all, " (EN, DE, FR, IT, +5)");
        assert!(format!("Found: 1.0{all}").len() <= 36);
        let five = super::languages(&super::TEXTS[..5].iter().map(|(file, _)| file.to_string()).collect::<Vec<_>>());
        assert_eq!(five, " (EN, DE, FR, IT, ES)");
        assert_eq!(super::languages_in(std::path::Path::new("/no such folder")), "");
    }

    #[test]
    fn every_language_of_the_games_program_is_known() {
        // As the program names them.
        for (name, short) in [("English", "EN"), ("French", "FR"), ("German", "DE"), ("Italian", "IT"), ("Spanish", "ES"), ("Hebrew", "HE"), ("Magyar", "HU"), ("Japanese", "JA"), ("US", "US")] {
            let files = vec!["lewton.h".to_string(), format!("{}.TXT", name.to_uppercase())];
            assert_eq!(super::language_codes(&files), [short], "{name}");
            assert_eq!(super::codes_among(&[format!("cd1/{}.txt", name.to_lowercase())]), [short], "{name}");
            assert_eq!(super::start_language("English", &files).to_lowercase(), name.to_lowercase());
        }
    }

    #[test]
    fn a_copy_starts_in_the_language_it_has() {
        const VALUES: &[(&str, &str)] = &[("SOFTWARE\\Maker\\Game\\Install Type", "Full"), ("SOFTWARE\\Maker\\Game\\Language", "English")];
        let root = std::env::temp_dir().join(format!("recomp-language-test-{}", std::process::id()));
        // Every release has the pictures of all languages, and the texts of its own.
        let started = |name: &str, texts: &[&str]| {
            let disc = root.join(name).join("CD1");
            std::fs::create_dir_all(&disc).unwrap();
            for file in ["ENGLISH.SCN", "FRENCH.SCN", "GERMAN.SCN"].iter().chain(texts) {
                std::fs::write(disc.join(file), b"").unwrap();
            }
            let values = super::start_registry(VALUES, &root.join(name));
            assert_eq!(values[0], VALUES[0]);
            assert_eq!(values.len(), 2);
            values[1].1.to_lowercase()
        };
        let french = started("french", &["FRENCH.TXT"]);
        let german = started("german", &["german.txt"]);
        let english = started("english", &["SPANISH.TXT", "ITALIAN.TXT", "ENGLISH.TXT"]);
        let both = started("both", &["german.txt", "english.txt"]);
        let none = started("none", &[]);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!([french, german, english, both, none], ["french", "german", "english", "english", "english"]);
        // No folder yet: the values as they are.
        assert_eq!(super::start_registry(VALUES, std::path::Path::new("/no such folder")), VALUES);
    }

    use super::{days_from_civil, dos_to_file_time, file_time_to_dos, memory_region, Region, FILETIME_1970, MEM_IMAGE, MEM_PRIVATE};

    #[test]
    fn dos_dates_round_trip_through_file_times() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        // 25 July 1999, 13:47:32: the date words Windows gives.
        let date = (19 << 9) | (7 << 5) | 25;
        let clock = (13 << 11) | (47 << 5) | 16;
        let time = dos_to_file_time(date, clock);
        assert_eq!((time - FILETIME_1970) / 10_000_000, 932_910_452);
        assert_eq!(file_time_to_dos(time), (date, clock));
    }
    use crate::cpu::test_cpu;
    use crate::host::LoadedModule;

    /// The movie decoder's stubs in DATA run from their bytes as they are when
    /// called, after the decoder has written them, and return to the caller.
    #[test]
    fn movie_decoder_stubs_in_data_run_as_written() {
        let mut cpu = test_cpu();
        cpu.esp = 0x2000;
        // inc esi; mov edx, 0x1234abcd; ret
        let stub = 0x47_3d7c;
        for (index, byte) in [0x46u8, 0xba, 0xcd, 0xab, 0x34, 0x12, 0xc3, 0x90].into_iter().enumerate() {
            cpu.w8(stub + index as u32, byte);
        }
        cpu.esi = 0x10;
        assert!(super::run_data_stub(&mut cpu, stub));
        assert_eq!((cpu.esi, cpu.edx, cpu.esp), (0x11, 0x1234_abcd, 0x2004));
        // The decoder writes a new value: the next call gives it.
        cpu.w32(stub + 2, 0x55);
        cpu.esp = 0x2000;
        assert!(super::run_data_stub(&mut cpu, stub));
        assert_eq!(cpu.edx, 0x55);
        // mov al, [esi+1]; add esi, 2; mov edx, [eax*4+0x474524]; ret
        let lookup = 0x47_61a0;
        for (index, byte) in [0x8au8, 0x46, 0x01, 0x83, 0xc6, 0x02, 0x8b, 0x14, 0x85, 0x24, 0x45, 0x47, 0x00, 0xc3].into_iter().enumerate() {
            cpu.w8(lookup + index as u32, byte);
        }
        cpu.w8(0x3001, 7);
        cpu.w32(0x47_4524 + 7 * 4, 0xbeef);
        (cpu.esi, cpu.eax, cpu.esp) = (0x3000, 0x99, 0x2000);
        assert!(super::run_data_stub(&mut cpu, lookup));
        assert_eq!((cpu.eax, cpu.esi, cpu.edx, cpu.esp), (7, 0x3002, 0xbeef, 0x2004));
        // mov cl, [esi+1]; add esi, 2; mov edx, [ecx*4+0x474524]; ret
        let lookup_cl = 0x47_6124;
        for (index, byte) in [0x8au8, 0x4e, 0x01, 0x83, 0xc6, 0x02, 0x8b, 0x14, 0x8d, 0x24, 0x45, 0x47, 0x00, 0xc3].into_iter().enumerate() {
            cpu.w8(lookup_cl + index as u32, byte);
        }
        (cpu.esi, cpu.ecx, cpu.esp) = (0x3000, 0x99, 0x2000);
        assert!(super::run_data_stub(&mut cpu, lookup_cl));
        assert_eq!((cpu.ecx, cpu.esi, cpu.edx, cpu.esp), (7, 0x3002, 0xbeef, 0x2004));
        // mov edx, [esi-1]; add esi, 3; mov dx, [esi-2]; ret
        let pixel = 0x47_6194;
        for (index, byte) in [0x8bu8, 0x56, 0xff, 0x83, 0xc6, 0x03, 0x66, 0x8b, 0x56, 0xfe, 0xc3].into_iter().enumerate() {
            cpu.w8(pixel + index as u32, byte);
        }
        for (index, byte) in [0x11u8, 0x22, 0x33, 0x44, 0x55].into_iter().enumerate() {
            cpu.w8(0x4000 + index as u32, byte);
        }
        (cpu.esi, cpu.esp) = (0x4001, 0x2000);
        assert!(super::run_data_stub(&mut cpu, pixel));
        // edx from 0x4000 (0x44332211), then dx from 0x4002 (0x4433).
        assert_eq!((cpu.esi, cpu.edx, cpu.esp), (0x4004, 0x4433_4433, 0x2004));
        // Anything else isn't run.
        cpu.w8(0x47_6300, 0xcc);
        assert!(!super::run_data_stub(&mut cpu, 0x47_6300));
        assert!(!super::run_data_stub(&mut cpu, 0x40_1000));
    }

    fn module(base: u32) -> LoadedModule {
        LoadedModule { name: String::new(), base, entry: 0, exports: Vec::new(), started: true }
    }

    #[test]
    fn a_stack_address_belongs_to_the_threads_stack_reservation() {
        let mut cpu = test_cpu();
        let block = cpu.allocate(0x40);
        cpu.fs_base = block;
        cpu.w32(block + 4, 0x7000_0000);
        cpu.w32(block + 8, 0x6fc0_0000);
        let region = memory_region(&cpu, 0x6fff_fe10);
        assert_eq!(region, Region { base: 0x6fff_f000, allocation: 0x6fc0_0000, size: 0x1000, kind: MEM_PRIVATE });
    }

    #[test]
    fn module_and_heap_addresses_are_told_apart() {
        let mut cpu = test_cpu();
        let block = cpu.allocate(0x40);
        cpu.fs_base = block;
        cpu.host.modules = vec![module(0x40_0000), module(0x1100_0000)];
        assert_eq!(memory_region(&cpu, 0x1101_9e6c).allocation, 0x1100_0000);
        assert_eq!(memory_region(&cpu, 0x1101_9e6c).kind, MEM_IMAGE);
        assert_eq!(memory_region(&cpu, 0x46_5010).allocation, 0x40_0000);
        // The heap starts above the DLL, but isn't part of it.
        assert_eq!(memory_region(&cpu, 0x2000_1234).kind, MEM_PRIVATE);
        assert_eq!(memory_region(&cpu, 0x2000_1234).allocation, 0x2000_1000);
    }
}
