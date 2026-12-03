// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0
//
// DEFLATE (RFC 1951) decoder and CRC-32 (ISO 3309), written against the spec
// with no external crates. Office packages use plain zlib-framed DEFLATE
// entry data, so the ZIP layer hands the raw compressed bytes here and checks
// the result against the CRC stored in the central directory.

use crate::{Error, Result};

const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
const CODE_LENGTH_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

struct Bits<'a> {
    data: &'a [u8],
    pos: usize,
    acc: u64,
    nbits: u32,
}

impl<'a> Bits<'a> {
    fn new(data: &'a [u8]) -> Bits<'a> {
        Bits {
            data,
            pos: 0,
            acc: 0,
            nbits: 0,
        }
    }

    fn fill(&mut self) {
        while self.nbits <= 56 && self.pos < self.data.len() {
            self.acc |= (self.data[self.pos] as u64) << self.nbits;
            self.pos += 1;
            self.nbits += 8;
        }
    }

    fn take(&mut self, n: u32) -> Result<u32> {
        if n == 0 {
            return Ok(0);
        }
        self.fill();
        if self.nbits < n {
            return Err(Error::new("deflate stream ended mid-code"));
        }
        let value = (self.acc & ((1u64 << n) - 1)) as u32;
        self.acc >>= n;
        self.nbits -= n;
        Ok(value)
    }

    fn align_byte(&mut self) {
        let drop = self.nbits % 8;
        self.acc >>= drop;
        self.nbits -= drop;
    }

    fn read_u16_le(&mut self) -> Result<u16> {
        let lo = self.take(8)? as u16;
        let hi = self.take(8)? as u16;
        Ok(lo | (hi << 8))
    }
}

/// Canonical Huffman table in the "count lengths, sort symbols" form, which
/// decodes one bit at a time and needs no lookup-table construction.
struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    fn from_lengths(lengths: &[u8]) -> Result<Huffman> {
        let mut counts = [0u16; 16];
        for &len in lengths {
            if len > 15 {
                return Err(Error::new("huffman code longer than 15 bits"));
            }
            counts[len as usize] += 1;
        }
        counts[0] = 0;
        let mut offsets = [0u16; 16];
        for len in 1..16 {
            offsets[len] = offsets[len - 1] + counts[len - 1];
        }
        let mut symbols = vec![0u16; lengths.len()];
        for (symbol, &len) in lengths.iter().enumerate() {
            if len != 0 {
                symbols[offsets[len as usize] as usize] = symbol as u16;
                offsets[len as usize] += 1;
            }
        }
        Ok(Huffman { counts, symbols })
    }

