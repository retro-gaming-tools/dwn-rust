//! The folder a disc goes into: ports whose programs are in one folder each
//! have their own.

use super::{game_copy, make_save_folder, own_folder_name};
use std::path::Path;

#[test]
fn an_install_from_the_discs_gets_the_save_folder_the_game_needs() {
    let game = std::env::temp_dir().join(format!("save-folder-test-{}-new", std::process::id()));
    let _ = std::fs::remove_dir_all(&game);
    std::fs::create_dir_all(&game).unwrap();
    make_save_folder(&game).unwrap();
    assert!(game.join("save").is_dir());
    // A second start leaves the folder and what is in it alone.
    std::fs::write(game.join("save").join("SG.1"), b"kept").unwrap();
    make_save_folder(&game).unwrap();
    assert_eq!(std::fs::read(game.join("save").join("SG.1")).unwrap(), b"kept");
    std::fs::remove_dir_all(&game).unwrap();
}

#[test]
fn a_save_folder_in_another_spelling_is_not_made_twice() {
    let game = std::env::temp_dir().join(format!("save-folder-test-{}-upper", std::process::id()));
    let _ = std::fs::remove_dir_all(&game);
    std::fs::create_dir_all(game.join("SAVE")).unwrap();
    make_save_folder(&game).unwrap();
    let names: Vec<_> = std::fs::read_dir(&game).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(names, vec![std::ffi::OsString::from("SAVE")]);
    std::fs::remove_dir_all(&game).unwrap();
}

#[test]
fn a_port_unpacks_into_a_folder_named_after_its_program() {
    let beside = Path::new("beside");
    let own = own_folder_name();
    assert_eq!(own, format!("{}-game", crate::host::launcher::program_name()));
    // Nothing there yet, or only another port's `game`: this port's own folder, to be filled.
    assert_eq!(game_copy(beside, |_| false), (beside.join(own), false));
}

#[test]
fn a_copy_stays_in_use_where_it_is() {
    let beside = Path::new("beside");
    // An earlier build's `game`, or one filled by hand, with its saves.
    assert_eq!(game_copy(beside, |folder| folder == beside.join("game")), (beside.join("game"), true));
    // The port's own folder comes first when both hold the game.
    assert_eq!(game_copy(beside, |_| true), (beside.join(own_folder_name()), true));
}
