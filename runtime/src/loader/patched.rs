//! The game's program with a CD patch on it, as in copies shared as an installed game.
//!
//! Such a file is the supported program with a few bytes changed: the CD check switched off,
//! and values that a program saved while it ran left in its data. The port puts the original
//! bytes back in memory (the player's file stays as it is), and takes the result only when its
//! SHA-256 is that of the program on the French disc 1. So any mix of these patches works, and
//! nothing else passes. Found 2026-12-25 with GitHub #1's copy (`development.md`).

use sha2::{Digest, Sha256};

/// A place the patches change: its offset in the file, and the bytes the program has there.
type Spot = (usize, &'static [u8]);

struct Program {
    size: usize,
    sha256: &'static str,
    spots: &'static [Spot],
}

/// The program of the French disc 1 (`RELEASED_PROGRAMS`), and what differs from it in: the
/// copy of GitHub #1 (`f5a56e81...`), and this program and the 1999 one with CheckSum_Bad's
/// patch (`99af232a...` and `0c16d1aa...`).
const NOIR: Program = Program {
    size: 560_160,
    sha256: super::RELEASED_PROGRAMS[0],
    spots: &[
        // Left by SafeDisc in the header of the program taken out of it.
        (0x5d4, &[0; 18]),
        (0x5f4, &[0; 5]),
        // The search for the CD drive (0x44054e, 0x440584, 0x44058d, 0x4405a1).
        (0x3fb4e, &[0x0f, 0x85, 0xa5, 0x02, 0x00, 0x00]),
        (0x3fb84, &[0x57, 0xe8]),
        (0x3fb8d, &[0x75, 0x08]),
        (0x3fba1, &[0x7e, 0xd9]),
        // Data a running program had changed when it was saved to a file.
        (0x64264, &[0; 6]),
        (0x64270, &[0]),
        (0x7df68, &[0; 7]),
        (0x7df84, &[0; 4]),
        (0x7f0f0, &[0]),
        // The names of the disc's folders and of the game's.
        (0x79291, b"CDn"),
        (0x7934f, b"C:\\Discworld Noir"),
    ],
};

/// The program without its patches, if that's what this file is.
pub(super) fn original(data: &[u8]) -> Option<Vec<u8>> {
    restored(data, &NOIR)
}

fn restored(data: &[u8], program: &Program) -> Option<Vec<u8>> {
    if data.len() != program.size {
        return None;
    }
    let mut file = data.to_vec();
    for (at, bytes) in program.spots {
        file.get_mut(*at..at + bytes.len())?.copy_from_slice(bytes);
    }
    let found: String = Sha256::digest(&file).iter().map(|byte| format!("{byte:02x}")).collect();
    (found == program.sha256).then_some(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up program of 64 bytes, each byte its own place.
    fn made_up() -> (Vec<u8>, Program) {
        let file: Vec<u8> = (0..64).collect();
        let sha256: String = Sha256::digest(&file).iter().map(|byte| format!("{byte:02x}")).collect();
        (file, Program { size: 64, sha256: Box::leak(sha256.into_boxed_str()), spots: &[(8, &[8, 9, 10]), (40, &[40])] })
    }

    #[test]
    fn any_mix_of_the_known_patches_is_taken_off() {
        let (file, program) = made_up();
        let mut one = file.clone();
        one[9] = 0x90;
        let mut both = one.clone();
        both[40] = 0;
        for patched in [&file, &one, &both] {
            assert_eq!(restored(patched, &program).as_ref(), Some(&file));
        }
    }

    #[test]
    fn a_program_changed_anywhere_else_is_not_taken() {
        let (file, program) = made_up();
        let mut other = file.clone();
        other[9] = 0x90;
        other[20] = 0;
        assert_eq!(restored(&other, &program), None);
        assert_eq!(restored(&file[..63], &program), None);
        assert_eq!(restored(&[], &program), None);
    }

    #[test]
    fn the_known_places_are_in_the_file_and_apart() {
        let mut spots: Vec<(usize, usize)> = NOIR.spots.iter().map(|(at, bytes)| (*at, at + bytes.len())).collect();
        spots.sort_unstable();
        assert!(spots.windows(2).all(|pair| pair[0].1 <= pair[1].0));
        assert!(spots.last().is_some_and(|(_, end)| *end <= NOIR.size));
    }
}
