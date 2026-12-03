// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// Minimal ZIP reader: locates the end-of-central-directory record, walks the
// central directory, and extracts entries by decompressing either stored or
// DEFLATE data. Zip64 records are honoured when the 32-bit fields saturate.
// Data descriptors are ignored because every field we need is in the central
// directory.

use crate::inflate::{crc32, inflate};
use crate::{Error, Result, DEFAULT_EXPANSION_LIMIT};

#[derive(Debug, Clone)]
pub struct Entry {
    pub name: String,
    pub method: u16,
    pub crc: u32,
    pub compressed_size: u64,
    pub uncompressed_size: u64,
    pub local_offset: u64,
    data_offset: u64,
}

impl Entry {
    pub fn is_dir(&self) -> bool {
        self.name.ends_with('/')
    }

    pub fn is_deflated(&self) -> bool {
        self.method == 8
    }

    pub fn ratio(&self) -> f64 {
        if self.uncompressed_size == 0 {
            0.0
        } else {
            self.compressed_size as f64 / self.uncompressed_size as f64
        }
    }
}

#[derive(Debug)]
pub struct Archive<'a> {
    data: &'a [u8],
    entries: Vec<Entry>,
}

fn u16_at(data: &[u8], at: usize) -> Result<u16> {
    let bytes = data
        .get(at..at + 2)
        .ok_or_else(|| Error::new(format!("zip: truncated 16-bit field at {at}")))?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn u32_at(data: &[u8], at: usize) -> Result<u32> {
    let bytes = data
        .get(at..at + 4)
        .ok_or_else(|| Error::new(format!("zip: truncated 32-bit field at {at}")))?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn u64_at(data: &[u8], at: usize) -> Result<u64> {
    let bytes = data
        .get(at..at + 8)
        .ok_or_else(|| Error::new(format!("zip: truncated 64-bit field at {at}")))?;
    Ok(u64::from_le_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
    ]))
}

fn find_eocd(data: &[u8]) -> Result<usize> {
    if data.len() < 22 {
        return Err(Error::new("zip: file is too small to be an archive"));
    }
    let start = data.len().saturating_sub(22 + 0xFFFF);
    let mut pos = data.len() - 22;
    loop {
        if u32_at(data, pos)? == 0x0605_4B50 {
            return Ok(pos);
        }
        if pos == start {
            return Err(Error::new("zip: end-of-central-directory record not found"));
        }
        pos -= 1;
    }
}

struct Directory {
    entries: usize,
    offset: u64,
}

fn locate_directory(data: &[u8], eocd: usize) -> Result<Directory> {
    let mut entries = u16_at(data, eocd + 10)? as usize;
    let mut offset = u32_at(data, eocd + 16)? as u64;
    let saturated = entries == 0xFFFF || u32_at(data, eocd + 16)? == 0xFFFF_FFFF;

    if saturated && eocd >= 20 && u32_at(data, eocd - 20)? == 0x0706_4B50 {
        let record = u64_at(data, eocd - 20 + 8)? as usize;
        if u32_at(data, record)? != 0x0606_4B50 {
            return Err(Error::new("zip: zip64 end record has a bad signature"));
        }
        entries = u64_at(data, record + 32)? as usize;
        offset = u64_at(data, record + 48)?;
    }
    Ok(Directory { entries, offset })
}

