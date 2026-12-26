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
    assert_eq!(game_copy(beside, &["FR"], |_| None), (beside.join(own), false));
}

#[test]
fn a_copy_stays_in_use_where_it_is() {
    let beside = Path::new("beside");
    // An earlier build's `game`, or one filled by hand, with its saves.
    assert_eq!(game_copy(beside, &["EN"], |folder| (folder == beside.join("game")).then(|| vec!["EN"])), (beside.join("game"), true));
    // The port's own folder comes first when both hold the game.
    assert_eq!(game_copy(beside, &["EN"], |_| Some(vec!["EN"])), (beside.join(own_folder_name()), true));
    // So does one whose language, or whose disc's, can't be told.
    assert_eq!(game_copy(beside, &[], |_| Some(vec!["EN"])), (beside.join(own_folder_name()), true));
    assert_eq!(game_copy(beside, &["FR"], |_| Some(Vec::new())), (beside.join(own_folder_name()), true));
}

#[test]
fn a_disc_in_a_language_no_release_is_known_in_gets_a_folder_too() {
    // Hungarian, one of the names in the game's program: until 0.71-beta the port didn't know
    // it, and started the English copy that was there.
    let beside = Path::new("/beside");
    let wanted = crate::host::noir::codes_among(&["cd1/magyar.txt".to_string()]);
    let english = |folder: &Path| (folder == beside.join(own_folder_name())).then(|| vec!["EN"]);
    assert_eq!(game_copy(beside, &wanted, english), (beside.join(format!("{}-hu", own_folder_name())), false));
}

#[test]
fn a_disc_in_another_language_gets_a_folder_of_its_own() {
    let beside = Path::new("beside");
    let (own, french) = (beside.join(own_folder_name()), beside.join(format!("{}-fr", own_folder_name())));
    let english = |folder: &Path| (folder == own).then(|| vec!["EN"]);
    assert_eq!(game_copy(beside, &["FR"], english), (french.clone(), false));
    // Once made, it's the French disc's, and the English one keeps its own.
    let both = |folder: &Path| if folder == french { Some(vec!["FR"]) } else { english(folder) };
    assert_eq!(game_copy(beside, &["FR"], both), (french.clone(), true));
    assert_eq!(game_copy(beside, &["EN"], both), (own.clone(), true));
    // A copy with that language added serves its disc too.
    assert_eq!(game_copy(beside, &["DE"], |folder| (folder == own).then(|| vec!["EN", "DE"])), (own.clone(), true));
    // An older `game` in another language leaves the port's own folder free.
    assert_eq!(game_copy(beside, &["FR"], |folder| (folder == beside.join("game")).then(|| vec!["EN"])), (own.clone(), false));
}
