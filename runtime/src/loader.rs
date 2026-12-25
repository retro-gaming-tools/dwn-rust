//! Sets up guest memory and starts the game.
//!
//! The game's data sections are read from the player's own files at run time,
//! at the same addresses the recompiler used.

use crate::cpu::{Cpu, GuestFn, Host, IMPORT_BASE};
use crate::{host, pe};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

const STACK_TOP: u32 = 0x7000_0000;
const STACK_SIZE: u32 = 0x0040_0000;
const THREAD_BLOCK: u32 = 0x7ffd_0000;
/// Rust frames stand in for the guest's calls, so the host stack has to be deep.
const HOST_STACK: usize = 512 * 1024 * 1024;

/// DLLs Windows would start before the program, dependencies first. The others
/// wait for LoadLibrary.
const STARTED_FIRST: &[&str] = &["msvcrt.dll", "msvcirt.dll", "newtoolsr.dll"];

pub struct Module {
    pub file: &'static str,
    pub base: u32,
    pub sha256: &'static str,
    /// `pe::Image::fingerprint` of that file: its code, and the places in its
    /// data that name places in the code.
    pub code: &'static str,
    pub pointers: &'static str,
    /// The version players know the game by, from `recompVersionNames`, such
    /// as `GOG release 1.52e`, on the program's module. The launcher shows it.
    pub name: &'static str,
}

/// The name of the version in a folder or disc image that passed `check_files` or
/// `check_image`: its files match the hashes, so it's the version the program's module names.
pub(crate) fn version_in(game: &Game) -> Option<&'static str> {
    Some(game.modules.first()?.name).filter(|name| !name.is_empty())
}

/// Larger than any program of the game: nothing bigger is read as one.
const LARGEST_PROGRAM: usize = 16 << 20;

/// How a file stands to a module's translated code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fit {
    /// The release translated.
    Supported,
    /// Another release, such as a translation, whose code and every address of
    /// it in its data are the translated one's: the code fits it, and its data
    /// comes from the player's file. Nobody tried it.
    Untested,
    /// Not a file the code fits, and why, for the log.
    Different(&'static str),
}

/// The text SafeDisc's loader carries in its data. The program inside is a separate,
/// encrypted file, so the port has no code or data to read from the loader.
const SAFEDISC_MARKER: &[u8] = b"BoG_ *90.0&!!";

/// A section only the loader has (`.txt`, `.text` and `.txt2`: the loader's own code and the
/// stub that starts the program), named in its header. The marker alone isn't enough: the
/// program taken out of the loader keeps it in its header, and so do the fixed programs
/// made from that one (checked 2026-12-14 on the TCA program and Loma's `dn.exe`).
const SAFEDISC_SECTION: &[u8] = b".txt2";

/// Why `fit` turned a SafeDisc loader down, told apart from other versions so the
/// player is told what to supply.
pub(crate) const PROTECTED: &str = "protected with SafeDisc";

fn contains(data: &[u8], needle: &[u8]) -> bool {
    data.windows(needle.len()).any(|window| window == needle)
}

/// Whether this is the loader SafeDisc wraps a program in.
pub(crate) fn safedisc_protected(data: &[u8]) -> bool {
    contains(&data[..data.len().min(0x400)], SAFEDISC_SECTION) && contains(data, SAFEDISC_MARKER)
}

/// How the file with these contents and this SHA-256 stands to the module. A file that
/// doesn't fit and is SafeDisc's loader is said to be that, and nothing that fits is.
fn fit(module: &Module, data: &[u8], found: &str) -> Fit {
    match fit_code(module, data, found) {
        Fit::Different(_) if safedisc_protected(data) => Fit::Different(PROTECTED),
        verdict => verdict,
    }
}

/// Fixed programs the port takes by their SHA-256: Loma's `dn.exe` (the common no-CD fix, also
/// in the Steam Deck folder and `DiscNoirGerSteamDeck`). Its code is the translated program's
/// with 12 patches (the CD check, the display, the resolution) and one data string, `CDn`
/// at 0x47a091 changed to `.`; only its data is read, the translated code runs instead of the
/// patches (so the fingerprint says "its code differs"). Tried 2026-12-18, see `development.md`.
const FIXED_PROGRAMS: &[&str] = &["8632d8b2ad158e8ef01c284ccf7f51b1b43b4d026d7eb8ac590519d5a2233f24"];

/// The file a fixed program comes as, and the program's name it stands in for when that
/// file is SafeDisc's loader or missing.
const FIXED_NAME: (&str, &str) = ("tin3_dxd.exe", "dn.exe");

/// Programs of other releases, by their SHA-256, that have been tried and so need no warning:
/// the one on the French disc 1 of August 2000, which has no SafeDisc. It is the translated
/// program without the 20 bytes SafeDisc left in that one's header (`development.md`).
const RELEASED_PROGRAMS: &[&str] = &["ae0bcdd0d083f5682d42e11e3046a9ecb4b0b2ac2807cb0dca2703966568ead0"];

fn fit_code(module: &Module, data: &[u8], found: &str) -> Fit {
    if module.file.eq_ignore_ascii_case(FIXED_NAME.0) && (RELEASED_PROGRAMS.contains(&found) || patched::original(data).is_some()) {
        return Fit::Supported;
    }
    fit_code_among(module, data, found, FIXED_PROGRAMS)
}

fn fit_code_among(module: &Module, data: &[u8], found: &str, fixed: &[&str]) -> Fit {
    if found == module.sha256 || (fixed.contains(&found) && module.file.eq_ignore_ascii_case(FIXED_NAME.0)) {
        return Fit::Supported;
    }
    let image = (data.len() <= LARGEST_PROGRAM).then(|| pe::Image::parse(data)).flatten();
    let Some(mut image) = image else { return Fit::Different("not a program this can read") };
    image.rebase(module.base);
    let (code, pointers) = image.fingerprint();
    if code != module.code {
        Fit::Different("its code differs")
    } else if pointers != module.pointers {
        Fit::Different("its data names other places in the code")
    } else {
        Fit::Untested
    }
}

/// Checks a file against a module, and writes its hash and the verdict to
/// `recomp.log`, so a player's log says which version they have even when it
/// isn't a supported one. Once per file and contents, since the launcher
/// checks again whenever the folder changes.
fn checked_file(module: &Module, place: &str, data: &[u8]) -> Fit {
    static LOGGED: std::sync::Mutex<Vec<(String, Fit)>> = std::sync::Mutex::new(Vec::new());
    let found: String = Sha256::digest(data).iter().map(|byte| format!("{byte:02x}")).collect();
    let key = format!("{} {} {place} {found}", module.file, module.sha256);
    let mut logged = LOGGED.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(&(_, verdict)) = logged.iter().find(|(known, _)| *known == key) {
        return verdict;
    }
    let verdict = fit(module, data, &found);
    let words = match verdict {
        Fit::Supported => "supported".to_string(),
        Fit::Untested => "an untested release with the supported one's code".to_string(),
        Fit::Different(why) => format!("different version: {why}"),
    };
    crate::runlog::line(&format!("checked {} ({place}): {} bytes, sha256 {found}, {words}", module.file, data.len()));
    logged.push((key, verdict));
    verdict
}

/// Where the game's files sit on a disc: the folder holding the program, with
/// the program's own folders in its name taken off, such as `GAME/` for a disc
/// with `GAME/PROGRAM.EXE`, or "" for the disc's top.
fn image_root(game: &Game, files: &[host::disc::Entry]) -> Option<String> {
    let program = game.modules.first()?.file.to_lowercase();
    let suffix = format!("/{program}");
    let mut roots: Vec<String> = files
        .iter()
        .map(|entry| entry.path.to_lowercase())
        .filter_map(|path| if path == program { Some(String::new()) } else { path.strip_suffix(&suffix).map(|root| format!("{root}/")) })
        .collect();
    // The shallowest copy, since a disc can carry a second one deeper down.
    roots.sort_by_key(|root| root.matches('/').count());
    let root = roots.into_iter().next()?;
    // Back to the disc's spelling, for the unpacked folder's name.
    let spelled = files.iter().find(|entry| entry.path.to_lowercase().starts_with(&root)).map(|entry| entry.path[..root.len()].to_string());
    Some(spelled.unwrap_or(root))
}

/// Checks a disc image as `check_files` checks a folder, with a reason short
/// enough for the launcher. Gives where on the disc the game is.
pub(crate) fn check_image(game: &Game, image: &std::path::Path) -> Result<String, String> {
    if one_of_several(image) {
        return Err(ONE_DISC.to_string());
    }
    image_fit(game, image).map(|(root, _)| root)
}

/// What the player reads who chose one image whose neighbours aren't the game's other discs.
const ONE_DISC: &str = "This is only one of the game's discs, and the game needs all of them. Put the images of all its discs into one folder, with no other images in it, and choose that folder.";

/// Whether most of the files the installer copies from the discs other than `own` are missing
/// among `there` (lower case with `/`). Disc 1 itself holds 50 of the 137, an install all of
/// them (the French and English releases, 2026-12-25), so one that's there says nothing.
fn lacks_other_discs(items: &[install_list::Item], own: u32, there: &std::collections::HashSet<String>) -> bool {
    let others: Vec<bool> = items.iter().filter(|item| item.disc != own).map(|item| there.contains(&item.to)).collect();
    others.iter().filter(|&&found| found).count() * 2 < others.len()
}

