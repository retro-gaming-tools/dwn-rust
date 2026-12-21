//! Takes the files of a release out of a `.zip` or `.rar` the player picked, for the
//! launcher's row "Add DRM-free program archive": the TCA release and Loma's fix are shared as such.
//!
//! A zip is read here, with no crate: its central directory and a small inflate (the decoder
//! of zlib's `puff.c`). A rar's compression is proprietary and has no reader of its own in
//! Rust, so it's handed to an unpacker the player has (`bsdtar`, `unrar` or 7-Zip; Windows
//! brings `tar`), and refused with a message when there's none. Nothing here reads game data.

use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

/// What a file is, by its first bytes (so a renamed archive still counts).
#[derive(Debug, PartialEq, Clone, Copy)]
pub(super) enum Kind {
    Zip,
    Rar,
}

pub(super) fn kind_of(path: &Path) -> Option<Kind> {
    use std::io::Read;
    let mut start = [0u8; 8];
    let read = std::fs::File::open(path).ok()?.read(&mut start).ok()?;
    kind_of_bytes(&start[..read])
}

fn kind_of_bytes(start: &[u8]) -> Option<Kind> {
    if start.starts_with(b"PK\x03\x04") || start.starts_with(b"PK\x05\x06") {
        Some(Kind::Zip)
    } else if start.starts_with(b"Rar!\x1a\x07") {
        Some(Kind::Rar)
    } else {
        None
    }
}

/// The most an archive may unpack to, so a made-up one can't fill the disk.
const LARGEST: u64 = 1 << 30;

/// Unpacks `archive` into the folder `target` (made if it's not there).
pub(super) fn extract(archive: &Path, target: &Path) -> Result<(), String> {
    std::fs::create_dir_all(target).map_err(|error| format!("couldn't make {}: {error}", target.display()))?;
    match kind_of(archive) {
        Some(Kind::Zip) => {
            let data = std::fs::read(archive).map_err(|error| format!("{} can't be read: {error}", archive.display()))?;
            unzip(&data, target).map(drop).map_err(|why| format!("{} can't be unpacked: {why}.", archive.display()))
        }
        Some(Kind::Rar) => unrar(archive, target),
        None => Err(format!("{} is neither a zip nor a rar archive.", archive.display())),
    }
}

// ---- rar, through an unpacker the player has ----

/// The unpackers to try for a rar, with their arguments, best first.
fn rar_commands(archive: &Path, target: &Path) -> Vec<(&'static str, Vec<String>)> {
    let archive = archive.display().to_string();
    let target_text = target.display().to_string();
    let mut commands: Vec<(&'static str, Vec<String>)> = vec![
        // libarchive's tar reads rar; Windows 10 and later have it as `tar`.
        ("bsdtar", vec!["-xf".into(), archive.clone(), "-C".into(), target_text.clone()]),
        ("unrar", vec!["x".into(), "-o+".into(), "-y".into(), "-inul".into(), archive.clone(), format!("{target_text}{}", std::path::MAIN_SEPARATOR)]),
        ("7z", vec!["x".into(), "-y".into(), format!("-o{target_text}"), archive.clone()]),
        ("7zz", vec!["x".into(), "-y".into(), format!("-o{target_text}"), archive.clone()]),
        ("7za", vec!["x".into(), "-y".into(), format!("-o{target_text}"), archive.clone()]),
    ];
    if cfg!(windows) {
        commands.insert(1, ("tar", vec!["-xf".into(), archive, "-C".into(), target_text]));
    }
    commands
}

fn unrar(archive: &Path, target: &Path) -> Result<(), String> {
    for (program, arguments) in rar_commands(archive, target) {
        let ran = Command::new(program).args(&arguments).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        // Not installed, or it couldn't read this one: the next may.
        if ran.is_ok_and(|status| status.success()) && std::fs::read_dir(target).is_ok_and(|mut files| files.next().is_some()) {
            return Ok(());
        }
    }
    Err(format!(
        "{} is a rar archive, and no program here can unpack one (looked for bsdtar, unrar and 7-Zip). Install one of them, or unpack the archive yourself and choose its folder.",
        archive.display()
    ))
}

