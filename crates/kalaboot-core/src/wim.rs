//! WIM (Windows Imaging Format) parser, decompressors and applier.
//!
//! 1:1 port of wimlib (LGPLv3 — compatible with KalaBoot's GPLv3) as
//! vendored in Rufus (`wimlib/`): `header.c`, `resource.c`,
//! `metadata_resource.c`, `dentry.c`, `xpress_decompress.c`,
//! `lzx_decompress.c`, `lzx_common.c`, `lzms_decompress.c`,
//! `lzms_common.c`, `decompress_common.c` and the canonical-Huffman
//! code builder from `compress_common.c` (needed by the adaptive
//! LZMS Huffman codes).
//!
//! What this covers, with no stubs:
//! * WIM header (208 bytes, incl. pipable `WLPWM` variant), resource
//!   headers, blob (lookup) table — including solid resources and
//!   solid chunk tables.
//! * Chunked resource decompression: uncompressed, XPRESS, LZX and
//!   LZMS, including the LZX E8 undo filter and the LZMS x86 filter.
//! * Metadata resources: binary dentry tree (files, directories,
//!   symlinks, hard links, named streams, timestamps, attributes).
//! * XML resource (via `crate::xml`) and SHA-1 verification of
//!   resources against their blob-table hashes.
//! * Applying an image to a directory: files, directories, symlinks,
//!   hard links, timestamps and read-only attributes.
//!
//! Rufus uses wimlib through `WIMApplyImage` / `wimlib_apply_image`
//! (`wimlib-apply` in `wue.c` / `rufus.c`); the extraction path here
//! is the same one, with the OS-specific parts (NTFS security
//! descriptors, reparse points other than symlinks) parsed but
//! materialized only where the host OS supports them.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::vhd::{WimCompression, WIM_MAGIC};

/// Errors from WIM parsing, decompression and application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WimError {
    /// Not a WIM file (bad magic / short header).
    NotAWim,
    /// The WIM header is malformed.
    BadHeader(String),
    /// A resource header or blob-table entry is malformed.
    BadResource(String),
    /// A compressed chunk is malformed or truncated.
    BadCompressedData(String),
    /// A Huffman code's lengths do not form a complete prefix code.
    BadHuffmanCode,
    /// The metadata resource is malformed.
    BadMetadata(String),
    /// A resource's SHA-1 does not match its blob-table hash.
    HashMismatch,
    /// The requested image index does not exist.
    ImageNotFound(u32),
    /// An I/O error while reading the WIM or writing the output.
    Io(String),
    /// The WIM uses a feature this port does not support (spanned
    /// WIMs, encrypted resources).
    Unsupported(String),
}

impl std::fmt::Display for WimError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WimError::NotAWim => write!(f, "not a WIM file"),
            WimError::BadHeader(m) => write!(f, "bad WIM header: {m}"),
            WimError::BadResource(m) => write!(f, "bad WIM resource: {m}"),
            WimError::BadCompressedData(m) => write!(f, "bad compressed data: {m}"),
            WimError::BadHuffmanCode => write!(f, "bad Huffman code"),
            WimError::BadMetadata(m) => write!(f, "bad WIM metadata: {m}"),
            WimError::HashMismatch => write!(f, "resource SHA-1 mismatch"),
            WimError::ImageNotFound(i) => write!(f, "WIM image {i} not found"),
            WimError::Io(m) => write!(f, "I/O error: {m}"),
            WimError::Unsupported(m) => write!(f, "unsupported WIM feature: {m}"),
        }
    }
}

impl std::error::Error for WimError {}

fn io_err(e: std::io::Error) -> WimError {
    WimError::Io(e.to_string())
}

fn le16(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}
fn le32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}
fn le64(b: &[u8]) -> u64 {
    u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
}

/// WIM magic for pipable WIMs (`"WLPWM\0\0\0"`); the header is at
/// the end of the file in that case.
pub const WIM_MAGIC_PIPABLE: u64 = 0x0000_004D_5750_4C57;

/// Header flags (`wimlib/header.h`).
pub const WIM_FLAG_RESERVED: u32 = 0x0000_0001;
/// The WIM uses compression (generic flag; the type bit says which format).
pub const WIM_FLAG_COMPRESSION: u32 = 0x0000_0002;
/// The WIM is read-only.
pub const WIM_FLAG_READONLY: u32 = 0x0000_0004;
/// The WIM is split across several files.
pub const WIM_FLAG_SPANNED: u32 = 0x0000_0008;
/// The WIM holds only file resources, no metadata.
pub const WIM_FLAG_RESOURCE_ONLY: u32 = 0x0000_0010;
/// The WIM holds only metadata, no file resources.
pub const WIM_FLAG_METADATA_ONLY: u32 = 0x0000_0020;
/// A write to the WIM is in progress.
pub const WIM_FLAG_WRITE_IN_PROGRESS: u32 = 0x0000_0040;
/// Reparse-point fixup flag.
pub const WIM_FLAG_RP_FIX: u32 = 0x0000_0080;
/// XPRESS compression.
pub const WIM_FLAG_COMPRESS_XPRESS: u32 = 0x0002_0000;
/// LZX compression.
pub const WIM_FLAG_COMPRESS_LZX: u32 = 0x0004_0000;
/// LZMS compression.
pub const WIM_FLAG_COMPRESS_LZMS: u32 = 0x0008_0000;
/// XPRESS compression, second variant.
pub const WIM_FLAG_COMPRESS_XPRESS_2: u32 = 0x0020_0000;

/// Compression format of a WIM, from its header flags. This is the
/// wimlib/MS-WIM mapping (`COMPRESS_XPRESS` 0x20000, `COMPRESS_LZX`
/// 0x40000, `COMPRESS_LZMS` 0x80000); the generic `COMPRESSION`
/// bit alone does not say which format.
pub fn compression_from_flags(flags: u32) -> WimCompression {
    if flags & WIM_FLAG_COMPRESS_LZMS != 0 {
        WimCompression::Lzms
    } else if flags & WIM_FLAG_COMPRESS_LZX != 0 {
        WimCompression::Lzx
    } else if flags & WIM_FLAG_COMPRESS_XPRESS != 0 || flags & WIM_FLAG_COMPRESS_XPRESS_2 != 0 {
        WimCompression::Xpress
    } else if flags & WIM_FLAG_COMPRESSION != 0 {
        // Bare COMPRESSION flag with no type bit: XPRESS is the
        // default compression type (wimlib_get_compression_type).
        WimCompression::Xpress
    } else {
        WimCompression::None
    }
}

/// Resource-header flags (`wimlib/resource.h`).
pub const RESHDR_FLAG_FREE: u8 = 0x01;
/// The resource is a metadata resource.
pub const RESHDR_FLAG_METADATA: u8 = 0x02;
/// The resource is stored compressed.
pub const RESHDR_FLAG_COMPRESSED: u8 = 0x04;
/// The resource spans WIM parts.
pub const RESHDR_FLAG_SPANNED: u8 = 0x08;
/// The resource is part of a solid (LZMS) resource.
pub const RESHDR_FLAG_SOLID: u8 = 0x10;

/// `uncompressed_size` value that marks a solid-resource entry
/// (`SOLID_RESOURCE_MAGIC_NUMBER`).
pub const SOLID_RESOURCE_MAGIC_NUMBER: u64 = 0x1_0000_0000;

/// On-disk WIM resource header: 24 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WimReshdr {
    /// Size of the resource as stored in the WIM.
    pub size_in_wim: u64,
    pub flags: u8,
    pub offset: u64,
    pub uncompressed_size: u64,
}

impl WimReshdr {
    /// `true` when this resource holds WIM metadata.
    pub fn is_metadata(&self) -> bool {
        self.flags & RESHDR_FLAG_METADATA != 0
    }
    /// `true` when the resource is stored compressed.
    pub fn is_compressed(&self) -> bool {
        self.flags & RESHDR_FLAG_COMPRESSED != 0
    }
    /// `true` when the resource is part of a solid resource.
    pub fn is_solid(&self) -> bool {
        self.flags & RESHDR_FLAG_SOLID != 0
    }
    /// `true` when this resource entry is free (unused).
    pub fn is_free(&self) -> bool {
        self.flags & RESHDR_FLAG_FREE != 0
    }
    /// `true` when this entry is the solid-resource marker (`SOLID_RESOURCE_MAGIC_NUMBER`).
    pub fn is_solid_resource(&self) -> bool {
        self.uncompressed_size == SOLID_RESOURCE_MAGIC_NUMBER
    }
}

/// Parse a 24-byte on-disk resource header.
pub fn parse_reshdr(buf: &[u8]) -> Option<WimReshdr> {
    if buf.len() < 24 {
        return None;
    }
    let mut size_in_wim = 0u64;
    for (i, &byte) in buf.iter().enumerate().take(7) {
        size_in_wim |= (byte as u64) << (8 * i);
    }
    Some(WimReshdr {
        size_in_wim,
        flags: buf[7],
        offset: le64(&buf[8..16]),
        uncompressed_size: le64(&buf[16..24]),
    })
}

/// Full 208-byte WIM header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WimFileHeader {
    pub magic: u64,
    pub header_size: u32,
    pub version: u32,
    pub flags: u32,
    pub chunk_size: u32,
    pub guid: [u8; 16],
    pub part_number: u16,
    pub total_parts: u16,
    pub image_count: u32,
    pub blob_table: WimReshdr,
    pub xml_data: WimReshdr,
    pub boot_metadata: WimReshdr,
    pub boot_index: u32,
    pub integrity_table: WimReshdr,
}

impl WimFileHeader {
    /// Compression format recorded in the header flags.
    pub fn compression(&self) -> WimCompression {
        compression_from_flags(self.flags)
    }
    /// `true` when the WIM is split across several files.
    pub fn is_spanned(&self) -> bool {
        self.flags & WIM_FLAG_SPANNED != 0
    }
    /// `true` when the WIM is read-only.
    pub fn is_readonly(&self) -> bool {
        self.flags & WIM_FLAG_READONLY != 0
    }
    /// Header version as a `(major, minor)` pair.
    pub fn version_pair(&self) -> (u16, u16) {
        ((self.version >> 16) as u16, (self.version & 0xffff) as u16)
    }
}

/// Parse the 208-byte WIM header at `buf[0..208]`. Returns `None`
/// when the magic is neither `MSWIM` nor pipable `WLPWM`.
pub fn parse_wim_file_header(buf: &[u8]) -> Option<WimFileHeader> {
    if buf.len() < 208 {
        return None;
    }
    let magic = le64(&buf[0..8]);
    if magic != WIM_MAGIC && magic != WIM_MAGIC_PIPABLE {
        return None;
    }
    let mut guid = [0u8; 16];
    guid.copy_from_slice(&buf[24..40]);
    Some(WimFileHeader {
        magic,
        header_size: le32(&buf[8..12]),
        version: le32(&buf[12..16]),
        flags: le32(&buf[16..20]),
        chunk_size: le32(&buf[20..24]),
        guid,
        part_number: le16(&buf[40..42]),
        total_parts: le16(&buf[42..44]),
        image_count: le32(&buf[44..48]),
        blob_table: parse_reshdr(&buf[48..72])?,
        xml_data: parse_reshdr(&buf[72..96])?,
        boot_metadata: parse_reshdr(&buf[96..120])?,
        boot_index: le32(&buf[120..124]),
        integrity_table: parse_reshdr(&buf[124..148])?,
    })
}

// ---------------------------------------------------------------------------
// Huffman decoding (full-table variant of wimlib's
// `make_huffman_decode_table` + `read_huffsym`).
//
// wimlib builds a root table plus subtables; here the root table is
// indexed by the full maximum codeword length (at most 16 bits, so
// at most 65536 entries), which is exactly equivalent for decoding
// — a codeword of length n occupies 2^(max_len - n) table entries.
// The empty-code case (all lengths 0) decodes as symbol 0 consuming
// 0 bits, exactly as in wimlib.
// ---------------------------------------------------------------------------

/// Canonical Huffman decode table: entry `symbol << 8 | length`.
#[derive(Debug, Clone)]
pub struct HuffmanDecoder {
    table: Vec<u32>,
    max_len: u8,
    /// `true` when the code is empty (all lengths 0).
    pub empty: bool,
}

impl HuffmanDecoder {
    /// Build a decode table from codeword lengths. Fails when the
    /// lengths do not form a complete prefix code (and are not all
    /// zero), mirroring `make_huffman_decode_table`.
    pub fn build(lens: &[u8], max_len: u8) -> Result<HuffmanDecoder, WimError> {
        let max_len = max_len as usize;
        let mut len_counts = vec![0u32; max_len + 1];
        for &l in lens {
            if l as usize > max_len {
                return Err(WimError::BadHuffmanCode);
            }
            len_counts[l as usize] += 1;
        }
        // Completeness check (wimlib `make_huffman_decode_table`).
        let mut remainder: i64 = 1;
        for &count in len_counts.iter().skip(1).take(max_len) {
            remainder = (remainder << 1) - count as i64;
            if remainder < 0 {
                return Err(WimError::BadHuffmanCode);
            }
        }
        let table_size = 1usize << max_len;
        if remainder != 0 {
            if remainder != (1i64 << max_len) {
                return Err(WimError::BadHuffmanCode);
            }
            // Empty code: every entry decodes symbol 0, length 0.
            return Ok(HuffmanDecoder {
                table: vec![0; table_size],
                max_len: max_len as u8,
                empty: true,
            });
        }
        // Canonical codewords: symbols sorted by (length, symbol).
        let mut syms: Vec<usize> = (0..lens.len()).filter(|&s| lens[s] > 0).collect();
        syms.sort_by_key(|&s| (lens[s], s));
        let mut next_code = vec![0u32; max_len + 1];
        let mut code = 0u32;
        for len in 1..=max_len {
            // The first codeword of length 1 is 0; longer lengths
            // build on the previous length's count. (len_counts[0]
            // counts zero-length symbols and must not be used.)
            let prev_count = if len == 1 { 0 } else { len_counts[len - 1] };
            code = (code + prev_count) << 1;
            next_code[len] = code;
        }
        let mut table = vec![0u32; table_size];
        for &sym in &syms {
            let len = lens[sym] as usize;
            let cw = next_code[len];
            next_code[len] += 1;
            let entry = ((sym as u32) << 8) | (len as u32);
            let start = (cw as usize) << (max_len - len);
            let end = start + (1usize << (max_len - len));
            for slot in &mut table[start..end] {
                *slot = entry;
            }
        }
        Ok(HuffmanDecoder {
            table,
            max_len: max_len as u8,
            empty: false,
        })
    }

    /// Decode one symbol from `bits`, consuming its codeword.
    #[inline]
    pub fn decode(&self, bits: &mut BitReader) -> u32 {
        bits.ensure(self.max_len as u32);
        let idx = bits.peek(self.max_len as u32) as usize;
        let entry = self.table[idx];
        let len = entry & 0xff;
        bits.remove(len);
        entry >> 8
    }
}

// ---------------------------------------------------------------------------
// Forward input bitstream for XPRESS and LZX
// (`wimlib/decompress_common.h`: `struct input_bitstream`).
// Bits are little-endian 16-bit coding units, ordered high to low.
// ---------------------------------------------------------------------------

/// Forward bit reader. Overrun reads yield zero bits, exactly as in
/// wimlib (higher-level code checksums the output anyway).
#[derive(Debug, Clone)]
pub struct BitReader<'a> {
    data: &'a [u8],
    /// Index of the next byte to read from `data`.
    next: usize,
    bitbuf: u32,
    bitsleft: u32,
}