/// Whether an image is one disc of a game that comes on several, so that it's no use alone:
/// unpacked by itself it passed for the game, which then stopped for want of its speech
/// (found 2026-12-25). An image of a whole installed game isn't one.
fn one_of_several(image: &std::path::Path) -> bool {
    if host::disc::is_drive(image) {
        return false;
    }
    let Ok(mut disc) = open_long_names(image) else { return false };
    let files = disc.files();
    let Some(number) = disc_number(&files) else { return false };
    match install_items(&mut disc) {
        Ok((items, _)) => lacks_other_discs(&items, number, &files.iter().map(|entry| entry.path.replace('\\', "/").to_lowercase()).collect()),
        Err(_) => number != 1,
    }
}

/// The folder that stands for a chosen image which is one of the game's discs, when others
/// are beside it: the game is installed from all of them. What's wrong with the folder, such
/// as a missing disc, `check_set` says.
pub(crate) fn set_folder(game: &Game, image: &std::path::Path) -> Option<std::path::PathBuf> {
    if !image.is_file() || !host::disc::is_image(image) || !one_of_several(image) {
        return None;
    }
    let folder = image.parent().map(|folder| if folder.as_os_str().is_empty() { std::path::Path::new(".") } else { folder })?;
    let discs = disc_set(game, folder)?;
    discs.iter().any(|(number, _)| *number != discs[0].0).then(|| folder.to_path_buf())
}

/// Whether a folder holds the files of disc 1 alone, as builds up to 0.6-beta unpacked a
/// single image: it has the game's program, but it's no install.
fn one_disc_only(folder: &std::path::Path) -> bool {
    let Some(list) = find_file(&folder.display().to_string(), "install.lst") else { return false };
    let Ok(text) = std::fs::read(list) else { return false };
    let names = |folder: &std::path::Path| -> Vec<std::path::PathBuf> { std::fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path()).collect() };
    let lower = |path: &std::path::Path| path.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    // The install has its files at the top and in `cdN` folders, one level down.
    let mut there = std::collections::HashSet::new();
    for path in names(folder) {
        if path.is_dir() {
            there.extend(names(&path).iter().map(|file| format!("{}/{}", lower(&path), lower(file))));
        } else {
            there.insert(lower(&path));
        }
    }
    lacks_other_discs(&install_list::parse(&String::from_utf8_lossy(&text)), 1, &there)
}

/// Why a folder can't take the game's files: something else is there already.
fn in_the_way(target: &std::path::Path) -> String {
    let holds = if one_disc_only(target) { "it holds the files of only one of the game's discs, from an earlier start with a single disc image" } else { "it holds other files" };
    format!("{} is in the way: {holds}. Move or delete it.", target.display())
}

/// Opens a disc by its long names, as Windows shows it. The French release's disc 1 has the
/// game only there: its short names list a single `JOLIETCD.TXT`, and the disc was refused
/// (found 2026-12-24). A disc without long names is listed by its short ones.
fn open_long_names(place: &std::path::Path) -> Result<host::disc::Disc, String> {
    let mut disc = host::disc::Disc::open(place)?;
    disc.use_long_names();
    Ok(disc)
}

/// `check_image`, also telling whether the disc holds a release nobody tried.
fn image_fit(game: &Game, image: &std::path::Path) -> Result<(String, bool), String> {
    let mut disc = open_long_names(image).map_err(|_| "Not a disc image this can read".to_string())?;
    let files = disc.files();
    // The count tells a disc of something else from an image that couldn't be
    // read: that one has no files at all.
    let root = image_root(game, &files).ok_or_else(|| format!("Not this game's disc ({} files)", files.len()))?;
    let mut untested = false;
    for module in game.modules {
        let place = format!("{root}{}", module.file);
        let entry = files.iter().find(|entry| entry.path.eq_ignore_ascii_case(&place));
        // A file the disc has no copy of (the DLL) comes from the files the player added.
        let data = match (entry, added_file(module.file)) {
            (Some(entry), _) => disc.read(entry).map_err(|_| "The disc image is damaged".to_string())?,
            (None, Some(added)) => std::fs::read(added).map_err(|_| format!("The added {} can't be read", module.file))?,
            (None, None) => return Err(format!("Not on the disc: {}. Add it with the launcher's row \"{ADD_ROW}\".", module.file)),
        };
        // A disc's program that isn't the game's (SafeDisc's loader) gives way to the one the
        // player added.
        let (data, place) = match added_in_place_of(module, &data, added_program().as_deref()) {
            Some(added) => (added, format!("{place}, the added program instead")),
            None => (data, place),
        };
        match checked_file(module, &format!("{} : {place}", image.display()), &data) {
            Fit::Supported => {}
            Fit::Untested => untested = true,
            Fit::Different(PROTECTED) => return Err("This disc's program is protected with SafeDisc. Add the folder of a release without that protection (its program and cw3220.dll) with the launcher's row \"Add DRM-free program files\" (or its zip or rar with \"Add DRM-free program archive\").".to_string()),
            Fit::Different(_) => return Err("This disc is a different version".to_string()),
        }
    }
    Ok((root, untested))
}

/// Whether a folder or disc image passes its check with a release nobody tried.
pub(crate) fn untested_in(game: &Game, place: &str) -> bool {
    let path = std::path::Path::new(place);
    match host::disc::is_image(path) {
        true => image_fit(game, path).is_ok_and(|(_, untested)| untested),
        false => folder_fit(game, place) == Ok(true),
    }
}

/// The game folder's name that every port knows: where earlier builds unpacked discs,
/// and where a player may put the game's files by hand.
const PLAIN_FOLDER: &str = "game";

/// The folder a port unpacks or copies a disc into, `<program>-game`, so that ports whose
/// programs are in one folder each keep their own.
pub(crate) fn own_folder_name() -> String {
    format!("{}-game", host::launcher::program_name())
}

/// The folder for a disc in `languages` when the port's own folder has the game in others,
/// such as `<program>-game-fr`.
fn language_folder_name(languages: &[&str]) -> String {
    format!("{}-{}", own_folder_name(), languages.join("-").to_lowercase())
}

/// Whether a copy with the languages `has` serves a disc in the languages `wanted`. A disc
/// or a copy whose languages can't be told is taken as it is.
fn serves(has: &[&str], wanted: &[&str]) -> bool {
    has.is_empty() || wanted.iter().all(|language| has.contains(language))
}

/// Where the files of a disc in the languages `wanted` go under `base`, and whether they're
/// there already: the port's own folder, or a `game`, which stays in use, with its saves. A
/// copy in another language is left alone, and the disc gets a folder of its own (before
/// 2026-12-24 that copy started, whatever disc was chosen). `game_in` gives the languages of
/// the game in a folder, or none if the game isn't there.
fn game_copy(base: &std::path::Path, wanted: &[&str], game_in: impl Fn(&std::path::Path) -> Option<Vec<&'static str>>) -> (std::path::PathBuf, bool) {
    let own = base.join(own_folder_name());
    let mut places = vec![own.clone(), base.join(PLAIN_FOLDER)];
    if !wanted.is_empty() {
        places.push(base.join(language_folder_name(wanted)));
    }
    if let Some(copy) = places.iter().find(|folder| game_in(folder).is_some_and(|has| serves(&has, wanted))) {
        return (copy.clone(), true);
    }
    match game_in(&own) {
        Some(_) => (base.join(language_folder_name(wanted)), false),
        None => (own, false),
    }
}

/// The languages of the game in a folder, or none if the game isn't there.
fn game_languages(game: &Game, folder: &std::path::Path) -> Option<Vec<&'static str>> {
    (check_files(game, &folder.display().to_string()).is_ok() && !one_disc_only(folder)).then(|| host::noir::codes_in(folder))
}

/// The languages of the files an install list puts in the game folder.
fn list_languages(items: &[install_list::Item]) -> Vec<&'static str> {
    host::noir::codes_among(&items.iter().map(|item| item.to.clone()).collect::<Vec<_>>())
}

/// The languages of a disc image or a drive: of what its install list copies when it has one,
/// else of its files.
fn disc_languages(place: &std::path::Path) -> Vec<&'static str> {
    let Ok(mut disc) = open_long_names(place) else { return Vec::new() };
    if let Ok((items, _)) = install_items(&mut disc) {
        return list_languages(&items);
    }
    host::noir::codes_among(&disc.files().iter().map(|entry| entry.path.replace('\\', "/").to_lowercase()).collect::<Vec<_>>())
}

/// The languages of what the player chose, or none when they can't be told, such as for a
/// disc that's gone or a later disc of the game.
fn chosen_languages(game: &Game, chosen: &str) -> Vec<&'static str> {
    let path = std::path::Path::new(chosen);
    if host::disc::is_image(path) {
        return disc_languages(path);
    }
    match disc_set(game, path) {
        Some(discs) => discs.iter().find(|(number, _)| *number == 1).map(|(_, first)| disc_languages(first)).unwrap_or_default(),
        None => host::noir::codes_in(path),
    }
}

/// Unpacks a disc image that `check_image` passed into `<program>-game` beside the program
/// (or in the XDG data folder, when the player chose it), unless that's done, and gives the
/// game's folder in it. `progress` gets the bytes written so far and the total.
pub(crate) fn unpack_image(game: &Game, image: &std::path::Path, progress: &mut dyn FnMut(u64, u64)) -> Result<String, String> {
    let root = check_image(game, image)?;
    let inside = |target: &std::path::Path| target.join(root.trim_end_matches('/')).display().to_string();
    let base = host::launcher::files_folder().unwrap_or_default();
    let (target, done) = game_copy(&base, &disc_languages(image), |folder| game_languages(game, std::path::Path::new(&inside(folder))));
    if !done {
        if target.exists() {
            return Err(in_the_way(&target));
        }
        host::disc::unpack_disc(open_long_names(image)?, &target, progress, &mut |_| Ok(()))?;
    }
    Ok(inside(&target))
}

