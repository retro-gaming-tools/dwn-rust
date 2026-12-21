//! A controller, working as a mouse. Strategy games like these have too many
//! buttons on screen to map to a controller's, so the left stick moves the
//! pointer, the right stick moves it slowly for small targets, and buttons or
//! triggers click. The game only ever sees mouse messages and keys.

use crate::cpu::Cpu;
use crate::host::{kernel32, video};
use std::time::Instant;

const WM_MOUSEMOVE: u32 = 0x200;
const WM_LBUTTONDOWN: u32 = 0x201;
const WM_LBUTTONUP: u32 = 0x202;
const WM_RBUTTONDOWN: u32 = 0x204;
const WM_RBUTTONUP: u32 = 0x205;
const MK_LBUTTON: u32 = 1;
const MK_RBUTTON: u32 = 2;

pub const AXIS_LEFT_TRIGGER: u8 = 4;
pub const AXIS_RIGHT_TRIGGER: u8 = 5;
const TRIGGER_PRESS: f32 = 0.5;
const TRIGGER_RELEASE: f32 = 0.3;
pub const BUTTON_SOUTH: u8 = 0;
pub const BUTTON_EAST: u8 = 1;
pub const BUTTON_WEST: u8 = 2;
pub const BUTTON_NORTH: u8 = 3;
pub const BUTTON_BACK: u8 = 4;
pub const BUTTON_START: u8 = 6;
pub const BUTTON_LEFT_STICK: u8 = 7;
pub const BUTTON_RIGHT_STICK: u8 = 8;
pub const BUTTON_LEFT_SHOULDER: u8 = 9;
pub const BUTTON_RIGHT_SHOULDER: u8 = 10;
const BUTTON_DPAD_UP: u8 = 11;
const BUTTON_DPAD_DOWN: u8 = 12;
// The d-pad's left (13) and right (14) are no buttons of the port's: they send nothing.
const KEY_RETURN: u32 = 0x0d;
const KEY_ESCAPE: u32 = 0x1b;
const KEY_SPACE: u32 = 0x20;
const KEY_F1: u32 = 0x70;
const KEY_F2: u32 = 0x71;
const KEY_F3: u32 = 0x72;
const KEY_F4: u32 = 0x73;
const KEY_PAGE_UP: u32 = 0x21;
const KEY_PAGE_DOWN: u32 = 0x22;
const KEY_UP: u32 = 0x26;
const KEY_DOWN: u32 = 0x28;

/// The game's mode: 1 in the open, 2 while one of its windows (bag, notebook) is open.
const WINDOW_MODE: u32 = 0x005b_86c0;
const WINDOW_OPEN: u32 = 2;

/// The character hook of Discworld Noir (0x43e59c stores it, 0x43ad70 is the one a
/// dialog's text field sets, 0 clears it): not zero while a text field takes the
/// typing, such as the name of a save.
const TEXT_HOOK: u32 = 0x0047_9c80;

const SCREEN_RIGHT: i32 = 639;
const SCREEN_BOTTOM: i32 = 479;
/// Worn sticks don't quite centre, so small readings count as none.
const DEAD_ZONE: f32 = 0.18;
/// Pixels a second at full tilt, for the left stick and the right stick.
const SPEEDS: [f32; 2] = [420.0, 90.0];
/// Longer gaps are a stall, which shouldn't throw the pointer across the screen.
const LONGEST_STEP: f32 = 0.1;

pub struct Pad {
    /// Each stick's x and y, from -1 to 1.
    pub sticks: [[f32; 2]; 2],
    /// Whether the left and right triggers are pressed.
    triggers: [bool; 2],
    last: Instant,
    /// Fractions of a pixel carried over, so slow movement still moves.
    leftover: [f32; 2],
    held: u32,
    /// Whether A has typed a save name into the text field that's open.
    named: bool,
    /// Whether A's press went to the text field, so its release goes nowhere.
    typed: bool,
    /// The key the d-pad's up and down sent when pressed (0: none), so the release lifts the
    /// same key even when a window opened or closed in between.
    dpad_sent: [u32; 2],
}