impl<'a> BitReader<'a> {
    /// Create a bit reader over `data`.
    pub fn new(data: &'a [u8]) -> BitReader<'a> {
        BitReader {
            data,
            next: 0,
            bitbuf: 0,
            bitsleft: 0,
        }
    }

    /// Ensure at least `num_bits` (<= 17) are buffered.
    pub fn ensure(&mut self, num_bits: u32) {
        if self.bitsleft >= num_bits {
            return;
        }
        if self.data.len() - self.next < 2 {
            self.bitsleft = 32;
            return;
        }
        let unit = le16(&self.data[self.next..self.next + 2]) as u32;
        self.bitbuf |= unit << (16 - self.bitsleft);
        self.next += 2;
        self.bitsleft += 16;
        if num_bits == 17 && self.bitsleft == 16 {
            if self.data.len() - self.next < 2 {
                self.bitsleft = 32;
                return;
            }
            let unit = le16(&self.data[self.next..self.next + 2]) as u32;
            self.bitbuf |= unit;
            self.next += 2;
            self.bitsleft = 32;
        }
    }

    #[inline]
    /// Look at the next `num_bits` bits without consuming them.
    pub fn peek(&self, num_bits: u32) -> u32 {
        if num_bits == 0 {
            return 0;
        }
        self.bitbuf >> (32 - num_bits)
    }

    #[inline]
    /// Discard the next `num_bits` bits.
    pub fn remove(&mut self, num_bits: u32) {
        self.bitbuf <<= num_bits;
        self.bitsleft -= num_bits;
    }

    #[inline]
    /// Read and consume the next `num_bits` bits.
    pub fn pop(&mut self, num_bits: u32) -> u32 {
        let bits = self.peek(num_bits);
        self.remove(num_bits);
        bits
    }

    #[inline]
    /// Ensure bits are buffered, then read and consume the next `num_bits` bits.
    pub fn read(&mut self, num_bits: u32) -> u32 {
        self.ensure(num_bits);
        self.pop(num_bits)
    }

    /// Next literal byte embedded in the stream (0 at end of input).
    pub fn read_byte(&mut self) -> u8 {
        if self.next >= self.data.len() {
            return 0;
        }
        let b = self.data[self.next];
        self.next += 1;
        b
    }

    /// Read the next little-endian `u16` (0 at end of input).
    pub fn read_u16(&mut self) -> u16 {
        if self.data.len() - self.next < 2 {
            return 0;
        }
        let v = le16(&self.data[self.next..self.next + 2]);
        self.next += 2;
        v
    }

    /// Read the next little-endian `u32` (0 at end of input).
    pub fn read_u32(&mut self) -> u32 {
        if self.data.len() - self.next < 4 {
            return 0;
        }
        let v = le32(&self.data[self.next..self.next + 4]);
        self.next += 4;
        v
    }

    /// Copy `count` literal bytes into `dst`; `false` at end of input.
    pub fn read_bytes(&mut self, dst: &mut [u8]) -> bool {
        if self.data.len() - self.next < dst.len() {
            return false;
        }
        dst.copy_from_slice(&self.data[self.next..self.next + dst.len()]);
        self.next += dst.len();
        true
    }

    /// Align on a coding-unit boundary.
    pub fn align(&mut self) {
        self.bitsleft = 0;
        self.bitbuf = 0;
    }
}

/// Copy an LZ77 match of `length` bytes from `out[out_pos - offset]`
/// to `out[out_pos]`, with overlap semantics
/// (`wimlib/decompress_common.h`: `lz_copy`). Returns `false` when
/// the offset or the length is out of range.
pub fn lz_copy(out: &mut [u8], out_pos: usize, length: usize, offset: usize) -> bool {
    if offset > out_pos {
        return false;
    }
    if length > out.len() - out_pos {
        return false;
    }
    let mut i = 0;
    while i < length {
        let b = out[out_pos - offset + i];
        out[out_pos + i] = b;
        i += 1;
    }
    true
}

// ---------------------------------------------------------------------------
// XPRESS decompression (`wimlib/xpress_decompress.c`).
// ---------------------------------------------------------------------------

pub const XPRESS_NUM_SYMBOLS: usize = 512;
pub const XPRESS_NUM_CHARS: usize = 256;
pub const XPRESS_MAX_CODEWORD_LEN: u8 = 15;
pub const XPRESS_MIN_MATCH_LEN: usize = 3;
pub const XPRESS_MAX_OFFSET: usize = 65535;

/// Decompress one XPRESS chunk into `out` (which must already have
/// the target uncompressed size).
pub fn xpress_decompress(compressed: &[u8], out: &mut [u8]) -> Result<(), WimError> {
    if compressed.len() < XPRESS_NUM_SYMBOLS / 2 {
        return Err(WimError::BadCompressedData(
            "XPRESS chunk shorter than Huffman table".to_string(),
        ));
    }
    let mut lens = [0u8; XPRESS_NUM_SYMBOLS];
    for i in 0..XPRESS_NUM_SYMBOLS / 2 {
        lens[2 * i] = compressed[i] & 0xf;
        lens[2 * i + 1] = compressed[i] >> 4;
    }
    let table = HuffmanDecoder::build(&lens, XPRESS_MAX_CODEWORD_LEN)?;
    let mut bits = BitReader::new(&compressed[XPRESS_NUM_SYMBOLS / 2..]);
    let mut out_pos = 0usize;
    while out_pos != out.len() {
        let sym = table.decode(&mut bits) as usize;
        if sym < XPRESS_NUM_CHARS {
            out[out_pos] = sym as u8;
            out_pos += 1;
        } else {
            let mut length = (sym & 0xf) as u32;
            let log2_offset = ((sym >> 4) & 0xf) as u32;
            bits.ensure(16);
            let offset = ((1u32 << log2_offset) | bits.pop(log2_offset)) as usize;
            if length == 0xf {
                length += bits.read_byte() as u32;
                if length == 0xf + 0xff {
                    length = bits.read_u16() as u32;
                }
            }
            length += XPRESS_MIN_MATCH_LEN as u32;
            if !lz_copy(out, out_pos, length as usize, offset) {
                return Err(WimError::BadCompressedData(
                    "XPRESS match out of range".to_string(),
                ));
            }
            out_pos += length as usize;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// LZX decompression (`wimlib/lzx_decompress.c`, `lzx_common.c`).
// ---------------------------------------------------------------------------

pub const LZX_NUM_CHARS: usize = 256;
pub const LZX_MIN_MATCH_LEN: usize = 2;
pub const LZX_MAX_MATCH_LEN: usize = 257;
pub const LZX_NUM_PRIMARY_LENS: usize = 7;
pub const LZX_NUM_LEN_HEADERS: usize = 8;
pub const LZX_LENCODE_NUM_SYMBOLS: usize = 249;
pub const LZX_PRECODE_NUM_SYMBOLS: usize = 20;
pub const LZX_PRECODE_ELEMENT_SIZE: u32 = 4;
pub const LZX_ALIGNEDCODE_NUM_SYMBOLS: usize = 8;
pub const LZX_ALIGNEDCODE_ELEMENT_SIZE: u32 = 3;
pub const LZX_NUM_ALIGNED_OFFSET_BITS: u32 = 3;
pub const LZX_MIN_ALIGNED_OFFSET_SLOT: usize = 8;
pub const LZX_MAX_OFFSET_SLOTS: usize = 50;
pub const LZX_MAX_MAIN_CODEWORD_LEN: u8 = 16;
pub const LZX_MAX_LEN_CODEWORD_LEN: u8 = 16;
pub const LZX_MAX_PRE_CODEWORD_LEN: u8 = 15;
pub const LZX_MAX_ALIGNED_CODEWORD_LEN: u8 = 7;
pub const LZX_DEFAULT_BLOCK_SIZE: u32 = 32768;
pub const LZX_MIN_WINDOW_ORDER: u32 = 15;
pub const LZX_MAX_WINDOW_SIZE: usize = 1 << 21;
pub const LZX_WIM_MAGIC_FILESIZE: i32 = 12_000_000;

pub const LZX_BLOCKTYPE_VERBATIM: u32 = 1;
pub const LZX_BLOCKTYPE_ALIGNED: u32 = 2;
pub const LZX_BLOCKTYPE_UNCOMPRESSED: u32 = 3;

/// Offset slot => first match offset using that slot
/// (`lzx_offset_slot_base`, 50 slots + 1 extra).
pub const LZX_OFFSET_SLOT_BASE: [i32; 51] = [
    -2, -1, 0, 1, 2, 4, 6, 10, 14, 22, 30, 46, 62, 94, 126, 190, 254, 382, 510, 766, 1022, 1534,
    2046, 3070, 4094, 6142, 8190, 12286, 16382, 24574, 32766, 49150, 65534, 98302, 131070, 196606,
    262142, 393214, 524286, 655358, 786430, 917502, 1048574, 1179646, 1310718, 1441790, 1572862,
    1703934, 1835006, 1966078, 2097150,
];

/// Offset slot => extra bits (`lzx_extra_offset_bits`).
pub const LZX_EXTRA_OFFSET_BITS: [u8; 50] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13, 14, 14, 15, 15, 16, 16, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17,
];

/// Round `max_bufsize` up to the next valid LZX window size and
/// return its order (log2); 0 when invalid (`lzx_get_window_order`).
pub fn lzx_get_window_order(max_bufsize: usize) -> u32 {
    if max_bufsize == 0 || max_bufsize > LZX_MAX_WINDOW_SIZE {
        return 0;
    }
    let mut order = 0u32;
    let mut size = 1usize;
    while size < max_bufsize {
        size <<= 1;
        order += 1;
    }
    order.max(LZX_MIN_WINDOW_ORDER)
}

/// Number of symbols in the main Huffman code for a window order
/// (`lzx_get_num_main_syms`).
pub fn lzx_get_num_main_syms(window_order: u32) -> usize {
    let window_size = 1u32 << window_order;
    let max_offset = window_size - LZX_MIN_MATCH_LEN as u32 - 1;
    let mut num_offset_slots = 30usize;
    while max_offset as i32 >= LZX_OFFSET_SLOT_BASE[num_offset_slots] {
        num_offset_slots += 1;
    }
    LZX_NUM_CHARS + num_offset_slots * LZX_NUM_LEN_HEADERS
}

/// LZX decompressor state. The codeword-length arrays persist across
/// blocks (delta encoding), exactly as in wimlib.
pub struct LzxDecoder {
    window_order: u32,
    num_main_syms: usize,
    maincode_lens: Vec<u8>,
    lencode_lens: [u8; LZX_LENCODE_NUM_SYMBOLS],
    alignedcode_lens: [u8; LZX_ALIGNEDCODE_NUM_SYMBOLS],
    extra_offset_bits: [u8; LZX_MAX_OFFSET_SLOTS],
    extra_offset_bits_minus_aligned: [u8; LZX_MAX_OFFSET_SLOTS],
}

impl LzxDecoder {
    /// Create an LZX decoder for blocks of up to `max_block_size` bytes; errors when the block size is out of range.
    pub fn new(max_block_size: usize) -> Result<LzxDecoder, WimError> {
        let window_order = lzx_get_window_order(max_block_size);
        if window_order == 0 {
            return Err(WimError::BadCompressedData(
                "LZX block size out of range".to_string(),
            ));
        }
        let num_main_syms = lzx_get_num_main_syms(window_order);
        let mut extra_minus = LZX_EXTRA_OFFSET_BITS;
        for slot in extra_minus
            .iter_mut()
            .skip(LZX_MIN_ALIGNED_OFFSET_SLOT)
            .take(LZX_MAX_OFFSET_SLOTS - LZX_MIN_ALIGNED_OFFSET_SLOT)
        {
            *slot -= LZX_NUM_ALIGNED_OFFSET_BITS as u8;
        }
        Ok(LzxDecoder {
            window_order,
            num_main_syms,
            maincode_lens: vec![0; num_main_syms],
            lencode_lens: [0; LZX_LENCODE_NUM_SYMBOLS],
            alignedcode_lens: [0; LZX_ALIGNEDCODE_NUM_SYMBOLS],
            extra_offset_bits: LZX_EXTRA_OFFSET_BITS,
            extra_offset_bits_minus_aligned: extra_minus,
        })
    }

    /// Read a precode, then decode `num_lens` codeword lengths
    /// into `lens` (delta encoding + RLE, `lzx_read_codeword_lens`).
    /// The delta of each length is taken from the *old* length at
    /// the same position (the arrays persist across blocks).
    /// `lens` must have at least 50 bytes of slack past `num_lens`
    /// (`LZX_READ_LENS_MAX_OVERRUN`); writes past `num_lens` are
    /// clamped into that slack and ignored.
    fn read_codeword_lens(
        &self,
        bits: &mut BitReader,
        lens: &mut [u8],
        num_lens: usize,
    ) -> Result<(), WimError> {
        let mut precode_lens = [0u8; LZX_PRECODE_NUM_SYMBOLS];
        for slot in precode_lens.iter_mut() {
            *slot = bits.read(LZX_PRECODE_ELEMENT_SIZE) as u8;
        }
        let precode = HuffmanDecoder::build(&precode_lens, LZX_MAX_PRE_CODEWORD_LEN)?;
        let mut len_ptr = 0usize;
        while len_ptr < num_lens {
            let presym = precode.decode(bits) as usize;
            if presym < 17 {
                // Difference from the old length at this position.
                let old = lens[len_ptr];
                let mut len = old as i32 - presym as i32;
                if len < 0 {
                    len += 17;
                }
                lens[len_ptr] = len as u8;
                len_ptr += 1;
            } else {
                let (run_len, len) = if presym == 17 {
                    (4 + bits.read(4) as usize, 0u8)
                } else if presym == 18 {
                    (20 + bits.read(5) as usize, 0u8)
                } else {
                    // Run of identical lengths.
                    let run_len = 4 + bits.read(1) as usize;
                    let next = precode.decode(bits) as usize;
                    if next > 17 {
                        return Err(WimError::BadCompressedData(
                            "LZX precode symbol out of range".to_string(),
                        ));
                    }
                    let old = lens[len_ptr];
                    let mut len = old as i32 - next as i32;
                    if len < 0 {
                        len += 17;
                    }
                    (run_len, len as u8)
                };
                for _ in 0..run_len {
                    if len_ptr < lens.len() {
                        lens[len_ptr] = len;
                    }
                    len_ptr += 1;
                }
            }
        }
        Ok(())
    }

    /// Read one block header; returns `(block_type, block_size)`.
    /// Updates `recent_offsets` for uncompressed blocks.
    fn read_block_header(
        &mut self,
        bits: &mut BitReader,
        recent_offsets: &mut [u32; 3],
    ) -> Result<(u32, u32), WimError> {
        bits.ensure(4);
        let block_type = bits.pop(3);
        let block_size = if bits.pop(1) == 1 {
            LZX_DEFAULT_BLOCK_SIZE
        } else {
            let mut size = bits.read(16);
            if self.window_order >= 16 {
                size = (size << 8) | bits.read(8);
            }
            size
        };
        match block_type {
            LZX_BLOCKTYPE_ALIGNED => {
                for slot in self.alignedcode_lens.iter_mut() {
                    *slot = bits.read(LZX_ALIGNEDCODE_ELEMENT_SIZE) as u8;
                }
                // Fall through to the verbatim header.
                self.read_verbatim_header(bits)?;
            }
            LZX_BLOCKTYPE_VERBATIM => {
                self.read_verbatim_header(bits)?;
            }
            LZX_BLOCKTYPE_UNCOMPRESSED => {
                bits.ensure(1);
                bits.align();
                recent_offsets[0] = bits.read_u32();
                recent_offsets[1] = bits.read_u32();
                recent_offsets[2] = bits.read_u32();
                if recent_offsets[0] == 0 || recent_offsets[1] == 0 || recent_offsets[2] == 0 {
                    return Err(WimError::BadCompressedData(
                        "LZX uncompressed block has a zero recent offset".to_string(),
                    ));
                }
            }
            _ => {
                return Err(WimError::BadCompressedData(
                    "LZX unknown block type".to_string(),
                ));
            }
        }
        Ok((block_type, block_size))
    }

    fn read_verbatim_header(&mut self, bits: &mut BitReader) -> Result<(), WimError> {
        // Main codeword lengths, in two parts (literals, then match
        // headers). The backing buffer has 50 bytes of slack for the
        // worst-case RLE overrun.
        let mut buf = vec![0u8; self.num_main_syms + 50];
        buf[..self.num_main_syms].copy_from_slice(&self.maincode_lens);
        self.read_codeword_lens(bits, &mut buf[..LZX_NUM_CHARS + 50], LZX_NUM_CHARS)?;
        self.read_codeword_lens(
            bits,
            &mut buf[LZX_NUM_CHARS..],
            self.num_main_syms - LZX_NUM_CHARS,
        )?;
        self.maincode_lens
            .copy_from_slice(&buf[..self.num_main_syms]);
        let mut len_buf = [0u8; LZX_LENCODE_NUM_SYMBOLS + 50];
        len_buf[..LZX_LENCODE_NUM_SYMBOLS].copy_from_slice(&self.lencode_lens);
        self.read_codeword_lens(bits, &mut len_buf, LZX_LENCODE_NUM_SYMBOLS)?;
        self.lencode_lens
            .copy_from_slice(&len_buf[..LZX_LENCODE_NUM_SYMBOLS]);
        Ok(())
    }

    /// Decompress one compressed (verbatim/aligned) block.
    fn decompress_block(
        &self,
        bits: &mut BitReader,
        block_type: u32,
        block_size: usize,
        out: &mut [u8],
        out_pos: usize,
        recent_offsets: &mut [u32; 3],
    ) -> Result<(), WimError> {
        let maincode = HuffmanDecoder::build(&self.maincode_lens, LZX_MAX_MAIN_CODEWORD_LEN)?;
        let lencode = HuffmanDecoder::build(&self.lencode_lens, LZX_MAX_LEN_CODEWORD_LEN)?;
        let alignedcode = if block_type == LZX_BLOCKTYPE_ALIGNED {
            Some(HuffmanDecoder::build(
                &self.alignedcode_lens,
                LZX_MAX_ALIGNED_CODEWORD_LEN,
            )?)
        } else {
            None
        };
        let (min_aligned_slot, extra_bits): (usize, &[u8; LZX_MAX_OFFSET_SLOTS]) =
            if block_type == LZX_BLOCKTYPE_ALIGNED {
                (
                    LZX_MIN_ALIGNED_OFFSET_SLOT,
                    &self.extra_offset_bits_minus_aligned,
                )
            } else {
                (LZX_MAX_OFFSET_SLOTS, &self.extra_offset_bits)
            };
        let block_end = out_pos + block_size;
        let mut pos = out_pos;
        while pos != block_end {
            let mainsym = maincode.decode(bits) as usize;
            if mainsym < LZX_NUM_CHARS {
                out[pos] = mainsym as u8;
                pos += 1;
                continue;
            }
            let mut length = mainsym % LZX_NUM_LEN_HEADERS;
            let offset_slot = (mainsym - LZX_NUM_CHARS) / LZX_NUM_LEN_HEADERS;
            if length == LZX_NUM_PRIMARY_LENS {
                length += lencode.decode(bits) as usize;
            }
            length += LZX_MIN_MATCH_LEN;
            let offset: u32 = if offset_slot < 3 {
                // Repeat offset (note: not a real LRU queue — using
                // R2 does not bump R1 down to R2).
                let off = recent_offsets[offset_slot];
                recent_offsets[offset_slot] = recent_offsets[0];
                off
            } else {
                let mut off = bits.read(extra_bits[offset_slot] as u32);
                if offset_slot >= min_aligned_slot {
                    let aligned = alignedcode
                        .as_ref()
                        .expect("aligned block always builds the aligned code")
                        .decode(bits);
                    off = (off << LZX_NUM_ALIGNED_OFFSET_BITS) | aligned;
                }
                off += LZX_OFFSET_SLOT_BASE[offset_slot] as u32;
                recent_offsets[2] = recent_offsets[1];
                recent_offsets[1] = recent_offsets[0];
                off
            };
            recent_offsets[0] = offset;
            if !lz_copy(out, pos, length, offset as usize) {
                return Err(WimError::BadCompressedData(
                    "LZX match out of range".to_string(),
                ));
            }
            pos += length;
        }
        Ok(())
    }

    /// Decompress a whole LZX chunk (one or more blocks).
    pub fn decompress(&mut self, compressed: &[u8], out: &mut [u8]) -> Result<(), WimError> {
        // Codeword lengths begin as all 0's for delta encoding.
        for l in self.maincode_lens.iter_mut() {
            *l = 0;
        }
        self.lencode_lens = [0; LZX_LENCODE_NUM_SYMBOLS];
        let mut bits = BitReader::new(compressed);
        let mut recent_offsets = [1u32; 3];
        let mut may_have_e8_byte = false;
        let mut out_pos = 0usize;
        while out_pos != out.len() {
            let (block_type, block_size) =
                self.read_block_header(&mut bits, &mut recent_offsets)?;
            if block_size == 0 || block_size as usize > out.len() - out_pos {
                return Err(WimError::BadCompressedData(
                    "LZX block size out of range".to_string(),
                ));
            }
            if block_type != LZX_BLOCKTYPE_UNCOMPRESSED {
                self.decompress_block(
                    &mut bits,
                    block_type,
                    block_size as usize,
                    out,
                    out_pos,
                    &mut recent_offsets,
                )?;
                // If the first E8 byte was in this block, it must
                // have been encoded as a literal mainsym 0xE8.
                may_have_e8_byte |= self.maincode_lens[0xE8] != 0;
            } else {
                let block_size = block_size as usize;
                if !bits.read_bytes(&mut out[out_pos..out_pos + block_size]) {
                    return Err(WimError::BadCompressedData(
                        "LZX uncompressed block truncated".to_string(),
                    ));
                }
                if block_size & 1 != 0 {
                    bits.read_byte();
                }
                may_have_e8_byte = true;
            }
            out_pos += block_size as usize;
        }
        if may_have_e8_byte {
            lzx_e8_undo(out);
        }
        Ok(())
    }
}

/// Decompress one LZX chunk. `max_block_size` is the chunk size
/// recorded in the WIM header (window order source).
pub fn lzx_decompress(
    compressed: &[u8],
    out: &mut [u8],
    max_block_size: usize,
) -> Result<(), WimError> {
    let mut d = LzxDecoder::new(max_block_size)?;
    d.decompress(compressed, out)
}

/// Undo the LZX E8 preprocessing (`lzx_postprocess` with
/// `undo_translate_target`): x86 CALL targets, relative again.
fn lzx_e8_undo(data: &mut [u8]) {
    lzx_e8_filter(data, false);
}

/// Do the LZX E8 preprocessing (forward direction, used by tests to
/// cross-check the undo filter against the C compressor's input).
/// This is the compressor-side counterpart of [`lzx_e8_undo`];
/// decompression only needs the undo direction, so this is kept for
/// the round-trip test and for a future WIM writer.
#[allow(dead_code)]
fn lzx_e8_do(data: &mut [u8]) {
    lzx_e8_filter(data, true);
}

fn lzx_e8_filter(data: &mut [u8], forward: bool) {
    let size = data.len();
    if size <= 10 {
        return;
    }
    // Scalar version of `lzx_e8_filter`: replace the last 6 bytes
    // with E8 as a trap so the scan never runs off the end, then
    // restore them.
    let tail = size - 6;
    let mut saved = [0u8; 6];
    saved.copy_from_slice(&data[tail..]);
    for b in &mut data[tail..] {
        *b = 0xE8;
    }
    let mut p = 0usize;
    loop {
        while data[p] != 0xE8 {
            p += 1;
        }
        if p >= tail {
            break;
        }
        lzx_translate_target(data, p + 1, p as i32, forward);
        p += 5;
    }
    data[tail..].copy_from_slice(&saved);
}

fn lzx_translate_target(data: &mut [u8], target: usize, input_pos: i32, forward: bool) {
    let v = le32(&data[target..target + 4]);
    if forward {
        // do_translate_target
        let rel = v as i32;
        if rel >= -input_pos && rel < LZX_WIM_MAGIC_FILESIZE {
            let abs = if rel < LZX_WIM_MAGIC_FILESIZE - input_pos {
                rel + input_pos
            } else {
                rel - LZX_WIM_MAGIC_FILESIZE
            };
            data[target..target + 4].copy_from_slice(&(abs as u32).to_le_bytes());
        }
    } else {
        // undo_translate_target
        let abs = v as i32;
        if abs >= 0 {
            if abs < LZX_WIM_MAGIC_FILESIZE {
                let rel = abs - input_pos;
                data[target..target + 4].copy_from_slice(&(rel as u32).to_le_bytes());
            }
        } else if abs >= -input_pos {
            let rel = abs + LZX_WIM_MAGIC_FILESIZE;
            data[target..target + 4].copy_from_slice(&(rel as u32).to_le_bytes());
        }
    }
}

// ---------------------------------------------------------------------------
// LZMS decompression (`wimlib/lzms_decompress.c`, `lzms_common.c`,
// canonical Huffman code builder from `compress_common.c`).
//
// LZMS reads range-coded bits forwards and Huffman-coded bits
// backwards (from the end of the input), and finishes with the x86
// filter that undoes the compressor's relative->absolute address
// translation.
// ---------------------------------------------------------------------------

// LZMS tables generated from `lzms_common.c` by script (see the
// file's header comment in the repo history): offset slot bases,
// extra offset bits, length slot bases, extra length bits.
include!("wim_lzms_tables.rs");

pub const LZMS_MIN_MATCH_LENGTH: usize = 1;
pub const LZMS_MAX_BUFFER_SIZE: usize = 1 << 30;
pub const LZMS_NUM_MAIN_PROBS: usize = 16;
pub const LZMS_NUM_MATCH_PROBS: usize = 32;
pub const LZMS_NUM_LZ_PROBS: usize = 64;
pub const LZMS_NUM_DELTA_PROBS: usize = 64;
pub const LZMS_NUM_LZ_REP_PROBS: usize = 64;
pub const LZMS_NUM_DELTA_REP_PROBS: usize = 64;
pub const LZMS_NUM_LITERAL_SYMS: usize = 256;
pub const LZMS_NUM_LENGTH_SYMS: usize = 54;
pub const LZMS_NUM_DELTA_POWER_SYMS: usize = 8;
pub const LZMS_MAX_NUM_OFFSET_SYMS: usize = 799;
pub const LZMS_MAX_CODEWORD_LENGTH: u8 = 15;
pub const LZMS_LITERAL_CODE_REBUILD_FREQ: u32 = 1024;
pub const LZMS_LZ_OFFSET_CODE_REBUILD_FREQ: u32 = 1024;
pub const LZMS_LENGTH_CODE_REBUILD_FREQ: u32 = 512;
pub const LZMS_DELTA_OFFSET_CODE_REBUILD_FREQ: u32 = 1024;
pub const LZMS_DELTA_POWER_CODE_REBUILD_FREQ: u32 = 512;
pub const LZMS_PROBABILITY_BITS: u32 = 6;
pub const LZMS_PROBABILITY_DENOMINATOR: u32 = 1 << LZMS_PROBABILITY_BITS;
pub const LZMS_INITIAL_PROBABILITY: i32 = 48;
pub const LZMS_INITIAL_RECENT_BITS: u64 = 0x0000_0000_5555_5555;
pub const LZMS_X86_ID_WINDOW_SIZE: i32 = 65535;
pub const LZMS_X86_MAX_TRANSLATION_OFFSET: i32 = 1023;

/// Binary search for the offset slot containing `value`
/// (`lzms_get_slot`).
fn lzms_get_slot(value: u32, slot_base: &[u32], num_slots: usize) -> usize {
    let mut l = 0usize;
    let mut r = num_slots - 1;
    loop {
        let slot = (l + r) / 2;
        if value >= slot_base[slot] {
            if value < slot_base[slot + 1] {
                return slot;
            }
            l = slot + 1;
        } else {
            if slot == 0 {
                return 0;
            }
            r = slot - 1;
        }
    }
}

/// Number of offset slots for a buffer of `uncompressed_size`
/// (`lzms_get_num_offset_slots`).
pub fn lzms_get_num_offset_slots(uncompressed_size: usize) -> usize {
    if uncompressed_size < 2 {
        return 0;
    }
    1 + lzms_get_slot(
        (uncompressed_size - 1) as u32,
        &LZMS_OFFSET_SLOT_BASE,
        LZMS_MAX_NUM_OFFSET_SYMS,
    )
}

// --- Canonical Huffman code construction (`compress_common.c`) ---

const LZMS_SYMBOL_MASK: u32 = (1 << 10) - 1;
const LZMS_FREQ_MASK: u32 = !LZMS_SYMBOL_MASK;

/// Build a length-limited canonical Huffman code from symbol
/// frequencies. Returns `(lens, codewords)`.
/// (`make_canonical_huffman_code`.)
pub fn make_canonical_huffman_code(
    num_syms: usize,
    max_codeword_len: u8,
    freqs: &[u32],
) -> (Vec<u8>, Vec<u32>) {
    let mut lens = vec![0u8; num_syms];
    let mut a = vec![0u32; num_syms];
    // sort_symbols: (frequency, symbol), ascending.
    let mut used: Vec<(u32, usize)> = freqs
        .iter()
        .enumerate()
        .filter(|(_, &f)| f != 0)
        .map(|(s, &f)| (f, s))
        .collect();
    used.sort_by_key(|&(f, s)| (f, s));
    let num_used = used.len();
    for (i, &(f, s)) in used.iter().enumerate() {
        a[i] = (f << 10) | s as u32;
    }
    if num_used == 0 {
        return (lens, a);
    }
    if num_used == 1 {
        // Two codewords are needed for the smallest complete code.
        let sym = used[0].1;
        let nonzero_idx = if sym != 0 { sym } else { 1 };
        a[0] = 0;
        lens[0] = 1;
        a[nonzero_idx] = 1;
        lens[nonzero_idx] = 1;
        return (lens, a);
    }
    lzms_build_tree(&mut a, num_used);
    let mut len_counts = vec![0u32; max_codeword_len as usize + 1];
    lzms_compute_length_counts(&mut a, num_used - 2, &mut len_counts, max_codeword_len);
    lzms_gen_codewords(&mut a, &mut lens, &len_counts, max_codeword_len, num_syms);
    (lens, a)
}

fn lzms_build_tree(a: &mut [u32], sym_count: usize) {
    let last_idx = sym_count - 1;
    let mut i = 0usize;
    let mut b = 0usize;
    let mut e = 0usize;
    loop {
        let new_freq: u32;
        if i < last_idx && (b == e || (a[i + 1] & LZMS_FREQ_MASK) <= (a[b] & LZMS_FREQ_MASK)) {
            // Two leaves.
            new_freq = (a[i] & LZMS_FREQ_MASK) + (a[i + 1] & LZMS_FREQ_MASK);
            i += 2;
        } else if b + 2 <= e
            && (i > last_idx || (a[b + 1] & LZMS_FREQ_MASK) < (a[i] & LZMS_FREQ_MASK))
        {
            // Two non-leaves.
            new_freq = (a[b] & LZMS_FREQ_MASK) + (a[b + 1] & LZMS_FREQ_MASK);
            a[b] = ((e as u32) << 10) | (a[b] & LZMS_SYMBOL_MASK);
            a[b + 1] = ((e as u32) << 10) | (a[b + 1] & LZMS_SYMBOL_MASK);
            b += 2;
        } else {
            // One leaf and one non-leaf.
            new_freq = (a[i] & LZMS_FREQ_MASK) + (a[b] & LZMS_FREQ_MASK);
            a[b] = ((e as u32) << 10) | (a[b] & LZMS_SYMBOL_MASK);
            i += 1;
            b += 1;
        }
        a[e] = new_freq | (a[e] & LZMS_SYMBOL_MASK);
        e += 1;
        if e >= last_idx {
            break;
        }
    }
}

fn lzms_compute_length_counts(
    a: &mut [u32],
    root_idx: usize,
    len_counts: &mut [u32],
    max_codeword_len: u8,
) {
    let max_len = max_codeword_len as usize;
    for c in len_counts.iter_mut() {
        *c = 0;
    }
    len_counts[1] = 2;
    // Root depth is 0.
    a[root_idx] &= LZMS_SYMBOL_MASK;
    let mut node = root_idx as i64 - 1;
    while node >= 0 {
        let node_usize = node as usize;
        let parent = (a[node_usize] >> 10) as usize;
        let parent_depth = (a[parent] >> 10) as usize;
        let depth = parent_depth + 1;
        let mut len = depth;
        a[node_usize] = (a[node_usize] & LZMS_SYMBOL_MASK) | ((depth as u32) << 10);
        if len >= max_len {
            len = max_len;
            loop {
                len -= 1;
                if len_counts[len] != 0 {
                    break;
                }
            }
        }
        len_counts[len] -= 1;
        len_counts[len + 1] += 2;
        node -= 1;
    }
}

fn lzms_gen_codewords(
    a: &mut [u32],
    lens: &mut [u8],
    len_counts: &[u32],
    max_codeword_len: u8,
    num_syms: usize,
) {
    let max_len = max_codeword_len as usize;
    // Longest lengths go to the lowest-frequency symbols.
    let mut i = 0usize;
    let mut len = max_len;
    loop {
        let mut count = len_counts[len];
        while count > 0 {
            lens[(a[i] & LZMS_SYMBOL_MASK) as usize] = len as u8;
            i += 1;
            count -= 1;
        }
        if len == 1 {
            break;
        }
        len -= 1;
    }
    let mut next_codewords = vec![0u32; max_len + 1];
    next_codewords[0] = 0;
    next_codewords[1] = 0;
    for len in 2..=max_len {
        next_codewords[len] = (next_codewords[len - 1] + len_counts[len - 1]) << 1;
    }
    for sym in 0..num_syms {
        let l = lens[sym] as usize;
        a[sym] = next_codewords[l];
        next_codewords[l] += 1;
    }
}

// --- LZMS range decoder ---

#[derive(Debug, Clone, Copy)]
struct LzmsProbEntry {
    num_recent_zero_bits: i32,
    recent_bits: u64,
}

fn lzms_get_probability(entry: &LzmsProbEntry) -> u32 {
    let mut prob = entry.num_recent_zero_bits as u32;
    prob += prob.wrapping_sub(1) >> 31;
    prob -= prob >> LZMS_PROBABILITY_BITS;
    prob
}

fn lzms_update_probability(entry: &mut LzmsProbEntry, bit: u32) {
    let delta = (entry.recent_bits >> (LZMS_PROBABILITY_DENOMINATOR - 1)) as i32 - bit as i32;
    entry.num_recent_zero_bits += delta;
    entry.recent_bits = (entry.recent_bits << 1) | bit as u64;
}

/// Range decoder reading forwards (`struct lzms_range_decoder`).
struct LzmsRangeDecoder<'a> {
    data: &'a [u8],
    range: u32,
    code: u32,
    next: usize,
}

impl<'a> LzmsRangeDecoder<'a> {
    fn new(data: &'a [u8]) -> LzmsRangeDecoder<'a> {
        LzmsRangeDecoder {
            data,
            range: 0xffff_ffff,
            code: ((le16(&data[0..2]) as u32) << 16) | le16(&data[2..4]) as u32,
            next: 4,
        }
    }

    /// Decode one bit (`lzms_decode_bit`). The probability entry
    /// is selected with the *old* state; the state is shifted
    /// before the bit is decoded, and OR-ed with 1 for a 1 bit.
    fn decode_bit(
        &mut self,
        state: &mut u32,
        num_states: u32,
        probs: &mut [LzmsProbEntry],
    ) -> bool {
        let idx = *state as usize;
        let prob = lzms_get_probability(&probs[idx]);
        *state = (*state << 1) & (num_states - 1);
        if self.range & 0xFFFF_0000 == 0 {
            self.range <<= 16;
            self.code <<= 16;
            if self.next < self.data.len() {
                self.code |= le16(&self.data[self.next..self.next + 2]) as u32;
                self.next += 2;
            }
        }
        let bound = (self.range >> LZMS_PROBABILITY_BITS) * prob;
        if self.code < bound {
            self.range = bound;
            lzms_update_probability(&mut probs[idx], 0);
            false
        } else {
            self.range -= bound;
            self.code -= bound;
            lzms_update_probability(&mut probs[idx], 1);
            *state |= 1;
            true
        }
    }
}

// --- LZMS backwards input bitstream ---

/// Bitstream reading backwards from the end of the input
/// (`struct lzms_input_bitstream`, scalar path of
/// `lzms_ensure_bits`).
struct LzmsBitReader<'a> {
    data: &'a [u8],
    /// One past the next little-endian 16-bit unit to read.
    next: usize,
    bitbuf: u64,
    bitsleft: u32,
}

impl<'a> LzmsBitReader<'a> {
    fn new(data: &'a [u8]) -> LzmsBitReader<'a> {
        LzmsBitReader {
            data,
            next: data.len(),
            bitbuf: 0,
            bitsleft: 0,
        }
    }

    fn ensure(&mut self, num_bits: u32) {
        if self.bitsleft >= num_bits {
            return;
        }
        let avail = 64 - self.bitsleft;
        if self.next > 0 {
            self.next -= 2;
            let unit = le16(&self.data[self.next..self.next + 2]) as u64;
            self.bitbuf |= unit << (avail - 16);
        }
        if self.next > 0 {
            self.next -= 2;
            let unit = le16(&self.data[self.next..self.next + 2]) as u64;
            self.bitbuf |= unit << (avail - 32);
        }
        self.bitsleft += 32;
    }

    #[inline]
    fn peek(&self, num_bits: u32) -> u64 {
        if num_bits == 0 {
            return 0;
        }
        self.bitbuf >> (64 - num_bits)
    }

    #[inline]
    fn remove(&mut self, num_bits: u32) {
        self.bitbuf <<= num_bits;
        self.bitsleft -= num_bits;
    }

    fn read(&mut self, num_bits: u32) -> u32 {
        self.ensure(num_bits);
        let bits = self.peek(num_bits) as u32;
        self.remove(num_bits);
        bits
    }
}

impl HuffmanDecoder {
    /// Decode one symbol from the LZMS backwards bitstream. The
    /// table is a full table (indexed by `max_len` bits), so this
    /// is the same lookup as `decode`, on the other bitstream.
    fn decode_lzms(&self, bits: &mut LzmsBitReader) -> u32 {
        bits.ensure(self.max_len as u32);
        let idx = bits.peek(self.max_len as u32) as usize;
        let entry = self.table[idx];
        let len = entry & 0xff;
        bits.remove(len);
        entry >> 8
    }
}

// --- LZMS adaptive Huffman codes ---

/// One adaptive Huffman code (`struct lzms_huffman_rebuild_info`).
struct LzmsAdaptiveCode {
    num_syms: usize,
    rebuild_freq: u32,
    until_rebuild: u32,
    freqs: Vec<u32>,
    table: HuffmanDecoder,
}

impl LzmsAdaptiveCode {
    fn new(num_syms: usize, rebuild_freq: u32) -> LzmsAdaptiveCode {
        let mut code = LzmsAdaptiveCode {
            num_syms,
            rebuild_freq,
            until_rebuild: rebuild_freq,
            freqs: vec![1; num_syms],
            table: HuffmanDecoder {
                table: Vec::new(),
                max_len: 0,
                empty: true,
            },
        };
        code.rebuild();
        code
    }

    fn rebuild(&mut self) {
        let (lens, _) =
            make_canonical_huffman_code(self.num_syms, LZMS_MAX_CODEWORD_LENGTH, &self.freqs);
        // A canonical code from nonzero frequencies is always
        // complete (or empty when there are no symbols).
        self.table =
            HuffmanDecoder::build(&lens, LZMS_MAX_CODEWORD_LENGTH).unwrap_or(HuffmanDecoder {
                table: vec![0; 1 << LZMS_MAX_CODEWORD_LENGTH],
                max_len: LZMS_MAX_CODEWORD_LENGTH,
                empty: true,
            });
        self.until_rebuild = self.rebuild_freq;
    }

    fn decode(&mut self, bits: &mut LzmsBitReader) -> usize {
        let sym = self.table.decode_lzms(bits) as usize;
        if sym < self.freqs.len() {
            self.freqs[sym] += 1;
        }
        if self.until_rebuild > 0 {
            self.until_rebuild -= 1;
        }
        if self.until_rebuild == 0 {
            self.rebuild();
            for f in self.freqs.iter_mut() {
                *f = (*f >> 1) + 1;
            }
        }
        sym
    }
}

/// Undo the LZMS x86 filter (`lzms_x86_filter(..., undo=true)`).
pub fn lzms_x86_filter_undo(data: &mut [u8]) {
    lzms_x86_filter(data, true);
}

/// Do the LZMS x86 filter (forward direction; test helper).
pub fn lzms_x86_filter_do(data: &mut [u8]) {
    lzms_x86_filter(data, false);
}

fn lzms_x86_filter(data: &mut [u8], undo: bool) {
    let size = data.len();
    if size <= 17 {
        return;
    }
    let mut last_target_usages = [-LZMS_X86_ID_WINDOW_SIZE - 1; 65536];
    let mut last_x86_pos = -LZMS_X86_MAX_TRANSLATION_OFFSET - 1;
    let tail = size - 16;
    // The C code plants a 0xE8 trap byte at `tail + 8` so the scan
    // always terminates; here the scan is bounded instead, which is
    // equivalent because the trap position is past `tail` and would
    // end the loop anyway.
    let mut p = 1usize;
    loop {
        let mut q = p;
        while q < size - 8 {
            if matches!(data[q], 0x48 | 0x4C | 0xE8 | 0xE9 | 0xF0 | 0xFF) {
                break;
            }
            q += 1;
        }
        if q >= tail {
            break;
        }
        p = lzms_translate_if_needed(data, q, &mut last_x86_pos, &mut last_target_usages, undo);
    }
}

fn lzms_translate_if_needed(
    data: &mut [u8],
    p: usize,
    last_x86_pos: &mut i32,
    last_target_usages: &mut [i32; 65536],
    undo: bool,
) -> usize {
    let mut max_trans_offset = LZMS_X86_MAX_TRANSLATION_OFFSET;
    let b0 = data[p];
    let opcode_nbytes: usize;
    if b0 >= 0xF0 {
        if b0 & 0x0F != 0 {
            // 0xFF: call indirect relative.
            if data[p + 1] == 0x15 {
                opcode_nbytes = 2;
            } else {
                return p + 1;
            }
        } else {
            // 0xF0: lock add relative.
            if data[p + 1] == 0x83 && data[p + 2] == 0x05 {
                opcode_nbytes = 3;
            } else {
                return p + 1;
            }
        }
    } else if b0 <= 0x4C {
        // 0x48 / 0x4C REX prefix: LEA or MOV, RIP-relative.
        if (data[p + 2] & 0x07) == 0x05
            && (data[p + 1] == 0x8D
                || (data[p + 1] == 0x8B && (b0 & 0x04) == 0 && (data[p + 2] & 0xF0) == 0))
        {
            opcode_nbytes = 3;
        } else {
            return p + 1;
        }
    } else if b0 & 0x01 != 0 {
        // 0xE9: jump relative — explicitly excluded from translation.
        return p + 5;
    } else {
        // 0xE8: call relative, reduced confidence window.
        opcode_nbytes = 1;
        max_trans_offset >>= 1;
    }
    let i = p as i32;
    let q = p + opcode_nbytes;
    let target16: u16;
    if undo {
        if i - *last_x86_pos <= max_trans_offset {
            let n = le32(&data[q..q + 4]);
            data[q..q + 4].copy_from_slice(&n.wrapping_sub(i as u32).to_le_bytes());
        }
        target16 = (i + le16(&data[q..q + 2]) as i32) as u16;
    } else {
        target16 = (i + le16(&data[q..q + 2]) as i32) as u16;
        if i - *last_x86_pos <= max_trans_offset {
            let n = le32(&data[q..q + 4]);
            data[q..q + 4].copy_from_slice(&n.wrapping_add(i as u32).to_le_bytes());
        }
    }
    let i2 = i + opcode_nbytes as i32 + 3;
    if i2 - last_target_usages[target16 as usize] <= LZMS_X86_ID_WINDOW_SIZE {
        *last_x86_pos = i2;
    }
    last_target_usages[target16 as usize] = i2;
    q + 4
}

/// Decompress one LZMS chunk into `out` (already sized).
pub fn lzms_decompress(compressed: &[u8], out: &mut [u8]) -> Result<(), WimError> {
    if !compressed.len().is_multiple_of(2) || compressed.len() < 4 {
        return Err(WimError::BadCompressedData(
            "LZMS chunk must be even-sized and at least 4 bytes".to_string(),
        ));
    }
    let out_nbytes = out.len();
    let mut rd = LzmsRangeDecoder::new(compressed);
    let mut is = LzmsBitReader::new(compressed);
    let num_offset_slots = lzms_get_num_offset_slots(out_nbytes);
    // Probability entries, all initialized to (48, 0x55555555).
    let init_prob = || LzmsProbEntry {
        num_recent_zero_bits: LZMS_INITIAL_PROBABILITY,
        recent_bits: LZMS_INITIAL_RECENT_BITS,
    };
    let mut probs_main = vec![init_prob(); LZMS_NUM_MAIN_PROBS];
    let mut probs_match = vec![init_prob(); LZMS_NUM_MATCH_PROBS];
    let mut probs_lz = vec![init_prob(); LZMS_NUM_LZ_PROBS];
    let mut probs_delta = vec![init_prob(); LZMS_NUM_DELTA_PROBS];
    let mut probs_lz_rep = vec![vec![init_prob(); LZMS_NUM_LZ_REP_PROBS]; 2];
    let mut probs_delta_rep = vec![vec![init_prob(); LZMS_NUM_DELTA_REP_PROBS]; 2];
    let mut literal = LzmsAdaptiveCode::new(LZMS_NUM_LITERAL_SYMS, LZMS_LITERAL_CODE_REBUILD_FREQ);
    let mut lz_offset = LzmsAdaptiveCode::new(num_offset_slots, LZMS_LZ_OFFSET_CODE_REBUILD_FREQ);
    let mut length = LzmsAdaptiveCode::new(LZMS_NUM_LENGTH_SYMS, LZMS_LENGTH_CODE_REBUILD_FREQ);
    let mut delta_offset =
        LzmsAdaptiveCode::new(num_offset_slots, LZMS_DELTA_OFFSET_CODE_REBUILD_FREQ);
    let mut delta_power = LzmsAdaptiveCode::new(
        LZMS_NUM_DELTA_POWER_SYMS,
        LZMS_DELTA_POWER_CODE_REBUILD_FREQ,
    );
    let mut recent_lz_offsets = [1u32, 2, 3, 4];
    let mut recent_delta_pairs = [1u64, 2, 3, 4];
    // Previous item type: 0 = literal, 1 = LZ match, 2 = delta match.
    let mut prev_item_type = 0u32;
    let mut main_state = 0u32;
    let mut match_state = 0u32;
    let mut lz_state = 0u32;
    let mut delta_state = 0u32;
    let mut lz_rep_states = [0u32; 2];
    let mut delta_rep_states = [0u32; 2];
    let mut out_pos = 0usize;
    while out_pos != out_nbytes {
        if !rd.decode_bit(&mut main_state, LZMS_NUM_MAIN_PROBS as u32, &mut probs_main) {
            // Literal.
            out[out_pos] = literal.decode(&mut is) as u8;
            out_pos += 1;
            prev_item_type = 0;
        } else if !rd.decode_bit(
            &mut match_state,
            LZMS_NUM_MATCH_PROBS as u32,
            &mut probs_match,
        ) {
            // LZ match.
            let offset: u32;
            if !rd.decode_bit(&mut lz_state, LZMS_NUM_LZ_PROBS as u32, &mut probs_lz) {
                // Explicit offset.
                let slot = lz_offset.decode(&mut is);
                offset = LZMS_OFFSET_SLOT_BASE[slot] + is.read(LZMS_EXTRA_OFFSET_BITS[slot] as u32);
                recent_lz_offsets[3] = recent_lz_offsets[2];
                recent_lz_offsets[2] = recent_lz_offsets[1];
                recent_lz_offsets[1] = recent_lz_offsets[0];
            } else {
                // Repeat offset (delayed LRU update via prev type).
                if !rd.decode_bit(
                    &mut lz_rep_states[0],
                    LZMS_NUM_LZ_REP_PROBS as u32,
                    &mut probs_lz_rep[0],
                ) {
                    let idx = (prev_item_type & 1) as usize;
                    offset = recent_lz_offsets[idx];
                    recent_lz_offsets[idx] = recent_lz_offsets[0];
                } else if !rd.decode_bit(
                    &mut lz_rep_states[1],
                    LZMS_NUM_LZ_REP_PROBS as u32,
                    &mut probs_lz_rep[1],
                ) {
                    let idx = 1 + (prev_item_type & 1) as usize;
                    offset = recent_lz_offsets[idx];
                    recent_lz_offsets[idx] = recent_lz_offsets[1];
                    recent_lz_offsets[1] = recent_lz_offsets[0];
                } else {
                    let idx = 2 + (prev_item_type & 1) as usize;
                    offset = recent_lz_offsets[idx];
                    recent_lz_offsets[idx] = recent_lz_offsets[2];
                    recent_lz_offsets[2] = recent_lz_offsets[1];
                    recent_lz_offsets[1] = recent_lz_offsets[0];
                }
            }
            recent_lz_offsets[0] = offset;
            prev_item_type = 1;
            let slot = length.decode(&mut is);
            let match_len = LZMS_LENGTH_SLOT_BASE[slot] as usize
                + is.read(LZMS_EXTRA_LENGTH_BITS[slot] as u32) as usize;
            if !lz_copy(out, out_pos, match_len, offset as usize) {
                return Err(WimError::BadCompressedData(
                    "LZMS match out of range".to_string(),
                ));
            }
            out_pos += match_len;
        } else {
            // Delta match.
            let (power, raw_offset): (u32, u32);
            let pair: u64;
            if !rd.decode_bit(
                &mut delta_state,
                LZMS_NUM_DELTA_PROBS as u32,
                &mut probs_delta,
            ) {
                // Explicit offset.
                power = delta_power.decode(&mut is) as u32;
                let slot = delta_offset.decode(&mut is);
                raw_offset =
                    LZMS_OFFSET_SLOT_BASE[slot] + is.read(LZMS_EXTRA_OFFSET_BITS[slot] as u32);
                pair = ((power as u64) << 32) | raw_offset as u64;
                recent_delta_pairs[3] = recent_delta_pairs[2];
                recent_delta_pairs[2] = recent_delta_pairs[1];
                recent_delta_pairs[1] = recent_delta_pairs[0];
            } else {
                if !rd.decode_bit(
                    &mut delta_rep_states[0],
                    LZMS_NUM_DELTA_REP_PROBS as u32,
                    &mut probs_delta_rep[0],
                ) {
                    let idx = (prev_item_type >> 1) as usize;
                    pair = recent_delta_pairs[idx];
                    recent_delta_pairs[idx] = recent_delta_pairs[0];
                } else if !rd.decode_bit(
                    &mut delta_rep_states[1],
                    LZMS_NUM_DELTA_REP_PROBS as u32,
                    &mut probs_delta_rep[1],
                ) {
                    let idx = 1 + (prev_item_type >> 1) as usize;
                    pair = recent_delta_pairs[idx];
                    recent_delta_pairs[idx] = recent_delta_pairs[1];
                    recent_delta_pairs[1] = recent_delta_pairs[0];
                } else {
                    let idx = 2 + (prev_item_type >> 1) as usize;
                    pair = recent_delta_pairs[idx];
                    recent_delta_pairs[idx] = recent_delta_pairs[2];
                    recent_delta_pairs[2] = recent_delta_pairs[1];
                    recent_delta_pairs[1] = recent_delta_pairs[0];
                }
                power = (pair >> 32) as u32;
                raw_offset = pair as u32;
            }
            recent_delta_pairs[0] = pair;
            prev_item_type = 2;
            let slot = length.decode(&mut is);
            let mut match_len = LZMS_LENGTH_SLOT_BASE[slot] as usize
                + is.read(LZMS_EXTRA_LENGTH_BITS[slot] as u32) as usize;
            let span = 1u32 << power;
            // u32 arithmetic, exactly as in C: `offset` wraps, and
            // the checks below detect the wrap.
            let offset = raw_offset.wrapping_shl(power);
            if offset >> power != raw_offset {
                return Err(WimError::BadCompressedData(
                    "LZMS delta offset overflow".to_string(),
                ));
            }
            if offset.checked_add(span).is_none() {
                return Err(WimError::BadCompressedData(
                    "LZMS delta offset+span overflow".to_string(),
                ));
            }
            if (offset + span) as usize > out_pos {
                return Err(WimError::BadCompressedData(
                    "LZMS delta match underrun".to_string(),
                ));
            }
            if match_len > out_nbytes - out_pos {
                return Err(WimError::BadCompressedData(
                    "LZMS delta match overrun".to_string(),
                ));
            }
            let span = span as usize;
            let offset = offset as usize;
            let mut matchptr = out_pos - offset;
            while match_len > 0 {
                let v = out[matchptr]
                    .wrapping_add(out[out_pos - span])
                    .wrapping_sub(out[matchptr - span]);
                out[out_pos] = v;
                out_pos += 1;
                matchptr += 1;
                match_len -= 1;
            }
        }
    }
    lzms_x86_filter_undo(out);
    Ok(())
}

// ---------------------------------------------------------------------------
// WIM container: blob (lookup) table, resource reading, metadata
// resources and image application (`wimlib/header.c`,
// `resource.c`, `metadata_resource.c`, `dentry.c`).
// ---------------------------------------------------------------------------

/// One blob-table (lookup-table) entry: 50 bytes on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlobEntry {
    pub reshdr: WimReshdr,
    pub part_number: u16,
    pub refcnt: u32,
    pub hash: [u8; 20],
}

/// All-zero SHA-1: marks an empty stream / unhashed blob.
pub const ZERO_HASH: [u8; 20] = [0; 20];

/// Parse the uncompressed blob-table resource. Solid-resource
/// entries (magic `uncompressed_size`) are kept as markers — they
/// are not blobs, but they are needed to locate solid resources.
/// Other entries with a zero hash, a zero size, a part number other
/// than this part, or a hash already seen are ignored, exactly as
/// in wimlib (`read_blob_table`).
pub fn parse_blob_table(data: &[u8], part_number: u16) -> Vec<BlobEntry> {
    let mut out = Vec::new();
    let mut seen: Vec<[u8; 20]> = Vec::new();
    let mut i = 0usize;
    while i + 50 <= data.len() {
        let entry = &data[i..i + 50];
        i += 50;
        let Some(reshdr) = parse_reshdr(entry) else {
            continue;
        };
        let part = le16(&entry[24..26]);
        let refcnt = le32(&entry[26..30]);
        let mut hash = [0u8; 20];
        hash.copy_from_slice(&entry[30..50]);
        if part != part_number {
            continue;
        }
        if reshdr.is_solid_resource() {
            // Resource entry, not a blob: keep it as a marker.
            out.push(BlobEntry {
                reshdr,
                part_number: part,
                refcnt,
                hash,
            });
            continue;
        }
        if hash == ZERO_HASH {
            continue;
        }
        if reshdr.size_in_wim == 0 && reshdr.uncompressed_size == 0 {
            continue;
        }
        if seen.contains(&hash) {
            continue;
        }
        seen.push(hash);
        out.push(BlobEntry {
            reshdr,
            part_number: part,
            refcnt,
            hash,
        });
    }
    out
}

/// Alternate (solid) chunk-table header: 16 bytes at the start of a
/// solid resource (`struct alt_chunk_table_header_disk`).
#[derive(Debug, Clone, Copy)]
struct AltChunkTableHeader {
    res_usize: u64,
    chunk_size: u32,
    compression_format: u32,
}

/// Solid compression formats in the alternate chunk-table header.
pub const ALT_COMPRESS_NONE: u32 = 0;
pub const ALT_COMPRESS_XPRESS: u32 = 1;
pub const ALT_COMPRESS_LZX: u32 = 2;
pub const ALT_COMPRESS_LZMS: u32 = 3;

fn alt_format_to_compression(format: u32) -> Option<WimCompression> {
    match format {
        ALT_COMPRESS_NONE => Some(WimCompression::None),
        ALT_COMPRESS_XPRESS => Some(WimCompression::Xpress),
        ALT_COMPRESS_LZX => Some(WimCompression::Lzx),
        ALT_COMPRESS_LZMS => Some(WimCompression::Lzms),
        _ => None,
    }
}

/// A fully-decoded chunk layout for one compressed resource.
#[derive(Debug, Clone)]
struct ChunkLayout {
    /// `(compressed_offset, compressed_size, uncompressed_size)` per chunk.
    chunks: Vec<(u64, u32, u32)>,
    compression: WimCompression,
    chunk_size: u32,
    uncompressed_size: u64,
}

/// Read `len` bytes at `offset` from `file`.
fn read_at(file: &mut File, offset: u64, len: usize) -> Result<Vec<u8>, WimError> {
    let mut buf = vec![0u8; len];
    file.seek(SeekFrom::Start(offset)).map_err(io_err)?;
    file.read_exact(&mut buf).map_err(io_err)?;
    Ok(buf)
}

/// Compute the chunk layout of a compressed resource
/// (`read_compressed_wim_resource` chunk-table handling).
fn chunk_layout(
    file: &mut File,
    reshdr: &WimReshdr,
    header_chunk_size: u32,
    header_compression: WimCompression,
    pipable: bool,
) -> Result<ChunkLayout, WimError> {
    let is_solid = reshdr.is_solid();
    let mut data_offset = reshdr.offset;
    let mut compression = header_compression;
    let mut chunk_size = header_chunk_size;
    let mut uncompressed_size = reshdr.uncompressed_size;
    if is_solid {
        // Alternate chunk-table header.
        if reshdr.size_in_wim < 16 {
            return Err(WimError::BadResource(
                "solid resource shorter than its chunk-table header".to_string(),
            ));
        }
        let hdr = read_at(file, reshdr.offset, 16)?;
        let alt = AltChunkTableHeader {
            res_usize: le64(&hdr[0..8]),
            chunk_size: le32(&hdr[8..12]),
            compression_format: le32(&hdr[12..16]),
        };
        uncompressed_size = alt.res_usize;
        chunk_size = alt.chunk_size;
        compression = alt_format_to_compression(alt.compression_format).ok_or_else(|| {
            WimError::BadResource(format!(
                "unknown solid compression format {}",
                alt.compression_format
            ))
        })?;
        data_offset += 16;
    }
    if chunk_size == 0 || !chunk_size.is_power_of_two() {
        return Err(WimError::BadResource(format!(
            "invalid chunk size {chunk_size}"
        )));
    }
    let num_chunks = uncompressed_size.div_ceil(chunk_size as u64) as usize;
    if num_chunks == 0 {
        return Ok(ChunkLayout {
            chunks: Vec::new(),
            compression,
            chunk_size,
            uncompressed_size,
        });
    }
    // Header-controlled bound (Group 2, memory-leak audit): every
    // chunk occupies at least 1 byte of the resource in the file
    // (`csize == 0` is rejected below), so a header claiming more
    // chunks than the resource has bytes is lying. Without this,
    // `Vec::with_capacity(num_chunks)` below allocates from a
    // header-controlled count (multi-GiB / abort on a crafted WIM).
    if num_chunks as u64 > reshdr.size_in_wim {
        return Err(WimError::BadResource(format!(
            "too many chunks {num_chunks} for resource of {} bytes",
            reshdr.size_in_wim
        )));
    }
    // Chunk-table entries: original format holds offsets (num_chunks-1
    // entries, 4 or 8 bytes); solid format holds sizes (num_chunks
    // entries, always 4 bytes); pipable format holds offsets in a
    // table at the end of the resource.
    let entry_size: usize = if is_solid || uncompressed_size <= u32::MAX as u64 {
        4
    } else {
        8
    };
    let num_entries = if is_solid { num_chunks } else { num_chunks - 1 };
    let table_size = num_entries * entry_size;
    // The chunk table lives inside the resource, so it cannot be
    // larger than the resource itself — bounds the `read_at`
    // allocation below (a crafted header could otherwise ask for
    // `num_chunks * 8` bytes).
    if table_size as u64 > reshdr.size_in_wim {
        return Err(WimError::BadResource(format!(
            "chunk table of {table_size} bytes does not fit in resource of {} bytes",
            reshdr.size_in_wim
        )));
    }
    let table_offset = if pipable && !is_solid {
        reshdr.offset + reshdr.size_in_wim - table_size as u64
    } else {
        data_offset
    };
    let table = if table_size > 0 {
        read_at(file, table_offset, table_size)?
    } else {
        Vec::new()
    };
    let mut offsets: Vec<u64> = Vec::with_capacity(num_chunks + 1);
    if is_solid {
        let mut cur = 0u64;
        for i in 0..num_chunks {
            offsets.push(cur);
            cur += le32(&table[i * 4..i * 4 + 4]) as u64;
        }
        offsets.push(cur);
    } else {
        offsets.push(0);
        for i in 0..num_entries {
            let v = if entry_size == 4 {
                le32(&table[i * 4..i * 4 + 4]) as u64
            } else {
                le64(&table[i * 8..i * 8 + 8])
            };
            offsets.push(v);
        }
    }
    let data_start = if pipable && !is_solid {
        reshdr.offset
    } else {
        data_offset + table_size as u64
    };
    let mut chunks = Vec::with_capacity(num_chunks);
    for i in 0..num_chunks {
        let chunk_usize = if i == num_chunks - 1 {
            let rem = uncompressed_size % chunk_size as u64;
            if rem == 0 {
                chunk_size as u64
            } else {
                rem
            }
        } else {
            chunk_size as u64
        } as u32;
        let csize: u64 = if pipable && !is_solid {
            if i == num_chunks - 1 {
                reshdr
                    .size_in_wim
                    .checked_sub(table_size as u64)
                    .and_then(|v| v.checked_sub(offsets[i]))
                    .and_then(|v| v.checked_sub(num_chunks as u64 * 4))
                    .ok_or_else(|| {
                        WimError::BadResource("pipable chunk size underflow".to_string())
                    })?
            } else {
                offsets[i + 1] - offsets[i]
            }
        } else if i == num_chunks - 1 {
            let full = if is_solid {
                reshdr.size_in_wim - 16
            } else {
                reshdr.size_in_wim
            };
            full.checked_sub(table_size as u64)
                .and_then(|v| v.checked_sub(offsets[i]))
                .ok_or_else(|| WimError::BadResource("last chunk size underflow".to_string()))?
        } else {
            offsets[i + 1] - offsets[i]
        };
        if csize == 0 || csize > chunk_usize as u64 {
            return Err(WimError::BadResource(format!(
                "invalid chunk size {csize} for chunk {i}"
            )));
        }
        let file_offset = if pipable && !is_solid {
            // Each chunk is prefixed with its 4-byte size.
            data_start + offsets[i] + (i as u64) * 4 + 4
        } else {
            data_start + offsets[i]
        };
        chunks.push((file_offset, csize as u32, chunk_usize));
    }
    Ok(ChunkLayout {
        chunks,
        compression,
        chunk_size,
        uncompressed_size,
    })
}

/// Decompress one chunk into `out` (already sized to the chunk's
/// uncompressed size). A chunk whose compressed size equals its
/// uncompressed size is stored uncompressed.
fn decompress_chunk(
    compressed: &[u8],
    out: &mut [u8],
    compression: WimCompression,
    chunk_size: u32,
) -> Result<(), WimError> {
    if compressed.len() == out.len() {
        out.copy_from_slice(compressed);
        return Ok(());
    }
    match compression {
        WimCompression::None => {
            if compressed.len() != out.len() {
                return Err(WimError::BadCompressedData(
                    "uncompressed chunk size mismatch".to_string(),
                ));
            }
            out.copy_from_slice(compressed);
            Ok(())
        }
        WimCompression::Xpress => xpress_decompress(compressed, out),
        WimCompression::Lzx => lzx_decompress(compressed, out, chunk_size as usize),
        WimCompression::Lzms => lzms_decompress(compressed, out),
    }
}

// --- Metadata resources: security data + dentry tree ---

/// Windows file attributes used by WIM dentries.
pub const FILE_ATTRIBUTE_READONLY: u32 = 0x0000_0001;
/// Windows file attribute: the entry is a directory.
pub const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x0000_0010;
/// Windows file attribute: the entry is a reparse point.
pub const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;

/// Reparse tag for symlinks (`IO_REPARSE_TAG_SYMLINK`).
pub const REPARSE_TAG_SYMLINK: u32 = 0xA000_000C;

/// One stream of an inode: a (possibly named) data stream or a
/// reparse-point stream, identified by its blob SHA-1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WimStream {
    /// Stream name (`None` = unnamed / main stream).
    pub name: Option<String>,
    pub hash: [u8; 20],
    /// `true` when this is the reparse-point stream.
    pub is_reparse: bool,
}

/// One directory entry (dentry) of a WIM image.
#[derive(Debug, Clone)]
pub struct WimDentry {
    /// Long file name (empty for the root).
    pub name: String,
    pub short_name: String,
    pub attributes: u32,
    pub security_id: u32,
    pub subdir_offset: u64,
    pub creation_time: u64,
    pub last_access_time: u64,
    pub last_write_time: u64,
    /// Hard-link group id (0 for reparse points).
    pub hard_link_group_id: u64,
    pub reparse_tag: u32,
    pub streams: Vec<WimStream>,
    /// Raw tagged-item bytes at the end of the dentry.
    pub extra_data: Vec<u8>,
    pub children: Vec<WimDentry>,
}

impl WimDentry {
    /// `true` when the dentry is a directory.
    pub fn is_directory(&self) -> bool {
        self.attributes & FILE_ATTRIBUTE_DIRECTORY != 0
    }
    /// `true` when the dentry is a symlink (reparse point with the symlink tag).
    pub fn is_symlink(&self) -> bool {
        self.attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
            && self.reparse_tag == REPARSE_TAG_SYMLINK
    }
    /// `true` when the dentry is a reparse point.
    pub fn is_reparse_point(&self) -> bool {
        self.attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    /// The unnamed data stream (file contents), if any.
    pub fn data_stream(&self) -> Option<&WimStream> {
        self.streams
            .iter()
            .find(|s| s.name.is_none() && !s.is_reparse)
    }
    /// The reparse-point stream (symlink target buffer), if any.
    pub fn reparse_stream(&self) -> Option<&WimStream> {
        self.streams.iter().find(|s| s.is_reparse)
    }
}

/// Decode UTF-16LE bytes (without a trailing NUL) to a Rust String,
/// replacing unpaired surrogates like wimlib's UTF-16 handling.
fn utf16le_to_string(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    String::from_utf16_lossy(&units)
}

/// Parse the security-data prefix of a metadata resource; returns
/// the offset of the root dentry (`read_wim_security_data`).
fn security_data_total_length(buf: &[u8]) -> Result<usize, WimError> {
    if buf.len() < 8 {
        return Err(WimError::BadMetadata(
            "metadata resource shorter than security data".to_string(),
        ));
    }
    let mut total = le32(&buf[0..4]) as usize;
    let num_entries = le32(&buf[4..8]);
    if num_entries > 0x8000_0000 {
        return Err(WimError::BadMetadata(
            "too many security descriptors".to_string(),
        ));
    }
    total = total.next_multiple_of(8);
    if total == 0 {
        total = 8;
    }
    if total > buf.len() {
        return Err(WimError::BadMetadata(
            "security data longer than metadata resource".to_string(),
        ));
    }
    Ok(total)
}

/// Parse one dentry at `offset`; returns the dentry and the offset
/// of the next sibling (`read_dentry`). `None` means end of
/// directory (length <= 8).
fn parse_dentry(buf: &[u8], offset: usize) -> Result<(Option<WimDentry>, usize), WimError> {
    if offset + 8 > buf.len() {
        return Err(WimError::BadMetadata(
            "dentry offset past end of metadata".to_string(),
        ));
    }
    let mut length = le64(&buf[offset..offset + 8]) as usize;
    length = length.next_multiple_of(8);
    if length <= 8 {
        return Ok((None, offset + 8));
    }
    if length < 102 || offset + length > buf.len() {
        return Err(WimError::BadMetadata(
            "dentry length out of range".to_string(),
        ));
    }
    let base = &buf[offset..offset + 102];
    let attributes = le32(&base[8..12]);
    let security_id = le32(&base[12..16]);
    let subdir_offset = le64(&base[16..24]);
    let creation_time = le64(&base[40..48]);
    let last_access_time = le64(&base[48..56]);
    let last_write_time = le64(&base[56..64]);
    let mut main_hash = [0u8; 20];
    main_hash.copy_from_slice(&base[64..84]);
    let (reparse_tag, hard_link_group_id) = if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        (le32(&base[88..92]), 0u64)
    } else {
        (0u32, le64(&base[88..96]))
    };
    let num_extra_streams = le16(&base[96..98]) as usize;
    let short_name_nbytes = le16(&base[98..100]) as usize;
    let name_nbytes = le16(&base[100..102]) as usize;
    if !short_name_nbytes.is_multiple_of(2) || !name_nbytes.is_multiple_of(2) {
        return Err(WimError::BadMetadata("odd dentry name length".to_string()));
    }
    // Minimum length with both names (102 + names + NULs, padded).
    let min_len = (102
        + name_nbytes
        + if name_nbytes > 0 { 2 } else { 0 }
        + short_name_nbytes
        + if short_name_nbytes > 0 { 2 } else { 0 })
    .next_multiple_of(8);
    if length < min_len {
        return Err(WimError::BadMetadata(
            "dentry too short for its names".to_string(),
        ));
    }
    let mut p = offset + 102;
    let name = if name_nbytes > 0 {
        let s = utf16le_to_string(&buf[p..p + name_nbytes]);
        p += name_nbytes + 2;
        s
    } else {
        String::new()
    };
    let short_name = if short_name_nbytes > 0 {
        let s = utf16le_to_string(&buf[p..p + short_name_nbytes]);
        p += short_name_nbytes + 2;
        s
    } else {
        String::new()
    };
    // Tagged items: raw bytes up to the end of the dentry.
    let extra_start = p.next_multiple_of(8);
    let extra_end = offset + length;
    let extra_data = if extra_start < extra_end {
        buf[extra_start..extra_end].to_vec()
    } else {
        Vec::new()
    };
    // Extra stream entries follow the dentry.
    let mut stream_offset = offset + length;
    let mut streams: Vec<WimStream> = Vec::with_capacity(1 + num_extra_streams);
    streams.push(WimStream {
        name: None,
        hash: main_hash,
        is_reparse: false,
    });
    for _ in 0..num_extra_streams {
        if stream_offset + 38 > buf.len() {
            return Err(WimError::BadMetadata(
                "extra stream entry past end of metadata".to_string(),
            ));
        }
        let mut entry_len = le64(&buf[stream_offset..stream_offset + 8]) as usize;
        entry_len = entry_len.next_multiple_of(8);
        if entry_len < 38 || stream_offset + entry_len > buf.len() {
            return Err(WimError::BadMetadata(
                "extra stream entry length out of range".to_string(),
            ));
        }
        let mut hash = [0u8; 20];
        hash.copy_from_slice(&buf[stream_offset + 16..stream_offset + 36]);
        let sname_nbytes = le16(&buf[stream_offset + 36..stream_offset + 38]) as usize;
        let sname = if sname_nbytes > 0 {
            let start = stream_offset + 38;
            if start + sname_nbytes > stream_offset + entry_len {
                return Err(WimError::BadMetadata(
                    "stream name past end of entry".to_string(),
                ));
            }
            Some(utf16le_to_string(&buf[start..start + sname_nbytes]))
        } else {
            None
        };
        streams.push(WimStream {
            name: sname,
            hash,
            is_reparse: false,
        });
        stream_offset += entry_len;
    }
    assign_stream_types(attributes, &mut streams);
    Ok((
        Some(WimDentry {
            name,
            short_name,
            attributes,
            security_id,
            subdir_offset,
            creation_time,
            last_access_time,
            last_write_time,
            hard_link_group_id,
            reparse_tag,
            streams,
            extra_data,
            children: Vec::new(),
        }),
        stream_offset,
    ))
}

/// Assign stream types for an unencrypted inode
/// (`assign_stream_types_unencrypted`): a named stream is data; the
/// first unnamed stream of a reparse point is the reparse stream.
/// A zero `main_hash` with unnamed extra streams is ignored.
fn assign_stream_types(attributes: u32, streams: &mut [WimStream]) {
    let mut found_reparse = false;
    let mut found_data = false;
    for (i, s) in streams.iter_mut().enumerate() {
        if s.name.is_some() {
            continue;
        }
        if i != 0 || s.hash != ZERO_HASH {
            if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 && !found_reparse {
                found_reparse = true;
                s.is_reparse = true;
            } else if !found_data {
                found_data = true;
            }
        }
    }
    if !found_reparse && !found_data {
        if let Some(first) = streams.first_mut() {
            first.is_reparse = attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0;
        }
    }
}

/// Parse the dentry tree of an uncompressed metadata resource
/// (`read_dentry_tree`).
pub fn parse_metadata_resource(buf: &[u8]) -> Result<WimDentry, WimError> {
    let root_offset = security_data_total_length(buf)?;
    let (root, _) = parse_dentry(buf, root_offset)?;
    let mut root = root
        .ok_or_else(|| WimError::BadMetadata("metadata resource has no root dentry".to_string()))?;
    parse_children(buf, &mut root, 0)?;
    Ok(root)
}

fn parse_children(buf: &[u8], dir: &mut WimDentry, depth: usize) -> Result<(), WimError> {
    if depth >= 16384 {
        return Err(WimError::BadMetadata("directory tree too deep".to_string()));
    }
    if dir.subdir_offset == 0 {
        return Ok(());
    }
    let mut offset = dir.subdir_offset as usize;
    loop {
        let (child, next) = parse_dentry(buf, offset)?;
        offset = next;
        let Some(mut child) = child else {
            return Ok(());
        };
        // Ignore unnamed non-root dentries, "." / "..", and names
        // with embedded NULs (`should_ignore_dentry`).
        if child.name.is_empty()
            || child.name == "."
            || child.name == ".."
            || child.name.contains('\0')
        {
            continue;
        }
        // Keep only the first dentry with a given name.
        if dir.children.iter().any(|c| c.name == child.name) {
            continue;
        }
        if child.subdir_offset != 0 && child.is_directory() {
            parse_children(buf, &mut child, depth + 1)?;
        }
        // Children of a non-directory are ignored.
        dir.children.push(child);
    }
}

/// Parse a symlink target from a reparse-point stream buffer
/// (REPARSE_DATA_BUFFER, `IO_REPARSE_TAG_SYMLINK`): the substitute
/// name, with the `\??\` NT prefix stripped and backslashes
/// converted to `/`.
pub fn parse_symlink_target(buf: &[u8]) -> Option<String> {
    if buf.len() < 20 {
        return None;
    }
    let tag = le32(&buf[0..4]);
    if tag != REPARSE_TAG_SYMLINK {
        return None;
    }
    let sub_off = le16(&buf[8..10]) as usize;
    let sub_len = le16(&buf[10..12]) as usize;
    let start = 20 + sub_off;
    if start + sub_len > buf.len() {
        return None;
    }
    let mut target = utf16le_to_string(&buf[start..start + sub_len]);
    if let Some(rest) = target.strip_prefix(r"\??\UNC\") {
        target = format!(r"\\{rest}");
    } else if let Some(rest) = target.strip_prefix(r"\??\") {
        target = rest.to_string();
    }
    Some(target.replace('\\', "/"))
}

/// Convert a Windows FILETIME (100 ns since 1601-01-01) to a
/// `SystemTime`; `None` for the zero FILETIME.
pub fn filetime_to_system_time(ft: u64) -> Option<std::time::SystemTime> {
    if ft == 0 {
        return None;
    }
    let secs_since_1601 = ft / 10_000_000;
    let nanos = ((ft % 10_000_000) * 100) as u32;
    const EPOCH_DIFF: u64 = 11_644_473_600;
    let unix_secs = secs_since_1601.saturating_sub(EPOCH_DIFF);
    Some(
        std::time::UNIX_EPOCH + Duration::from_secs(unix_secs) + Duration::from_nanos(nanos as u64),
    )
}

// --- Open WIM file, read resources, apply images ---

/// Statistics from applying one image.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApplyStats {
    pub files: u64,
    pub directories: u64,
    pub symlinks: u64,
    pub hard_links: u64,
    pub bytes_written: u64,
}