impl<'a> Archive<'a> {
    pub fn open(data: &'a [u8]) -> Result<Archive<'a>> {
        let eocd = find_eocd(data)?;
        let directory = locate_directory(data, eocd)?;
        let mut at = directory.offset as usize;
        let mut entries = Vec::with_capacity(directory.entries.min(4096));
        for _ in 0..directory.entries {
            if u32_at(data, at)? != 0x0201_4B50 {
                return Err(Error::new(format!("zip: bad central header at {at}")));
            }
            let method = u16_at(data, at + 10)?;
            let crc = u32_at(data, at + 16)?;
            let mut compressed = u32_at(data, at + 20)? as u64;
            let mut uncompressed = u32_at(data, at + 24)? as u64;
            let name_len = u16_at(data, at + 28)? as usize;
            let extra_len = u16_at(data, at + 30)? as usize;
            let comment_len = u16_at(data, at + 32)? as usize;
            let mut local_offset = u32_at(data, at + 42)? as u64;
            let name_end = at + 46 + name_len;
            let name_bytes = data
                .get(at + 46..name_end)
                .ok_or_else(|| Error::new("zip: truncated entry name"))?;
            let name = String::from_utf8_lossy(name_bytes).into_owned();

            if compressed == 0xFFFF_FFFF
                || uncompressed == 0xFFFF_FFFF
                || local_offset == 0xFFFF_FFFF
            {
                parse_zip64_extra(
                    data,
                    at + 46 + name_len,
                    extra_len,
                    &mut uncompressed,
                    &mut compressed,
                    &mut local_offset,
                )?;
            }

            let local = local_offset as usize;
            if u32_at(data, local)? != 0x0403_4B50 {
                return Err(Error::new(format!("zip: bad local header for '{name}'")));
            }
            let local_name = u16_at(data, local + 26)? as usize;
            let local_extra = u16_at(data, local + 28)? as usize;
            let data_offset = (local + 30 + local_name + local_extra) as u64;

            entries.push(Entry {
                name,
                method,
                crc,
                compressed_size: compressed,
                uncompressed_size: uncompressed,
                local_offset: local_offset,
                data_offset,
            });
            at = name_end + extra_len + comment_len;
        }
        Ok(Archive { data, entries })
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn find(&self, name: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.name == name)
    }

    pub fn read(&self, entry: &Entry) -> Result<Vec<u8>> {
        self.read_with_limit(entry, DEFAULT_EXPANSION_LIMIT)
    }

    pub fn read_with_limit(&self, entry: &Entry, limit: usize) -> Result<Vec<u8>> {
        let start = entry.data_offset as usize;
        let end = start
            .checked_add(entry.compressed_size as usize)
            .ok_or_else(|| Error::new("zip: entry size overflows the address space"))?;
        let raw = self
            .data
            .get(start..end)
            .ok_or_else(|| Error::new(format!("zip: '{}' runs past end of file", entry.name)))?;
        let bytes = match entry.method {
            0 => raw.to_vec(),
            8 => {
                let cap = if entry.uncompressed_size == 0 {
                    limit
                } else {
                    (entry.uncompressed_size as usize).min(limit)
                };
                inflate(raw, cap)?
            }
            other => {
                return Err(Error::new(format!(
                    "zip: '{}' uses unsupported compression method {other}",
                    entry.name
                )))
            }
        };
        if entry.uncompressed_size != 0 && bytes.len() as u64 != entry.uncompressed_size {
            return Err(Error::new(format!(
                "zip: '{}' expanded to {} bytes, header says {}",
                entry.name,
                bytes.len(),
                entry.uncompressed_size
            )));
        }
        if crc32(&bytes) != entry.crc {
            return Err(Error::new(format!(
                "zip: CRC mismatch for '{}'",
                entry.name
            )));
        }
        Ok(bytes)
    }

    pub fn read_text(&self, entry: &Entry) -> Result<String> {
        let bytes = self.read(entry)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}

fn parse_zip64_extra(
    data: &[u8],
    mut at: usize,
    extra_len: usize,
    uncompressed: &mut u64,
    compressed: &mut u64,
    local_offset: &mut u64,
) -> Result<()> {
    let end = at + extra_len;
    while at + 4 <= end {
        let id = u16_at(data, at)?;
        let size = u16_at(data, at + 2)? as usize;
        let body = at + 4;
        if id == 0x0001 {
            let mut cursor = body;
            if *uncompressed == 0xFFFF_FFFF {
                *uncompressed = u64_at(data, cursor)?;
                cursor += 8;
            }
            if *compressed == 0xFFFF_FFFF {
                *compressed = u64_at(data, cursor)?;
                cursor += 8;
            }
            if *local_offset == 0xFFFF_FFFF {
                *local_offset = u64_at(data, cursor)?;
            }
            return Ok(());
        }
        at = body + size;
    }
    Err(Error::new(
        "zip: zip64 extra field missing for a saturated entry",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stored_zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut central = Vec::new();
        for (name, body) in files {
            let offset = out.len() as u32;
            let crc = crc32(body);
            out.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
            out.extend_from_slice(&20u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&crc.to_le_bytes());
            out.extend_from_slice(&(body.len() as u32).to_le_bytes());
            out.extend_from_slice(&(body.len() as u32).to_le_bytes());
            out.extend_from_slice(&(name.len() as u16).to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(body);

            central.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
            central.extend_from_slice(&20u16.to_le_bytes());
            central.extend_from_slice(&20u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&crc.to_le_bytes());
            central.extend_from_slice(&(body.len() as u32).to_le_bytes());
            central.extend_from_slice(&(body.len() as u32).to_le_bytes());
            central.extend_from_slice(&(name.len() as u16).to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u32.to_le_bytes());
            central.extend_from_slice(&offset.to_le_bytes());
            central.extend_from_slice(name.as_bytes());
        }
        let cd_offset = out.len() as u32;
        let cd_size = central.len() as u32;
        out.extend_from_slice(&central);
        out.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&(files.len() as u16).to_le_bytes());
        out.extend_from_slice(&(files.len() as u16).to_le_bytes());
        out.extend_from_slice(&cd_size.to_le_bytes());
        out.extend_from_slice(&cd_offset.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out
    }

    #[test]
    fn reads_stored_entries() {
        let zip = stored_zip(&[("a.txt", b"hello"), ("nested/b.xml", b"<x/>")]);
        let archive = Archive::open(&zip).unwrap();
        assert_eq!(archive.entries().len(), 2);
        let a = archive.find("a.txt").unwrap();
        assert_eq!(archive.read(a).unwrap(), b"hello");
        let b = archive.find("nested/b.xml").unwrap();
        assert_eq!(archive.read_text(b).unwrap(), "<x/>");
    }

    #[test]
    fn rejects_crc_corruption() {
        let mut zip = stored_zip(&[("a.txt", b"hello")]);
        // Flip one payload byte; the stored CRC must then fail.
        let pos = zip.windows(5).position(|w| w == b"hello").unwrap();
        zip[pos] = b'H';
        let archive = Archive::open(&zip).unwrap();
        let a = archive.find("a.txt").unwrap();
        assert!(archive.read(a).is_err());
    }

    #[test]
    fn reports_missing_eocd() {
        assert!(Archive::open(b"not a zip at all").is_err());
    }
}