/// The drive behind a read-only folder that is a mounted CD or DVD, read like a disc image.
pub(crate) fn disc_drive(folder: &std::path::Path) -> Option<std::path::PathBuf> {
    (folder.is_dir() && !host::disc::is_writable(folder)).then(|| host::disc::drive_of(folder)).flatten()
}

/// A game folder that can't be written to, such as a mounted CD or DVD, is copied into
/// `<program>-game` beside the program, since the game writes its saves and settings beside
/// its files. Gives the folder to use: the copy, or `folder` itself when it's writable.
pub(crate) fn copy_read_only(game: &Game, folder: &str, progress: &mut dyn FnMut(u64, u64)) -> Result<String, String> {
    let path = std::path::Path::new(folder);
    if !path.is_dir() || host::disc::is_writable(path) {
        return Ok(folder.to_string());
    }
    let base = host::launcher::files_folder().unwrap_or_default();
    let (target, done) = game_copy(&base, &host::noir::codes_in(path), |copy| game_languages(game, copy));
    let copy = target.display().to_string();
    if done {
        return Ok(copy);
    }
    if target.exists() {
        return Err(format!("{folder} can't be written to, and {copy} is in the way of a copy: it holds other files. Move or delete it."));
    }
    host::disc::copy_folder(path, &target, progress)?;
    Ok(copy)
}

/// The number of the disc an image is: the `CDn` folder most of its files are in.
fn disc_number(files: &[host::disc::Entry]) -> Option<u32> {
    let mut counts: HashMap<u32, usize> = HashMap::new();
    for entry in files {
        let lower = entry.path.to_lowercase().replace('\\', "/");
        let Some((folder, _)) = lower.split_once('/') else { continue };
        if let Some(number) = folder.strip_prefix("cd").and_then(|digits| digits.parse().ok()) {
            *counts.entry(number).or_default() += 1;
        }
    }
    counts.into_iter().max_by_key(|&(number, count)| (count, number)).map(|(number, _)| number)
}

/// The images in a folder that are discs of a game with numbered discs, by number. A sheet
/// (`.cue`, `.ccd`) isn't counted beside the data file it names, which is an image itself.
fn discs_in(folder: &std::path::Path) -> Vec<(u32, std::path::PathBuf)> {
    let mut images: Vec<std::path::PathBuf> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path()).filter(|path| host::disc::is_image(path)).collect();
    images.sort();
    let discs: Vec<(u32, std::path::PathBuf)> = images
        .into_iter()
        .filter_map(|path| {
            let mut disc = open_long_names(&path).ok()?;
            let number = disc_number(&disc.files())?;
            Some((number, path))
        })
        .collect();
    let sheet = |path: &std::path::Path| path.extension().is_some_and(|end| end.eq_ignore_ascii_case("cue") || end.eq_ignore_ascii_case("ccd"));
    let data: std::collections::HashSet<u32> = discs.iter().filter(|(_, path)| !sheet(path)).map(|(number, _)| *number).collect();
    discs.into_iter().filter(|(number, path)| !sheet(path) || !data.contains(number)).collect()
}

/// The discs of a folder that holds the game's disc images (the three images of a 3-CD game,
/// with or without their `.cue` sheets), by number: the game folder is made from them as the
/// game's installer would (`install_images`). Not a game folder itself, nor one with a single
/// disc, which stands for that image.
pub(crate) fn disc_set(game: &Game, folder: &std::path::Path) -> Option<Vec<(u32, std::path::PathBuf)>> {
    if !folder.is_dir() || check_files(game, &folder.display().to_string()).is_ok() {
        return None;
    }
    let discs = discs_in(folder);
    (discs.len() > 1 || (!discs.is_empty() && host::disc::image_in(folder).is_none())).then_some(discs)
}

/// The installer's file list on disc 1 (`INSTALL.LST`) and the discs it copies from.
fn install_items(disc: &mut host::disc::Disc) -> Result<(Vec<install_list::Item>, Vec<u32>), String> {
    let files = disc.files();
    let entry = files.iter().find(|entry| entry.path.eq_ignore_ascii_case("install.lst")).ok_or("Disc 1 has no INSTALL.LST: it isn't this game's disc")?;
    let text = String::from_utf8_lossy(&disc.read(entry).map_err(|_| "Disc 1's image is damaged".to_string())?).into_owned();
    let items = install_list::parse(&text);
    let needed = install_list::discs_of(&items);
    if needed.is_empty() {
        return Err("Disc 1's INSTALL.LST lists no files".to_string());
    }
    Ok((items, needed))
}

/// What a folder of disc images gives the installer: its file list, from disc 1's
/// `INSTALL.LST`, and the discs. Refuses a folder that lacks a disc the list copies from, that
/// has one twice (two languages would be mixed), or whose disc 1's program isn't one this port
/// takes (the message of `check_image`).
fn read_set(game: &Game, folder: &std::path::Path) -> Result<(Vec<install_list::Item>, Vec<(u32, std::path::PathBuf)>), String> {
    let discs = disc_set(game, folder).ok_or("This folder holds no disc images of the game")?;
    let mut known = std::collections::HashSet::new();
    if let Some((number, _)) = discs.iter().find(|(number, _)| !known.insert(*number)) {
        return Err(format!("This folder holds more than one image of disc {number}, such as in two languages. Keep one image of each disc in it."));
    }
    let first = discs.iter().find(|(number, _)| *number == 1).map(|(_, path)| path.clone()).ok_or("Disc 1 is missing from this folder")?;
    let mut disc = open_long_names(&first)?;
    let (items, needed) = install_items(&mut disc)?;
    let missing: Vec<String> = needed.iter().filter(|number| !discs.iter().any(|(have, _)| have == *number)).map(|number| number.to_string()).collect();
    if !missing.is_empty() {
        let (words, verb) = if missing.len() == 1 { ("Disc", "is") } else { ("Discs", "are") };
        return Err(format!("{words} {} {verb} missing from this folder: the game's files are copied from all {} discs, as its installer does.", missing.join(" and "), needed.len()));
    }
    image_fit(game, &first)?;
    Ok((items, discs))
}

/// Whether `folder` holds the game's disc images, all of them, with a program this port takes:
/// gives how many discs.
pub(crate) fn check_set(game: &Game, folder: &std::path::Path) -> Result<usize, String> {
    read_set(game, folder).map(|(_, discs)| discs.len())
}

/// Builds the game folder (`<program>-game` beside the program, or in the XDG data folder)
/// from a folder of the game's disc images, copying each file the way disc 1's `INSTALL.LST`
/// says, as the full install does: the scenes of discs 2 and 3 go beside disc 1's, the speech
/// from disc 3, and so on. Unless that's done already. Gives the game folder. `progress` gets
/// the bytes written so far and the total.
pub(crate) fn install_images(game: &Game, folder: &std::path::Path, progress: &mut dyn FnMut(u64, u64)) -> Result<String, String> {
    let (items, discs) = read_set(game, folder)?;
    let base = host::launcher::files_folder().unwrap_or_default();
    let (target, done) = game_copy(&base, &list_languages(&items), |copy| game_languages(game, copy));
    if done {
        return Ok(target.display().to_string());
    }
    if target.exists() {
        return Err(in_the_way(&target));
    }
    let mut opened: HashMap<u32, Opened> = HashMap::new();
    for (number, path) in &discs {
        opened.insert(*number, open_disc(path)?);
    }
    let wanted = plan(&items);
    let total: u64 = wanted.iter().filter_map(|item| opened.get(&item.disc)?.1.get(&item.from)).map(|entry| entry.size).sum();
    install_plan(&target, &wanted, Some(total), &mut |number| opened.remove(&number).ok_or_else(|| format!("Disc {number} is missing")), progress)?;
    Ok(target.display().to_string())
}

/// A disc that's open, and its files by lower-case name with `/` between the parts.
type Opened = (host::disc::Disc, HashMap<String, host::disc::Entry>);

fn open_disc(path: &std::path::Path) -> Result<Opened, String> {
    let mut disc = open_long_names(path)?;
    let names = disc.files().into_iter().map(|entry| (entry.path.to_lowercase().replace('\\', "/"), entry)).collect();
    Ok((disc, names))
}

/// The files to copy, each disc's together so that every disc is read once, in turn. A later
/// line for a file replaces an earlier one, as the installer's copy would: only the last is made.
fn plan(items: &[install_list::Item]) -> Vec<&install_list::Item> {
    let mut last: HashMap<&str, usize> = HashMap::new();
    for (at, item) in items.iter().enumerate() {
        last.insert(item.to.as_str(), at);
    }
    let mut wanted: Vec<&install_list::Item> = items.iter().enumerate().filter(|(at, item)| last[item.to.as_str()] == *at).map(|(_, item)| item).collect();
    // Stable: the list's order stays within a disc.
    wanted.sort_by_key(|item| item.disc);
    wanted
}

/// What one disc counts for in the progress of an install that doesn't know the others' sizes.
const DISC_SHARE: u64 = 1000;