impl Default for Pad {
    fn default() -> Pad {
        Pad {
            sticks: [[0.0; 2]; 2],
            triggers: [false; 2],
            last: Instant::now(),
            leftover: [0.0; 2],
            held: 0,
            named: false,
            typed: false,
            dpad_sent: [0; 2],
        }
    }
}

/// The key a button presses and the character that comes with it. Back opens the
/// game's menu (F1), X is Enter (the double click) and Y is Space (the single click; swapped
/// 2026-12-20, user: "swap x and y mapping on controller, so x does the double clicking"). The
/// left shoulder button opens the bag with the items (F2), the right one the
/// notebook (F3).
fn key_for(button: u8) -> Option<(u32, Option<u32>)> {
    match button {
        BUTTON_START => Some((KEY_ESCAPE, None)),
        BUTTON_BACK => Some((KEY_F1, None)),
        BUTTON_LEFT_SHOULDER => Some((KEY_F2, None)),
        BUTTON_RIGHT_SHOULDER => Some((KEY_F3, None)),
        BUTTON_LEFT_STICK => Some((KEY_F4, None)),
        BUTTON_WEST => Some((KEY_RETURN, None)),
        BUTTON_NORTH => Some((KEY_SPACE, Some(KEY_SPACE))),
        _ => None,
    }
}

/// The key the d-pad's up and down send (user, 2026-12-20: "the game's manual also notes that
/// page up and page down keys can be used to scroll up and down. maybe add this to d-pad up
/// and down. and left and right will be left empty"). While a window of the game is open
/// (the bag, the notebook) they are Page Up and Page Down, which scroll it; otherwise the
/// arrow keys, since Page Up and Page Down walk diagonally in the open (the game's own key
/// handler sets the diagonal only when no window is open). Left and right send nothing.
/// None for any other button.
fn dpad_key(button: u8, window_open: bool) -> Option<u32> {
    match (button, window_open) {
        (BUTTON_DPAD_UP, true) => Some(KEY_PAGE_UP),
        (BUTTON_DPAD_DOWN, true) => Some(KEY_PAGE_DOWN),
        (BUTTON_DPAD_UP, false) => Some(KEY_UP),
        (BUTTON_DPAD_DOWN, false) => Some(KEY_DOWN),
        _ => None,
    }
}

/// Whether one of the game's windows (the bag, the notebook) is open: the game's mode
/// (0x5b86c0, set at 0x436eb2 when a window opens and 0x436fc0 when it closes) is 2 then, 1
/// in the open. The game's key handler tells the same way (0x436108).
fn window_open(cpu: &Cpu) -> bool {
    cpu.r32(WINDOW_MODE) == WINDOW_OPEN
}

/// Where a save file keeps its name: a string ending in a zero, after 22 bytes
/// of dates (`SAVE\SG.N`, 32 bytes of it, from the saves of the original).
const NAME_AT: usize = 22;
const NAME_LONGEST: usize = 32;

/// The name in a save file's bytes.
fn name_in_save(bytes: &[u8]) -> Option<&str> {
    let field = bytes.get(NAME_AT..)?;
    let field = &field[..field.len().min(NAME_LONGEST)];
    let end = field.iter().position(|&byte| byte == 0).unwrap_or(field.len());
    std::str::from_utf8(&field[..end]).ok()
}

/// The next number for a save: one more than the highest save named with a
/// number alone, or 1. Saves with other names, such as "er", don't count.
fn next_number<'a>(names: impl IntoIterator<Item = &'a str>) -> u32 {
    let highest = names.into_iter().filter_map(|name| name.trim().parse::<u32>().ok()).max().unwrap_or(0);
    highest.saturating_add(1)
}

/// The next save number, from the names in the game's save files.
fn next_save_number(cpu: &Cpu) -> u32 {
    let folder = kernel32::host_path(cpu, "C:SAVE");
    let mut contents = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let file = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if !file.strip_prefix("sg.").is_some_and(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())) {
            continue;
        }
        if let Ok(bytes) = std::fs::read(entry.path()) {
            contents.push(bytes);
        }
    }
    next_number(contents.iter().filter_map(|bytes| name_in_save(bytes)))
}

/// The name A types: the next number, as the saves of the player are named.
fn save_name(cpu: &Cpu) -> String {
    next_save_number(cpu).to_string()
}