/// Mutable state shared across the recursive `apply_dentry` walk:
/// progress accounting, the total byte count, hard-link targets seen
/// so far, and the progress callback.
struct ApplyContext<'a> {
    stats: &'a mut ApplyStats,
    done: &'a mut u64,
    total: u64,
    hard_links: &'a mut HashMap<u64, PathBuf>,
    progress: &'a mut dyn FnMut(u64, u64),
}

/// An open WIM file: header, blob table and XML data.
pub struct WimFile {
    file: File,
    file_size: u64,
    header: WimFileHeader,
    blobs: Vec<BlobEntry>,
    /// Raw XML resource text (UTF-16LE decoded), if present.
    xml_text: Option<String>,
}

impl WimFile {
    /// Open a WIM file and read its header, blob table and XML
    /// resource. Spanned WIMs are rejected (part 1 only is read).
    pub fn open(path: &Path) -> Result<WimFile, WimError> {
        let mut file = File::open(path).map_err(io_err)?;
        let file_size = file.metadata().map_err(io_err)?.len();
        let mut head = [0u8; 208];
        file.read_exact(&mut head).map_err(io_err)?;
        let mut header = parse_wim_file_header(&head).ok_or(WimError::NotAWim)?;
        if header.magic == WIM_MAGIC_PIPABLE {
            // Pipable WIM: the header is at the end of the file.
            file.seek(SeekFrom::End(-208)).map_err(io_err)?;
            let mut tail = [0u8; 208];
            file.read_exact(&mut tail).map_err(io_err)?;
            header = parse_wim_file_header(&tail).ok_or(WimError::NotAWim)?;
        }
        if header.header_size < 208 {
            return Err(WimError::BadHeader(
                "header size smaller than 208".to_string(),
            ));
        }
        if header.is_spanned() && header.total_parts > 1 {
            return Err(WimError::Unsupported(
                "spanned WIMs (multiple parts) are not supported".to_string(),
            ));
        }
        let mut wim = WimFile {
            file,
            file_size,
            header,
            blobs: Vec::new(),
            xml_text: None,
        };
        // Blob table.
        let blob_reshdr = wim.header.blob_table;
        if blob_reshdr.size_in_wim > 0 {
            let blob_data = wim.read_resource_raw(&blob_reshdr, None)?;
            wim.blobs = parse_blob_table(&blob_data, wim.header.part_number);
        }
        // XML data.
        let xml_reshdr = wim.header.xml_data;
        if xml_reshdr.size_in_wim > 0 {
            let xml_data = wim.read_resource_raw(&xml_reshdr, None)?;
            wim.xml_text = Some(decode_utf16le_lossy(&xml_data));
        }
        Ok(wim)
    }