// ---- zip ----

fn u16_at(data: &[u8], at: usize) -> Result<usize, String> {
    data.get(at..at + 2).map(|bytes| u16::from_le_bytes([bytes[0], bytes[1]]) as usize).ok_or_else(|| "the archive is damaged".to_string())
}

fn u32_at(data: &[u8], at: usize) -> Result<usize, String> {
    data.get(at..at + 4).map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize).ok_or_else(|| "the archive is damaged".to_string())
}

/// The relative path a name in an archive stands for, or `None` for a folder. A name that
/// leads out of the target folder, or names a drive, is refused: archives are made by others.
fn safe_path(name: &str) -> Result<Option<PathBuf>, String> {
    let name = name.replace('\\', "/");
    if name.ends_with('/') {
        return Ok(None);
    }
    let mut path = PathBuf::new();
    for part in Path::new(&name).components() {
        match part {
            Component::Normal(part) if !part.to_string_lossy().contains(':') => path.push(part),
            Component::CurDir => {}
            _ => return Err(format!("it holds a file named {name:?}, which leads out of its folder")),
        }
    }
    Ok((!path.as_os_str().is_empty()).then_some(path))
}

/// Unpacks a zip's files into `target`; says how many. Stored and deflated files only, with no
/// password and no zip64 (a release's few files are neither).
fn unzip(data: &[u8], target: &Path) -> Result<usize, String> {
    // The end record is the last 22 bytes, or before a comment of up to 64 KiB.
    let last = data.len().checked_sub(22).ok_or("the archive is damaged")?;
    let end = (0..=last.min(65535)).map(|back| last - back).find(|&at| data[at..].starts_with(b"PK\x05\x06")).ok_or("it has no list of files: the archive is damaged")?;
    let entries = u16_at(data, end + 10)?;
    let mut at = u32_at(data, end + 16)?;
    if entries == 0xffff || at == 0xffff_ffff {
        return Err("zip64 archives aren't supported".to_string());
    }
    let mut total = 0u64;
    let mut count = 0;
    for _ in 0..entries {
        if !data.get(at..).is_some_and(|rest| rest.starts_with(b"PK\x01\x02")) {
            return Err("the archive's list of files is damaged".to_string());
        }
        let flags = u16_at(data, at + 8)?;
        let method = u16_at(data, at + 10)?;
        let crc = u32_at(data, at + 16)? as u32;
        let packed = u32_at(data, at + 20)?;
        let size = u32_at(data, at + 24)?;
        let (name_length, extra_length, comment_length) = (u16_at(data, at + 28)?, u16_at(data, at + 30)?, u16_at(data, at + 32)?);
        let local = u32_at(data, at + 42)?;
        let name = String::from_utf8_lossy(data.get(at + 46..at + 46 + name_length).ok_or("the archive is damaged")?).into_owned();
        at += 46 + name_length + extra_length + comment_length;
        let Some(relative) = safe_path(&name)? else { continue };
        if flags & 1 != 0 {
            return Err(format!("{name} is protected with a password"));
        }
        if packed == 0xffff_ffff || size == 0xffff_ffff {
            return Err("zip64 archives aren't supported".to_string());
        }
        total += size as u64;
        if total > LARGEST {
            return Err("it unpacks to more than 1 GB".to_string());
        }
        // The file's own header says where its data starts (its name and extra differ from the list's).
        if !data.get(local..).is_some_and(|rest| rest.starts_with(b"PK\x03\x04")) {
            return Err(format!("{name}'s header is damaged"));
        }
        let start = local + 30 + u16_at(data, local + 26)? + u16_at(data, local + 28)?;
        let stored = data.get(start..start + packed).ok_or_else(|| format!("{name} is cut short"))?;
        let contents = match method {
            0 => stored.to_vec(),
            8 => inflate(stored, size).map_err(|why| format!("{name}: {why}"))?,
            other => return Err(format!("{name} uses compression method {other}, which isn't supported")),
        };
        if contents.len() != size || crc32(&contents) != crc {
            return Err(format!("{name} doesn't match its checksum: the archive is damaged"));
        }
        let path = target.join(relative);
        std::fs::create_dir_all(path.parent().unwrap_or(target)).map_err(|error| format!("couldn't make a folder for {name}: {error}"))?;
        std::fs::write(&path, contents).map_err(|error| format!("couldn't write {}: {error}", path.display()))?;
        count += 1;
    }
    Ok(count)
}