/// Copies the planned files into `target`, asking `disc_for` for each disc when its turn comes.
/// `bytes_total` is the size of everything when all the discs are known, and the progress then
/// counts bytes; otherwise each disc is an equal share of it.
fn install_plan(
    target: &std::path::Path,
    wanted: &[&install_list::Item],
    bytes_total: Option<u64>,
    disc_for: &mut dyn FnMut(u32) -> Result<Opened, String>,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<(), String> {
    // The files go to a folder beside the target first, which takes the target's name only when
    // all are there, so a copy that was interrupted is never taken for a whole game.
    let mut partial_name = target.file_name().unwrap_or_default().to_os_string();
    partial_name.push(".installing");
    let partial = target.with_file_name(partial_name);
    let _ = std::fs::remove_dir_all(&partial);
    let failed = |error: std::io::Error| format!("The game couldn't be installed from the discs into {}: {error}", target.display());
    let mut numbers: Vec<u32> = wanted.iter().map(|item| item.disc).collect();
    numbers.dedup();
    let mut written = 0;
    for (turn, number) in numbers.iter().enumerate() {
        let (mut disc, names) = disc_for(*number)?;
        let group: Vec<&&install_list::Item> = wanted.iter().filter(|item| item.disc == *number).collect();
        let group_total: u64 = group.iter().filter_map(|item| names.get(&item.from)).map(|entry| entry.size).sum();
        let mut in_group = 0;
        for item in group {
            let entry = names.get(&item.from).cloned().ok_or_else(|| format!("{} isn't on disc {}: the image is another release or damaged.", item.from, item.disc))?;
            let data = disc.read(&entry).map_err(|error| format!("The image of disc {} ends early or can't be read at {}: {error}", item.disc, item.from))?;
            let path = partial.join(&item.to);
            std::fs::create_dir_all(path.parent().unwrap_or(&partial)).map_err(failed)?;
            std::fs::write(&path, &data).map_err(failed)?;
            written += entry.size;
            in_group += entry.size;
            match bytes_total {
                Some(total) => progress(written, total),
                None => progress(turn as u64 * DISC_SHARE + DISC_SHARE * in_group / group_total.max(1), numbers.len() as u64 * DISC_SHARE),
            }
        }
    }
    std::fs::rename(&partial, target).map_err(failed)
}

/// The number of the disc in a drive, when it's one of a game with numbered discs.
pub(crate) fn numbered_disc(drive: &std::path::Path) -> Option<u32> {
    if !host::disc::is_drive(drive) {
        return None;
    }
    let mut disc = open_long_names(drive).ok()?;
    disc_number(&disc.files())
}

/// A later disc of the game in the drive the player chose, such as disc 3 left there when
/// the install was done: the install made from the discs is what runs, the drive isn't read.
fn later_disc_in(chosen: &str) -> bool {
    numbered_disc(std::path::Path::new(chosen)).is_some_and(|number| number != 1)
}

/// What disc 1 in a drive gives the installer: its file list and the discs it copies from.
/// Refuses another disc, with what to do, and a disc 1 whose program isn't one this port takes.
fn read_drive_set(game: &Game, drive: &std::path::Path, number_in: &dyn Fn(&std::path::Path) -> Option<u32>) -> Result<(Vec<install_list::Item>, Vec<u32>), String> {
    let number = number_in(drive).ok_or("This isn't a disc of the game")?;
    if number != 1 {
        return Err(format!("This is disc {number}. Put disc 1 in the drive: the install starts with it and asks for the other discs."));
    }
    let mut disc = open_long_names(drive)?;
    let found = install_items(&mut disc)?;
    image_fit(game, drive)?;
    Ok(found)
}

/// Whether the disc in a drive is disc 1 of the game, with a program this port takes: gives
/// how many discs the install will ask for.
pub(crate) fn check_drive_set(game: &Game, drive: &std::path::Path) -> Result<usize, String> {
    read_drive_set(game, drive, &numbered_disc).map(|(_, needed)| needed.len())
}

/// The disc the install is waiting for, found in the drive it started in or any other drive
/// (a mounted image can come up as a drive of its own). `ask` is called each time none is
/// there: it shows the request for a moment and says whether to go on looking.
fn find_disc(
    number: u32,
    first: &std::path::Path,
    number_in: &dyn Fn(&std::path::Path) -> Option<u32>,
    drives: &dyn Fn() -> Vec<std::path::PathBuf>,
    ask: &mut dyn FnMut(u32) -> bool,
) -> Result<Opened, String> {
    loop {
        let mut places = vec![first.to_path_buf()];
        places.extend(drives().into_iter().filter(|drive| drive != first));
        if let Some(place) = places.iter().find(|place| number_in(place) == Some(number)) {
            return open_disc(place);
        }
        if !ask(number) {
            return Err(format!("Disc {number} wasn't put in, so the install was stopped. Start again and put the discs in when asked."));
        }
    }
}

/// `install_images` for the discs of a drive: the game folder is made as the installer would,
/// from disc 1 in `drive` and then from each of the others as the player puts it in. `ask`
/// gets the number of the disc that's wanted while none of the drives holds it.
pub(crate) fn install_from_drive(game: &Game, drive: &std::path::Path, progress: &mut dyn FnMut(u64, u64), ask: &mut dyn FnMut(u32) -> bool) -> Result<String, String> {
    install_from_places(game, drive, &numbered_disc, &drives::optical_drives, progress, ask)
}

/// `install_from_drive` with the way a place's disc number is read and the places to look in
/// handed over, so that a test can stand in images for drives.
fn install_from_places(
    game: &Game,
    first: &std::path::Path,
    number_in: &dyn Fn(&std::path::Path) -> Option<u32>,
    drives: &dyn Fn() -> Vec<std::path::PathBuf>,
    progress: &mut dyn FnMut(u64, u64),
    ask: &mut dyn FnMut(u32) -> bool,
) -> Result<String, String> {
    let base = host::launcher::files_folder().unwrap_or_default();
    let (target, done) = game_copy(&base, &disc_languages(first), |copy| game_languages(game, copy));
    if done {
        return Ok(target.display().to_string());
    }
    let (items, _) = read_drive_set(game, first, number_in)?;
    if target.exists() {
        return Err(in_the_way(&target));
    }
    install_plan(&target, &plan(&items), None, &mut |number| find_disc(number, first, number_in, drives, ask), progress)?;
    Ok(target.display().to_string())
}

/// How far down a disc's copy is searched for the game, since a disc can hold it in a folder.
const COPY_DEPTH: usize = 2;

/// The file in a copy that names what the player chose when it was last started from there.
const COPIED_FROM: &str = "copied-from.txt";

/// The copies of the game this port made of discs: where it unpacks or copies to, and the
/// folders in there.
fn kept_copies(game: &Game) -> Vec<String> {
    let base = host::launcher::files_folder().unwrap_or_default();
    let start = format!("{}-", own_folder_name());
    let mut others: Vec<String> = std::fs::read_dir(if base.as_os_str().is_empty() { std::path::Path::new(".") } else { &base })
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(&start) && !name.ends_with(".installing"))
        .collect();
    others.sort();
    let mut names = vec![own_folder_name(), PLAIN_FOLDER.to_string()];
    names.extend(others);
    names.iter().filter_map(|name| game_inside(game, &base.join(name), COPY_DEPTH)).collect()
}

/// The copy this port made of what the player chose: one in its languages. When those can't
/// be told, since the disc is gone or a later one is in the drive, the copy last started from
/// that place, else the first.
fn kept_copy(game: &Game, chosen: &str) -> Option<String> {
    let copies = kept_copies(game);
    if copies.is_empty() {
        return None;
    }
    let wanted = chosen_languages(game, chosen);
    if !wanted.is_empty() {
        return copies.into_iter().find(|copy| serves(&host::noir::codes_in(std::path::Path::new(copy)), &wanted));
    }
    let started = |copy: &String| {
        let note = std::path::Path::new(copy).join(COPIED_FROM);
        let from = std::fs::read_to_string(&note).ok()?;
        (from == chosen).then(|| std::fs::metadata(&note).and_then(|meta| meta.modified()).ok()).flatten()
    };
    let last = copies.iter().filter_map(|copy| Some((started(copy)?, copy))).max_by_key(|(when, _)| *when).map(|(_, copy)| copy.clone());
    last.or_else(|| copies.into_iter().next())
}

fn game_inside(game: &Game, folder: &std::path::Path, deeper: usize) -> Option<String> {
    let text = folder.display().to_string();
    if find_file(&text, game.modules.first()?.file).is_some() && check_files(game, &text).is_ok() && !one_disc_only(folder) {
        return Some(text);
    }
    if deeper == 0 {
        return None;
    }
    let mut inside: Vec<_> = std::fs::read_dir(folder).ok()?.flatten().map(|entry| entry.path()).filter(|path| path.is_dir()).collect();
    inside.sort();
    inside.iter().find_map(|folder| game_inside(game, folder, deeper - 1))
}

/// Whether what was chosen can't be read any more: a deleted or moved image or folder, or a
/// drive with no disc in it.
fn gone(chosen: &str) -> bool {
    let path = std::path::Path::new(chosen);
    if host::disc::is_drive(path) {
        host::disc::Disc::open(path).is_err()
    } else {
        !chosen.is_empty() && !path.exists()
    }
}

/// Whether the game can't run from the chosen place itself: a disc image, a folder of the
/// game's disc images, a folder that can't be written to, or a place that's gone.
fn runs_from_a_copy(game: &Game, chosen: &str) -> bool {
    let path = std::path::Path::new(chosen);
    gone(chosen) || host::disc::is_image(path) || (path.is_dir() && !host::disc::is_writable(path)) || disc_set(game, path).is_some()
}

/// The copy that runs for a choice that's gone, such as a disc taken out again.
pub(crate) fn stand_in(game: &Game, chosen: &str) -> Option<String> {
    (gone(chosen) || later_disc_in(chosen)).then(|| kept_copy(game, chosen)).flatten()
}