    fn decode(&self, bits: &mut Bits<'_>) -> Result<u16> {
        let mut code = 0i32;
        let mut first = 0i32;
        let mut index = 0i32;
        for len in 1..=15usize {
            code |= bits.take(1)? as i32;
            let count = self.counts[len] as i32;
            if code - first < count {
                return Ok(self.symbols[(index + code - first) as usize]);
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err(Error::new("invalid huffman code in deflate stream"))
    }
}

fn fixed_tables() -> (Huffman, Huffman) {
    let mut lit = [0u8; 288];
    for (i, len) in lit.iter_mut().enumerate() {
        *len = match i {
            0..=143 => 8,
            144..=255 => 9,
            256..=279 => 7,
            _ => 8,
        };
    }
    let dist = [5u8; 32];
    (
        Huffman::from_lengths(&lit).expect("fixed literal table is valid"),
        Huffman::from_lengths(&dist).expect("fixed distance table is valid"),
    )
}

fn dynamic_tables(bits: &mut Bits<'_>) -> Result<(Huffman, Huffman)> {
    let hlit = bits.take(5)? as usize + 257;
    let hdist = bits.take(5)? as usize + 1;
    let hclen = bits.take(4)? as usize + 4;
    if hlit > 286 || hdist > 30 {
        return Err(Error::new("dynamic block declares too many symbols"));
    }
    let mut code_lengths = [0u8; 19];
    for &slot in CODE_LENGTH_ORDER.iter().take(hclen) {
        code_lengths[slot] = bits.take(3)? as u8;
    }
    let code_table = Huffman::from_lengths(&code_lengths)?;

    let mut lengths = vec![0u8; hlit + hdist];
    let mut filled = 0;
    while filled < lengths.len() {
        let symbol = code_table.decode(bits)?;
        match symbol {
            0..=15 => {
                lengths[filled] = symbol as u8;
                filled += 1;
            }
            16 => {
                if filled == 0 {
                    return Err(Error::new("repeat code with no previous length"));
                }
                let prev = lengths[filled - 1];
                let repeat = 3 + bits.take(2)? as usize;
                for _ in 0..repeat {
                    if filled == lengths.len() {
                        return Err(Error::new("code length repeat overruns the table"));
                    }
                    lengths[filled] = prev;
                    filled += 1;
                }
            }
            17 => {
                let repeat = 3 + bits.take(3)? as usize;
                filled += repeat;
            }
            18 => {
                let repeat = 11 + bits.take(7)? as usize;
                filled += repeat;
            }
            _ => return Err(Error::new("invalid code-length symbol")),
        }
        if filled > lengths.len() {
            return Err(Error::new("code lengths overrun the table"));
        }
    }
    let lit = Huffman::from_lengths(&lengths[..hlit])?;
    let dist = Huffman::from_lengths(&lengths[hlit..])?;
    Ok((lit, dist))
}

fn decode_block(
    bits: &mut Bits<'_>,
    lit: &Huffman,
    dist: &Huffman,
    out: &mut Vec<u8>,
    limit: usize,
) -> Result<()> {
    loop {
        let symbol = lit.decode(bits)?;
        match symbol {
            0..=255 => {
                if out.len() >= limit {
                    return Err(Error::new("inflated data exceeds the size limit"));
                }
                out.push(symbol as u8);
            }
            256 => return Ok(()),
            257..=285 => {
                let idx = symbol as usize - 257;
                let length =
                    LENGTH_BASE[idx] as usize + bits.take(LENGTH_EXTRA[idx] as u32)? as usize;
                let code = dist.decode(bits)? as usize;
                if code >= DIST_BASE.len() {
                    return Err(Error::new("invalid distance symbol"));
                }
                let distance =
                    DIST_BASE[code] as usize + bits.take(DIST_EXTRA[code] as u32)? as usize;
                if distance == 0 || distance > out.len() {
                    return Err(Error::new("match distance points before the output start"));
                }
                if out.len() + length > limit {
                    return Err(Error::new("inflated data exceeds the size limit"));
                }
                let start = out.len() - distance;
                for i in 0..length {
                    let byte = out[start + i];
                    out.push(byte);
                }
            }
            _ => return Err(Error::new("invalid literal/length symbol")),
        }
    }
}

/// Decompress a raw DEFLATE stream (no zlib header). `limit` bounds the output
/// so a hostile archive cannot exhaust memory.
pub fn inflate(data: &[u8], limit: usize) -> Result<Vec<u8>> {
    let mut bits = Bits::new(data);
    let mut out: Vec<u8> = Vec::new();
    loop {
        let final_block = bits.take(1)? == 1;
        let btype = bits.take(2)?;
        match btype {
            0 => {
                bits.align_byte();
                let len = bits.read_u16_le()? as usize;
                let nlen = bits.read_u16_le()? as usize;
                if len != (!nlen & 0xFFFF) {
                    return Err(Error::new("stored block length check failed"));
                }
                if out.len() + len > limit {
                    return Err(Error::new("inflated data exceeds the size limit"));
                }
                for _ in 0..len {
                    let byte = bits.take(8)? as u8;
                    out.push(byte);
                }
            }
            1 => {
                let (lit, dist) = fixed_tables();
                decode_block(&mut bits, &lit, &dist, &mut out, limit)?;
            }
            2 => {
                let (lit, dist) = dynamic_tables(&mut bits)?;
                decode_block(&mut bits, &lit, &dist, &mut out, limit)?;
            }
            other => {
                return Err(Error::new(format!("reserved deflate block type {other}")));
            }
        }
        if final_block {
            break;
        }
    }
    Ok(out)
}

const CRC_TABLE: [u32; 256] = build_crc_table();

const fn build_crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut value = i as u32;
        let mut bit = 0;
        while bit < 8 {
            value = if value & 1 != 0 {
                0xEDB8_8320 ^ (value >> 1)
            } else {
                value >> 1
            };
            bit += 1;
        }
        table[i] = value;
        i += 1;
    }
    table
}