/// A key as the keyboard posts it, for a character of a save name.
fn name_key(character: char) -> u32 {
    character.to_ascii_uppercase() as u32
}

/// A, while a text field is open, types a save name, and a second A confirms it
/// (Enter), so a player with no keyboard can save. Returns whether it took the
/// button; a trigger's click doesn't come this way.
fn fill_in_name(cpu: &mut Cpu, down: bool) -> bool {
    if !down {
        return std::mem::take(&mut cpu.host.pad.typed);
    }
    if cpu.r32(TEXT_HOOK) == 0 {
        cpu.host.pad.named = false;
        return false;
    }
    cpu.host.pad.typed = true;
    if cpu.host.pad.named {
        video::post_key(cpu, KEY_RETURN, true, None);
        video::post_key(cpu, KEY_RETURN, false, None);
        return true;
    }
    for character in save_name(cpu).chars() {
        video::post_key(cpu, name_key(character), true, Some(character as u32));
        video::post_key(cpu, name_key(character), false, None);
    }
    cpu.host.pad.named = true;
    true
}

impl Pad {
    /// The mouse buttons the controller holds down, as Windows' MK_ flags.
    pub fn held_buttons(&self) -> u32 {
        self.held
    }
}

/// Past the dead zone, a squared curve gives fine control near the centre.
fn curve(value: f32) -> f32 {
    let beyond = ((value.abs() - DEAD_ZONE) / (1.0 - DEAD_ZONE)).clamp(0.0, 1.0);
    value.signum() * beyond * beyond
}

/// Records an axis, numbered as SDL does: left x and y, right x and y, then the
/// left and right triggers.
pub fn set_axis(cpu: &mut Cpu, axis: u8, value: f32) {
    match axis {
        0..=3 => cpu.host.pad.sticks[(axis / 2) as usize][(axis % 2) as usize] = value,
        AXIS_LEFT_TRIGGER => set_trigger(cpu, 0, BUTTON_EAST, value),
        AXIS_RIGHT_TRIGGER => set_trigger(cpu, 1, BUTTON_SOUTH, value),
        _ => {}
    }
}

/// A trigger is a button with two thresholds, so a finger resting near one
/// doesn't click over and over.
fn set_trigger(cpu: &mut Cpu, index: usize, button: u8, value: f32) {
    let held = cpu.host.pad.triggers[index];
    let down = value >= if held { TRIGGER_RELEASE } else { TRIGGER_PRESS };
    if down != held {
        cpu.host.pad.triggers[index] = down;
        press(cpu, button, down);
    }
}

/// Moves the pointer for the time since the last call.
pub fn advance(cpu: &mut Cpu) {
    let pad = &mut cpu.host.pad;
    let now = Instant::now();
    let elapsed = (now - pad.last).as_secs_f32().min(LONGEST_STEP);
    pad.last = now;
    let mut whole = [0i32; 2];
    for axis in 0..2 {
        let wanted: f32 = (0..2).map(|stick| curve(pad.sticks[stick][axis]) * SPEEDS[stick] * elapsed).sum();
        let total = pad.leftover[axis] + wanted;
        whole[axis] = total.trunc() as i32;
        pad.leftover[axis] = total.fract();
    }
    if whole == [0, 0] {
        return;
    }
    let (x, y) = cpu.host.pointer;
    let x = (x as i32 + whole[0]).clamp(0, SCREEN_RIGHT) as u32;
    let y = (y as i32 + whole[1]).clamp(0, SCREEN_BOTTOM) as u32;
    cpu.host.pointer = (x, y);
    let held = video::held_keys(cpu);
    cpu.host.post((WM_MOUSEMOVE, held, x | (y << 16)));
}

/// Handles a controller button going down or up.
pub fn set_button(cpu: &mut Cpu, button: u8, down: bool) {
    if button == BUTTON_SOUTH && fill_in_name(cpu, down) {
        return;
    }
    press(cpu, button, down);
}