/// The folder holding the files the game would run from, without writing anything: a disc's
/// copy once it's made, else the chosen place.
pub(crate) fn files_of(game: &Game, chosen: &str) -> String {
    runs_from_a_copy(game, chosen).then(|| kept_copy(game, chosen)).flatten().unwrap_or_else(|| chosen.to_string())
}

/// Whether nothing is left to unpack or copy before the game starts from `chosen`.
pub(crate) fn prepared(game: &Game, chosen: &str) -> bool {
    !runs_from_a_copy(game, chosen) || kept_copy(game, chosen).is_some()
}

/// The folder the game runs in for what the player chose, unpacking a disc image or copying a
/// read-only folder first where that isn't done yet. The choice itself stays as it is.
pub(crate) fn playable_folder(game: &Game, chosen: &str, progress: &mut dyn FnMut(u64, u64), ask: &mut dyn FnMut(u32) -> bool) -> Result<String, String> {
    if let Some(copy) = stand_in(game, chosen) {
        return Ok(copy);
    }
    let path = std::path::Path::new(chosen);
    let folder = if numbered_disc(path).is_some() {
        // The discs of a drive: the game's files are on several of them.
        install_from_drive(game, path, progress, ask)
    } else if host::disc::is_image(path) {
        unpack_image(game, path, progress)
    } else if disc_set(game, path).is_some() {
        install_images(game, path, progress)
    } else {
        copy_read_only(game, chosen, progress)
    }?;
    if folder != chosen {
        // For when the disc is gone, as the settings name it. Without the note the first copy runs.
        let _ = std::fs::write(std::path::Path::new(&folder).join(COPIED_FROM), host::launcher::absolute(chosen));
    }
    Ok(folder)
}

pub struct Game {
    pub title: &'static str,
    /// The release, from the generated repo's `VERSION` file, such as `0.5-beta`.
    pub version: &'static str,
    pub needs: &'static str,
    pub command: &'static str,
    /// Command-line switches, the guest address each sets to 1, and its label.
    pub switches: &'static [(&'static str, u32, &'static str)],
    /// The renderers the launcher offers, from `recompRenderers`: the game's own switch that
    /// picks each, and its label. The first is the default.
    pub renderers: &'static [(&'static str, &'static str)],
    /// The languages the launcher offers, from `recompLanguages`, the same way.
    pub languages: &'static [(&'static str, &'static str)],
    /// Mods with a row in the launcher. Mods not listed are always on.
    pub mods: &'static [ModRow],
    /// Mods' checks of the chosen folder and settings (`//! launcher-check:`),
    /// whose warnings the launcher shows.
    pub checks: &'static [LauncherCheck],
    pub modules: &'static [Module],
    pub table: &'static [(u32, GuestFn)],
    pub icon: &'static [u8],
    /// CD music files, from `recompMusic`: see `host::State::music`.
    pub music: &'static [(&'static str, u32, u32)],
    /// Registry strings the game expects from its installer, from
    /// `recompRegistry`: the key and name, and the text.
    pub registry: &'static [(&'static str, &'static str)],
    /// The volume label of the game's CD, from `recompCd`. With one, the game
    /// finds a CD drive D: with that label, which is the game folder.
    pub cd: &'static str,
    /// The launcher's look, from `launcherTheme` in port.json, as
    /// `name=value` pairs split by `;`: see `host::launcher::Theme`. Empty is
    /// the plain look.
    pub theme: &'static str,
}

/// The game opens its saves as `SAVE\SG.N` in its folder and says nothing when the folder is
/// missing: the save menu closes and nothing is written. The game's installer makes the folder,
/// so an install made from the discs needs it made here. A folder already there stays as it is.
fn make_save_folder(game_folder: &std::path::Path) -> std::io::Result<()> {
    let exists = |name: &str| game_folder.join(name).is_dir();
    // Another spelling (a copy made on a system that keeps the case) counts as the folder.
    if exists("save") || exists("SAVE") || exists("Save") {
        return Ok(());
    }
    std::fs::create_dir_all(game_folder.join("save"))
}

/// A program with no console would otherwise end without a word, so a crash
/// goes into `<program>.log` and tells the player.
fn report_crashes(title: &'static str) {
    std::panic::set_hook(Box::new(move |information| {
        let text = format!("{title} stopped with an error:\n\n{information}");
        let backtrace = std::backtrace::Backtrace::force_capture();
        crate::runlog::line(&format!("\n{text}\n\nbacktrace:\n{backtrace}"));
        let text = match crate::runlog::path() {
            Some(path) => format!("{text}\n\nPlease send this file with your report:\n{}", path.display()),
            None => text,
        };
        if crate::runlog::automated() {
            eprintln!("{text}");
        } else {
            host::video::show_error(title, &text);
        }
    }));
}

mod archive;
mod drives;
mod install_list;
mod patched;
#[cfg(test)]
mod crash_tests;
#[cfg(test)]
pub(crate) mod disc_set_tests;
#[cfg(test)]
mod fit_tests;
#[cfg(test)]
mod folder_tests;

/// Without a path, the game folder is `<program>-game` or `game` here or beside the
/// program, or else this folder or the program's own, for a build copied in with the game's
/// files.
pub(crate) fn default_folder(game: &Game) -> String {
    let program = std::env::current_exe().ok().and_then(|path| Some(path.parent()?.to_path_buf()));
    // With the XDG folders chosen, an unpacked disc is in the data folder.
    let bases = [Some(std::path::PathBuf::new()), program.clone(), host::launcher::files_folder()];
    let own = own_folder_name();
    let mut places: Vec<std::path::PathBuf> = bases.into_iter().flatten().flat_map(|base| [base.join(&own), base.join(PLAIN_FOLDER)]).collect();
    places.push(std::path::PathBuf::from("."));
    places.extend(program);
    let first_file = game.modules[0].file;
    let found = places.iter().map(|place| place.to_string_lossy().to_string()).find(|place| find_file(place, first_file).is_some());
    found.unwrap_or(own)
}

/// Checks the files the code was recompiled from, before anything starts.
pub(crate) fn check_files(game: &Game, folder: &str) -> Result<(), String> {
    folder_fit(game, folder).map(|_| ())
}

/// `check_files`, telling whether the folder holds a release nobody tried.
fn folder_fit(game: &Game, folder: &str) -> Result<bool, String> {
    let mut missing = Vec::new();
    let mut different = Vec::new();
    let mut protected = Vec::new();
    let mut untested = false;
    for module in game.modules {
        match find_program(folder, module.file) {
            None => missing.push(module.file),
            Some(path) => {
                let file = std::fs::read(&path).unwrap_or_default();
                match checked_file(module, &path.display().to_string(), &file) {
                    Fit::Supported => {}
                    Fit::Untested => untested = true,
                    Fit::Different(PROTECTED) => protected.push(module.file),
                    Fit::Different(_) => different.push(module.file),
                }
            }
        }
    }
    if missing.is_empty() && different.is_empty() && protected.is_empty() {
        return Ok(untested);
    }
    let absolute = std::fs::canonicalize(folder).map_or(folder.to_string(), |path| path.display().to_string());
    let mut text = format!("{} can't start, because of the files in this folder:\n{absolute}\n", game.title);
    if !missing.is_empty() {
        text.push_str(&format!("\nMissing: {}\n", missing.join(", ")));
    }
    if !protected.is_empty() {
        text.push_str(&format!(
            "\nProtected with SafeDisc: {}\n\nSafeDisc keeps the game's program in an encrypted file that only its own disc check opens, and this port can't read it. Put the same version's program file without that protection in its place (the one an unprotected release of the game has), or pick the folder that has it with the launcher's row \"Add DRM-free program files\" (its zip or rar with \"Add DRM-free program archive\"): it is kept apart from your game files.\n",
            protected.join(", ")
        ));
    }
    if !different.is_empty() {
        text.push_str(&format!("\nFrom a different version: {}\n", different.join(", ")));
    }
    text.push_str(&format!(
        "\n{} needs {}.\n\nPut this program in the game's folder, or put the game's files in a folder named {} beside it, or start it with the folder as its argument.",
        game.title,
        game.needs,
        own_folder_name()
    ));
    Err(text)
}

fn find_file(folder: &str, name: &str) -> Option<std::path::PathBuf> {
    find_file_among(folder, name, FIXED_PROGRAMS)
}

/// The folder the launcher's "Add DRM-free program files" row keeps the player's files in, beside
/// the port's other files (`<program>-program`).
fn added_folder() -> std::path::PathBuf {
    host::launcher::files_folder().unwrap_or_default().join(format!("{}-program", host::launcher::program_name()))
}

/// The program file the player added, if there is one.
pub(crate) fn added_program() -> Option<std::path::PathBuf> {
    added_file(FIXED_NAME.0)
}

/// The file of the game's that the player added under this module name (`tin3_dxd.exe` or
/// `cw3220.dll`), if there is one.
fn added_file(name: &str) -> Option<std::path::PathBuf> {
    let name = name.rsplit('/').next().unwrap_or(name);
    Some(added_folder().join(name)).filter(|path| path.is_file())
}

/// Whether `data` is the game's own program (or a fixed one) and not a loader or launcher.
/// The program file added by the player stands in for whatever is under the program's name
/// that isn't.
fn added_in_place_of(module: &Module, data: &[u8], added: Option<&std::path::Path>) -> Option<Vec<u8>> {
    if !module.file.eq_ignore_ascii_case(FIXED_NAME.0) || has_game_code(data) {
        return None;
    }
    std::fs::read(added?).ok()
}