/// CRC-32 as used by ZIP (initial value all ones, final inversion).
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc = CRC_TABLE[((crc ^ byte as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

/// Incremental CRC-32 so large entries can be checked while streaming.
pub fn crc32_update(crc: u32, data: &[u8]) -> u32 {
    let mut state = crc ^ 0xFFFF_FFFF;
    for &byte in data {
        state = CRC_TABLE[((state ^ byte as u32) & 0xFF) as usize] ^ (state >> 8);
    }
    state ^ 0xFFFF_FFFF
}

#[cfg(test)]
mod tests {
    use super::*;

    struct BitWriter {
        out: Vec<u8>,
        acc: u64,
        nbits: u32,
    }

    impl BitWriter {
        fn new() -> BitWriter {
            BitWriter {
                out: Vec::new(),
                acc: 0,
                nbits: 0,
            }
        }

        fn bit(&mut self, bit: u32) {
            self.acc |= (bit as u64) << self.nbits;
            self.nbits += 1;
            if self.nbits == 8 {
                self.out.push(self.acc as u8);
                self.acc = 0;
                self.nbits = 0;
            }
        }

        fn value_lsb(&mut self, value: u32, n: u32) {
            for i in 0..n {
                self.bit((value >> i) & 1);
            }
        }

        fn code_msb(&mut self, code: u32, n: u32) {
            for i in (0..n).rev() {
                self.bit((code >> i) & 1);
            }
        }

        fn finish(mut self) -> Vec<u8> {
            if self.nbits > 0 {
                self.out.push(self.acc as u8);
            }
            self.out
        }
    }

    #[test]
    fn crc32_matches_the_standard_check_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"a"), 0xE8B7_BE43);
    }

    #[test]
    fn stored_block_round_trip() {
        let mut w = BitWriter::new();
        w.value_lsb(1, 1); // BFINAL
        w.value_lsb(0, 2); // stored
                           // align to byte before LEN/NLEN
        while w.nbits != 0 {
            w.bit(0);
        }
        w.value_lsb(3, 16);
        w.value_lsb(!3u32 & 0xFFFF, 16);
        for b in b"abc" {
            w.value_lsb(*b as u32, 8);
        }
        let raw = w.finish();
        assert_eq!(inflate(&raw, 100).unwrap(), b"abc");
    }

    #[test]
    fn fixed_huffman_literals_decode() {
        let mut w = BitWriter::new();
        w.value_lsb(1, 1); // BFINAL
        w.value_lsb(1, 2); // fixed huffman
        for b in b"hello" {
            let code = 0x30 + *b as u32; // literals 0..=143 are 8-bit codes
            w.code_msb(code, 8);
        }
        w.code_msb(0, 7); // end of block (symbol 256)
        let raw = w.finish();
        assert_eq!(inflate(&raw, 100).unwrap(), b"hello");
    }

    #[test]
    fn output_limit_is_enforced() {
        let mut w = BitWriter::new();
        w.value_lsb(1, 1);
        w.value_lsb(0, 2);
        while w.nbits != 0 {
            w.bit(0);
        }
        w.value_lsb(4, 16);
        w.value_lsb(!4u32 & 0xFFFF, 16);
        for b in b"abcd" {
            w.value_lsb(*b as u32, 8);
        }
        let raw = w.finish();
        assert!(inflate(&raw, 3).is_err());
    }

    #[test]
    fn rejects_reserved_block_type() {
        let mut w = BitWriter::new();
        w.value_lsb(1, 1);
        w.value_lsb(3, 2);
        let raw = w.finish();
        assert!(inflate(&raw, 100).is_err());
    }
}
