//! Which other releases of a program the translated code fits (a made-up
//! program, no game data).

use super::{add_program_to, added_in_place_of, check_files, find_file_among, find_program_among, fit, fit_code_among, Fit, Game, Module, PROTECTED};
use crate::pe::Image;
use sha2::{Digest, Sha256};

const BASE: u32 = 0x40_0000;
/// Where the file holds its code, data and resources; in memory they're at
/// 0x401000, 0x402000 and 0x403000.
const CODE: usize = 0x400;
const DATA: usize = 0x600;
const RESOURCES: usize = 0x800;
const FUNCTION: u32 = BASE + 0x1000;

fn put(file: &mut [u8], at: usize, value: u32) {
    file[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

/// A Windows program without relocations, with a pointer to its code and a
/// text in its data.
fn program() -> Vec<u8> {
    let mut file = vec![0u8; 0xa00];
    file[..2].copy_from_slice(b"MZ");
    put(&mut file, 0x3c, 0x40);
    file[0x40..0x44].copy_from_slice(b"PE\0\0");
    put(&mut file, 0x44, 0x14c | 3 << 16);
    put(&mut file, 0x54, 224 | 0x102 << 16);
    let optional = 0x58;
    put(&mut file, optional + 16, 0x1000);
    put(&mut file, optional + 28, BASE);
    put(&mut file, optional + 56, 0x4000);
    put(&mut file, optional + 60, 0x400);
    put(&mut file, optional + 96 + 2 * 8, 0x3000);
    put(&mut file, optional + 100 + 2 * 8, 0x200);
    for (index, (rva, at, flags)) in [(0x1000, CODE, 0x6000_0020), (0x2000, DATA, 0xc000_0040), (0x3000, RESOURCES, 0x4000_0040)].into_iter().enumerate() {
        let section = optional + 224 + index * 40;
        put(&mut file, section + 8, 0x200);
        put(&mut file, section + 12, rva);
        put(&mut file, section + 16, 0x200);
        put(&mut file, section + 20, at as u32);
        put(&mut file, section + 36, flags);
    }
    // Borland's names for the sections, as the game's program has them.
    file[0x138..0x13c].copy_from_slice(b"CODE");
    file[0x160..0x164].copy_from_slice(b"DATA");
    file[CODE] = 0xc3;
    put(&mut file, DATA + 8, FUNCTION);
    file[DATA + 0x20..DATA + 0x27].copy_from_slice(b"Welcome");
    file
}

fn hash(file: &[u8]) -> String {
    Sha256::digest(file).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn leaked(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// The module the recompiler would write for this file.
fn translated(file: &[u8]) -> Module {
    let (code, pointers) = Image::parse(file).unwrap().fingerprint();
    Module { file: "GAME.EXE", base: BASE, sha256: leaked(hash(file)), code: leaked(code), pointers: leaked(pointers), name: "" }
}

/// The verdict on the program after a change.
fn changed(change: impl FnOnce(&mut Vec<u8>)) -> Fit {
    let module = translated(&program());
    let mut other = program();
    change(&mut other);
    fit(&module, &other, &hash(&other))
}

#[test]
fn the_translated_release_is_supported_and_a_translation_untested() {
    assert_eq!(changed(|_| {}), Fit::Supported);
    // Another text, another build time in the header.
    assert_eq!(changed(|file| file[DATA + 0x20..DATA + 0x27].copy_from_slice(b"Bonjour")), Fit::Untested);
    assert_eq!(changed(|file| put(file, 0x48, 12345)), Fit::Untested);
    // Resources hold texts whose bytes can look like anything.
    assert_eq!(changed(|file| put(file, RESOURCES + 0x40, FUNCTION + 0x10)), Fit::Untested);
}

#[test]
fn other_code_doesnt_fit() {
    assert_eq!(changed(|file| file[CODE + 1] = 0x90), Fit::Different("its code differs"));
}

#[test]
fn data_naming_other_places_in_the_code_doesnt_fit() {
    let different = Fit::Different("its data names other places in the code");
    assert_eq!(changed(|file| put(file, DATA + 8, FUNCTION + 4)), different);
    assert_eq!(changed(|file| put(file, DATA + 8, 0)), different);
    // At any byte, as the recompiler looks for them.
    assert_eq!(changed(|file| put(file, DATA + 0x41, FUNCTION)), different);
}

#[test]
fn a_program_that_names_its_pointers_is_judged_by_them() {
    let judged = |file: &[u8]| {
        let mut image = Image::parse(file).unwrap();
        image.relocated = vec![BASE + 0x2008];
        image.fingerprint()
    };
    let mut other = program();
    put(&mut other, DATA + 0x40, FUNCTION);
    assert_eq!(judged(&other), judged(&program()));
    put(&mut other, DATA + 8, FUNCTION + 4);
    assert_ne!(judged(&other), judged(&program()));
}

#[test]
fn a_broken_file_doesnt_fit() {
    let unread = Fit::Different("not a program this can read");
    assert_eq!(changed(|file| file.truncate(0x500)), unread);
    assert_eq!(changed(|file| file.truncate(1)), unread);
    assert_eq!(changed(|file| file.fill(0)), unread);
}

const MARKER: &[u8] = b"BoG_ *90.0&!!";

/// What SafeDisc's loader has: the marker text and its own section named in the header.
fn like_the_loader(file: &mut [u8]) {
    file[0x300..0x305].copy_from_slice(b".txt2");
    file[DATA + 0x40..DATA + 0x4d].copy_from_slice(MARKER);
}

/// What the program keeps from the loader it was taken out of: the marker, in its header
/// (the TCA program and Loma's `dn.exe` have it at 0x5d4), but no `.txt2`.
fn like_a_program_taken_out(file: &mut [u8]) {
    file[0x2d4..0x2d4 + MARKER.len()].copy_from_slice(MARKER);
}

#[test]
fn a_safedisc_loader_is_told_apart_from_another_version() {
    // The loader's code isn't the program's, so it doesn't fit; it's said to be SafeDisc's.
    let protected = changed(|file| {
        like_the_loader(file);
        file[CODE + 1] = 0x90;
    });
    assert_eq!(protected, Fit::Different(PROTECTED));
    // Another program that kept the marker (a fixed program such as Loma's `dn.exe`, whose
    // code is patched) is another version, not SafeDisc's loader.
    let patched = changed(|file| {
        like_a_program_taken_out(file);
        file[CODE + 1] = 0x90;
    });
    assert_eq!(patched, Fit::Different("its code differs"));
    // Nothing that fits is called protected, whatever it contains.
    assert_eq!(changed(|file| like_the_loader(file)), Fit::Untested);
    assert_eq!(changed(|file| like_a_program_taken_out(file)), Fit::Untested);
    // The supported release is supported with the marker, as the TCA program is.
    let mut release = program();
    like_a_program_taken_out(&mut release);
    let module = translated(&release);
    assert_eq!(fit(&module, &release, &hash(&release)), Fit::Supported);
}

#[test]
fn a_folder_with_a_safedisc_loader_is_told_what_to_supply() {
    let modules: &'static [Module] = Box::leak(vec![translated(&program())].into_boxed_slice());
    let game = Game {
        title: "Test Game",
        version: "0",
        needs: "the game",
        command: "",
        switches: &[],
        renderers: &[],
        languages: &[],
        mods: &[],
        checks: &[],
        modules,
        table: &[],
        icon: &[],
        music: &[],
        registry: &[],
        cd: "",
        theme: "",
    };
    let folder = std::env::temp_dir().join(format!("recomp-safedisc-test-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut loader = program();
    like_the_loader(&mut loader);
    loader[CODE + 1] = 0x90;
    std::fs::write(folder.join("GAME.EXE"), &loader).unwrap();
    let protected = check_files(&game, folder.to_str().unwrap());
    // Another version of the program, not a loader, even with the marker in its header.
    let mut other = program();
    like_a_program_taken_out(&mut other);
    other[CODE + 1] = 0x90;
    std::fs::write(folder.join("GAME.EXE"), &other).unwrap();
    let different = check_files(&game, folder.to_str().unwrap());
    // The supported program passes.
    std::fs::write(folder.join("GAME.EXE"), program()).unwrap();
    let supported = check_files(&game, folder.to_str().unwrap());
    std::fs::remove_dir_all(&folder).unwrap();

    let problem = protected.unwrap_err();
    assert!(problem.contains("\nProtected with SafeDisc: GAME.EXE\n"), "{problem}");
    assert!(problem.contains("without that protection"), "{problem}");
    assert!(!problem.contains("From a different version"), "{problem}");
    let problem = different.unwrap_err();
    assert!(problem.contains("From a different version: GAME.EXE"), "{problem}");
    assert!(!problem.contains("SafeDisc"), "{problem}");
    assert_eq!(supported, Ok(()));
}

/// A fixed program, such as Loma's `dn.exe`: the code patched in a few places.
fn fixed_program() -> Vec<u8> {
    let mut file = program();
    like_a_program_taken_out(&mut file);
    file[CODE + 1] = 0x90;
    file
}

#[test]
fn a_known_fixed_program_is_supported_though_its_code_differs() {
    let program_module = Module { file: "tin3_dxd.exe", ..translated(&program()) };
    let fixed = fixed_program();
    let known = [hash(&fixed)];
    let known: Vec<&str> = known.iter().map(String::as_str).collect();
    assert_eq!(fit_code_among(&program_module, &fixed, &hash(&fixed), &known), Fit::Supported);
    // Not on the list, it's another version.
    assert_eq!(fit_code_among(&program_module, &fixed, &hash(&fixed), &[]), Fit::Different("its code differs"));
    // The list is for the program, not for the DLL.
    let dll = Module { file: "cw3220.dll", ..translated(&program()) };
    assert_eq!(fit_code_among(&dll, &fixed, &hash(&fixed), &known), Fit::Different("its code differs"));
}

#[test]
fn a_fixed_program_stands_in_for_a_safedisc_loader_beside_it() {
    let folder = std::env::temp_dir().join(format!("recomp-fixed-test-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let place = folder.to_str().unwrap();
    let fixed = fixed_program();
    let known = [hash(&fixed)];
    let known: Vec<&str> = known.iter().map(String::as_str).collect();
    let found = |known: &[&str]| find_file_among(place, "tin3_dxd.exe", known).map(|path| path.file_name().unwrap().to_string_lossy().to_string());
    std::fs::write(folder.join("dn.exe"), &fixed).unwrap();
    // Nothing under the program's name.
    let alone = found(&known);
    // A SafeDisc loader under it, and a launcher such as the Steam Deck folder's (no marker
    // either): neither has the game's CODE section.
    let mut loader = program();
    like_the_loader(&mut loader);
    loader[0x138..0x13c].copy_from_slice(b".txt");
    std::fs::write(folder.join("tin3_dxd.exe"), &loader).unwrap();
    let beside_a_loader = found(&known);
    let unknown = found(&[]);
    let mut launcher = program();
    launcher[0x138..0x13c].copy_from_slice(b".tex");
    std::fs::write(folder.join("tin3_dxd.exe"), &launcher).unwrap();
    let beside_a_launcher = found(&known);
    // A program that isn't a loader keeps its name.
    std::fs::write(folder.join("tin3_dxd.exe"), program()).unwrap();
    let beside_a_program = found(&known);
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(alone.as_deref(), Some("dn.exe"));
    assert_eq!(beside_a_loader.as_deref(), Some("dn.exe"));
    assert_eq!(beside_a_launcher.as_deref(), Some("dn.exe"));
    assert_eq!(unknown.as_deref(), Some("tin3_dxd.exe"));
    assert_eq!(beside_a_program.as_deref(), Some("tin3_dxd.exe"));
}

fn game_with(module: Module) -> Game {
    game_with_modules(vec![module])
}

fn game_with_modules(modules: Vec<Module>) -> Game {
    let modules: &'static [Module] = Box::leak(modules.into_boxed_slice());
    Game {
        title: "Test Game",
        version: "0",
        needs: "the game",
        command: "",
        switches: &[],
        renderers: &[],
        languages: &[],
        mods: &[],
        checks: &[],
        modules,
        table: &[],
        icon: &[],
        music: &[],
        registry: &[],
        cd: "",
        theme: "",
    }
}

/// What a SafeDisc loader looks like under the program's name: the marker, its own section,
/// code that isn't the program's, and no `CODE` section.
fn a_loader() -> Vec<u8> {
    let mut loader = program();
    like_the_loader(&mut loader);
    loader[CODE + 1] = 0x90;
    loader[0x138..0x13c].copy_from_slice(b".txt");
    loader
}

#[test]
fn the_added_program_stands_in_for_a_loader_but_not_for_the_games_own() {
    let root = std::env::temp_dir().join(format!("recomp-added-test-{}", std::process::id()));
    let folder = root.join("game");
    std::fs::create_dir_all(&folder).unwrap();
    let place = folder.to_str().unwrap();
    let added = root.join("added.exe");
    std::fs::write(&added, program()).unwrap();
    let found = |name: &str, added: Option<&std::path::Path>| find_program_among(place, name, &[], added).map(|path| path.file_name().unwrap().to_string_lossy().to_string());
    let empty = (found("tin3_dxd.exe", None), found("tin3_dxd.exe", Some(&added)));
    std::fs::write(folder.join("tin3_dxd.exe"), a_loader()).unwrap();
    let loader = (found("tin3_dxd.exe", None), found("tin3_dxd.exe", Some(&added)));
    std::fs::write(folder.join("tin3_dxd.exe"), program()).unwrap();
    let own = found("tin3_dxd.exe", Some(&added));
    // Another file of the game's (the DLL) that the folder lacks comes from the added ones; one
    // the folder has stays.
    let missing_dll = (found("cw3220.dll", None), found("cw3220.dll", Some(&added)));
    std::fs::write(folder.join("cw3220.dll"), program()).unwrap();
    let own_dll = found("cw3220.dll", Some(&added));
    std::fs::remove_dir_all(&root).unwrap();
    // Nothing under the program's name: not a game folder, added file or not.
    assert_eq!(empty, (None, None));
    assert_eq!(loader, (Some("tin3_dxd.exe".to_string()), Some("added.exe".to_string())));
    assert_eq!(own.as_deref(), Some("tin3_dxd.exe"));
    assert_eq!(missing_dll, (None, Some("added.exe".to_string())));
    assert_eq!(own_dll.as_deref(), Some("cw3220.dll"));
}

#[test]
fn the_added_program_stands_in_for_a_disc_programs_loader() {
    let root = std::env::temp_dir().join(format!("recomp-added-disc-test-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let added = root.join("added.exe");
    std::fs::write(&added, program()).unwrap();
    let module = Module { file: "tin3_dxd.exe", ..translated(&program()) };
    let dll = Module { file: "cw3220.dll", ..translated(&program()) };
    let instead = added_in_place_of(&module, &a_loader(), Some(&added));
    let own = added_in_place_of(&module, &program(), Some(&added));
    let none = added_in_place_of(&module, &a_loader(), None);
    let other_file = added_in_place_of(&dll, &a_loader(), Some(&added));
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(instead, Some(program()));
    assert_eq!(own, None);
    assert_eq!(none, None);
    assert_eq!(other_file, None);
}

#[test]
fn only_a_program_without_safedisc_can_be_added() {
    let game = game_with(translated(&program()));
    let root = std::env::temp_dir().join(format!("recomp-add-program-test-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let kept = root.join("kept");
    // A folder holding the game's program under its name.
    let folder = |name: &str, data: &[u8]| {
        let path = root.join(name);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("GAME.EXE"), data).unwrap();
        path
    };
    let loader = folder("loader", &a_loader());
    let mut changed = program();
    changed[CODE + 1] = 0x90;
    let other = folder("other", &changed);
    let good = folder("good", &program());
    let empty = root.join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let refused = [add_program_to(&game, &loader, &kept), add_program_to(&game, &other, &kept), add_program_to(&game, &empty, &kept)];
    let nothing_kept = !kept.exists();
    let accepted = add_program_to(&game, &good, &kept);
    let copy = std::fs::read(kept.join("tin3_dxd.exe")).ok();
    // A file in the folder stands for the folder.
    let kept_again = root.join("kept-again");
    let by_file = add_program_to(&game, &good.join("GAME.EXE"), &kept_again);
    let file_copy = std::fs::read(kept_again.join("tin3_dxd.exe")).ok();
    std::fs::remove_dir_all(&root).unwrap();
    let [loader_problem, other_problem, missing_problem] = refused.map(|result| result.unwrap_err());
    assert!(loader_problem.contains("SafeDisc's loader"), "{loader_problem}");
    assert!(other_problem.contains("its code differs"), "{other_problem}");
    assert!(missing_problem.contains("has no GAME.EXE"), "{missing_problem}");
    assert!(nothing_kept, "a refused folder leaves nothing behind");
    assert_eq!(accepted, Ok(()));
    assert_eq!(copy, Some(program()));
    assert_eq!(by_file, Ok(()));
    assert_eq!(file_copy, Some(program()));
}

/// A second file of the game's, such as the DLL, whose module is made from it.
fn a_dll() -> Vec<u8> {
    let mut dll = program();
    dll[DATA + 0x20..DATA + 0x27].copy_from_slice(b"Library");
    dll
}

#[test]
fn the_games_dll_is_added_with_the_program_and_must_fit() {
    let game = game_with_modules(vec![translated(&program()), Module { file: "cw3220.dll", ..translated(&a_dll()) }]);
    let root = std::env::temp_dir().join(format!("recomp-add-dll-test-{}", std::process::id()));
    let folder = |name: &str, dll: Option<Vec<u8>>| {
        let path = root.join(name);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("GAME.EXE"), program()).unwrap();
        if let Some(dll) = dll {
            std::fs::write(path.join("cw3220.dll"), dll).unwrap();
        }
        path
    };
    let both = folder("both", Some(a_dll()));
    let program_only = folder("program-only", None);
    let mut wrong = a_dll();
    wrong[CODE + 1] = 0x90;
    let wrong_dll = folder("wrong-dll", Some(wrong));
    let kept = root.join("kept");
    let refused = add_program_to(&game, &wrong_dll, &kept);
    let nothing_kept = !kept.exists();
    let accepted = add_program_to(&game, &both, &kept);
    let copies = (std::fs::read(kept.join("tin3_dxd.exe")).ok(), std::fs::read(kept.join("cw3220.dll")).ok());
    let kept_alone = root.join("kept-alone");
    let alone = add_program_to(&game, &program_only, &kept_alone);
    let alone_copies = (kept_alone.join("tin3_dxd.exe").is_file(), kept_alone.join("cw3220.dll").exists());
    std::fs::remove_dir_all(&root).unwrap();
    assert!(refused.unwrap_err().contains("its code differs"), "a DLL of another version is refused");
    assert!(nothing_kept, "and nothing is kept, not even the program");
    assert_eq!(accepted, Ok(()));
    assert_eq!(copies, (Some(program()), Some(a_dll())));
    // A folder without the DLL still adds the program: the game's own folder may have it.
    assert_eq!(alone, Ok(()));
    assert_eq!(alone_copies, (true, false));
}

#[test]
fn the_release_the_module_names_is_supported_without_reading_it() {
    let module = Module { file: "GAME.EXE", base: BASE, sha256: "aaaa", code: "", pointers: "", name: "" };
    assert_eq!(fit(&module, b"", "aaaa"), Fit::Supported);
    assert_ne!(fit(&module, b"", "cccc"), Fit::Supported);
}

#[test]
fn the_unprotected_release_is_supported_with_no_warning() {
    // The program on the French disc 1 of August 2000: the same code, another header.
    let found = "ae0bcdd0d083f5682d42e11e3046a9ecb4b0b2ac2807cb0dca2703966568ead0";
    let program_module = Module { file: "tin3_dxd.exe", ..translated(&program()) };
    assert_eq!(fit(&program_module, b"", found), Fit::Supported);
    // Only as the game's program, not as its DLL.
    let dll = Module { file: "cw3220.dll", ..translated(&program()) };
    assert_ne!(fit(&dll, b"", found), Fit::Supported);
}
