//! Checksum and small safe ZIP extraction helpers for portable updates.

use flate2::read::DeflateDecoder;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::Path;

/// Maximum extracted size of one file and of the whole archive.
const MAX_FILE_BYTES: usize = 512 * 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 1024 * 1024 * 1024;

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// The lowercase SHA-256 recorded for `asset` in a `SHA256SUMS.txt`.
pub(crate) fn parse_checksum(sums: &str, asset: &str) -> Option<String> {
    for line in sums.lines() {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?;
        let name = name.trim_start_matches('*');
        if name == asset && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

/// Extracts the regular files directly inside `expected_top` from a portable
/// update zip into `dest`. Other folders and unsafe paths are refused.
pub(crate) fn extract_portable_zip(
    archive: &[u8],
    expected_top: &str,
    dest: &Path,
) -> Result<(), String> {
    let eocd = find_eocd(archive).ok_or_else(|| "invalid update archive".to_owned())?;
    let entries = u16::from_le_bytes([archive[eocd + 10], archive[eocd + 11]]) as usize;
    let cd_size = u32::from_le_bytes(archive[eocd + 12..eocd + 16].try_into().unwrap()) as usize;
    let cd_offset = u32::from_le_bytes(archive[eocd + 16..eocd + 20].try_into().unwrap()) as usize;
    if entries == 0
        || entries == u16::MAX as usize
        || cd_offset == u32::MAX as usize
        || cd_offset
            .checked_add(cd_size)
            .is_none_or(|end| end > archive.len())
    {
        return Err("invalid update archive directory".into());
    }
    fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    let mut cursor = cd_offset;
    let mut total = 0usize;
    let prefix = format!("{expected_top}/");
    let mut extracted = 0usize;
    for _ in 0..entries {
        let header = archive
            .get(cursor..cursor + 46)
            .ok_or_else(|| "truncated update archive directory".to_owned())?;
        if header[..4] != [0x50, 0x4b, 0x01, 0x02] {
            return Err("invalid update archive entry".into());
        }
        let method = u16::from_le_bytes([header[10], header[11]]);
        let compressed = u32::from_le_bytes(header[20..24].try_into().unwrap()) as usize;
        let uncompressed = u32::from_le_bytes(header[24..28].try_into().unwrap()) as usize;
        let name_len = u16::from_le_bytes([header[28], header[29]]) as usize;
        let extra_len = u16::from_le_bytes([header[30], header[31]]) as usize;
        let comment_len = u16::from_le_bytes([header[32], header[33]]) as usize;
        let local_offset = u32::from_le_bytes(header[42..46].try_into().unwrap()) as usize;
        let name_bytes = archive
            .get(cursor + 46..cursor + 46 + name_len)
            .ok_or_else(|| "truncated update archive name".to_owned())?;
        cursor = cursor
            .checked_add(46 + name_len + extra_len + comment_len)
            .ok_or_else(|| "invalid update archive entry size".to_owned())?;
        if cursor > cd_offset + cd_size {
            return Err("update archive directory overrun".into());
        }
        let name = std::str::from_utf8(name_bytes)
            .map_err(|_| "update archive names must be UTF-8".to_owned())?
            .replace('\\', "/");
        if name.ends_with('/') {
            continue;
        }
        let Some(relative) = name.strip_prefix(&prefix) else {
            continue;
        };
        if relative.is_empty()
            || relative.contains('/')
            || relative == "data"
            || relative == ".."
            || relative == "."
        {
            return Err(format!("unsafe update archive entry: {name}"));
        }
        if uncompressed > MAX_FILE_BYTES || total.saturating_add(uncompressed) > MAX_TOTAL_BYTES {
            return Err("update archive is too large".into());
        }
        let local = archive
            .get(local_offset..local_offset + 30)
            .ok_or_else(|| "truncated update archive local header".to_owned())?;
        if local[..4] != [0x50, 0x4b, 0x03, 0x04] {
            return Err("invalid update archive local header".into());
        }
        let local_name = u16::from_le_bytes([local[26], local[27]]) as usize;
        let local_extra = u16::from_le_bytes([local[28], local[29]]) as usize;
        let data_start = local_offset
            .checked_add(30 + local_name + local_extra)
            .ok_or_else(|| "invalid update archive data offset".to_owned())?;
        let data_end = data_start
            .checked_add(compressed)
            .filter(|end| *end <= archive.len())
            .ok_or_else(|| "truncated update archive data".to_owned())?;
        let raw = &archive[data_start..data_end];
        let mut data = Vec::with_capacity(uncompressed);
        match method {
            0 => data.extend_from_slice(raw),
            8 => {
                DeflateDecoder::new(raw)
                    .read_to_end(&mut data)
                    .map_err(|_| "invalid deflated update archive entry".to_owned())?;
            }
            _ => return Err("unsupported update archive compression".into()),
        }
        if data.len() != uncompressed {
            return Err("update archive entry size mismatch".into());
        }
        total = total.saturating_add(data.len());
        let target = dest.join(relative);
        fs::write(&target, &data).map_err(|e| e.to_string())?;
        extracted += 1;
    }
    if extracted == 0 {
        return Err(format!("update archive is missing {expected_top}"));
    }
    Ok(())
}

fn find_eocd(archive: &[u8]) -> Option<usize> {
    if archive.len() < 22 {
        return None;
    }
    let start = archive.len().saturating_sub(22 + u16::MAX as usize);
    (start..=archive.len() - 22)
        .rev()
        .find(|&i| archive[i..i + 4] == [0x50, 0x4b, 0x05, 0x06])
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::Compression;
    use flate2::write::DeflateEncoder;
    use std::io::Write as _;

    fn stored_zip(name: &str, data: &[u8]) -> Vec<u8> {
        zip_with(name, data, false)
    }

    fn deflated_zip(name: &str, data: &[u8]) -> Vec<u8> {
        zip_with(name, data, true)
    }

    fn zip_with(name: &str, data: &[u8], deflate: bool) -> Vec<u8> {
        let mut out = Vec::new();
        let crc = crc32(data);
        let payload = if deflate {
            let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
            encoder.write_all(data).unwrap();
            encoder.finish().unwrap()
        } else {
            data.to_vec()
        };
        let method = if deflate { 8u16 } else { 0u16 };
        // Local file header.
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&payload);
        let cd_offset = out.len() as u32;
        // Central directory entry.
        out.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]); // extra, comment, disk, internal, external
        out.extend_from_slice(&0u32.to_le_bytes()); // local offset
        out.extend_from_slice(name.as_bytes());
        let cd_size = out.len() as u32 - cd_offset;
        // End of central directory.
        out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        out.extend_from_slice(&[0, 0, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&cd_size.to_le_bytes());
        out.extend_from_slice(&cd_offset.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out
    }

    fn crc32(data: &[u8]) -> u32 {
        let mut crc = !0u32;
        for byte in data {
            crc ^= *byte as u32;
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ 0xedb8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    #[test]
    fn checksums_are_read_by_asset_name() {
        let sums = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef  argus-v0.8.0-windows-x64.zip\n\
                    fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210  other.zip\n";
        assert_eq!(
            parse_checksum(sums, "argus-v0.8.0-windows-x64.zip").as_deref(),
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
        );
        assert_eq!(parse_checksum(sums, "missing.zip"), None);
    }

    #[test]
    fn extraction_keeps_only_the_top_folder_files() {
        let zip = stored_zip("argus-v0.8.0-windows-x64/argus.exe", b"new exe");
        let dir = std::env::temp_dir().join(format!("argus-zip-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        extract_portable_zip(&zip, "argus-v0.8.0-windows-x64", &dir).unwrap();
        assert_eq!(fs::read(dir.join("argus.exe")).unwrap(), b"new exe");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn deflated_entries_extract_too() {
        let zip = deflated_zip(
            "argus-v0.8.0-windows-x64/argus.exe",
            b"new portable executable with some repetition repetition repetition",
        );
        let dir = std::env::temp_dir().join(format!("argus-zip-deflate-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        extract_portable_zip(&zip, "argus-v0.8.0-windows-x64", &dir).unwrap();
        assert_eq!(
            fs::read(dir.join("argus.exe")).unwrap(),
            b"new portable executable with some repetition repetition repetition"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unsafe_names_are_refused() {
        let zip = stored_zip("argus-v0.8.0-windows-x64/../evil.exe", b"bad");
        let dir = std::env::temp_dir().join(format!("argus-zip-bad-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        assert!(extract_portable_zip(&zip, "argus-v0.8.0-windows-x64", &dir).is_err());
        assert!(!dir.join("evil.exe").exists());
        fs::remove_dir_all(dir).ok();
    }
}