    /// The parsed WIM file header.
    pub fn header(&self) -> &WimFileHeader {
        &self.header
    }

    /// The lookup-table entries (blobs) of this WIM.
    pub fn blobs(&self) -> &[BlobEntry] {
        &self.blobs
    }

    /// The decoded XML metadata document, if the WIM has one.
    pub fn xml_text(&self) -> Option<&str> {
        self.xml_text.as_deref()
    }

    /// Image descriptions from the XML resource
    /// (`crate::xml::wim_images_from_xml`).
    pub fn images_from_xml(&self) -> Vec<crate::xml::WimImageInfo> {
        match &self.xml_text {
            Some(text) => crate::xml::wim_images_from_xml(text).unwrap_or_default(),
            None => Vec::new(),
        }
    }

    /// The metadata blob for image `image` (1-based), in blob-table
    /// order: metadata blobs are assigned to images in table order
    /// (`read_metadata_resource` / wimlib image numbering).
    pub fn metadata_blob(&self, image: u32) -> Option<&BlobEntry> {
        let mut n = 0u32;
        for blob in &self.blobs {
            if blob.reshdr.is_metadata() && !blob.reshdr.is_solid() && blob.refcnt == 1 {
                n += 1;
                if n == image {
                    return Some(blob);
                }
            }
        }
        None
    }