/// What a button does: a click, a key or the stats. The triggers come here
/// directly, so they click in a text field too.
fn press(cpu: &mut Cpu, button: u8, down: bool) {
    // Pressing in the right stick shows the frame counter, as the right shoulder button
    // did before it became the notebook.
    if button == BUTTON_RIGHT_STICK {
        if down {
            video::toggle_stats(cpu);
        }
        return;
    }
    let (x, y) = cpu.host.pointer;
    let position = x | (y << 16);
    let mouse = |pressed, released, flag| (if down { pressed } else { released }, flag);
    let click = match button {
        BUTTON_SOUTH => Some(mouse(WM_LBUTTONDOWN, WM_LBUTTONUP, MK_LBUTTON)),
        BUTTON_EAST => Some(mouse(WM_RBUTTONDOWN, WM_RBUTTONUP, MK_RBUTTON)),
        _ => None,
    };
    if let Some((message, flag)) = click {
        let pad = &mut cpu.host.pad;
        pad.held = if down { pad.held | flag } else { pad.held & !flag };
        let held = video::held_keys(cpu);
        cpu.host.post((message, held, position));
        return;
    }
    if button == BUTTON_DPAD_UP || button == BUTTON_DPAD_DOWN {
        let slot = usize::from(button == BUTTON_DPAD_DOWN);
        let key = if down { dpad_key(button, window_open(cpu)).unwrap_or(0) } else { cpu.host.pad.dpad_sent[slot] };
        cpu.host.pad.dpad_sent[slot] = if down { key } else { 0 };
        if key != 0 {
            video::post_key(cpu, key, down, None);
        }
        return;
    }
    let Some((key, character)) = key_for(button) else { return };
    // Start is Escape, with its character, as the keyboard's: Discworld Noir
    // skips movies and cut scenes on the character. Space takes its own.
    video::post_key(cpu, key, down, character);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn posted(cpu: &Cpu) -> Vec<(u32, u32)> {
        cpu.host.messages.iter().map(|&(message, w, _)| (message, w)).collect()
    }

    #[test]
    fn buttons_press_the_keys_noir_reads() {
        assert_eq!(key_for(BUTTON_BACK), Some((0x70, None)));
        // X (west) is Return, the double click; Y (north) is Space, with its character.
        assert_eq!(key_for(BUTTON_WEST), Some((0x0d, None)));
        assert_eq!(key_for(BUTTON_NORTH), Some((0x20, Some(0x20))));
        assert_eq!(key_for(BUTTON_START), Some((0x1b, None)));
        assert_eq!(key_for(BUTTON_LEFT_SHOULDER), Some((0x71, None)));
        assert_eq!(key_for(BUTTON_RIGHT_SHOULDER), Some((0x72, None)));
        assert_eq!(key_for(BUTTON_LEFT_STICK), Some((0x73, None)));
        assert_eq!(key_for(BUTTON_RIGHT_STICK), None);
        assert_eq!(key_for(BUTTON_SOUTH), None);
        assert_eq!(key_for(BUTTON_EAST), None);
    }

    #[test]
    fn the_shoulder_buttons_open_the_bag_and_the_notebook() {
        let mut cpu = crate::cpu::test_cpu();
        set_button(&mut cpu, BUTTON_LEFT_SHOULDER, true);
        set_button(&mut cpu, BUTTON_LEFT_SHOULDER, false);
        // F2 down and up, with no character: the game reads the key.
        assert_eq!(posted(&cpu), [(0x100, 0x71), (0x101, 0x71)]);
        cpu.host.messages.clear();
        set_button(&mut cpu, BUTTON_RIGHT_SHOULDER, true);
        set_button(&mut cpu, BUTTON_RIGHT_SHOULDER, false);
        assert_eq!(posted(&cpu), [(0x100, 0x72), (0x101, 0x72)]);
    }

    #[test]
    fn the_left_stick_press_opens_the_additional_inventories() {
        let mut cpu = crate::cpu::test_cpu();
        set_button(&mut cpu, BUTTON_LEFT_STICK, true);
        set_button(&mut cpu, BUTTON_LEFT_STICK, false);
        // F4: the manual's key for the inventories beyond the bag, once the game has one.
        assert_eq!(posted(&cpu), [(0x100, 0x73), (0x101, 0x73)]);
    }

    /// The d-pad's up and down scroll a window (Page Up, Page Down) and are the arrow keys in
    /// the open, where Page Up and Down would walk diagonally; left and right send nothing.
    #[test]
    fn the_dpad_pages_in_a_window_and_is_the_arrow_keys_in_the_open() {
        assert_eq!(dpad_key(BUTTON_DPAD_UP, true), Some(0x21));
        assert_eq!(dpad_key(BUTTON_DPAD_DOWN, true), Some(0x22));
        assert_eq!(dpad_key(BUTTON_DPAD_UP, false), Some(0x26));
        assert_eq!(dpad_key(BUTTON_DPAD_DOWN, false), Some(0x28));
        for window in [true, false] {
            assert_eq!(dpad_key(13, window), None, "left");
            assert_eq!(dpad_key(14, window), None, "right");
            assert_eq!(dpad_key(BUTTON_SOUTH, window), None);
        }
        // The buttons that send a key are not the d-pad's.
        for button in [13, 14] {
            assert_eq!(key_for(button), None);
        }
    }

    #[test]
    fn the_dpad_sends_page_keys_only_while_the_games_window_mode_is_2() {
        let mut cpu = crate::cpu::test_cpu();
        // In the open (mode 1): the arrow keys.
        cpu.w32(WINDOW_MODE, 1);
        set_button(&mut cpu, BUTTON_DPAD_UP, true);
        set_button(&mut cpu, BUTTON_DPAD_UP, false);
        assert_eq!(posted(&cpu), [(0x100, 0x26), (0x101, 0x26)]);
        // A window open (mode 2): Page Down, and the release is Page Down too.
        cpu.host.messages.clear();
        cpu.w32(WINDOW_MODE, 2);
        set_button(&mut cpu, BUTTON_DPAD_DOWN, true);
        set_button(&mut cpu, BUTTON_DPAD_DOWN, false);
        assert_eq!(posted(&cpu), [(0x100, 0x22), (0x101, 0x22)]);
        // Left and right send nothing, in either mode.
        cpu.host.messages.clear();
        for mode in [1, 2] {
            cpu.w32(WINDOW_MODE, mode);
            for button in [13, 14] {
                set_button(&mut cpu, button, true);
                set_button(&mut cpu, button, false);
            }
        }
        assert!(posted(&cpu).is_empty());
    }

    /// A key held while the window closes is released as the key that went down, so the game
    /// is never left with Page Up held (which would walk diagonally).
    #[test]
    fn a_dpad_release_lifts_the_key_that_went_down_even_if_the_window_closed() {
        let mut cpu = crate::cpu::test_cpu();
        cpu.w32(WINDOW_MODE, 2);
        set_button(&mut cpu, BUTTON_DPAD_UP, true);
        cpu.w32(WINDOW_MODE, 1);
        set_button(&mut cpu, BUTTON_DPAD_UP, false);
        assert_eq!(posted(&cpu), [(0x100, 0x21), (0x101, 0x21)]);
        // And the other way round: down in the open, up when a window has opened.
        cpu.host.messages.clear();
        set_button(&mut cpu, BUTTON_DPAD_UP, true);
        cpu.w32(WINDOW_MODE, 2);
        set_button(&mut cpu, BUTTON_DPAD_UP, false);
        assert_eq!(posted(&cpu), [(0x100, 0x26), (0x101, 0x26)]);
        // A release with no press before it sends nothing.
        cpu.host.messages.clear();
        set_button(&mut cpu, BUTTON_DPAD_DOWN, false);
        assert!(posted(&cpu).is_empty());
    }

    /// A save file's start as the game writes it: dates, then the name and zeros.
    fn save_file(name: &str) -> Vec<u8> {
        let mut bytes = b"9906041206N69906041206".to_vec();
        bytes.extend_from_slice(name.as_bytes());
        bytes.resize(96, 0);
        bytes
    }

    #[test]
    fn the_name_is_read_from_a_save_file() {
        assert_eq!(name_in_save(&save_file("2")), Some("2"));
        assert_eq!(name_in_save(&save_file("Save 1137")), Some("Save 1137"));
        assert_eq!(name_in_save(&save_file("")), Some(""));
        assert_eq!(name_in_save(b"short"), None);
    }

    #[test]
    fn the_next_number_follows_the_highest_numbered_save() {
        assert_eq!(next_number([]), 1);
        assert_eq!(next_number(["1", "2"]), 3);
        // Other names don't count, nor do numbers that aren't alone.
        assert_eq!(next_number(["er", "4", "Save 1141", "2"]), 5);
        assert_eq!(next_number(["er", "Save 7"]), 1);
        assert_eq!(next_number(["9", "12", "3"]), 13);
        assert_eq!(next_number([u32::MAX.to_string().as_str()]), u32::MAX);
    }

    #[test]
    fn the_name_continues_the_numbers_of_the_saves_in_the_game_folder() {
        let folder = std::env::temp_dir().join(format!("noir-pad-saves-{}", std::process::id()));
        let saves = folder.join("Save");
        std::fs::create_dir_all(&saves).unwrap();
        std::fs::write(saves.join("SG.1"), save_file("1")).unwrap();
        std::fs::write(saves.join("sg.2"), save_file("2")).unwrap();
        std::fs::write(saves.join("SG.3"), save_file("Save 1141")).unwrap();
        std::fs::write(saves.join("notes.txt"), save_file("40")).unwrap();
        let mut cpu = crate::cpu::test_cpu();
        cpu.host.folder = folder.clone();
        assert_eq!(save_name(&cpu), "3");
        // With no save folder at all, the first save is 1.
        cpu.host.folder = folder.join("none");
        assert_eq!(save_name(&cpu), "1");
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_types_a_name_in_a_text_field_and_then_confirms() {
        let mut cpu = crate::cpu::test_cpu();
        cpu.w32(TEXT_HOOK, 0x43ad70);
        set_button(&mut cpu, BUTTON_SOUTH, true);
        set_button(&mut cpu, BUTTON_SOUTH, false);
        let typed: String = cpu.host.messages.iter().filter(|m| m.0 == 0x102).map(|m| char::from_u32(m.1).unwrap()).collect();
        assert_eq!(typed, save_name(&cpu));
        // Nothing clicked: the text field took the button.
        assert!(!posted(&cpu).iter().any(|m| m.0 == WM_LBUTTONDOWN || m.0 == WM_LBUTTONUP));
        cpu.host.messages.clear();
        set_button(&mut cpu, BUTTON_SOUTH, true);
        set_button(&mut cpu, BUTTON_SOUTH, false);
        // The second press is Enter, with its character.
        assert_eq!(posted(&cpu), [(0x100, 13), (0x102, 13), (0x101, 13)]);
    }

    #[test]
    fn a_clicks_outside_a_text_field_and_the_trigger_clicks_inside_it() {
        let mut cpu = crate::cpu::test_cpu();
        set_button(&mut cpu, BUTTON_SOUTH, true);
        set_button(&mut cpu, BUTTON_SOUTH, false);
        assert_eq!(posted(&cpu).iter().map(|m| m.0).collect::<Vec<_>>(), [WM_LBUTTONDOWN, WM_LBUTTONUP]);
        // In a text field the right trigger still clicks, so the tick can be hit.
        cpu.host.messages.clear();
        cpu.w32(TEXT_HOOK, 0x43ad70);
        set_axis(&mut cpu, AXIS_RIGHT_TRIGGER, 1.0);
        set_axis(&mut cpu, AXIS_RIGHT_TRIGGER, 0.0);
        assert_eq!(posted(&cpu).iter().map(|m| m.0).collect::<Vec<_>>(), [WM_LBUTTONDOWN, WM_LBUTTONUP]);
    }

    #[test]
    fn a_new_text_field_gets_a_new_name() {
        let mut cpu = crate::cpu::test_cpu();
        cpu.w32(TEXT_HOOK, 0x43ad70);
        set_button(&mut cpu, BUTTON_SOUTH, true);
        set_button(&mut cpu, BUTTON_SOUTH, false);
        // The field closes; a click elsewhere resets, and the next field is typed in again.
        cpu.w32(TEXT_HOOK, 0);
        set_button(&mut cpu, BUTTON_SOUTH, true);
        set_button(&mut cpu, BUTTON_SOUTH, false);
        cpu.w32(TEXT_HOOK, 0x43ad70);
        cpu.host.messages.clear();
        set_button(&mut cpu, BUTTON_SOUTH, true);
        set_button(&mut cpu, BUTTON_SOUTH, false);
        assert_eq!(cpu.host.messages.iter().filter(|m| m.0 == 0x102).count(), save_name(&cpu).len());
    }
}
