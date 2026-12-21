//! A folder of the game's disc images becomes the game folder as the game's installer would
//! make it, from disc 1's file list. The discs are made here and hold no game data.

use super::*;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const SECTOR: usize = 2048;

const PROGRAM: &str = "the program";
const ENGINE: &str = "the engine";

/// Disc 1's list: the program and DLL at the top, a scene, and from the other discs a scene
/// that goes beside it, a movie that stays in its own folder, and the speech.
const LIST: &str = "100 FULL\nM1:TIN3_DXD.EXE > TIN3_DXD.EXE\nM1:CW3220.DLL > CW3220.DLL\nM1:INSTALL.LST > INSTALL.LST\nF1:CD1\\SCENE.SCN > CD1\\SCENE.SCN\nF2:CD2\\TITLE.SCN > CD1\\TITLE.SCN\nF2:CD2\\MOVIE.BMV > CD2\\MOVIE.BMV\nM3:CD3\\SPEECH.SMP > CD1\\SPEECH.SMP\n";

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

/// An ISO 9660 image of these files, each at the top or in one folder (`CD1/NAME`).
fn iso(files: &[(&str, &str)]) -> Vec<u8> {
    let mut folders: Vec<&str> = Vec::new();
    for (path, _) in files {
        if let Some((folder, _)) = path.split_once('/') {
            if !folders.contains(&folder) {
                folders.push(folder);
            }
        }
    }
    // Sector 16 is the descriptor, 18 the top folder, then one sector per folder, then the data.
    let first_data = 19 + folders.len();
    let mut image = vec![0u8; (first_data + files.len()) * SECTOR];
    image[16 * SECTOR + 1..16 * SECTOR + 6].copy_from_slice(b"CD001");
    let top = record(&[0], 18, SECTOR, 2);
    image[16 * SECTOR + 156..16 * SECTOR + 156 + top.len()].copy_from_slice(&top);
    let mut root = Vec::new();
    let mut inside: Vec<Vec<u8>> = vec![Vec::new(); folders.len()];
    for (number, (path, contents)) in files.iter().enumerate() {
        let sector = first_data + number;
        image[sector * SECTOR..sector * SECTOR + contents.len()].copy_from_slice(contents.as_bytes());
        match path.split_once('/') {
            Some((folder, name)) => {
                let at = folders.iter().position(|known| *known == folder).unwrap();
                inside[at].extend(record(format!("{name};1").as_bytes(), sector, contents.len(), 0));
            }
            None => root.extend(record(format!("{path};1").as_bytes(), sector, contents.len(), 0)),
        }
    }
    for (number, folder) in folders.iter().enumerate() {
        root.extend(record(folder.as_bytes(), 19 + number, SECTOR, 2));
        let at = (19 + number) * SECTOR;
        image[at..at + inside[number].len()].copy_from_slice(&inside[number]);
    }
    image[18 * SECTOR..18 * SECTOR + root.len()].copy_from_slice(&root);
    image
}

fn hash(text: &str) -> &'static str {
    let found: String = Sha256::digest(text.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect();
    Box::leak(found.into_boxed_str())
}

fn game() -> Game {
    let modules: Vec<Module> = [("tin3_dxd.exe", PROGRAM), ("cw3220.dll", ENGINE)].iter().map(|(file, contents)| Module { file, base: 0, sha256: hash(contents), code: "", pointers: "", name: "" }).collect();
    Game {
        title: "Test Game",
        version: "0",
        needs: "a test disc",
        command: "",
        switches: &[],
        renderers: &[],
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
    }
}

struct Lab {
    root: PathBuf,
    images: PathBuf,
    beside: PathBuf,
}