    /// Read a blob's uncompressed data, verifying its SHA-1 against
    /// the blob-table hash.
    pub fn read_blob(&mut self, blob: &BlobEntry) -> Result<Vec<u8>, WimError> {
        self.read_resource_raw(&blob.reshdr, Some(&blob.hash))
    }

    /// Read a resource described by `reshdr`, verifying its SHA-1
    /// when `expected_hash` is given. Uncompressed resources are
    /// read directly; compressed ones go through the chunk layout;
    /// solid blobs are read out of their solid resource.
    pub fn read_resource_raw(
        &mut self,
        reshdr: &WimReshdr,
        expected_hash: Option<&[u8; 20]>,
    ) -> Result<Vec<u8>, WimError> {
        if reshdr.size_in_wim == 0 {
            return Ok(Vec::new());
        }
        if reshdr.is_solid() && !reshdr.is_solid_resource() {
            // A blob inside a solid resource: find the solid
            // resource (the run's magic-size entry) and slice the
            // blob out of it.
            let blob = self
                .blobs
                .iter()
                .find(|b| {
                    !b.reshdr.is_solid_resource()
                        && b.reshdr.offset == reshdr.offset
                        && b.reshdr.size_in_wim == reshdr.size_in_wim
                        && b.reshdr.uncompressed_size == reshdr.uncompressed_size
                })
                .ok_or_else(|| WimError::BadResource("solid blob not in blob table".to_string()))?
                .clone();
            let data = self.read_solid_blob(&blob)?;
            if let Some(hash) = expected_hash {
                if crate::secureboot::sha1(&data) != *hash {
                    return Err(WimError::HashMismatch);
                }
            }
            return Ok(data);
        }
        let data = self.read_resource_data(reshdr)?;
        if let Some(hash) = expected_hash {
            if crate::secureboot::sha1(&data) != *hash {
                return Err(WimError::HashMismatch);
            }
        }
        Ok(data)
    }

