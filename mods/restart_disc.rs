//! Restart Game goes back to disc 1, `tin3_dxd.exe` 0x44f290 (the game's restart, called
//! from its main loop). After a save from disc 2 or 3 the game stayed on that disc, and New
//! Game then asked for disc 1 through a scene, `alfredo.scn`, that only the original disc 1
//! has: no installer copies it, so the game ended with "Cannot find the file alfredo.scn!".
//! On disc 1 New Game doesn't need that scene, as right after the program's start.
//!
//! The change itself is the game's own: its request for a disc and the check in its main
//! loop, which enters the disc's folder and opens the speech and text files there.

use crate::code::*;
use recomp_runtime::{host, Cpu};

/// The game's disc change (see "Disc change" in `docs/original-engine.md`).
struct Disc;

impl Disc {
    const FIRST: u8 = b'1';
    /// The digit of the disc the game is on.
    const CURRENT: u32 = 0x5b_9e54;
    /// The digit of the disc asked for.
    const WANTED: u32 = 0x5b_9c18;
    /// When the game last tried to enter the disc's folder, in milliseconds. It waits 750
    /// between two tries.
    const LAST_TRY: u32 = 0x5b_9b10;
    /// Makes the disc asked for the current one, and has the main loop enter it.
    const CHANGE: u32 = 0x44_02f8;
    /// The main loop's try to enter it.
    const TRY_TO_ENTER: u32 = 0x44_01c4;

    fn change_to(cpu: &mut Cpu, digit: u8) {
        cpu.w8(Self::WANTED, digit);
        host::call_guest(cpu, Self::CHANGE, &[]);
        cpu.w32(Self::LAST_TRY, 0);
        host::call_guest(cpu, Self::TRY_TO_ENTER, &[]);
    }
}

/// The game's restart (no arguments, no result).
pub fn f_0044f290(cpu: &mut Cpu) {
    o_0044f290(cpu);
    if cpu.r8(Disc::CURRENT) != Disc::FIRST {
        Disc::change_to(cpu, Disc::FIRST);
    }
}
