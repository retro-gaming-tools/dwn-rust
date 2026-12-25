//! The launcher from a picked file to the folder that runs: a disc image stays the choice
//! that's saved (user, 2026-12-04). Extreme Assault's copy has the same kind of tests. The
//! discs are made here and hold no game data.

use super::*;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const FILES: &[(&str, &str)] = &[("GAME.EXE", "the program"), ("ENGINE.DLL", "the engine")];

struct Player {
    game: Game,
    root: PathBuf,
    beside: PathBuf,
    /// Saving and loading the settings writes and sets the global hotkey list.
    _list: std::sync::MutexGuard<'static, ()>,
}

impl Player {
    fn new(test: &str) -> Player {
        let list = hotkeys::list_lock();
        let root = std::env::temp_dir().join(format!("launcher-test-{}-{test}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let beside = root.join("program");
        std::fs::create_dir_all(&beside).unwrap();
        recomp_host::settings::set_program_folder_for_tests(Some(beside.clone()));
        let modules: Vec<loader::Module> = FILES
            .iter()
            .map(|(file, contents)| {
                let sha256: String = Sha256::digest(contents.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect();
                loader::Module { file, base: 0, sha256: Box::leak(sha256.into_boxed_str()), code: "", pointers: "", name: "Test release" }
            })
            .collect();
        let game = Game {
            title: "Test",
            version: "0",
            needs: "a test disc",
            command: "GAME.EXE",
            switches: &[],
            renderers: &[("-g", "Glide"), ("-s", "Software")],
            languages: &[],
            mods: &[],
            checks: &[],
            modules: Box::leak(modules.into_boxed_slice()),
            table: &[],
            icon: &[],
            music: &[],
            registry: &[],
            cd: "",
            theme: "",
        };
        Player { game, root, beside, _list: list }
    }

    /// The three discs of a game in one folder, each a `.bin` with its `.cue`; returns the
    /// folder. The discs hold folders, so their images come from the loader's tests.
    fn three_discs(&self) -> PathBuf {
        let list = "M1:GAME.EXE > GAME.EXE\nM1:ENGINE.DLL > ENGINE.DLL\nM1:INSTALL.LST > INSTALL.LST\nF1:CD1\\A > CD1\\A\nF2:CD2\\B > CD1\\B\nF3:CD3\\C > CD1\\C\n";
        let folder = self.root.join("three");
        std::fs::create_dir_all(&folder).unwrap();
        let discs: [&[(&str, &str)]; 3] = [&[FILES[0], FILES[1], ("INSTALL.LST", list), ("CD1/A", "a")], &[("CD2/B", "b")], &[("CD3/C", "c")]];
        for (at, files) in discs.iter().enumerate() {
            let name = format!("DISC_{}", at + 1);
            std::fs::write(folder.join(format!("{name}.bin")), loader::disc_set_tests::iso(files)).unwrap();
            std::fs::write(folder.join(format!("{name}.cue")), format!("FILE \"{name}.bin\" BINARY\n  TRACK 01 MODE1/2048\n    INDEX 01 00:00:00\n")).unwrap();
        }
        folder
    }

    /// A folder with a `.cue` and the ISO 9660 `.bin` it names; returns the `.cue`.
    fn disc(&self, name: &str, files: &[(&str, &str)]) -> PathBuf {
        const SECTOR: usize = 2048;
        fn record(name: &[u8], sector: usize, size: usize, flags: u8) -> Vec<u8> {
            let mut record = vec![0u8; (33 + name.len() + 1) & !1];
            record[0] = record.len() as u8;
            record[2..6].copy_from_slice(&(sector as u32).to_le_bytes());
            record[10..14].copy_from_slice(&(size as u32).to_le_bytes());
            record[25] = flags;
            record[32] = name.len() as u8;
            record[33..33 + name.len()].copy_from_slice(name);
            record
        }
        let mut image = vec![0u8; (19 + files.len()) * SECTOR];
        image[16 * SECTOR + 1..16 * SECTOR + 6].copy_from_slice(b"CD001");
        let top = record(&[0], 18, SECTOR, 2);
        image[16 * SECTOR + 156..16 * SECTOR + 156 + top.len()].copy_from_slice(&top);
        let mut at = 18 * SECTOR;
        for (number, (file, contents)) in files.iter().enumerate() {
            let entry = record(format!("{file};1").as_bytes(), 19 + number, contents.len(), 0);
            image[at..at + entry.len()].copy_from_slice(&entry);
            at += entry.len();
            let data = (19 + number) * SECTOR;
            image[data..data + contents.len()].copy_from_slice(contents.as_bytes());
        }
        let folder = self.root.join(name);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(format!("{name}.bin")), image).unwrap();
        let cue = folder.join(format!("{name}.cue"));
        std::fs::write(&cue, format!("FILE \"{name}.bin\" BINARY\n  TRACK 01 MODE1/2048\n    INDEX 01 00:00:00\n")).unwrap();
        cue
    }

    /// The folder beside the program that this port unpacks into.
    fn own_folder(&self) -> PathBuf {
        self.beside.join(loader::own_folder_name())
    }

    fn folder(&self, path: &Path, files: &[(&str, &str)]) {
        std::fs::create_dir_all(path).unwrap();
        for (file, contents) in files {
            std::fs::write(path.join(file), contents).unwrap();
        }
    }

    fn settings(&self) -> Settings {
        Settings {
            folder: String::new(),
            scale: 3,
            fullscreen: false,
            vsync: true,
            processor: false,
            anisotropy: loader::DEFAULT_ANISOTROPY,
            msaa: 1,
            scaling: crate::host::scaling::DEFAULT,
            vivid: crate::host::scaling::Vivid::Off,
            xdg: false,
            skip_launcher: false,
            switches: Vec::new(),
            renderer: 0,
            language: 0,
            mods: Vec::new(),
        }
    }

    fn pick(&self, settings: &mut Settings, path: &Path) -> bool {
        settings.folder = game_place(&self.game, &path.display().to_string());
        folder_status(&self.game, &settings.folder).1
    }

    /// Start, as the launcher does it and then the loader; returns the folder that runs.
    fn start(&self, settings: &Settings) -> PathBuf {
        prepare_start(&self.game, &settings.folder, &mut |_, _| {}, &mut |_| false).unwrap();
        save(&self.game, settings);
        PathBuf::from(loader::playable_folder(&self.game, &settings.folder, &mut |_, _| {}, &mut |_| false).unwrap())
    }

    fn next_launch(&self) -> Settings {
        let mut settings = self.settings();
        load(&self.game, &mut settings, false);
        settings
    }

    fn saved(&self) -> String {
        std::fs::read_to_string(self.beside.join(settings_file())).unwrap()
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn real(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap()
}

/// A launcher test saves the settings, which writes the hotkey list out, and loads them, which
/// sets the list from the file: that changes the one global list under a hotkey test that is
/// in the middle of its own changes. So a `Player` holds the list's lock while it exists.
#[test]
fn a_launcher_test_waits_for_the_hotkey_list() {
    let released = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (ready, started) = std::sync::mpsc::channel();
    let holder = {
        let released = released.clone();
        std::thread::spawn(move || {
            let _list = hotkeys::list_lock();
            ready.send(()).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(300));
            released.store(true, std::sync::atomic::Ordering::SeqCst);
        })
    };
    started.recv().unwrap();
    let _player = Player::new("waits");
    assert!(released.load(std::sync::atomic::Ordering::SeqCst), "the Player didn't wait for the hotkey list");
    holder.join().unwrap();
}

#[test]
fn the_image_path_is_saved_and_used_next_launch() {
    let player = Player::new("saved");
    let image = player.disc("disc", FILES);
    let mut settings = player.settings();
    assert!(player.pick(&mut settings, &image));
    // Not unpacked yet: a start that skips the launcher would have nothing to show it.
    assert!(!loader::prepared(&player.game, &settings.folder));
    let runs = player.start(&settings);
    assert_eq!(runs, player.own_folder());

    let again = player.next_launch();
    assert_eq!(Path::new(&again.folder), real(&image));
    assert!(loader::prepared(&player.game, &again.folder));
    std::fs::write(runs.join("SAVE"), "progress").unwrap();
    assert_eq!(player.start(&again), runs);
    assert_eq!(std::fs::read_to_string(runs.join("SAVE")).unwrap(), "progress");
}

#[test]
fn vsync_turned_off_in_the_game_is_used_next_launch() {
    let player = Player::new("vsync");
    let image = player.disc("disc", FILES);
    let mut settings = player.settings();
    assert!(player.pick(&mut settings, &image));
    player.start(&settings);
    assert!(player.saved().contains("vsync=1\n"));
    assert!(player.next_launch().vsync);
    // As the VSync hotkey keeps it (`save_setting`), with the other choices left alone.
    let kept = with_setting(&player.saved(), "vsync", "0");
    std::fs::write(player.beside.join(settings_file()), &kept).unwrap();
    let again = player.next_launch();
    assert!(!again.vsync);
    assert_eq!(again.folder, player.next_launch().folder);
    assert_eq!(kept.matches("vsync=").count(), player.saved().matches("vsync=").count());
    player.start(&again);
    assert!(player.saved().contains("vsync=0\n"));
}

#[test]
fn every_way_of_picking_is_what_gets_saved() {
    let player = Player::new("picking");
    let cue = player.disc("disc", FILES);
    let installed = player.root.join("installed");
    player.folder(&installed, FILES);
    let cases = [
        (cue.clone(), cue.clone()),                               // the sheet
        (cue.with_extension("bin"), cue.with_extension("bin")),   // the image
        (cue.parent().unwrap().to_path_buf(), cue.clone()),       // a folder holding only an image
        (installed.join("GAME.EXE"), installed.clone()),          // a file of the game
        (installed.clone(), installed.clone()),                   // the game's folder
    ];
    for (picked, chosen) in cases {
        let mut settings = player.settings();
        assert!(player.pick(&mut settings, &picked), "{}", picked.display());
        assert_eq!(Path::new(&settings.folder), chosen);
        player.start(&settings);
        assert_eq!(Path::new(&player.next_launch().folder), real(&chosen));
    }
}

#[test]
fn any_of_the_three_discs_images_or_their_folder_installs_the_whole_game() {
    let player = Player::new("three-discs");
    let folder = player.three_discs();
    for picked in [folder.clone(), folder.join("DISC_1.bin"), folder.join("DISC_1.cue"), folder.join("DISC_3.bin")] {
        let mut settings = player.settings();
        assert!(player.pick(&mut settings, &picked), "{}", picked.display());
        assert_eq!(Path::new(&settings.folder), folder);
        assert!(folder_status(&player.game, &settings.folder).0.contains("3 disc images"));
        let runs = player.start(&settings);
        assert_eq!(std::fs::read_to_string(runs.join("cd1/c")).unwrap(), "c");
        assert_eq!(Path::new(&player.next_launch().folder), real(&folder));
        std::fs::remove_dir_all(runs).unwrap();
    }
    // As 0.6-beta saved a picked image: it now means the folder too.
    std::fs::write(player.beside.join(settings_file()), format!("{SETTINGS_HEADER}folder={}\n", folder.join("DISC_1.bin").display())).unwrap();
    assert_eq!(Path::new(&player.next_launch().folder), folder);
}

#[test]
fn one_disc_without_the_others_is_a_problem_with_what_to_do() {
    let player = Player::new("one-disc");
    let folder = player.three_discs();
    for name in ["DISC_2.bin", "DISC_2.cue", "DISC_3.bin", "DISC_3.cue"] {
        std::fs::remove_file(folder.join(name)).unwrap();
    }
    for picked in [folder.join("DISC_1.bin"), folder.clone()] {
        let mut settings = player.settings();
        assert!(!player.pick(&mut settings, &picked), "{}", picked.display());
        assert!(problem_text(&player.game, &settings.folder).unwrap().contains("images of all its discs into one folder"));
        assert!(prepare_start(&player.game, &settings.folder, &mut |_, _| {}, &mut |_| false).is_err());
    }
    assert!(!player.own_folder().exists());
}

#[test]
fn a_deleted_image_leaves_its_copy_running() {
    let player = Player::new("deleted");
    let image = player.disc("disc", FILES);
    let mut settings = player.settings();
    player.pick(&mut settings, &image);
    let runs = player.start(&settings);
    let again = player.next_launch();
    std::fs::remove_dir_all(image.parent().unwrap()).unwrap();

    assert_eq!(folder_status(&player.game, &again.folder), ("Not there: using its copy".to_string(), true));
    assert_eq!(problem_text(&player.game, &again.folder), None);
    assert!(loader::prepared(&player.game, &again.folder));
    assert_eq!(player.start(&again), runs);
    // The choice stays, for when the image is back.
    assert!(player.saved().contains(&format!("folder={}\n", again.folder)));
}

#[test]
fn a_deleted_image_that_was_never_unpacked_is_a_problem() {
    let player = Player::new("never");
    let gone = player.root.join("disc.cue").display().to_string();
    assert!(!folder_status(&player.game, &gone).1);
    assert!(!loader::prepared(&player.game, &gone));
    assert!(!player.own_folder().exists());
}

#[test]
fn nothing_chosen_takes_no_copy() {
    let player = Player::new("nothing");
    player.folder(&player.own_folder(), FILES);
    assert_eq!(loader::stand_in(&player.game, ""), None);
    assert_eq!(loader::files_of(&player.game, ""), "");
}

#[test]
fn a_discs_files_are_its_copy_once_made() {
    let player = Player::new("files");
    let image = player.disc("disc", FILES).display().to_string();
    assert_eq!(loader::files_of(&player.game, &image), image);
    // A disc that holds the game in a folder.
    let inside = player.own_folder().join("GAME");
    player.folder(&inside, FILES);
    assert_eq!(Path::new(&loader::files_of(&player.game, &image)), inside);
    // A game folder that can be written to is its own.
    let installed = player.root.join("installed");
    player.folder(&installed, FILES);
    assert_eq!(Path::new(&loader::files_of(&player.game, &installed.display().to_string())), installed);
}

#[test]
fn an_image_of_something_else_is_refused() {
    let player = Player::new("other-disc");
    let mut settings = player.settings();
    assert!(!player.pick(&mut settings, &player.disc("other", &[("OTHER.EXE", "other")])));
    assert_eq!(prepare_start(&player.game, &settings.folder, &mut |_, _| {}, &mut |_| false).unwrap_err().0, message::UNPACK_FAILED);
    assert!(!player.own_folder().exists());
}

#[test]
fn a_saved_cpu_drawing_no_longer_counts() {
    let player = Player::new("drawing");
    let installed = player.root.join("installed");
    player.folder(&installed, FILES);
    // As 0.6-beta and 0.61-beta saved the launcher's row "3D drawn by".
    let text = format!("{SETTINGS_HEADER}folder={}\nscale=5\ndrawing=processor\n", installed.display());
    std::fs::write(player.beside.join(settings_file()), text).unwrap();
    let settings = player.next_launch();
    assert_eq!((settings.scale, settings.processor), (5, false));
    save(&player.game, &settings);
    assert!(!player.saved().contains("drawing="));
}