    /// Read the (possibly compressed) data of a resource that is not
    /// a member of a solid resource.
    fn read_resource_data(&mut self, reshdr: &WimReshdr) -> Result<Vec<u8>, WimError> {
        if !reshdr.is_compressed() && !reshdr.is_solid() {
            // Stored uncompressed.
            if reshdr.size_in_wim != reshdr.uncompressed_size {
                return Err(WimError::BadResource(
                    "uncompressed resource size mismatch".to_string(),
                ));
            }
            return read_at(&mut self.file, reshdr.offset, reshdr.size_in_wim as usize);
        }
        let pipable = self.header.magic == WIM_MAGIC_PIPABLE;
        let layout = chunk_layout(
            &mut self.file,
            reshdr,
            self.header.chunk_size,
            self.header.compression(),
            pipable,
        )?;
        // Cap the first allocation: the declared uncompressed size
        // comes from the WIM header, so `with_capacity` on it
        // verbatim lets a crafted header force a huge allocation
        // before any chunk is read. The vector still grows chunk
        // by chunk to the real size (chunk count is bounded in
        // `chunk_layout`).
        let mut out = Vec::with_capacity((layout.uncompressed_size as usize).min(64 * 1024 * 1024));
        for (file_offset, csize, usize_) in &layout.chunks {
            let compressed = read_at(&mut self.file, *file_offset, *csize as usize)?;
            let mut chunk = vec![0u8; *usize_ as usize];
            decompress_chunk(
                &compressed,
                &mut chunk,
                layout.compression,
                layout.chunk_size,
            )?;
            out.extend_from_slice(&chunk);
        }
        Ok(out)
    }

    /// Read a blob that lives inside a solid resource. A solid
    /// blob's reshdr `offset` is its offset within the run's
    /// concatenated uncompressed data, and `size_in_wim` is the
    /// blob's size (`assign_blob_to_solid_resource`).
    fn read_solid_blob(&mut self, blob: &BlobEntry) -> Result<Vec<u8>, WimError> {
        let reshdr = &blob.reshdr;
        // Find the blob's index, then expand to its solid run.
        let pos = self
            .blobs
            .iter()
            .position(|b| {
                !b.reshdr.is_solid_resource()
                    && b.reshdr.offset == reshdr.offset
                    && b.reshdr.size_in_wim == reshdr.size_in_wim
                    && b.hash == blob.hash
            })
            .ok_or_else(|| {
                WimError::BadResource("solid blob is not part of a solid resource".to_string())
            })?;
        let mut run_start = pos;
        while run_start > 0 && self.blobs[run_start - 1].reshdr.is_solid() {
            run_start -= 1;
        }
        let mut run_end = pos + 1;
        while run_end < self.blobs.len() && self.blobs[run_end].reshdr.is_solid() {
            run_end += 1;
        }
        // Walk the run's solid resources in order, subtracting their
        // uncompressed sizes, until the blob's resource is found.
        // (Collect the resource headers first: reading a resource
        // borrows `self` mutably.)
        let resource_reshdrs: Vec<WimReshdr> = self.blobs[run_start..run_end]
            .iter()
            .filter(|e| e.reshdr.is_solid_resource())
            .map(|e| e.reshdr)
            .collect();
        let mut offset = reshdr.offset;
        let size = reshdr.size_in_wim;
        for resource_reshdr in &resource_reshdrs {
            let alt = read_at(&mut self.file, resource_reshdr.offset, 16)?;
            let res_usize = le64(&alt[0..8]);
            if offset + size <= res_usize {
                let resource_data = self.read_resource_data(resource_reshdr)?;
                if offset as usize + size as usize > resource_data.len() {
                    return Err(WimError::BadResource(
                        "solid blob past end of solid resource".to_string(),
                    ));
                }
                return Ok(
                    resource_data[offset as usize..offset as usize + size as usize].to_vec(),
                );
            }
            offset -= res_usize;
        }
        Err(WimError::BadResource(
            "solid blob could not be assigned to a solid resource".to_string(),
        ))
    }

    /// Parse the metadata resource of image `image` (1-based) into
    /// its dentry tree, verifying the metadata SHA-1.
    pub fn metadata_for_image(&mut self, image: u32) -> Result<WimDentry, WimError> {
        if image == 0 || image > self.header.image_count {
            return Err(WimError::ImageNotFound(image));
        }
        let blob = self
            .metadata_blob(image)
            .ok_or(WimError::ImageNotFound(image))?
            .clone();
        // wimlib's 512x sanity limit on metadata expansion.
        if self.file_size > 0 && blob.reshdr.uncompressed_size / 512 > self.file_size {
            return Err(WimError::BadMetadata(
                "metadata resource implausibly large".to_string(),
            ));
        }
        let data = self.read_blob(&blob)?;
        parse_metadata_resource(&data)
    }

    /// Apply image `image` (1-based) to `dest`, creating the
    /// directory if needed. Files, directories, symlinks and hard
    /// links are created; timestamps and the read-only attribute
    /// are applied. Named streams are written on Windows
    /// (`path:stream`); on other platforms they are skipped.
    /// `progress` is called as `(bytes_done, bytes_total)`.
    pub fn apply_image(
        &mut self,
        image: u32,
        dest: &Path,
        progress: &mut dyn FnMut(u64, u64),
    ) -> Result<ApplyStats, WimError> {
        let root = self.metadata_for_image(image)?;
        fs::create_dir_all(dest).map_err(io_err)?;
        let total = total_data_bytes(&root, self);
        let mut stats = ApplyStats::default();
        let mut done = 0u64;
        let mut hard_links: HashMap<u64, PathBuf> = HashMap::new();
        let mut ctx = ApplyContext {
            stats: &mut stats,
            done: &mut done,
            total,
            hard_links: &mut hard_links,
            progress,
        };
        self.apply_dentry(&root, dest, &mut ctx)?;
        Ok(stats)
    }

    fn apply_dentry(
        &mut self,
        dentry: &WimDentry,
        path: &Path,
        ctx: &mut ApplyContext<'_>,
    ) -> Result<(), WimError> {
        if dentry.is_directory() {
            fs::create_dir_all(path).map_err(io_err)?;
            ctx.stats.directories += 1;
            for child in &dentry.children {
                let child_path = path.join(&child.name);
                self.apply_dentry(child, &child_path, &mut *ctx)?;
            }
            apply_times(path, dentry);
            return Ok(());
        }
        // Hard link: same group id seen before.
        if dentry.hard_link_group_id != 0 {
            if let Some(first) = ctx.hard_links.get(&dentry.hard_link_group_id) {
                let first = first.clone();
                fs::hard_link(&first, path).map_err(io_err)?;
                ctx.stats.hard_links += 1;
                apply_times(path, dentry);
                return Ok(());
            }
        }
        if dentry.is_symlink() {
            let target = self.symlink_target(dentry)?;
            #[cfg(unix)]
            std::os::unix::fs::symlink(&target, path).map_err(io_err)?;
            #[cfg(windows)]
            std::os::windows::fs::symlink_file(&target, path).map_err(io_err)?;
            #[cfg(not(any(unix, windows)))]
            {
                let _ = target;
                return Err(WimError::Unsupported(
                    "symlinks are not supported on this platform".to_string(),
                ));
            }
            ctx.stats.symlinks += 1;
            return Ok(());
        }
        // Regular file: stream the unnamed data stream to disk.
        let mut file_size = 0u64;
        if let Some(stream) = dentry.data_stream() {
            file_size = self.stream_blob_size(stream);
            let mut out = File::create(path).map_err(io_err)?;
            self.write_stream_to(
                stream,
                &mut out,
                &mut *ctx.done,
                ctx.total,
                &mut *ctx.progress,
            )?;
            drop(out);
        } else {
            File::create(path).map_err(io_err)?;
        }
        ctx.stats.files += 1;
        ctx.stats.bytes_written += file_size;
        if dentry.hard_link_group_id != 0 {
            ctx.hard_links
                .insert(dentry.hard_link_group_id, path.to_path_buf());
        }
        // Named streams.
        for stream in dentry.streams.iter().filter(|s| s.name.is_some()) {
            self.write_named_stream(path, stream)?;
        }
        apply_times(path, dentry);
        if dentry.attributes & FILE_ATTRIBUTE_READONLY != 0 {
            if let Ok(meta) = fs::metadata(path) {
                let mut perms = meta.permissions();
                perms.set_readonly(true);
                let _ = fs::set_permissions(path, perms);
            }
        }
        Ok(())
    }

    /// The symlink target of a reparse-point dentry, from its
    /// reparse stream.
    fn symlink_target(&mut self, dentry: &WimDentry) -> Result<String, WimError> {
        let stream = dentry
            .reparse_stream()
            .ok_or_else(|| WimError::BadMetadata("symlink has no reparse stream".to_string()))?;
        let buf = self.read_stream_bytes(stream)?;
        parse_symlink_target(&buf)
            .ok_or_else(|| WimError::BadMetadata("symlink reparse buffer is invalid".to_string()))
    }

    /// Uncompressed size of a stream's blob (0 for a zero hash).
    fn stream_blob_size(&self, stream: &WimStream) -> u64 {
        if stream.hash == ZERO_HASH {
            return 0;
        }
        match self
            .blobs
            .iter()
            .find(|b| !b.reshdr.is_solid_resource() && b.hash == stream.hash)
        {
            Some(blob) => blob.reshdr.uncompressed_size,
            None => 0,
        }
    }

    /// Read a stream's full data (small streams: reparse buffers).
    fn read_stream_bytes(&mut self, stream: &WimStream) -> Result<Vec<u8>, WimError> {
        if stream.hash == ZERO_HASH {
            return Ok(Vec::new());
        }
        let blob = self
            .blobs
            .iter()
            .find(|b| !b.reshdr.is_solid_resource() && b.hash == stream.hash)
            .ok_or_else(|| WimError::BadResource("stream hash not in blob table".to_string()))?
            .clone();
        self.read_blob(&blob)
    }

