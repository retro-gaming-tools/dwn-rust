//! The machine's CD and DVD drives, to look in when the install asks for the next disc: the
//! disc may be put in the same drive, or (a mounted image on Windows) show up as another one.
//! Meant for the shared disc crate once a second port wants it.

use std::path::PathBuf;

/// Whether a name in `/dev` is an optical drive: `sr0`, `sr1`, and so on.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(super) fn is_optical_name(name: &str) -> bool {
    name.strip_prefix("sr").is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
}

/// The drives that can hold a disc, whether there is one in them or not, as the disc crate
/// opens them (`/dev/sr0`, `\\.\D:`).
#[cfg(target_os = "linux")]
pub(super) fn optical_drives() -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir("/dev")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| is_optical_name(&entry.file_name().to_string_lossy()))
        .map(|entry| entry.path())
        .collect();
    found.sort();
    found
}

#[cfg(windows)]
pub(super) fn optical_drives() -> Vec<PathBuf> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetDriveTypeW(root: *const u16) -> u32;
    }
    const DRIVE_CDROM: u32 = 5;
    ('A'..='Z')
        .filter(|letter| {
            let root: Vec<u16> = format!("{letter}:\\").encode_utf16().chain(std::iter::once(0)).collect();
            let kind = unsafe { GetDriveTypeW(root.as_ptr()) };
            kind == DRIVE_CDROM
        })
        .map(|letter| PathBuf::from(format!(r"\\.\{letter}:")))
        .collect()
}

#[cfg(not(any(target_os = "linux", windows)))]
pub(super) fn optical_drives() -> Vec<PathBuf> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_optical_names_in_dev_are_drives() {
        assert!(is_optical_name("sr0") && is_optical_name("sr12"));
        // Disks and their partitions, and a bare prefix, are not.
        assert!(!is_optical_name("sda") && !is_optical_name("sda1") && !is_optical_name("sr") && !is_optical_name("sr0p1") && !is_optical_name("srx"));
    }
}
