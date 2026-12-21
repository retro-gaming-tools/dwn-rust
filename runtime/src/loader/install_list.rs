//! The installer's file list, `INSTALL.LST` on disc 1: which file of which disc goes where for
//! each install type. The port reads it to build the full install from a folder of the game's
//! disc images, as the installer would (a made-up list in the tests, no game data).
//!
//! A line is `<type><disc>:<from> > <to>`, with the type `M` (every install has it), `T`
//! (typical and full) or `F` (full only), such as `F2:CD2\TITLE.SCN > CD1\TITLE.SCN`. The lines
//! before the first one give the three installs' sizes (`1266454528 FULL`).

/// One file the installer copies.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Item {
    pub(super) kind: char,
    pub(super) disc: u32,
    /// Where it is on the disc, and where it goes in the install: lower case with `/`, since
    /// Windows doesn't tell cases apart and the disc's names are matched without regard to it.
    pub(super) from: String,
    pub(super) to: String,
}

fn normal(path: &str) -> String {
    path.trim().replace('\\', "/").to_lowercase()
}

/// Every line that names a file, in the list's order (a later copy of a file replaces an
/// earlier one, as the installer's would). Lines that aren't one, such as the sizes, are skipped.
pub(super) fn parse(text: &str) -> Vec<Item> {
    text.lines()
        .filter_map(|line| {
            let (head, paths) = line.trim().split_once(':')?;
            let mut chars = head.chars();
            let kind = chars.next().filter(|kind| matches!(kind, 'M' | 'T' | 'F'))?;
            let disc = chars.as_str().parse().ok()?;
            let (from, to) = paths.split_once(" > ")?;
            Some(Item { kind, disc, from: normal(from), to: normal(to) })
        })
        .collect()
}

/// The discs the full install reads from, lowest first.
pub(super) fn discs_of(items: &[Item]) -> Vec<u32> {
    let mut discs: Vec<u32> = items.iter().map(|item| item.disc).collect();
    discs.sort_unstable();
    discs.dedup();
    discs
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = "1000 FULL\n400 TYPICAL\n300 MINIMAL\nM1:GAME.EXE > GAME.EXE\nF1:CD1\\SCENE.SCN > CD1\\SCENE.SCN\nF2:CD2\\Movie.BMV > CD2\\Movie.BMV\nF2:CD2\\TITLE.SCN > CD1\\TITLE.SCN\nT3:CD3\\SPEECH.SMP > CD1\\SPEECH.SMP\n";

    #[test]
    fn the_lists_files_are_read_in_order_with_the_sizes_skipped() {
        let items = parse(LIST);
        assert_eq!(items.len(), 5);
        assert_eq!(items[0], Item { kind: 'M', disc: 1, from: "game.exe".into(), to: "game.exe".into() });
        // Backslashes and case are normalised; a file can land in another folder.
        assert_eq!(items[3], Item { kind: 'F', disc: 2, from: "cd2/title.scn".into(), to: "cd1/title.scn".into() });
        assert_eq!(items[2].from, "cd2/movie.bmv");
    }

    #[test]
    fn the_discs_are_listed_once_and_in_order() {
        assert_eq!(discs_of(&parse(LIST)), vec![1, 2, 3]);
        assert_eq!(discs_of(&parse("F3:A > B\nF1:C > D\nF3:E > F")), vec![1, 3]);
    }

    #[test]
    fn lines_that_aren_t_files_are_skipped() {
        assert!(parse("").is_empty());
        // No disc number, an unknown type, no arrow, a path with a colon-less head.
        assert!(parse("M:A > B\nX1:A > B\nF1:A B\nnothing").is_empty());
        assert_eq!(parse("  F1:A > B  \r\n").len(), 1);
    }
}