    /// Stream a stream's data into `out`, chunk by chunk, reporting
    /// progress. Solid blobs are read whole (they share one
    /// resource) and then written.
    fn write_stream_to(
        &mut self,
        stream: &WimStream,
        out: &mut dyn Write,
        done: &mut u64,
        total: u64,
        progress: &mut dyn FnMut(u64, u64),
    ) -> Result<(), WimError> {
        if stream.hash == ZERO_HASH {
            return Ok(());
        }
        let blob = self
            .blobs
            .iter()
            .find(|b| !b.reshdr.is_solid_resource() && b.hash == stream.hash)
            .ok_or_else(|| WimError::BadResource("stream hash not in blob table".to_string()))?
            .clone();
        let reshdr = blob.reshdr;
        if reshdr.is_solid() && !reshdr.is_solid_resource() {
            let data = self.read_solid_blob(&blob)?;
            out.write_all(&data).map_err(io_err)?;
            *done += data.len() as u64;
            progress(*done, total);
            if crate::secureboot::sha1(&data) != blob.hash {
                return Err(WimError::HashMismatch);
            }
            return Ok(());
        }
        if !reshdr.is_compressed() && !reshdr.is_solid() {
            // Copy directly, in 1 MiB pieces.
            let mut remaining = reshdr.size_in_wim;
            let mut offset = reshdr.offset;
            let mut buf = [0u8; 1 << 20];
            while remaining > 0 {
                let n = remaining.min(buf.len() as u64) as usize;
                self.file.seek(SeekFrom::Start(offset)).map_err(io_err)?;
                self.file.read_exact(&mut buf[..n]).map_err(io_err)?;
                out.write_all(&buf[..n]).map_err(io_err)?;
                offset += n as u64;
                remaining -= n as u64;
                *done += n as u64;
                progress(*done, total);
            }
            return Ok(());
        }
        let pipable = self.header.magic == WIM_MAGIC_PIPABLE;
        let layout = chunk_layout(
            &mut self.file,
            &reshdr,
            self.header.chunk_size,
            self.header.compression(),
            pipable,
        )?;
        // Incremental SHA-1: the old code kept a copy of the whole
        // decompressed blob (`hasher_data`) just to hash it, so
        // applying a multi-GiB file needed that much RAM on top of
        // the chunk stream. Hash chunk by chunk instead.
        let mut hasher = crate::secureboot::Sha1::new();
        for (file_offset, csize, usize_) in &layout.chunks {
            let compressed = read_at(&mut self.file, *file_offset, *csize as usize)?;
            let mut chunk = vec![0u8; *usize_ as usize];
            decompress_chunk(
                &compressed,
                &mut chunk,
                layout.compression,
                layout.chunk_size,
            )?;
            out.write_all(&chunk).map_err(io_err)?;
            hasher.update(&chunk);
            *done += chunk.len() as u64;
            progress(*done, total);
        }
        if hasher.finalize() != blob.hash {
            return Err(WimError::HashMismatch);
        }
        Ok(())
    }

    /// Write a named stream. On Windows this is `path:stream`;
    /// elsewhere named streams have no portable equivalent and are
    /// skipped.
    fn write_named_stream(&mut self, path: &Path, stream: &WimStream) -> Result<(), WimError> {
        let Some(name) = &stream.name else {
            return Ok(());
        };
        #[cfg(windows)]
        {
            let stream_path = format!("{}:{}", path.display(), name);
            let mut out = File::create(&stream_path).map_err(io_err)?;
            let mut dummy_done = 0u64;
            let total = self.stream_blob_size(stream);
            self.write_stream_to(stream, &mut out, &mut dummy_done, total, &mut |_, _| {})?;
            drop(out);
        }
        #[cfg(not(windows))]
        {
            // Named streams have no portable equivalent; skipped.
            let _ = (path, name);
        }
        Ok(())
    }
}

/// Decode a UTF-16LE byte buffer (with optional BOM) lossily.
fn decode_utf16le_lossy(data: &[u8]) -> String {
    let mut bytes = data;
    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        bytes = &bytes[2..];
    }
    utf16le_to_string(bytes)
}

/// Total uncompressed data bytes of all files under `dentry`, for
/// progress reporting.
fn total_data_bytes(dentry: &WimDentry, wim: &WimFile) -> u64 {
    let mut total = 0u64;
    if !dentry.is_directory() {
        if let Some(stream) = dentry.data_stream() {
            total += wim.stream_blob_size(stream);
        }
    }
    for child in &dentry.children {
        total += total_data_bytes(child, wim);
    }
    total
}

/// Apply creation / access / write times to `path`. Access and
/// write times use `std`; on Windows the creation time is set with
/// `SetFileTime` (std cannot set it).
///
/// On Windows the handle must carry `FILE_WRITE_ATTRIBUTES` (a plain
/// read-only `File::open` cannot `set_times` — it fails silently and
/// the file keeps its creation time), and directories need
/// `FILE_FLAG_BACKUP_SEMANTICS` to open at all.
fn apply_times(path: &Path, dentry: &WimDentry) {
    let mut times = fs::FileTimes::new();
    if let Some(t) = filetime_to_system_time(dentry.last_access_time) {
        times = times.set_accessed(t);
    }
    if let Some(t) = filetime_to_system_time(dentry.last_write_time) {
        times = times.set_modified(t);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_WRITE_ATTRIBUTES: u32 = 0x100;
        const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        if let Ok(f) = std::fs::OpenOptions::new()
            .access_mode(FILE_WRITE_ATTRIBUTES)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
        {
            let _ = f.set_times(times);
        }
    }
    #[cfg(not(windows))]
    if let Ok(f) = File::open(path) {
        let _ = f.set_times(times);
    }
    #[cfg(windows)]
    apply_creation_time(path, dentry.creation_time);
}