/// `find_file`, for the files the game is started from: a program under the module's name that
/// isn't the game's (a SafeDisc loader), with no fixed one beside it, gives way to the program
/// the player added. Not for looking for the game's folder, which no added file may decide.
fn find_program(folder: &str, name: &str) -> Option<std::path::PathBuf> {
    find_program_among(folder, name, FIXED_PROGRAMS, added_file(name).as_deref())
}

/// `find_file_among`, with the files the player added: the program stands in for what isn't
/// the game's, and any other file of the game's (the DLL the disc doesn't have as a file) is
/// taken from there when the folder lacks it.
fn find_program_among(folder: &str, name: &str, fixed: &[&str], added: Option<&std::path::Path>) -> Option<std::path::PathBuf> {
    let found = find_file_among(folder, name, fixed);
    if !name.eq_ignore_ascii_case(FIXED_NAME.0) {
        return found.or_else(|| added.map(std::path::Path::to_path_buf));
    }
    let taken = found.as_ref().is_some_and(|path| std::fs::read(path).is_ok_and(|data| has_game_code(&data)));
    // Only for a program that is there: with none in the folder it isn't a game folder, whatever
    // files were added (a folder of disc images would pass for one and nothing would be installed).
    match added {
        Some(added) if found.is_some() && !taken => Some(added.to_path_buf()),
        _ => found,
    }
}

/// The launcher's row for the files of a release without SafeDisc.
pub(crate) const ADD_ROW: &str = "Add DRM-free program files";

/// Takes the folder the player picked (a file in it works too): it has to hold the game's
/// program without SafeDisc (the same check a folder's program gets), and any other file of the
/// game's that it has (the DLL) has to fit too. They're copied into `added_folder`, where every
/// folder and disc image that has the game's data finds them. Gives the reason when not, with
/// nothing kept.
pub(crate) fn add_program(game: &Game, picked: &std::path::Path) -> Result<(), String> {
    if archive::kind_of(picked).is_some() {
        return add_program_from_archive(game, picked, &added_folder());
    }
    add_program_to(game, picked, &added_folder())
}

/// A release shared as a zip or rar: unpacked beside the added files, taken from the folder in
/// it that holds the program (releases come in a folder of their own, or two deep), and the
/// unpacked copy deleted again whatever the outcome.
fn add_program_from_archive(game: &Game, archive: &std::path::Path, folder: &std::path::Path) -> Result<(), String> {
    let mut name = folder.file_name().unwrap_or_default().to_os_string();
    name.push(".unpacking");
    let work = folder.with_file_name(name);
    let _ = std::fs::remove_dir_all(&work);
    let result = archive::extract(archive, &work).and_then(|()| {
        let inside = folder_with_program(game, &work, 4).ok_or_else(|| {
            let program = game.modules.first().map_or("the program", |module| module.file);
            format!("{} has no {program} (or Loma's fixed {}) in it. {} needs {}, with a program file without SafeDisc.", archive.display(), FIXED_NAME.1, game.title, game.needs)
        })?;
        add_program_to(game, &inside, folder)
    });
    let _ = std::fs::remove_dir_all(&work);
    result
}

/// The folder at or below `root` (to `deeper` levels) that holds the game's program.
fn folder_with_program(game: &Game, root: &std::path::Path, deeper: usize) -> Option<std::path::PathBuf> {
    let program = game.modules.first()?.file;
    if find_file_among(&root.display().to_string(), program, FIXED_PROGRAMS).is_some() {
        return Some(root.to_path_buf());
    }
    if deeper == 0 {
        return None;
    }
    let mut inside: Vec<_> = std::fs::read_dir(root).ok()?.flatten().map(|entry| entry.path()).filter(|path| path.is_dir()).collect();
    inside.sort();
    inside.iter().find_map(|folder| folder_with_program(game, folder, deeper - 1))
}

fn add_program_to(game: &Game, picked: &std::path::Path, folder: &std::path::Path) -> Result<(), String> {
    let source = if picked.is_dir() { picked } else { picked.parent().unwrap_or(picked) };
    let place = source.to_string_lossy().to_string();
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for (index, module) in game.modules.iter().enumerate() {
        let Some(path) = find_file_among(&place, module.file, FIXED_PROGRAMS) else {
            if index == 0 {
                return Err(format!("{place} has no {} (or Loma's fixed {}). {} needs {}, with a program file without SafeDisc.", module.file, FIXED_NAME.1, game.title, game.needs));
            }
            continue;
        };
        let data = std::fs::read(&path).map_err(|error| format!("{} can't be read: {error}", path.display()))?;
        match checked_file(module, &format!("added: {}", path.display()), &data) {
            Fit::Supported | Fit::Untested => {}
            Fit::Different(PROTECTED) => return Err(format!("{} is SafeDisc's loader: the game's program is in an encrypted file next to it, which this port can't read. Add a folder with a program file without that protection.", path.display())),
            Fit::Different(why) => return Err(format!("{} can't be used: {why}. {} needs {}, in files without SafeDisc.", path.display(), game.title, game.needs)),
        }
        let name = if index == 0 { FIXED_NAME.0 } else { module.file.rsplit('/').next().unwrap_or(module.file) };
        files.push((name.to_string(), data));
    }
    std::fs::create_dir_all(folder).map_err(|error| format!("couldn't make {}: {error}", folder.display()))?;
    for (name, data) in files {
        let target = folder.join(name);
        std::fs::write(&target, &data).map_err(|error| format!("couldn't write {}: {error}", target.display()))?;
    }
    Ok(())
}

/// Whether this is the game's own program: it has the section `CODE` (Borland's), which a
/// SafeDisc loader and the launchers fixes ship under the program's name don't.
fn has_game_code(data: &[u8]) -> bool {
    contains(&data[..data.len().min(0x400)], b"CODE\0\0\0\0")
}

/// `find_exact`, except that a file that isn't the game's program (a SafeDisc loader, a
/// launcher, nothing) under the program's name gives way to a fixed program beside it under
/// its own name, as in the Steam Deck folder.
fn find_file_among(folder: &str, name: &str, fixed: &[&str]) -> Option<std::path::PathBuf> {
    let found = find_exact(folder, name);
    if name.eq_ignore_ascii_case(FIXED_NAME.0) {
        let taken = found.as_ref().is_some_and(|path| std::fs::read(path).is_ok_and(|data| has_game_code(&data)));
        if !taken {
            let hash = |path: &std::path::PathBuf| std::fs::read(path).ok().map(|data| Sha256::digest(&data).iter().map(|byte| format!("{byte:02x}")).collect::<String>());
            if let Some(other) = find_exact(folder, FIXED_NAME.1).filter(|path| hash(path).is_some_and(|found| fixed.contains(&found.as_str()))) {
                return Some(other);
            }
        }
    }
    found
}

fn find_exact(folder: &str, name: &str) -> Option<std::path::PathBuf> {
    // A name may hold folders, such as `Z/WINZ.EXE` on a copy of a disc. Each
    // part is matched without regard to case.
    let mut path = std::path::PathBuf::from(folder);
    for part in name.split('/') {
        path = std::fs::read_dir(&path).ok()?.flatten().find(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case(part)).map(|entry| entry.path())?;
    }
    Some(path)
}

fn load_images(modules: &[Module], folder: &str) -> Vec<(String, pe::Image)> {
    modules
        .iter()
        .map(|module| {
            let path = find_program(folder, module.file).unwrap_or_else(|| panic!("{} is missing from {folder}", module.file));
            let file = std::fs::read(path).expect("a game file can't be read");
            // A CD patch's changes are taken off in memory: the data is the game's own.
            let file = patched::original(&file).unwrap_or(file);
            let mut image = pe::Image::parse(&file).expect("a game file isn't a 32-bit Windows program");
            image.rebase(module.base);
            // Other modules import it by its name alone, whatever folder it's in.
            (module.file.rsplit('/').next().unwrap_or(module.file).to_lowercase(), image)
        })
        .collect()
}

fn resolve(image: &pe::Image, others: &[(String, pe::Image)], cpu: &mut Cpu, known: &mut HashMap<String, u32>) {
    for import in &image.imports {
        let label = match &import.name {
            Some(name) => format!("{}!{name}", import.dll),
            None => format!("{}!#{}", import.dll, import.ordinal),
        };
        let export = others.iter().find(|(file, _)| *file == import.dll).and_then(|(_, other)| {
            other.exports.iter().find(|e| match &import.name {
                Some(name) => e.name.as_deref() == Some(name),
                None => e.ordinal == import.ordinal,
            })
        });
        let address = match export {
            Some(export) => export.address,
            None => *known.entry(label.clone()).or_insert_with(|| {
                let key = import.name.clone().unwrap_or_else(|| format!("#{}", import.ordinal));
                let function = host::find(&import.dll, &key);
                IMPORT_BASE + cpu.imports.push(Host { name: label.clone(), function }) as u32
            }),
        };
        cpu.w32(import.slot, address);
    }
}