fn crc32(data: &[u8]) -> u32 {
    let table: Vec<u32> = (0..256u32).map(|byte| (0..8).fold(byte, |value, _| if value & 1 != 0 { 0xedb8_8320 ^ (value >> 1) } else { value >> 1 })).collect();
    !data.iter().fold(!0u32, |crc, &byte| table[((crc ^ byte as u32) & 0xff) as usize] ^ (crc >> 8))
}

// ---- inflate (RFC 1951), as zlib's puff.c does it ----

struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    buffer: u32,
    count: u32,
}

impl Bits<'_> {
    fn take(&mut self, need: u32) -> Result<u32, String> {
        while self.count < need {
            let byte = *self.data.get(self.at).ok_or("the compressed data ends early")?;
            self.at += 1;
            self.buffer |= (byte as u32) << self.count;
            self.count += 8;
        }
        let value = self.buffer & ((1u32 << need) - 1);
        self.buffer = self.buffer.checked_shr(need).unwrap_or(0);
        self.count -= need;
        Ok(value)
    }
}

/// A canonical Huffman code: how many codes each length has, and the symbols in code order.
struct Huffman {
    count: [u16; 16],
    symbol: Vec<u16>,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Huffman {
        let mut count = [0u16; 16];
        for &length in lengths {
            count[length as usize] += 1;
        }
        let mut offsets = [0u16; 16];
        for length in 1..15 {
            offsets[length + 1] = offsets[length] + count[length];
        }
        let mut symbol = vec![0u16; lengths.len()];
        for (value, &length) in lengths.iter().enumerate() {
            if length != 0 {
                symbol[offsets[length as usize] as usize] = value as u16;
                offsets[length as usize] += 1;
            }
        }
        Huffman { count, symbol }
    }