impl Lab {
    fn new(test: &str) -> Lab {
        let root = std::env::temp_dir().join(format!("disc-set-test-{}-{test}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let images = root.join("images");
        let beside = root.join("program");
        std::fs::create_dir_all(&images).unwrap();
        std::fs::create_dir_all(&beside).unwrap();
        recomp_host::settings::set_program_folder_for_tests(Some(beside.clone()));
        Lab { root, images, beside }
    }

    fn disc(&self, name: &str, files: &[(&str, &str)]) {
        std::fs::write(self.images.join(name), iso(files)).unwrap();
    }

    fn disc_1(&self, program: &str) {
        self.disc("DISC_1.iso", &[("TIN3_DXD.EXE", program), ("CW3220.DLL", ENGINE), ("INSTALL.LST", LIST), ("CD1/SCENE.SCN", "scene one")]);
    }

    fn disc_2(&self) {
        self.disc("DISC_2.iso", &[("CD2/TITLE.SCN", "title two"), ("CD2/MOVIE.BMV", "movie two")]);
    }

    fn disc_3(&self) {
        self.disc("DISC_3.iso", &[("CD3/SPEECH.SMP", "speech three")]);
    }

    fn installed(&self) -> PathBuf {
        self.beside.join(own_folder_name())
    }

    fn read(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(self.installed().join(path)).ok()
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
fn a_folder_of_all_the_discs_is_installed_as_the_list_says() {
    let lab = Lab::new("all");
    lab.disc_1(PROGRAM);
    lab.disc_2();
    lab.disc_3();
    let game = game();
    assert_eq!(check_set(&game, &lab.images), Ok(3));
    let mut last = (0, 0);
    let installed = install_images(&game, &lab.images, &mut |written, total| last = (written, total)).unwrap();
    assert_eq!(PathBuf::from(&installed), lab.installed());
    // Disc 2's scene lands beside disc 1's, its movie stays in its folder, disc 3's speech
    // goes to the first folder, and the program and the list are at the top.
    assert_eq!(lab.read("cd1/scene.scn").as_deref(), Some("scene one"));
    assert_eq!(lab.read("cd1/title.scn").as_deref(), Some("title two"));
    assert_eq!(lab.read("cd2/movie.bmv").as_deref(), Some("movie two"));
    assert_eq!(lab.read("cd1/speech.smp").as_deref(), Some("speech three"));
    assert_eq!(lab.read("tin3_dxd.exe").as_deref(), Some(PROGRAM));
    assert_eq!(lab.read("cw3220.dll").as_deref(), Some(ENGINE));
    assert!(lab.read("install.lst").is_some());
    assert!(last.0 > 0 && last.0 == last.1, "the progress ends at the total: {last:?}");
    assert!(!lab.beside.join(format!("{}.installing", own_folder_name())).exists(), "no half-done folder is left");
    assert_eq!(check_files(&game, &installed), Ok(()));
    // Once made, it stays: a second start installs nothing again.
    std::fs::write(lab.installed().join("cd1/scene.scn"), "a save game's neighbour").unwrap();
    assert_eq!(install_images(&game, &lab.images, &mut |_, _| {}), Ok(installed));
    assert_eq!(lab.read("cd1/scene.scn").as_deref(), Some("a save game's neighbour"));
}

#[test]
fn a_missing_disc_is_named_and_nothing_is_installed() {
    let lab = Lab::new("missing");
    lab.disc_1(PROGRAM);
    lab.disc_2();
    let game = game();
    let problem = check_set(&game, &lab.images).unwrap_err();
    assert!(problem.contains("Disc 3 is missing"), "{problem}");
    assert!(install_images(&game, &lab.images, &mut |_, _| {}).is_err());
    assert!(!lab.installed().exists());
    // Nothing from disc 1 either: no disc 1 at all.
    std::fs::remove_file(lab.images.join("DISC_1.iso")).unwrap();
    lab.disc_3();
    let problem = check_set(&game, &lab.images).unwrap_err();
    assert!(problem.contains("Disc 1 is missing"), "{problem}");
}

#[test]
fn a_program_this_port_doesnt_take_is_refused_before_anything_is_copied() {
    let lab = Lab::new("program");
    lab.disc_1("another program");
    lab.disc_2();
    lab.disc_3();
    let game = game();
    let problem = check_set(&game, &lab.images).unwrap_err();
    assert!(problem.contains("different version"), "{problem}");
    assert!(install_images(&game, &lab.images, &mut |_, _| {}).is_err());
    assert!(!lab.installed().exists());
}

#[test]
fn a_file_the_list_names_but_a_disc_lacks_stops_the_install_without_a_game_folder() {
    let lab = Lab::new("lacks");
    lab.disc_1(PROGRAM);
    lab.disc("DISC_2.iso", &[("CD2/TITLE.SCN", "title two")]);
    lab.disc_3();
    let problem = install_images(&game(), &lab.images, &mut |_, _| {}).unwrap_err();
    assert!(problem.contains("cd2/movie.bmv isn't on disc 2"), "{problem}");
    assert!(!lab.installed().exists(), "a half-done install is never taken for the game folder");
}

#[test]
fn only_a_folder_without_the_game_and_with_images_is_a_set() {
    let lab = Lab::new("kinds");
    let game = game();
    assert!(disc_set(&game, &lab.images).is_none(), "an empty folder");
    lab.disc_1(PROGRAM);
    assert!(disc_set(&game, &lab.images).is_none(), "one image stands for itself (`image_in`)");
    lab.disc_2();
    assert_eq!(disc_set(&game, &lab.images).map(|discs| discs.iter().map(|(number, _)| *number).collect::<Vec<_>>()), Some(vec![1, 2]));
    // The game's own files in the folder make it a game folder, whatever else is there.
    std::fs::write(lab.images.join("TIN3_DXD.EXE"), PROGRAM).unwrap();
    std::fs::write(lab.images.join("CW3220.DLL"), ENGINE).unwrap();
    assert!(disc_set(&game, &lab.images).is_none());
    let _: &Path = &lab.root;
}

#[test]
fn added_files_dont_make_a_folder_of_images_or_an_empty_one_a_game_folder() {
    let lab = Lab::new("added");
    lab.disc_1("a loader");
    lab.disc_2();
    lab.disc_3();
    let game = game();
    // The player's added program and DLL (the launcher's row), which stand in for the disc's
    // loader: they make the discs usable, and they don't make any folder a game.
    let added = added_folder();
    std::fs::create_dir_all(&added).unwrap();
    std::fs::write(added.join("tin3_dxd.exe"), PROGRAM).unwrap();
    std::fs::write(added.join("cw3220.dll"), ENGINE).unwrap();
    let empty = lab.root.join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let in_empty = check_files(&game, &empty.display().to_string());
    assert!(in_empty.is_err(), "an empty folder isn't a game folder, whatever was added");
    assert!(check_files(&game, &lab.images.display().to_string()).is_err(), "nor is a folder of images");
    assert!(disc_set(&game, &lab.images).is_some());
    // The disc's loader isn't the game's, so the added program is used for it, and the folder
    // that results is the game's.
    assert_eq!(check_set(&game, &lab.images), Ok(3));
    let installed = install_images(&game, &lab.images, &mut |_, _| {}).unwrap();
    assert_eq!(check_files(&game, &installed), Ok(()));
}

#[test]
fn a_zip_of_the_release_is_added_from_the_folder_in_it_that_holds_the_program() {
    let lab = Lab::new("zip");
    // The zip holds `tca/tin3_dxd.exe` and `tca/cw3220.dll`: a folder of its own.
    let module = |file: &'static str, contents: &str| Module { file, base: 0, sha256: hash(contents), code: "", pointers: "", name: "" };
    let modules: &'static [Module] = Box::leak(vec![module("tin3_dxd.exe", &"program ".repeat(30)), module("cw3220.dll", "library")].into_boxed_slice());
    let template = game();
    let game = Game { modules, ..template };
    let zip = lab.root.join("release.zip");
    std::fs::write(&zip, archive::tests::ZIP).unwrap();
    let kept = lab.root.join("kept");
    let added = add_program_from_archive(&game, &zip, &kept);
    let program = std::fs::read(kept.join("tin3_dxd.exe")).ok();
    let library = std::fs::read(kept.join("cw3220.dll")).ok();
    let work_left = lab.root.join("kept.unpacking").exists();
    assert_eq!(added, Ok(()));
    assert_eq!(program, Some(b"program ".repeat(30)));
    assert_eq!(library, Some(b"library".to_vec()));
    assert!(!work_left, "the unpacked copy is deleted again");
    // The same through the launcher's entry point, which tells an archive by its first bytes
    // (renamed, it still counts).
    let renamed = lab.root.join("release.dat");
    std::fs::rename(&zip, &renamed).unwrap();
    assert_eq!(archive::kind_of(&renamed), Some(archive::Kind::Zip));
    // A zip with no program in it is refused with nothing kept.
    let modules: &'static [Module] = Box::leak(vec![module("other.exe", "x")].into_boxed_slice());
    let other = Game { modules, ..template };
    let kept_again = lab.root.join("kept-again");
    let problem = add_program_from_archive(&other, &renamed, &kept_again).unwrap_err();
    assert!(problem.contains("has no other.exe"), "{problem}");
    assert!(!kept_again.exists() && !lab.root.join("kept-again.unpacking").exists());
    // A name leading out of the folder is refused.
    let evil = lab.root.join("evil.zip");
    std::fs::write(&evil, archive::tests::ZIP_OUT_OF_THE_FOLDER).unwrap();
    let problem = add_program_from_archive(&game, &evil, &kept_again).unwrap_err();
    assert!(problem.contains("leads out of its folder"), "{problem}");
    assert!(!lab.root.join("evil.txt").exists());
}

#[test]
fn a_folder_of_images_runs_from_a_copy_and_is_prepared_once_installed() {
    let lab = Lab::new("prepared");
    lab.disc_1(PROGRAM);
    lab.disc_2();
    lab.disc_3();
    let game = game();
    let chosen = lab.images.display().to_string();
    assert!(!prepared(&game, &chosen));
    let installed = playable_folder(&game, &chosen, &mut |_, _| {}, &mut |_| false).unwrap();
    assert!(prepared(&game, &chosen));
    assert_eq!(files_of(&game, &chosen), installed);
}

// The discs of a drive: images stand in for the drives, and "putting a disc in" changes which
// image the drives show.

fn image_number(path: &Path) -> Option<u32> {
    let mut disc = host::disc::Disc::open(path).ok()?;
    disc.use_long_names();
    disc_number(&disc.files())
}

#[test]
fn the_plan_reads_each_disc_once_and_keeps_the_last_copy_of_a_file() {
    let items = install_list::parse("F2:CD2\\A > CD1\\A\nF1:CD1\\A > CD1\\A\nF3:CD3\\B > CD1\\B\nF1:X > X\n");
    let wanted = plan(&items);
    // The file CD1\A is on two discs: the later line, from disc 1, is the one that counts.
    assert_eq!(wanted.iter().map(|item| (item.disc, item.from.as_str())).collect::<Vec<_>>(), vec![(1, "cd1/a"), (1, "x"), (3, "cd3/b")]);
}

#[test]
fn the_other_discs_are_asked_for_in_turn_and_the_game_is_installed_as_from_images() {
    let lab = Lab::new("swap");
    lab.disc_1(PROGRAM);
    lab.disc_2();
    lab.disc_3();
    let game = game();
    let first = lab.images.join("DISC_1.iso");
    // No other drive holds a disc until the player puts one in: each request brings the next.
    let inserted: std::cell::RefCell<Vec<PathBuf>> = std::cell::RefCell::new(Vec::new());
    let mut asked = Vec::new();
    let mut ask = |number: u32| {
        asked.push(number);
        *inserted.borrow_mut() = vec![lab.images.join(format!("DISC_{number}.iso"))];
        true
    };
    let mut last = (0, 0);
    let mut shares = Vec::new();
    let installed = install_from_places(&game, &first, &image_number, &|| inserted.borrow().clone(), &mut |done, total| { shares.push(done); last = (done, total) }, &mut ask).unwrap();
    assert_eq!(asked, vec![2, 3]);
    assert_eq!(PathBuf::from(&installed), lab.installed());
    assert_eq!(lab.read("cd1/scene.scn").as_deref(), Some("scene one"));
    assert_eq!(lab.read("cd1/title.scn").as_deref(), Some("title two"));
    assert_eq!(lab.read("cd2/movie.bmv").as_deref(), Some("movie two"));
    assert_eq!(lab.read("cd1/speech.smp").as_deref(), Some("speech three"));
    assert_eq!(lab.read("tin3_dxd.exe").as_deref(), Some(PROGRAM));
    assert_eq!(check_files(&game, &installed), Ok(()));
    assert!(last.0 > 0 && last.0 == last.1, "the progress ends at the total: {last:?}");
    assert!(shares.windows(2).all(|pair| pair[0] <= pair[1]), "the progress never goes back: {shares:?}");
    assert!(!lab.beside.join(format!("{}.installing", own_folder_name())).exists());
    // Once made, it stays: another start asks for nothing.
    assert_eq!(install_from_places(&game, &first, &image_number, &|| Vec::new(), &mut |_, _| {}, &mut |_| panic!("asked again")), Ok(installed));
}

#[test]
fn a_disc_that_is_already_in_another_drive_is_not_asked_for() {
    let lab = Lab::new("swap-drives");
    lab.disc_1(PROGRAM);
    lab.disc_2();
    lab.disc_3();
    let first = lab.images.join("DISC_1.iso");
    let others = vec![lab.images.join("DISC_3.iso"), lab.images.join("DISC_2.iso")];
    let installed = install_from_places(&game(), &first, &image_number, &|| others.clone(), &mut |_, _| {}, &mut |number| panic!("asked for disc {number}"));
    assert_eq!(installed.map(PathBuf::from), Ok(lab.installed()));
}

#[test]
fn stopping_at_the_request_leaves_no_game_folder() {
    let lab = Lab::new("swap-stop");
    lab.disc_1(PROGRAM);
    lab.disc_2();
    lab.disc_3();
    let first = lab.images.join("DISC_1.iso");
    let mut asked = Vec::new();
    let problem = install_from_places(&game(), &first, &image_number, &|| Vec::new(), &mut |_, _| {}, &mut |number| { asked.push(number); false }).unwrap_err();
    assert_eq!(asked, vec![2]);
    assert!(problem.contains("Disc 2 wasn't put in"), "{problem}");
    assert!(!lab.installed().exists(), "a stopped install is never taken for the game folder");
}

#[test]
fn another_disc_than_the_first_in_the_drive_is_told_to_put_disc_1_in() {
    let lab = Lab::new("swap-second");
    lab.disc_1(PROGRAM);
    lab.disc_2();
    lab.disc_3();
    let second = lab.images.join("DISC_2.iso");
    let problem = read_drive_set(&game(), &second, &image_number).unwrap_err();
    assert!(problem.contains("This is disc 2. Put disc 1 in the drive"), "{problem}");
    // Disc 1 passes, and the list says three discs.
    let (_, needed) = read_drive_set(&game(), &lab.images.join("DISC_1.iso"), &image_number).unwrap();
    assert_eq!(needed, vec![1, 2, 3]);
    // A disc 1 with a program this port doesn't take is refused before any disc is asked for.
    lab.disc_1("another program");
    let problem = read_drive_set(&game(), &lab.images.join("DISC_1.iso"), &image_number).unwrap_err();
    assert!(problem.contains("different version"), "{problem}");
}