fn start(game: &'static Game, folder: String, switches: Vec<bool>, mods: Vec<usize>, command: &'static str) {
    let table = game.table;
    let images = load_images(game.modules, &folder);
    let mut cpu = Cpu {
        eax: 0, ecx: 0, edx: 0, ebx: 0, esp: STACK_TOP - 0x100, ebp: 0, esi: 0, edi: 0,
        cf: false, zf: false, sf: false, of: false, df: false, parity: 1,
        fs_base: THREAD_BLOCK,
        st: [0.0; 8], top: 0, c0: false, c1: false, c2: false, c3: false, fpu_control: 0x27f,
        memory: crate::sys::reserve_memory(),
        functions: table.iter().copied().collect(),
        imports: crate::cpu::Imports::default(),
        host: Box::new(host::State::new(&folder)),
        trace: std::env::var_os("RECOMP_TRACE").is_some(),
        trace_filter: std::env::var("RECOMP_TRACE").ok().filter(|value| value != "1"),
        watched: HashMap::new(),
        watch_counts: HashMap::new(),
        profiling: false,
        hits: HashMap::new(),
        error_function: None,
    };
    crate::sys::protect_null_page(cpu.memory);
    println!(
        "memory: guest {:p} to {:p}, the game thread's host heap at {:p}",
        cpu.memory,
        cpu.memory.wrapping_add(1 << 32),
        &*cpu.host as *const host::State
    );
    let errors = cpu.host.script.steps.front().and_then(|step| step.strip_prefix("errors:").map(str::to_string));
    if let Some(address) = errors {
        cpu.host.script.steps.pop_front();
        cpu.error_function = u32::from_str_radix(&address, 16).ok();
        cpu.profiling = true;
    }
    // A script can name a DLL with a `watch:` first step, to log its exports.
    let watched = cpu.host.script.steps.front().and_then(|step| step.strip_prefix("watch:").map(str::to_string));
    if let Some(watched) = watched {
        cpu.host.script.steps.pop_front();
        for (name, image) in &images {
            if *name == watched.to_lowercase() {
                for export in &image.exports {
                    cpu.watched.insert(export.address, export.name.clone().unwrap_or_default());
                }
            }
        }
    }
    for (_, image) in &images {
        unsafe { std::ptr::copy_nonoverlapping(image.memory.as_ptr(), cpu.memory.add(image.base as usize), image.memory.len()) };
    }
    let mut known = HashMap::new();
    for (_, image) in &images {
        resolve(image, &images, &mut cpu, &mut known);
    }
    for ((_, address, _), on) in game.switches.iter().zip(switches) {
        if on {
            cpu.w32(*address, 1);
        }
    }
    cpu.w32(THREAD_BLOCK, 0xffff_ffff); // No exception handlers yet.
    cpu.w32(THREAD_BLOCK + 4, STACK_TOP);
    cpu.w32(THREAD_BLOCK + 8, STACK_TOP - STACK_SIZE);
    cpu.w32(THREAD_BLOCK + 0x18, THREAD_BLOCK);

    println!("{} modules loaded, {} functions, {} imports for the runtime", images.len(), table.len(), cpu.imports.len());
    if let Ok(path) = std::env::var("RECOMP_IMPORTS") {
        let _ = std::fs::write(path, cpu.imports.missing().join("\n"));
    }
    cpu.host.title = game.title;
    cpu.host.command = command;
    cpu.host.icon = game.icon;
    cpu.host.music = game.music;
    cpu.host.cd = game.cd;
    let start_values = host::noir::start_registry(game.registry, &cpu.host.folder);
    cpu.host.registry = host::registry::Registry::load(&cpu.host.folder, &start_values);
    cpu.host.mod_choices = game.mods.iter().zip(mods).map(|(row, chosen)| (row.file, chosen)).collect();
    let entry = images[0].1.entry;
    let order = start_order(&images);
    for (name, image) in images {
        cpu.host.modules.push(host::LoadedModule {
            name,
            base: image.base,
            entry: image.entry,
            exports: image.exports,
            started: !image.is_dll, // The program's entry point runs last, below.
        });
    }
    for name in order.iter().map(String::as_str).chain(STARTED_FIRST.iter().copied()) {
        if let Some(index) = cpu.host.modules.iter().position(|module| module.name == *name) {
            cpu.start_module(index);
        }
    }
    cpu.push(0); // Returning from here ends the game.
    cpu.call(entry);
    println!("the game's entry point returned");
}

/// The DLLs the program imports, directly or through another of the game's
/// DLLs, in the order Windows starts them: each after the DLLs it imports.
/// Dungeon Keeper 2's QMIXER.DLL has to start before the program, or its C
/// runtime has no thread-local storage when its threads start.
fn start_order(images: &[(String, pe::Image)]) -> Vec<String> {
    fn visit(name: &str, images: &[(String, pe::Image)], order: &mut Vec<String>, seen: &mut Vec<String>) {
        if seen.iter().any(|done| done == name) {
            return;
        }
        seen.push(name.to_string());
        let Some((_, image)) = images.iter().find(|(file, _)| file == name) else { return };
        let mut needed: Vec<&str> = image.imports.iter().map(|import| import.dll.as_str()).collect();
        needed.dedup();
        for dll in needed {
            visit(dll, images, order, seen);
        }
        if image.is_dll {
            order.push(name.to_string());
        }
    }
    let mut order = Vec::new();
    let mut seen = Vec::new();
    if let Some((program, _)) = images.first() {
        visit(program, images, &mut order, &mut seen);
    }
    order
}

/// What the player chose, on the command line or in the launcher.
pub struct Settings {
    pub folder: String,
    /// How many times 640x480 3D is drawn at, from 1 to 6.
    pub scale: u32,
    pub fullscreen: bool,
    /// Whether each picture waits for the display's refresh, so none is torn. Off by default.
    pub vsync: bool,
    /// Whether Glide is drawn by the processor, only as `--drawing=processor` asks: the
    /// launcher has no choice of it and none is saved, so the graphics card draws wherever
    /// it can.
    pub processor: bool,
    /// Anisotropic filtering on the graphics card: 1 (off), 2, 4, 8 or 16.
    pub anisotropy: u32,
    /// Anti-aliasing of Glide on the graphics card, samples per pixel: 1 (off, the default), 2, 4
    /// or 8 (`recomp_msaa`). The launcher's *Anti-aliasing* row, `--msaa=N`, or the hotkey's last
    /// choice.
    pub msaa: i32,
    /// How the picture is put in the window (`host::scaling`): the launcher's *Scaling* row,
    /// `--scaling=NAME`, or the hotkey's last choice.
    pub scaling: host::scaling::Mode,
    /// How much the colours are pushed (`--vivid=off|light|strong`, the *Vivid colours* row, the
    /// hotkey's last choice).
    pub vivid: host::scaling::Vivid,
    /// Whether settings, `recomp.log` and unpacked discs go to the XDG folders (Linux).
    pub xdg: bool,
    /// Whether later starts go straight into the game, past the launcher.
    pub skip_launcher: bool,
    /// One for each of the game's switches.
    pub switches: Vec<bool>,
    /// An index into the game's renderers.
    pub renderer: usize,
    /// An index into the game's languages.
    pub language: usize,
    /// One for each of the game's mod rows: the chosen value's index (0 is Off).
    pub mods: Vec<usize>,
}

/// What a mod's launcher check is told: the chosen game folder, and the
/// chosen text language's label, such as `English` (empty for a game with
/// no language list).
pub struct Choices<'a> {
    pub folder: &'a std::path::Path,
    pub language: &'a str,
}

/// A mod's check of the launcher's choices: two short lines of warning, or
/// `None` when all is well.
pub type LauncherCheck = fn(&Choices) -> Option<[String; 2]>;

/// The first warning any of the game's checks gives for these settings.
pub fn check_choices(game: &Game, settings: &Settings) -> Option<[String; 2]> {
    let language = game.languages.get(settings.language).map_or("", |(_, label)| *label);
    // For a disc, the checks read its copy, once there is one.
    let folder = files_of(game, &settings.folder);
    let choices = Choices { folder: std::path::Path::new(&folder), language };
    game.checks.iter().find_map(|check| check(&choices))
}

/// A mod's row in the launcher: the file in `mods/`, its label, the values it
/// steps through (`Off`, `On` for an On/Off row), the index it starts with,
/// and whether it's on the launcher's advanced page.
pub struct ModRow {
    pub file: &'static str,
    pub label: &'static str,
    pub values: &'static [&'static str],
    pub default: usize,
    pub advanced: bool,
}

impl ModRow {
    /// A value's index, from its name (ignoring case) or its number.
    pub fn find(&self, value: &str) -> Option<usize> {
        let value = value.trim();
        self.values.iter().position(|name| name.eq_ignore_ascii_case(value)).or_else(|| value.parse().ok().filter(|&at| at < self.values.len()))
    }
}

/// The renderer or language named by a label or a switch, ignoring case.
pub fn find_choice(choices: &[(&str, &str)], name: &str) -> Option<usize> {
    choices.iter().position(|(switch, label)| label.eq_ignore_ascii_case(name) || switch.eq_ignore_ascii_case(name))
}

/// The game's command line, with the chosen renderer's and language's switches in place of
/// any others from those lists.
fn command_with_choices(game: &Game, settings: &Settings) -> String {
    let lists = [(game.renderers, settings.renderer), (game.languages, settings.language)];
    let listed = |word: &str| lists.iter().any(|(list, _)| list.iter().any(|(switch, _)| switch.eq_ignore_ascii_case(word)));
    let mut words: Vec<&str> = game.command.split_whitespace().filter(|word| !listed(word)).collect();
    for (list, index) in lists {
        if let Some((chosen, _)) = list.get(index) {
            words.push(chosen);
        }
    }
    words.join(" ")
}

pub const DEFAULT_SCALE: u32 = 3;
pub const DEFAULT_ANISOTROPY: u32 = 16;

/// The nearest offered anisotropy at or below `wanted`: 1 (off), 2, 4, 8 or 16.
pub fn anisotropy_step(wanted: u32) -> u32 {
    [16, 8, 4, 2].into_iter().find(|&step| wanted >= step).unwrap_or(1)
}