#[cfg(windows)]
fn apply_creation_time(path: &Path, creation_time: u64) {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    if creation_time == 0 {
        return;
    }
    const FILE_WRITE_ATTRIBUTES: u32 = 0x100;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    let Ok(f) = std::fs::OpenOptions::new()
        .access_mode(FILE_WRITE_ATTRIBUTES)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
    else {
        return;
    };
    let handle = windows::Win32::Foundation::HANDLE(f.as_raw_handle());
    let filetime = windows::Win32::Foundation::FILETIME {
        dwLowDateTime: creation_time as u32,
        dwHighDateTime: (creation_time >> 32) as u32,
    };
    unsafe {
        let _ =
            windows::Win32::Storage::FileSystem::SetFileTime(handle, Some(&filetime), None, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod vectors {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/wim_vectors.rs"));
    }

    fn hex_decode_str(s: &str) -> Vec<u8> {
        let b = s.as_bytes();
        let mut out = Vec::with_capacity(b.len() / 2);
        let val = |c: u8| -> u8 {
            match c {
                b'0'..=b'9' => c - b'0',
                b'a'..=b'f' => c - b'a' + 10,
                b'A'..=b'F' => c - b'A' + 10,
                _ => 0,
            }
        };
        for pair in b.as_chunks::<2>().0 {
            out.push((val(pair[0]) << 4) | val(pair[1]));
        }
        out
    }

    /// Deterministic test inputs (same recipes as the C harness
    /// inputs in /tmp/wimvec/mkinput.rs).
    fn test_input_a() -> Vec<u8> {
        let phrase = b"The quick brown fox jumps over the lazy dog. KalaBoot is a bootable USB creator written in Rust. ";
        let mut data = Vec::with_capacity(65536);
        while data.len() < 65536 {
            let take = 65536usize.saturating_sub(data.len()).min(phrase.len());
            data.extend_from_slice(&phrase[..take]);
        }
        let mut i = 0;
        while i + 8 <= data.len() {
            data[i..i + 8].copy_from_slice(b"ABCDEFGH");
            i += 997;
        }
        data
    }

    fn lcg(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    fn test_input_b() -> Vec<u8> {
        let mut data = Vec::with_capacity(65536);
        let mut st: u64 = 0x1234_5678_9abc_def0;
        while data.len() < 65536 {
            let r = lcg(&mut st) % 20;
            if r == 0 {
                data.push(0xE8);
                for _ in 0..4 {
                    data.push(lcg(&mut st) as u8);
                }
            } else if r < 3 {
                data.extend_from_slice(b"call printf; mov eax, ebx; ");
            } else {
                data.push(b'a' + (lcg(&mut st) % 26) as u8);
            }
        }
        data.truncate(65536);
        data
    }

    fn test_input_c() -> Vec<u8> {
        let phrase = b"Hello KalaBoot world! ";
        let mut data = Vec::with_capacity(5000);
        while data.len() < 5000 {
            let take = 5000usize.saturating_sub(data.len()).min(phrase.len());
            data.extend_from_slice(&phrase[..take]);
        }
        data
    }

    #[test]
    fn xpress_decompresses_wimlib_vectors() {
        for (hex, expected) in [
            (vectors::XPRESS_A_COMPRESSED_HEX, test_input_a()),
            (vectors::XPRESS_B_COMPRESSED_HEX, test_input_b()),
            (vectors::XPRESS_C_COMPRESSED_HEX, test_input_c()),
        ] {
            let compressed = hex_decode_str(hex);
            let mut out = vec![0u8; expected.len()];
            xpress_decompress(&compressed, &mut out).unwrap();
            assert_eq!(out, expected);
        }
    }

    #[test]
    fn lzx_decompresses_wimlib_vectors() {
        let a32 = test_input_a()[..32768].to_vec();
        let b32 = test_input_b()[..32768].to_vec();
        for (hex, expected, block) in [
            (vectors::LZX_A_COMPRESSED_HEX, a32, 32768usize),
            (vectors::LZX_B_COMPRESSED_HEX, b32, 32768usize),
            (vectors::LZX_C_COMPRESSED_HEX, test_input_c(), 32768usize),
        ] {
            let compressed = hex_decode_str(hex);
            let mut out = vec![0u8; expected.len()];
            lzx_decompress(&compressed, &mut out, block).unwrap();
            assert_eq!(out, expected);
        }
    }

    #[test]
    fn lzms_decompresses_wimlib_vectors() {
        for (hex, expected) in [
            (vectors::LZMS_A_COMPRESSED_HEX, test_input_a()),
            (vectors::LZMS_B_COMPRESSED_HEX, test_input_b()),
            (vectors::LZMS_C_COMPRESSED_HEX, test_input_c()),
        ] {
            let compressed = hex_decode_str(hex);
            let mut out = vec![0u8; expected.len()];
            lzms_decompress(&compressed, &mut out).unwrap();
            assert_eq!(out, expected);
        }
    }

    #[test]
    fn decompressors_reject_garbage() {
        let mut out = vec![0u8; 100];
        assert!(xpress_decompress(&[0u8; 10], &mut out).is_err());
        assert!(xpress_decompress(&[0xFFu8; 300], &mut out).is_err());
        assert!(lzx_decompress(&[0xFFu8; 100], &mut out, 32768).is_err());
        assert!(lzms_decompress(&[0u8; 3], &mut out).is_err());
        assert!(lzms_decompress(&[0u8; 5], &mut out).is_err());
        // Odd-length LZMS input is invalid.
        let odd = hex_decode_str(vectors::LZMS_C_COMPRESSED_HEX);
        let mut odd = odd[..odd.len() - 1].to_vec();
        odd.pop();
        assert!(lzms_decompress(&odd, &mut vec![0u8; 5000]).is_err());
    }

    #[test]
    fn canonical_huffman_code_is_complete_and_decodable() {
        // Classic textbook frequencies.
        let freqs = [5u32, 9, 12, 13, 16, 45];
        let (lens, codewords) = make_canonical_huffman_code(6, 15, &freqs);
        // Kraft equality: complete code.
        let mut kraft = 0f64;
        for &l in &lens {
            if l > 0 {
                kraft += 1f64 / (1u64 << l) as f64;
            }
        }
        assert!((kraft - 1.0).abs() < 1e-9, "kraft={kraft} lens={lens:?}");
        assert!(lens.iter().all(|&l| l <= 15));
        // Encode with the codewords, decode with the table.
        let table = HuffmanDecoder::build(&lens, 15).unwrap();
        let msg = [5usize, 0, 3, 5, 1, 2, 4, 5];
        let mut bits: Vec<bool> = Vec::new();
        for &s in &msg {
            let len = lens[s] as usize;
            let cw = codewords[s];
            for i in (0..len).rev() {
                bits.push((cw >> i) & 1 == 1);
            }
        }
        // Pack bits MSB-first into 16-bit units like the forward
        // bitstream, then decode.
        let mut packed = Vec::new();
        let (chunks, rem) = bits.as_chunks::<16>();
        for c in chunks {
            let mut v = 0u16;
            for &b in c {
                v = (v << 1) | b as u16;
            }
            packed.extend_from_slice(&v.to_le_bytes());
        }
        if !rem.is_empty() {
            let mut v = 0u16;
            for &b in rem {
                v = (v << 1) | b as u16;
            }
            v <<= 16 - rem.len();
            packed.extend_from_slice(&v.to_le_bytes());
        }
        let mut reader = BitReader::new(&packed);
        for &want in &msg {
            assert_eq!(table.decode(&mut reader), want as u32);
        }
        // Empty and single-symbol edge cases.
        let (lens, _) = make_canonical_huffman_code(4, 15, &[0, 0, 0, 0]);
        assert!(lens.iter().all(|&l| l == 0));
        let (lens, _) = make_canonical_huffman_code(4, 15, &[0, 7, 0, 0]);
        assert_eq!(lens, vec![1, 1, 0, 0]);
    }

    #[test]
    fn e8_filters_round_trip() {
        let mut data = test_input_b();
        let orig = data.clone();
        lzx_e8_do(&mut data);
        lzx_e8_undo(&mut data);
        assert_eq!(data, orig);
        let mut data = test_input_b();
        lzms_x86_filter_do(&mut data);
        lzms_x86_filter_undo(&mut data);
        assert_eq!(data, orig);
        // Tiny inputs are untouched.
        let mut tiny = vec![0xE8u8, 1, 2, 3];
        lzx_e8_undo(&mut tiny);
        assert_eq!(tiny, vec![0xE8u8, 1, 2, 3]);
        let mut tiny = vec![0xE8u8; 20];
        lzms_x86_filter_undo(&mut tiny);
        assert_eq!(tiny, vec![0xE8u8; 20]);
    }

    #[test]
    fn symlink_target_parses() {
        let mut buf = Vec::new();
        let target = "\\??\\C:\\Windows\\System32\\foo.dll";
        let target_utf16: Vec<u8> = target
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        buf.extend_from_slice(&REPARSE_TAG_SYMLINK.to_le_bytes());
        buf.extend_from_slice(&(4u16 + target_utf16.len() as u16).to_le_bytes());
        buf.extend_from_slice(&0u16.to_le_bytes());
        buf.extend_from_slice(&0u16.to_le_bytes());
        buf.extend_from_slice(&(target_utf16.len() as u16).to_le_bytes());
        buf.extend_from_slice(&0u16.to_le_bytes());
        buf.extend_from_slice(&(target_utf16.len() as u16).to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&target_utf16);
        assert_eq!(
            parse_symlink_target(&buf).as_deref(),
            Some("C:/Windows/System32/foo.dll")
        );
        assert!(parse_symlink_target(&[0u8; 10]).is_none());
    }

    #[test]
    fn filetime_conversion() {
        // 2024-12-24 12:00:00 UTC: (1735041600 + 11644473600) * 10^7.
        let ft = 133_795_152_000_000_000u64;
        let t = filetime_to_system_time(ft).unwrap();
        let secs = t.duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        assert_eq!(secs, 1_735_041_600);
        assert!(filetime_to_system_time(0).is_none());
    }

    // --- Minimal-WIM builders ---

    fn utf16le(s: &str) -> Vec<u8> {
        s.encode_utf16().flat_map(|u| u.to_le_bytes()).collect()
    }

    fn reshdr_bytes(size_in_wim: u64, flags: u8, offset: u64, uncompressed_size: u64) -> [u8; 24] {
        let mut b = [0u8; 24];
        for (i, slot) in b.iter_mut().enumerate().take(7) {
            *slot = ((size_in_wim >> (8 * i)) & 0xff) as u8;
        }
        b[7] = flags;
        b[8..16].copy_from_slice(&offset.to_le_bytes());
        b[16..24].copy_from_slice(&uncompressed_size.to_le_bytes());
        b
    }

    fn blob_entry_bytes(reshdr: [u8; 24], part: u16, refcnt: u32, hash: [u8; 20]) -> [u8; 50] {
        let mut b = [0u8; 50];
        b[..24].copy_from_slice(&reshdr);
        b[24..26].copy_from_slice(&part.to_le_bytes());
        b[26..30].copy_from_slice(&refcnt.to_le_bytes());
        b[30..50].copy_from_slice(&hash);
        b
    }

    /// One dentry (no extra streams). `subdir_offset` is patched by
    /// the caller via the returned length: the dentry is
    /// `dentry_len(name)` bytes long.
    fn dentry_len(name: &str) -> usize {
        let nbytes = utf16le(name).len();
        (102 + nbytes + if nbytes > 0 { 2 } else { 0 }).next_multiple_of(8)
    }

    fn build_dentry(
        name: &str,
        attributes: u32,
        hash: [u8; 20],
        subdir_offset: u64,
        hard_link_group_id: u64,
        reparse_tag: u32,
    ) -> Vec<u8> {
        let name_bytes = utf16le(name);
        let len = dentry_len(name);
        let mut d = vec![0u8; len];
        d[0..8].copy_from_slice(&(len as u64).to_le_bytes());
        d[8..12].copy_from_slice(&attributes.to_le_bytes());
        d[12..16].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        d[16..24].copy_from_slice(&subdir_offset.to_le_bytes());
        // creation / access / write times: 2024-12-24 12:00 UTC.
        let ft = 133_795_152_000_000_000u64;
        d[40..48].copy_from_slice(&ft.to_le_bytes());
        d[48..56].copy_from_slice(&ft.to_le_bytes());
        d[56..64].copy_from_slice(&ft.to_le_bytes());
        d[64..84].copy_from_slice(&hash);
        if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            d[88..92].copy_from_slice(&reparse_tag.to_le_bytes());
        } else {
            d[88..96].copy_from_slice(&hard_link_group_id.to_le_bytes());
        }
        d[96..98].copy_from_slice(&0u16.to_le_bytes());
        d[98..100].copy_from_slice(&0u16.to_le_bytes());
        d[100..102].copy_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        d[102..102 + name_bytes.len()].copy_from_slice(&name_bytes);
        d
    }

    struct BuiltWim {
        bytes: Vec<u8>,
    }

    /// Build a minimal WIM in memory:
    /// root -> `hello.txt` (data `file_data`), `sub/` (empty dir),
    /// `link` (symlink to `hello.txt`, only when `with_link`).
    /// `compress_file`: the file data is the XPRESS-compressed
    /// `input_c` vector (5000 bytes) instead of plain text.
    fn build_minimal_wim(compress_file: bool, with_link: bool) -> BuiltWim {
        // File data (uncompressed) and its blob hash.
        let (file_data, file_hash, file_resource, file_flags, header_flags) = if compress_file {
            let input_c = test_input_c();
            (
                input_c.clone(),
                crate::secureboot::sha1(&input_c),
                hex_decode_str(vectors::XPRESS_C_COMPRESSED_HEX),
                RESHDR_FLAG_COMPRESSED,
                WIM_FLAG_COMPRESSION | WIM_FLAG_COMPRESS_XPRESS,
            )
        } else {
            let data = b"Hello from inside a WIM!\n".to_vec();
            (
                data.clone(),
                crate::secureboot::sha1(&data),
                data,
                0u8,
                0u32,
            )
        };
        let file_uncompressed_size = file_data.len() as u64;
        // Reparse buffer for the symlink.
        let link_target = "hello.txt";
        let link_utf16 = utf16le(link_target);
        let mut reparse = Vec::new();
        reparse.extend_from_slice(&REPARSE_TAG_SYMLINK.to_le_bytes());
        reparse.extend_from_slice(&(4u16 + link_utf16.len() as u16).to_le_bytes());
        reparse.extend_from_slice(&0u16.to_le_bytes());
        reparse.extend_from_slice(&0u16.to_le_bytes());
        reparse.extend_from_slice(&(link_utf16.len() as u16).to_le_bytes());
        reparse.extend_from_slice(&0u16.to_le_bytes());
        reparse.extend_from_slice(&(link_utf16.len() as u16).to_le_bytes());
        reparse.extend_from_slice(&0u32.to_le_bytes());
        reparse.extend_from_slice(&link_utf16);
        let reparse_hash = crate::secureboot::sha1(&reparse);

        // Metadata: security data + root + children.
        let root_len = dentry_len("");
        let hello_len = dentry_len("hello.txt");
        let sub_len = dentry_len("sub");
        let link_len = dentry_len("link");
        let children_off = 8 + root_len as u64;
        let mut meta = Vec::new();
        meta.extend_from_slice(&8u32.to_le_bytes()); // security total_length
        meta.extend_from_slice(&0u32.to_le_bytes()); // num_entries
        let hello_off = children_off;
        let sub_off = hello_off + hello_len as u64;
        let link_off = sub_off + sub_len as u64;
        let end_off = link_off + if with_link { link_len as u64 } else { 0 };
        meta.extend_from_slice(&build_dentry(
            "",
            FILE_ATTRIBUTE_DIRECTORY,
            ZERO_HASH,
            children_off,
            0,
            0,
        ));
        meta.extend_from_slice(&build_dentry("hello.txt", 0, file_hash, 0, 0, 0));
        meta.extend_from_slice(&build_dentry(
            "sub",
            FILE_ATTRIBUTE_DIRECTORY,
            ZERO_HASH,
            end_off + 8, // its own (empty) children list
            0,
            0,
        ));
        if with_link {
            meta.extend_from_slice(&build_dentry(
                "link",
                FILE_ATTRIBUTE_REPARSE_POINT,
                reparse_hash,
                0,
                0,
                REPARSE_TAG_SYMLINK,
            ));
        }
        // End of root's children.
        meta.extend_from_slice(&0u64.to_le_bytes());
        // End of sub's (empty) children.
        meta.extend_from_slice(&0u64.to_le_bytes());
        let meta_hash = crate::secureboot::sha1(&meta);

        build_minimal_wim_with_parts(
            meta,
            meta_hash,
            file_resource,
            file_uncompressed_size,
            file_hash,
            file_flags,
            header_flags,
            Some(reparse),
            reparse_hash,
            with_link,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn build_minimal_wim_with_parts(
        meta: Vec<u8>,
        meta_hash: [u8; 20],
        file_resource_data: Vec<u8>,
        file_uncompressed_size: u64,
        file_blob_hash: [u8; 20],
        file_flags: u8,
        header_flags: u32,
        reparse: Option<Vec<u8>>,
        reparse_hash: [u8; 20],
        with_link: bool,
    ) -> BuiltWim {
        // The blob table: metadata entry + file entry (+ reparse
        // entry when a link is present).
        let xml = "<WIM><TOTALBYTES>0</TOTALBYTES><IMAGE INDEX=\"1\"><NAME>Test</NAME><DESCRIPTION>Test image</DESCRIPTION></IMAGE></WIM>";
        let xml_utf16 = utf16le(xml);
        // Layout: header(208) | blob table | xml | metadata | file | reparse?
        let header_len = 208u64;
        let mut entries: Vec<[u8; 50]> = Vec::new();
        // Sizes first: blob table has 2 or 3 entries.
        let num_entries = if with_link { 3 } else { 2 };
        let blob_table_len = (num_entries * 50) as u64;
        let xml_off = header_len + blob_table_len;
        let meta_off = xml_off + xml_utf16.len() as u64;
        let file_off = meta_off + meta.len() as u64;
        let reparse_off = file_off + file_resource_data.len() as u64;
        let blob_table_reshdr = reshdr_bytes(blob_table_len, 0, header_len, blob_table_len);
        let xml_reshdr = reshdr_bytes(xml_utf16.len() as u64, 0, xml_off, xml_utf16.len() as u64);
        let meta_reshdr = reshdr_bytes(
            meta.len() as u64,
            RESHDR_FLAG_METADATA,
            meta_off,
            meta.len() as u64,
        );
        let file_reshdr = reshdr_bytes(
            file_resource_data.len() as u64,
            file_flags,
            file_off,
            file_uncompressed_size,
        );
        entries.push(blob_entry_bytes(meta_reshdr, 1, 1, meta_hash));
        entries.push(blob_entry_bytes(file_reshdr, 1, 1, file_blob_hash));
        if with_link {
            let reparse_data = reparse.clone().unwrap();
            let reparse_reshdr = reshdr_bytes(
                reparse_data.len() as u64,
                0,
                reparse_off,
                reparse_data.len() as u64,
            );
            entries.push(blob_entry_bytes(reparse_reshdr, 1, 1, reparse_hash));
        }
        // Header.
        let mut header = [0u8; 208];
        header[0..8].copy_from_slice(&WIM_MAGIC.to_le_bytes());
        header[8..12].copy_from_slice(&208u32.to_le_bytes());
        header[12..16].copy_from_slice(&0x10d00u32.to_le_bytes());
        header[16..20].copy_from_slice(&header_flags.to_le_bytes());
        header[20..24].copy_from_slice(&32768u32.to_le_bytes());
        header[40..42].copy_from_slice(&1u16.to_le_bytes()); // part_number
        header[42..44].copy_from_slice(&1u16.to_le_bytes()); // total_parts
        header[44..48].copy_from_slice(&1u32.to_le_bytes());
        header[48..72].copy_from_slice(&blob_table_reshdr);
        header[72..96].copy_from_slice(&xml_reshdr);
        header[96..120].copy_from_slice(&reshdr_bytes(0, 0, 0, 0));
        header[120..124].copy_from_slice(&1u32.to_le_bytes());
        header[124..148].copy_from_slice(&reshdr_bytes(0, 0, 0, 0));
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&header);
        for e in &entries {
            bytes.extend_from_slice(e);
        }
        bytes.extend_from_slice(&xml_utf16);
        bytes.extend_from_slice(&meta);
        bytes.extend_from_slice(&file_resource_data);
        if with_link {
            bytes.extend_from_slice(&reparse.unwrap());
        }
        BuiltWim { bytes }
    }

    fn write_temp_wim(wim: &BuiltWim) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("kalaboot-wim-test-{}.wim", std::process::id()));
        let mut f = File::create(&path).unwrap();
        f.write_all(&wim.bytes).unwrap();
        drop(f);
        path
    }

    #[test]
    fn wim_header_and_blob_table_parse() {
        let wim = build_minimal_wim(false, false);
        let header = parse_wim_file_header(&wim.bytes).unwrap();
        assert_eq!(header.image_count, 1);
        assert_eq!(header.chunk_size, 32768);
        assert_eq!(header.compression(), WimCompression::None);
        assert_eq!(header.boot_index, 1);
        let blob_data = &wim.bytes[208..208 + 100];
        let blobs = parse_blob_table(blob_data, 1);
        assert_eq!(blobs.len(), 2);
        assert!(blobs[0].reshdr.is_metadata());
        assert_eq!(blobs[0].refcnt, 1);
        // Wrong part / zero hash / duplicates are ignored.
        let mut bad = blob_data.to_vec();
        bad[24..26].copy_from_slice(&2u16.to_le_bytes());
        assert_eq!(parse_blob_table(&bad, 1).len(), 1);
        assert!(parse_reshdr(&[0u8; 10]).is_none());
        assert!(parse_wim_file_header(b"not a wim at all, really not").is_none());
    }

    #[test]
    fn chunk_layout_rejects_header_claimed_chunk_count() {
        // Group 2 (memory-leak audit): a resource of 100 bytes
        // cannot hold more than 100 chunks, but a crafted header
        // claiming 1 GiB uncompressed at 32 KiB chunks asks for
        // 32768 of them — `Vec::with_capacity(num_chunks)` used to
        // allocate from that header-controlled count.
        let path =
            std::env::temp_dir().join(format!("kalaboot-wim-chunk-{}.bin", std::process::id()));
        std::fs::write(&path, vec![0u8; 100]).unwrap();
        let mut file = File::open(&path).unwrap();
        let reshdr = WimReshdr {
            size_in_wim: 100,
            flags: RESHDR_FLAG_COMPRESSED,
            offset: 0,
            uncompressed_size: 1024 * 1024 * 1024,
        };
        let err =
            chunk_layout(&mut file, &reshdr, 32768, WimCompression::Xpress, false).unwrap_err();
        assert!(matches!(err, WimError::BadResource(_)));
        drop(file);
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn wim_minimal_apply_uncompressed() {
        let wim = build_minimal_wim(false, true);
        let path = write_temp_wim(&wim);
        let mut file = WimFile::open(&path).unwrap();
        assert_eq!(file.header().image_count, 1);
        assert_eq!(file.blobs().len(), 3);
        let images = file.images_from_xml();
        assert_eq!(images.len(), 1);
        assert_eq!(images[0].name, "Test");
        let root = file.metadata_for_image(1).unwrap();
        assert_eq!(root.children.len(), 3);
        let dest = std::env::temp_dir().join(format!("kalaboot-wim-apply-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dest);
        let mut seen = (0u64, 0u64);
        let stats = file
            .apply_image(1, &dest, &mut |done, total| {
                seen = (done, total);
            })
            .unwrap();
        assert_eq!(stats.files, 1);
        assert_eq!(stats.directories, 2); // root + sub
        assert_eq!(stats.symlinks, 1);
        assert_eq!(stats.bytes_written, 25);
        assert_eq!(seen.1, 25);
        assert_eq!(
            fs::read_to_string(dest.join("hello.txt")).unwrap(),
            "Hello from inside a WIM!\n"
        );
        assert!(dest.join("sub").is_dir());
        #[cfg(unix)]
        {
            let target = fs::read_link(dest.join("link")).unwrap();
            assert_eq!(target.to_string_lossy(), "hello.txt");
        }
        // Timestamps were applied.
        let meta = fs::metadata(dest.join("hello.txt")).unwrap();
        let modified = meta.modified().unwrap();
        let secs = modified
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        assert_eq!(secs, 1_735_041_600);
        let _ = fs::remove_dir_all(&dest);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn wim_xpress_compressed_file_applies() {
        let wim = build_minimal_wim(true, false);
        let path = write_temp_wim(&wim);
        let mut file = WimFile::open(&path).unwrap();
        assert_eq!(file.header().compression(), WimCompression::Xpress);
        let dest = std::env::temp_dir().join(format!("kalaboot-wim-xpress-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dest);
        let stats = file.apply_image(1, &dest, &mut |_, _| {}).unwrap();
        assert_eq!(stats.files, 1);
        assert_eq!(stats.bytes_written, 5000);
        assert_eq!(fs::read(dest.join("hello.txt")).unwrap(), test_input_c());
        let _ = fs::remove_dir_all(&dest);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn wim_solid_resource_reads_blobs() {
        // Two blobs packed into one uncompressed solid resource
        // (alt format 0 = none): blob A at offset 0, blob B after.
        let blob_a = b"solid-blob-A-data".to_vec();
        let blob_b = b"solid-blob-B-longer-data".to_vec();
        let hash_a = crate::secureboot::sha1(&blob_a);
        let hash_b = crate::secureboot::sha1(&blob_b);
        let mut solid_data = Vec::new();
        solid_data.extend_from_slice(&(blob_a.len() as u64 + blob_b.len() as u64).to_le_bytes());
        solid_data.extend_from_slice(&32768u32.to_le_bytes());
        solid_data.extend_from_slice(&0u32.to_le_bytes()); // format none
                                                           // One chunk, uncompressed (csize == usize).
        let total = blob_a.len() + blob_b.len();
        solid_data.extend_from_slice(&(total as u32).to_le_bytes());
        solid_data.extend_from_slice(&blob_a);
        solid_data.extend_from_slice(&blob_b);
        // Blob table: resource entry + two blob entries.
        let header_len = 208u64;
        let blob_table_len = 3 * 50;
        let solid_off = header_len + blob_table_len as u64;
        let mut entries: Vec<[u8; 50]> = Vec::new();
        let res_reshdr = reshdr_bytes(
            solid_data.len() as u64,
            RESHDR_FLAG_SOLID,
            solid_off,
            SOLID_RESOURCE_MAGIC_NUMBER,
        );
        entries.push(blob_entry_bytes(res_reshdr, 1, 1, ZERO_HASH));
        // Keep the resource entry: zero hash would normally be
        // skipped, so give it a hash.
        entries[0] = blob_entry_bytes(res_reshdr, 1, 1, crate::secureboot::sha1(&solid_data));
        entries.push(blob_entry_bytes(
            reshdr_bytes(
                blob_a.len() as u64,
                RESHDR_FLAG_SOLID,
                0,
                blob_a.len() as u64,
            ),
            1,
            1,
            hash_a,
        ));
        entries.push(blob_entry_bytes(
            reshdr_bytes(
                blob_b.len() as u64,
                RESHDR_FLAG_SOLID,
                blob_a.len() as u64,
                blob_b.len() as u64,
            ),
            1,
            1,
            hash_b,
        ));
        let mut header = [0u8; 208];
        header[0..8].copy_from_slice(&WIM_MAGIC.to_le_bytes());
        header[8..12].copy_from_slice(&208u32.to_le_bytes());
        header[12..16].copy_from_slice(&0xe00u32.to_le_bytes()); // solid version
        header[16..20].copy_from_slice(&0u32.to_le_bytes());
        header[20..24].copy_from_slice(&32768u32.to_le_bytes());
        header[40..42].copy_from_slice(&1u16.to_le_bytes()); // part_number
        header[42..44].copy_from_slice(&1u16.to_le_bytes()); // total_parts
        header[44..48].copy_from_slice(&0u32.to_le_bytes());
        header[48..72].copy_from_slice(&reshdr_bytes(
            blob_table_len as u64,
            0,
            header_len,
            blob_table_len as u64,
        ));
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&header);
        for e in &entries {
            bytes.extend_from_slice(e);
        }
        bytes.extend_from_slice(&solid_data);
        let path =
            std::env::temp_dir().join(format!("kalaboot-wim-solid-{}.wim", std::process::id()));
        {
            let mut f = File::create(&path).unwrap();
            f.write_all(&bytes).unwrap();
        }
        let mut wim = WimFile::open(&path).unwrap();
        assert_eq!(wim.blobs().len(), 3);
        let blob_a_entry = wim.blobs()[1].clone();
        let blob_b_entry = wim.blobs()[2].clone();
        assert_eq!(wim.read_blob(&blob_a_entry).unwrap(), blob_a);
        assert_eq!(wim.read_blob(&blob_b_entry).unwrap(), blob_b);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn wim_two_chunk_resource_uses_offset_table() {
        // One LZX resource, 2 chunks of 32768, each compressed with
        // the same vector (decompresses to input_a[..32768] twice).
        let chunk = hex_decode_str(vectors::LZX_A_COMPRESSED_HEX);
        let uncompressed_size = 65536u64;
        let mut resource = Vec::new();
        resource.extend_from_slice(&(chunk.len() as u32).to_le_bytes()); // offset of chunk 1
        resource.extend_from_slice(&chunk);
        resource.extend_from_slice(&chunk);
        let mut expected = test_input_a()[..32768].to_vec();
        expected.extend_from_slice(&test_input_a()[..32768]);
        let hash = crate::secureboot::sha1(&expected);
        let header_len = 208u64;
        let blob_table_len = 50u64;
        let res_off = header_len + blob_table_len;
        let mut header = [0u8; 208];
        header[0..8].copy_from_slice(&WIM_MAGIC.to_le_bytes());
        header[8..12].copy_from_slice(&208u32.to_le_bytes());
        header[12..16].copy_from_slice(&0x10d00u32.to_le_bytes());
        header[16..20]
            .copy_from_slice(&(WIM_FLAG_COMPRESSION | WIM_FLAG_COMPRESS_LZX).to_le_bytes());
        header[20..24].copy_from_slice(&32768u32.to_le_bytes());
        header[40..42].copy_from_slice(&1u16.to_le_bytes()); // part_number
        header[42..44].copy_from_slice(&1u16.to_le_bytes()); // total_parts
        header[44..48].copy_from_slice(&0u32.to_le_bytes());
        header[48..72].copy_from_slice(&reshdr_bytes(
            blob_table_len,
            0,
            header_len,
            blob_table_len,
        ));
        let entry = blob_entry_bytes(
            reshdr_bytes(
                resource.len() as u64,
                RESHDR_FLAG_COMPRESSED,
                res_off,
                uncompressed_size,
            ),
            1,
            1,
            hash,
        );
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&header);
        bytes.extend_from_slice(&entry);
        bytes.extend_from_slice(&resource);
        let path =
            std::env::temp_dir().join(format!("kalaboot-wim-2chunk-{}.wim", std::process::id()));
        {
            let mut f = File::create(&path).unwrap();
            f.write_all(&bytes).unwrap();
        }
        let mut wim = WimFile::open(&path).unwrap();
        let blob = wim.blobs()[0].clone();
        assert_eq!(wim.read_blob(&blob).unwrap(), expected);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn wim_errors_are_sane() {
        let path =
            std::env::temp_dir().join(format!("kalaboot-wim-missing-{}.wim", std::process::id()));
        assert!(matches!(WimFile::open(&path), Err(WimError::Io(_))));
        let mut file = WimFile::open(&write_temp_wim(&build_minimal_wim(false, false))).unwrap();
        assert!(matches!(
            file.metadata_for_image(0),
            Err(WimError::ImageNotFound(0))
        ));
        assert!(matches!(
            file.metadata_for_image(2),
            Err(WimError::ImageNotFound(2))
        ));
    }
}