    fn decode(&self, bits: &mut Bits) -> Result<u16, String> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for length in 1..16 {
            code |= bits.take(1)? as i32;
            let count = self.count[length] as i32;
            if code - count < first {
                return self.symbol.get((index + (code - first)) as usize).copied().ok_or_else(|| "the compressed data is damaged".to_string());
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err("the compressed data is damaged".to_string())
    }
}

const LENGTH_BASE: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LENGTH_EXTRA: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DISTANCE_BASE: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
const DISTANCE_EXTRA: [u8; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];

/// Decompresses a raw deflate stream that is `size` bytes long once done; more output than
/// that is refused, whatever the stream claims.
fn inflate(data: &[u8], size: usize) -> Result<Vec<u8>, String> {
    let mut bits = Bits { data, at: 0, buffer: 0, count: 0 };
    let mut out: Vec<u8> = Vec::with_capacity(size.min(1 << 26));
    loop {
        let last = bits.take(1)?;
        match bits.take(2)? {
            0 => {
                bits.buffer = 0;
                bits.count = 0;
                let length = u16_at(data, bits.at)?;
                let inverse = u16_at(data, bits.at + 2)?;
                if length != !inverse & 0xffff {
                    return Err("a stored block is damaged".to_string());
                }
                let block = data.get(bits.at + 4..bits.at + 4 + length).ok_or("the compressed data ends early")?;
                if out.len() + length > size {
                    return Err("it unpacks to more than it says".to_string());
                }
                out.extend_from_slice(block);
                bits.at += 4 + length;
            }
            1 => {
                let mut lengths = [8u8; 288];
                lengths[144..256].fill(9);
                lengths[256..280].fill(7);
                inflate_codes(&mut bits, &mut out, size, &Huffman::new(&lengths), &Huffman::new(&[5u8; 30]))?;
            }
            2 => {
                let (literals, distances) = dynamic_codes(&mut bits)?;
                inflate_codes(&mut bits, &mut out, size, &literals, &distances)?;
            }
            _ => return Err("the compressed data is damaged".to_string()),
        }
        if last == 1 {
            return Ok(out);
        }
    }
}

fn dynamic_codes(bits: &mut Bits) -> Result<(Huffman, Huffman), String> {
    const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
    let literals = bits.take(5)? as usize + 257;
    let distances = bits.take(5)? as usize + 1;
    let code_lengths = bits.take(4)? as usize + 4;
    if literals > 286 || distances > 30 {
        return Err("the compressed data is damaged".to_string());
    }
    let mut lengths = [0u8; 320];
    for &slot in ORDER.iter().take(code_lengths) {
        lengths[slot] = bits.take(3)? as u8;
    }
    let code = Huffman::new(&lengths[..19]);
    let mut index = 0;
    let mut all = [0u8; 320];
    while index < literals + distances {
        let symbol = code.decode(bits)?;
        if symbol < 16 {
            all[index] = symbol as u8;
            index += 1;
            continue;
        }
        let (value, repeat) = match symbol {
            16 => (*all.get(index.wrapping_sub(1)).filter(|_| index > 0).ok_or("the compressed data is damaged")?, 3 + bits.take(2)? as usize),
            17 => (0, 3 + bits.take(3)? as usize),
            _ => (0, 11 + bits.take(7)? as usize),
        };
        if index + repeat > literals + distances {
            return Err("the compressed data is damaged".to_string());
        }
        all[index..index + repeat].fill(value);
        index += repeat;
    }
    Ok((Huffman::new(&all[..literals]), Huffman::new(&all[literals..literals + distances])))
}

fn inflate_codes(bits: &mut Bits, out: &mut Vec<u8>, size: usize, literals: &Huffman, distances: &Huffman) -> Result<(), String> {
    loop {
        let symbol = literals.decode(bits)? as usize;
        match symbol {
            0..=255 => {
                if out.len() >= size {
                    return Err("it unpacks to more than it says".to_string());
                }
                out.push(symbol as u8);
            }
            256 => return Ok(()),
            _ => {
                let symbol = symbol - 257;
                if symbol >= LENGTH_BASE.len() {
                    return Err("the compressed data is damaged".to_string());
                }
                let length = LENGTH_BASE[symbol] as usize + bits.take(LENGTH_EXTRA[symbol] as u32)? as usize;
                let far = distances.decode(bits)? as usize;
                if far >= DISTANCE_BASE.len() {
                    return Err("the compressed data is damaged".to_string());
                }
                let distance = DISTANCE_BASE[far] as usize + bits.take(DISTANCE_EXTRA[far] as u32)? as usize;
                if distance > out.len() || out.len() + length > size {
                    return Err("the compressed data is damaged".to_string());
                }
                for _ in 0..length {
                    out.push(out[out.len() - distance]);
                }
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    // Made with Python's zlib and zipfile (`analysis/noir-install/gen_zip_vectors.py`).
    const DYNAMIC_DEFLATE: &[u8] = &[21, 144, 217, 9, 0, 81, 8, 3, 91, 177, 181, 128, 15, 20, 36, 130, 71, 255, 235, 126, 41, 50, 38, 26, 186, 207, 100, 203, 98, 221, 134, 177, 104, 155, 148, 117, 237, 149, 238, 8, 55, 211, 196, 88, 73, 150, 239, 155, 246, 141, 2, 48, 165, 49, 100, 186, 71, 180, 96, 97, 192, 33, 3, 103, 153, 104, 106, 107, 231, 19, 244, 196, 33, 75, 85, 90, 59, 59, 61, 248, 23, 68, 251, 205, 22, 120, 91, 106, 213, 226, 167, 65, 133, 75, 111, 226, 70, 115, 146, 153, 35, 70, 188, 17, 206, 217, 42, 58, 198, 206, 0, 145, 183, 183, 235, 67, 3, 93, 97, 179, 24, 74, 133, 106, 61, 61, 116, 233, 165, 179, 5, 121, 153, 233, 37, 109, 61, 61, 27, 138, 213, 66, 63, 45, 82, 229, 149, 233, 30, 82, 35, 178, 41, 39, 207, 42, 158, 5, 231, 169, 101, 193, 186, 38, 158, 184, 19, 204, 183, 221, 8, 231, 147, 22, 117, 23, 112, 186, 174, 137, 86, 188, 179, 148, 73, 179, 63, 78, 147, 227, 173, 205, 156, 43, 137, 228, 221, 185, 239, 145, 46, 247, 30, 216, 149, 38, 185, 130, 233, 23, 167, 123, 113, 85, 187, 155, 124];
    /// A zip of `tca/tin3_dxd.exe` (`"program "` thirty times, deflated) and `tca/cw3220.dll`
    /// (`"library"`, stored).
    pub(crate) const ZIP: &[u8] = &[80, 75, 3, 4, 20, 0, 0, 0, 8, 0, 0, 0, 33, 0, 52, 25, 64, 114, 13, 0, 0, 0, 240, 0, 0, 0, 16, 0, 0, 0, 116, 99, 97, 47, 116, 105, 110, 51, 95, 100, 120, 100, 46, 101, 120, 101, 43, 40, 202, 79, 47, 74, 204, 85, 40, 24, 33, 52, 0, 80, 75, 3, 4, 20, 0, 0, 0, 0, 0, 0, 0, 33, 0, 188, 152, 128, 161, 7, 0, 0, 0, 7, 0, 0, 0, 14, 0, 0, 0, 116, 99, 97, 47, 99, 119, 51, 50, 50, 48, 46, 100, 108, 108, 108, 105, 98, 114, 97, 114, 121, 80, 75, 1, 2, 20, 3, 20, 0, 0, 0, 8, 0, 0, 0, 33, 0, 52, 25, 64, 114, 13, 0, 0, 0, 240, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 1, 0, 0, 0, 0, 116, 99, 97, 47, 116, 105, 110, 51, 95, 100, 120, 100, 46, 101, 120, 101, 80, 75, 1, 2, 20, 3, 20, 0, 0, 0, 0, 0, 0, 0, 33, 0, 188, 152, 128, 161, 7, 0, 0, 0, 7, 0, 0, 0, 14, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 1, 59, 0, 0, 0, 116, 99, 97, 47, 99, 119, 51, 50, 50, 48, 46, 100, 108, 108, 80, 75, 5, 6, 0, 0, 0, 0, 2, 0, 2, 0, 122, 0, 0, 0, 110, 0, 0, 0, 0, 0];
    pub(crate) const ZIP_OUT_OF_THE_FOLDER: &[u8] = &[80, 75, 3, 4, 20, 0, 0, 0, 0, 0, 0, 0, 33, 0, 131, 22, 220, 140, 1, 0, 0, 0, 1, 0, 0, 0, 11, 0, 0, 0, 46, 46, 47, 101, 118, 105, 108, 46, 116, 120, 116, 120, 80, 75, 1, 2, 20, 3, 20, 0, 0, 0, 0, 0, 0, 0, 33, 0, 131, 22, 220, 140, 1, 0, 0, 0, 1, 0, 0, 0, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 1, 0, 0, 0, 0, 46, 46, 47, 101, 118, 105, 108, 46, 116, 120, 116, 80, 75, 5, 6, 0, 0, 0, 0, 1, 0, 1, 0, 57, 0, 0, 0, 42, 0, 0, 0, 0, 0];

    /// The text the vectors were made from: a fixed generator over a few letters.
    fn text(length: usize) -> Vec<u8> {
        let letters = b"etaoin shrdlu";
        let mut x: u64 = 12345;
        (0..length)
            .map(|_| {
                x = (x * 1103515245 + 12345) & 0x7fff_ffff;
                letters[((x >> 16) as usize) % letters.len()]
            })
            .collect()
    }

    fn folder(test: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("archive-test-{}-{test}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn a_dynamic_huffman_block_inflates_to_the_text_it_was_made_from() {
        assert_eq!(inflate(DYNAMIC_DEFLATE, 400), Ok(text(400)));
    }

    #[test]
    fn a_long_stream_with_matches_far_back_inflates_exactly() {
        // 20000 bytes of the text, twice: the second half is matched against the first at a
        // distance of 20000 (`analysis/noir-install/gen_large_vector.py`, made-up text).
        let packed = include_bytes!("archive_large.deflate");
        let mut expected = text(20000);
        expected.extend(text(20000));
        let out = inflate(packed, 40000).unwrap();
        assert_eq!(out.len(), expected.len());
        assert!(out == expected, "the decoded bytes differ");
    }

    #[test]
    fn a_stored_block_and_a_limit_on_the_size() {
        // Final, stored: length 3 and its complement, then the bytes.
        let stored = [1, 3, 0, 0xfc, 0xff, b'a', b'b', b'c'];
        assert_eq!(inflate(&stored, 3), Ok(b"abc".to_vec()));
        assert!(inflate(&stored, 2).is_err(), "more than the size says is refused");
        assert!(inflate(&stored[..6], 3).is_err(), "cut short");
        assert!(inflate(DYNAMIC_DEFLATE, 100).is_err(), "a stream that unpacks to more than its size says");
        assert!(inflate(&DYNAMIC_DEFLATE[..40], 400).is_err());
    }

    #[test]
    fn the_crc_is_the_zip_one() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn a_zip_is_unpacked_with_its_folders() {
        let target = folder("unzip");
        let count = unzip(ZIP, &target);
        let program = std::fs::read(target.join("tca/tin3_dxd.exe")).ok();
        let library = std::fs::read(target.join("tca/cw3220.dll")).ok();
        std::fs::remove_dir_all(&target).unwrap();
        assert_eq!(count, Ok(2));
        assert_eq!(program, Some(b"program ".repeat(30)));
        assert_eq!(library, Some(b"library".to_vec()));
    }

    #[test]
    fn a_damaged_zip_is_refused_and_a_name_leading_out_of_the_folder_too() {
        let target = folder("damaged");
        let mut flipped = ZIP.to_vec();
        // The last byte of the stored file's data, just before the list of files (two entries of
        // 46 bytes with their names of 16 and 14, and the 22 of the end record): its checksum no
        // longer fits.
        flipped[ZIP.len() - (22 + 46 + 16 + 46 + 14) - 1] ^= 1;
        let damaged = unzip(&flipped, &target);
        let cut = unzip(&ZIP[..ZIP.len() - 30], &target);
        let outside = unzip(ZIP_OUT_OF_THE_FOLDER, &target);
        let nothing_outside = !target.parent().unwrap().join("evil.txt").exists();
        let empty = unzip(b"", &target);
        std::fs::remove_dir_all(&target).unwrap();
        assert!(damaged.is_err(), "{damaged:?}");
        assert!(cut.is_err(), "{cut:?}");
        assert!(outside.unwrap_err().contains("leads out of its folder"));
        assert!(nothing_outside);
        assert!(empty.is_err());
    }

    #[test]
    fn archives_are_told_by_their_first_bytes() {
        assert_eq!(kind_of_bytes(ZIP), Some(Kind::Zip));
        assert_eq!(kind_of_bytes(b"PK\x05\x06"), Some(Kind::Zip));
        assert_eq!(kind_of_bytes(b"Rar!\x1a\x07\x01\x00"), Some(Kind::Rar));
        assert_eq!(kind_of_bytes(b"MZ\x90\x00"), None);
        assert_eq!(kind_of_bytes(b""), None);
    }

    #[test]
    fn a_rar_is_given_to_an_unpacker_with_the_archive_and_the_folder() {
        let commands = rar_commands(Path::new("/in/release.rar"), Path::new("/out/folder"));
        let programs: Vec<&str> = commands.iter().map(|(program, _)| *program).collect();
        assert!(programs.starts_with(&["bsdtar"]) && programs.contains(&"unrar") && programs.contains(&"7z"), "{programs:?}");
        for (program, arguments) in &commands {
            let all = arguments.join(" ");
            assert!(all.contains("/in/release.rar") && all.contains("/out/folder"), "{program}: {all}");
        }
    }

    #[test]
    fn something_that_isnt_an_archive_is_said_so() {
        let target = folder("neither");
        let file = target.join("plain.txt");
        std::fs::write(&file, "text").unwrap();
        let problem = extract(&file, &target.join("out")).unwrap_err();
        std::fs::remove_dir_all(&target).unwrap();
        assert!(problem.contains("neither a zip nor a rar"), "{problem}");
    }
}