/// Reads `[folder] [--scale=N] [--fullscreen] [--vsync=on|off] [--scaling=enhanced|smooth|sharp|pixel] [--vivid=off|light|strong]
/// [--drawing=processor|card] [--renderer=NAME] [--language=NAME]
/// [--mod-off=NAME] [--mod-on=NAME] [--mod=NAME:VALUE] [--play] [game switches]`. `--mod-off` picks a row's
/// first value and `--mod-on` its second; `--mod=` takes a value's name or number.
pub(crate) fn settings_from_arguments(game: &Game, arguments: &[String]) -> Settings {
    let has = |wanted: &str| arguments.iter().any(|argument| argument.eq_ignore_ascii_case(wanted));
    let scale = arguments.iter().find_map(|argument| argument.strip_prefix("--scale=")?.parse().ok());
    let scale = scale.or_else(|| std::env::var("RECOMP_SCALE").ok()?.parse().ok());
    Settings {
        folder: arguments.iter().find(|argument| !argument.starts_with("--")).cloned().unwrap_or_else(|| default_folder(game)),
        scale: scale.unwrap_or(DEFAULT_SCALE).clamp(1, 6),
        fullscreen: has("--fullscreen"),
        // Off unless asked or saved (user, 2026-12-11, with the launcher's VSync row). Every
        // earlier save wrote `vsync=1`, so those players keep On.
        vsync: has("--vsync=on"),
        processor: has("--drawing=processor"),
        anisotropy: arguments.iter().find_map(|argument| argument.strip_prefix("--anisotropy=")?.parse().ok()).map_or(DEFAULT_ANISOTROPY, anisotropy_step),
        msaa: recomp_msaa::from_arguments(arguments).unwrap_or(1),
        scaling: arguments.iter().find_map(|argument| host::scaling::Mode::from_name(argument.strip_prefix("--scaling=")?)).unwrap_or(host::scaling::DEFAULT),
        vivid: arguments.iter().find_map(|argument| host::scaling::Vivid::from_name(argument.strip_prefix("--vivid=")?)).unwrap_or(host::scaling::Vivid::Off),
        xdg: host::launcher::xdg_on(),
        skip_launcher: false,
        switches: game.switches.iter().map(|(name, _, _)| has(name)).collect(),
        renderer: arguments.iter().find_map(|argument| find_choice(game.renderers, argument.strip_prefix("--renderer=")?)).unwrap_or(0),
        language: arguments.iter().find_map(|argument| find_choice(game.languages, argument.strip_prefix("--language=")?)).unwrap_or(0),
        mods: game.mods.iter().map(|row| mod_from_arguments(row, arguments).unwrap_or(row.default)).collect(),
    }
}

/// The value a command line chose for a mod row, if it named the row.
pub fn mod_from_arguments(row: &ModRow, arguments: &[String]) -> Option<usize> {
    let named = |prefix: &str| arguments.iter().any(|argument| argument.strip_prefix(prefix).is_some_and(|name| name.eq_ignore_ascii_case(row.file)));
    let chosen = arguments.iter().find_map(|argument| {
        let (file, value) = argument.strip_prefix("--mod=")?.split_once(':')?;
        file.eq_ignore_ascii_case(row.file).then(|| row.find(value)).flatten()
    });
    chosen.or(if named("--mod-off=") { Some(0) } else if named("--mod-on=") { Some(1) } else { None })
}

/// Runs the game on a thread with a host stack deep enough for its calls.
pub fn run(game: &'static Game) {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    host::launcher::choose_folders(game, &arguments);
    crate::runlog::start(game.title, game.version, || host::launcher::settings_folder(game));
    report_crashes(game.title);
    let mut settings = settings_from_arguments(game, &arguments);
    host::launcher::snapshot(game, &settings);
    // The port's keys as the player set them, with or without the launcher.
    host::launcher::load_hotkeys(game);
    if host::launcher::wanted(&arguments) {
        // The launcher guesses no folder: it shows the one saved last time, or none to choose.
        if !arguments.iter().any(|argument| !argument.starts_with("--")) {
            settings.folder = String::new();
        }
        // A player starts in fullscreen unless they chose a window before
        // (the saved setting wins) or asked for one with `--window`.
        settings.fullscreen = !arguments.iter().any(|argument| argument == "--window");
        if host::launcher::skipped(game, &arguments, &mut settings) {
            // Straight into the game with the saved settings.
        } else {
            match host::launcher::show(game, settings) {
                host::launcher::Outcome::Start(chosen) => settings = chosen,
                host::launcher::Outcome::Quit => std::process::exit(0),
                host::launcher::Outcome::Unavailable(unchanged) => settings = unchanged,
            }
        }
        // A disc image that was deleted, or a disc taken out again: the copy made from it
        // runs, and the saved choice stays.
        if let Some(copy) = stand_in(game, &settings.folder) {
            settings.folder = copy;
        }
    }
    // The graphics code reads these when the game opens its window.
    std::env::set_var("RECOMP_SCALE", settings.scale.to_string());
    if settings.fullscreen {
        std::env::set_var("RECOMP_FULLSCREEN", "1");
    }
    // Only ever set: the player's own RECOMP_NO_VSYNC wins, as it does for tests.
    if !settings.vsync {
        std::env::set_var("RECOMP_NO_VSYNC", "1");
    }
    if std::env::var_os("RECOMP_ANISOTROPY").is_none() {
        std::env::set_var("RECOMP_ANISOTROPY", settings.anisotropy.to_string());
    }
    // The player's own RECOMP_MSAA wins, as it does for tests.
    if std::env::var_os("RECOMP_MSAA").is_none() {
        std::env::set_var("RECOMP_MSAA", settings.msaa.to_string());
    }
    // The player's own RECOMP_SCALING and RECOMP_VIVID win, as they do for tests.
    if std::env::var_os("RECOMP_VIVID").is_none() {
        std::env::set_var("RECOMP_VIVID", settings.vivid.name());
    }
    if std::env::var_os("RECOMP_SCALING").is_none() {
        std::env::set_var("RECOMP_SCALING", settings.scaling.name());
    }
    // The player's own RECOMP_GLIDE wins, as it does for tests.
    if settings.processor && std::env::var_os("RECOMP_GLIDE").is_none() {
        std::env::set_var("RECOMP_GLIDE", "cpu");
    }
    let command: &'static str = Box::leak(command_with_choices(game, &settings).into_boxed_str());
    let Settings { mut folder, switches, mods, .. } = settings;
    // A mounted CD or DVD stands for its drive, unless the game runs from it as it is.
    if check_files(game, &folder).is_err() {
        if let Some(drive) = disc_drive(std::path::Path::new(&folder)) {
            folder = drive.display().to_string();
        }
    }
    // One of the game's disc images stands for the folder it's in with the others.
    if let Some(set) = set_folder(game, std::path::Path::new(&folder)) {
        folder = set.display().to_string();
    }
    // A folder that holds only a disc image stands for that image.
    if std::path::Path::new(&folder).is_dir() && check_files(game, &folder).is_err() && disc_set(game, std::path::Path::new(&folder)).is_none() {
        if let Some(image) = host::disc::image_in(std::path::Path::new(&folder)) {
            folder = image.display().to_string();
        }
    }
    // A folder of the game's disc images, with no launcher to install from them.
    if disc_set(game, std::path::Path::new(&folder)).is_some() {
        match install_images(game, std::path::Path::new(&folder), &mut |_, _| {}) {
            Ok(installed) => folder = installed,
            Err(problem) => {
                host::video::show_error(game.title, &format!("{} can't use the disc images in this folder:\n{folder}\n\n{problem}\n\n{} needs {}.", game.title, game.title, game.needs));
                std::process::exit(1);
            }
        }
    }
    // The discs of a drive, with no launcher to ask for the next one: only a game that was
    // installed from them before can run.
    if numbered_disc(std::path::Path::new(&folder)).is_some() {
        match install_from_drive(game, std::path::Path::new(&folder), &mut |_, _| {}, &mut |_| false) {
            Ok(installed) => folder = installed,
            Err(problem) => {
                host::video::show_error(game.title, &format!("{} can't use the disc in this drive:\n{folder}\n\n{problem}\n\n{} needs {}.", game.title, game.title, game.needs));
                std::process::exit(1);
            }
        }
    }
    // A disc image given on the command line, with no launcher to unpack it.
    if host::disc::is_image(std::path::Path::new(&folder)) {
        match unpack_image(game, std::path::Path::new(&folder), &mut |_, _| {}) {
            Ok(unpacked) => folder = unpacked,
            Err(problem) => {
                host::video::show_error(game.title, &format!("{} can't use this disc image:\n{folder}\n\n{problem}.\n\n{} needs {}.", game.title, game.title, game.needs));
                std::process::exit(1);
            }
        }
    }
    // A game on a disc, or anywhere else read-only, with no launcher to copy it.
    if check_files(game, &folder).is_ok() {
        match copy_read_only(game, &folder, &mut |_, _| {}) {
            Ok(copied) => folder = copied,
            Err(problem) => {
                host::video::show_error(game.title, &problem);
                std::process::exit(1);
            }
        }
    }
    crate::runlog::line(&format!("game folder: {folder}\ncommand: {command}"));
    if let Err(text) = check_files(game, &folder) {
        crate::runlog::line(&text);
        host::video::show_error(game.title, &text);
        std::process::exit(1);
    }
    if let Err(error) = make_save_folder(std::path::Path::new(&folder)) {
        crate::runlog::line(&format!("couldn't make the save folder in {folder}: {error}"));
    }
    let thread = std::thread::Builder::new().name("game".into()).stack_size(HOST_STACK).spawn(move || start(game, folder, switches, mods, command));
    if thread.expect("couldn't start the game's thread").join().is_err() {
        std::process::exit(1);
    }
}
