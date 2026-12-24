//! SHA-256 hashing of files (FR-07, FR-19).
//!
//! Hashes stream in 1 MiB chunks so multi-gigabyte ISOs never load
//! fully into memory. The `progress` callback receives
//! `(bytes_done, total_bytes)` after every chunk.

use crate::error::KalabootError;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

/// 1 MiB read chunks — matches the write path's chunk size.
pub const CHUNK_SIZE: usize = 1024 * 1024;

/// Compute the SHA-256 hex digest of a file, streaming in 1 MiB chunks.
///
/// `progress` is called after every chunk with `(bytes_done, total_bytes)`.
/// It is also called once with `(0, total)` before reading starts, so a
/// caller can initialise its UI even for an empty file.
pub fn sha256_file(
    path: &Path,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<String, KalabootError> {
    let file = File::open(path).map_err(|e| crate::error::io_with_path(e, path))?;
    let total = file
        .metadata()
        .map_err(|e| crate::error::io_with_path(e, path))?
        .len();
    let mut reader = BufReader::with_capacity(CHUNK_SIZE, file);
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; CHUNK_SIZE];
    let mut done: u64 = 0;
    progress(0, total);
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| crate::error::io_with_path(e, path))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        done += n as u64;
        progress(done, total);
    }
    Ok(hex_encode(&hasher.finalize()))
}

/// Lowercase hex encoding of a digest.
pub fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

// ---------------------------------------------------------------------------
// MD5 (RFC 1321) and SHA-1 (FIPS 180-1) — small pure-Rust implementations.
// KalaBoot needs all four checksums for the checksum dialog (FR-08);
// pulling two extra crates for MD5/SHA-1 would add supply-chain
// surface for ~200 lines of well-known, vector-tested code. SHA-256
// and SHA-512 come from the `sha2` crate (already a dependency).
// ---------------------------------------------------------------------------

/// MD5 digest state (RFC 1321). Feed with [`Md5::update`], finish
/// with [`Md5::finalize`].
pub struct Md5 {
    state: [u32; 4],
    len: u64,
    buf: [u8; 64],
    buf_len: usize,
}

const MD5_S: [u32; 64] = [
    7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9,
    14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10, 15,
    21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
];
const MD5_K: [u32; 64] = [
    0xd76a_a478,
    0xe8c7_b756,
    0x2420_70db,
    0xc1bd_ceee,
    0xf57c_0faf,
    0x4787_c62a,
    0xa830_4613,
    0xfd46_9501,
    0x6980_98d8,
    0x8b44_f7af,
    0xffff_5bb1,
    0x895c_d7be,
    0x6b90_1122,
    0xfd98_7193,
    0xa679_438e,
    0x49b4_0821,
    0xf61e_2562,
    0xc040_b340,
    0x265e_5a51,
    0xe9b6_c7aa,
    0xd62f_105d,
    0x0244_1453,
    0xd8a1_e681,
    0xe7d3_fbc8,
    0x21e1_cde6,
    0xc337_07d6,
    0xf4d5_0d87,
    0x455a_14ed,
    0xa9e3_e905,
    0xfcef_a3f8,
    0x676f_02d9,
    0x8d2a_4c8a,
    0xfffa_3942,
    0x8771_f681,
    0x6d9d_6122,
    0xfde5_380c,
    0xa4be_ea44,
    0x4bde_cfa9,
    0xf6bb_4b60,
    0xbebf_bc70,
    0x289b_7ec6,
    0xeaa1_27fa,
    0xd4ef_3085,
    0x0488_1d05,
    0xd9d4_d039,
    0xe6db_99e5,
    0x1fa2_7cf8,
    0xc4ac_5665,
    0xf429_2244,
    0x432a_ff97,
    0xab94_23a7,
    0xfc93_a039,
    0x655b_59c3,
    0x8f0c_cc92,
    0xffeff47d,
    0x8584_5dd1,
    0x6fa8_7e4f,
    0xfe2c_e6e0,
    0xa301_4314,
    0x4e08_11a1,
    0xf753_7e82,
    0xbd3a_f235,
    0x2ad7_d2bb,
    0xeb86_d391,
];

impl Md5 {
    /// Create a fresh MD5 hasher (initial state per RFC 1321).
    pub fn new() -> Self {
        Md5 {
            state: [0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476],
            len: 0,
            buf: [0; 64],
            buf_len: 0,
        }
    }

    /// Feed more bytes into the hash; may be called any number of times before `finalize`.
    pub fn update(&mut self, mut data: &[u8]) {
        self.len = self.len.wrapping_add(data.len() as u64);
        if self.buf_len > 0 {
            let need = 64 - self.buf_len;
            let take = need.min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                self.compress(&block);
                self.buf_len = 0;
            }
        }
        while data.len() >= 64 {
            let (block, rest) = data.split_at(64);
            let mut b = [0u8; 64];
            b.copy_from_slice(block);
            self.compress(&b);
            data = rest;
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    /// Finish the hash and return the 16-byte MD5 digest (little-endian state words).
    pub fn finalize(mut self) -> [u8; 16] {
        let bit_len = self.len.wrapping_mul(8);
        self.update(&[0x80]);
        while self.buf_len != 56 {
            self.update(&[0]);
        }
        self.update(&bit_len.to_le_bytes());
        let mut out = [0u8; 16];
        for (i, w) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&w.to_le_bytes());
        }
        out
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut m = [0u32; 16];
        for (i, chunk) in block.as_chunks::<4>().0.iter().enumerate() {
            m[i] = u32::from_le_bytes(*chunk);
        }
        let (mut a, mut b, mut c, mut d) =
            (self.state[0], self.state[1], self.state[2], self.state[3]);
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let tmp = d;
            d = c;
            c = b;
            b = b.wrapping_add(
                a.wrapping_add(f)
                    .wrapping_add(MD5_K[i])
                    .wrapping_add(m[g])
                    .rotate_left(MD5_S[i]),
            );
            a = tmp;
        }
        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
    }
}

impl Default for Md5 {
    fn default() -> Self {
        Self::new()
    }
}

/// SHA-1 digest state (FIPS 180-1). Same feed/finish shape as [`Md5`].
pub struct Sha1 {
    state: [u32; 5],
    len: u64,
    buf: [u8; 64],
    buf_len: usize,
}

impl Sha1 {
    /// Create a fresh SHA-1 hasher (initial state per FIPS 180-1).
    pub fn new() -> Self {
        Sha1 {
            state: [
                0x6745_2301,
                0xEFCD_AB89,
                0x98BA_DCFE,
                0x1032_5476,
                0xC3D2_E1F0,
            ],
            len: 0,
            buf: [0; 64],
            buf_len: 0,
        }
    }

    /// Feed more bytes into the hash; may be called any number of times before `finalize`.
    pub fn update(&mut self, mut data: &[u8]) {
        self.len = self.len.wrapping_add(data.len() as u64);
        if self.buf_len > 0 {
            let need = 64 - self.buf_len;
            let take = need.min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                self.compress(&block);
                self.buf_len = 0;
            }
        }
        while data.len() >= 64 {
            let (block, rest) = data.split_at(64);
            let mut b = [0u8; 64];
            b.copy_from_slice(block);
            self.compress(&b);
            data = rest;
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    /// Finish the hash and return the 20-byte SHA-1 digest (big-endian state words).
    pub fn finalize(mut self) -> [u8; 20] {
        let bit_len = self.len.wrapping_mul(8);
        self.update(&[0x80]);
        while self.buf_len != 56 {
            self.update(&[0]);
        }
        self.update(&bit_len.to_be_bytes());
        let mut out = [0u8; 20];
        for (i, w) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&w.to_be_bytes());
        }
        out
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 80];
        for (i, chunk) in block.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*chunk);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (
            self.state[0],
            self.state[1],
            self.state[2],
            self.state[3],
            self.state[4],
        );
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i / 20 {
                0 => ((b & c) | (!b & d), 0x5A82_7999u32),
                1 => (b ^ c ^ d, 0x6ED9_EBA1),
                2 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let tmp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = tmp;
        }
        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
    }
}

impl Default for Sha1 {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// All four checksums, in one streaming pass (FR-08).
// ---------------------------------------------------------------------------

/// MD5 + SHA-1 + SHA-256 + SHA-512 hex digests of one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecksumSet {
    pub md5: String,
    pub sha1: String,
    pub sha256: String,
    pub sha512: String,
}

/// Compute all four checksums of `path` in a single streaming pass
/// (1 MiB chunks, same as [`sha256_file`]). `progress` is called
/// after every chunk with `(bytes_done, total_bytes)`, and once with
/// `(0, total)` before reading starts.
pub fn checksums_file(
    path: &Path,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<ChecksumSet, KalabootError> {
    use sha2::{Digest as _, Sha256, Sha512};
    let file = File::open(path).map_err(|e| crate::error::io_with_path(e, path))?;
    let total = file
        .metadata()
        .map_err(|e| crate::error::io_with_path(e, path))?
        .len();
    let mut reader = BufReader::with_capacity(CHUNK_SIZE, file);
    let mut md5 = Md5::new();
    let mut sha1 = Sha1::new();
    let mut sha256 = Sha256::new();
    let mut sha512 = Sha512::new();
    let mut buf = vec![0u8; CHUNK_SIZE];
    let mut done: u64 = 0;
    progress(0, total);
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| crate::error::io_with_path(e, path))?;
        if n == 0 {
            break;
        }
        let chunk = &buf[..n];
        md5.update(chunk);
        sha1.update(chunk);
        sha256.update(chunk);
        sha512.update(chunk);
        done += n as u64;
        progress(done, total);
    }
    Ok(ChecksumSet {
        md5: hex_encode(&md5.finalize()),
        sha1: hex_encode(&sha1.finalize()),
        sha256: hex_encode(&sha256.finalize()),
        sha512: hex_encode(&sha512.finalize()),
    })
}

/// Convenience wrappers for the individual algorithms.
pub fn md5_file(path: &Path, progress: &mut dyn FnMut(u64, u64)) -> Result<String, KalabootError> {
    Ok(checksums_file(path, progress)?.md5)
}
/// SHA-1 hex digest of a file, streaming in chunks and reporting `(bytes_done, total)` to `progress`.
pub fn sha1_file(path: &Path, progress: &mut dyn FnMut(u64, u64)) -> Result<String, KalabootError> {
    Ok(checksums_file(path, progress)?.sha1)
}
/// SHA-512 hex digest of a file, streaming in chunks and reporting `(bytes_done, total)` to `progress`.
pub fn sha512_file(
    path: &Path,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<String, KalabootError> {
    Ok(checksums_file(path, progress)?.sha512)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn sha256_of_known_content() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hello.txt");
        std::fs::write(&path, b"hello world").unwrap();
        let mut seen = Vec::new();
        let digest = sha256_file(&path, &mut |done, total| seen.push((done, total))).unwrap();
        // echo -n "hello world" | sha256sum
        assert_eq!(
            digest,
            "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9"
        );
        assert_eq!(seen.first(), Some(&(0, 11)));
        assert_eq!(seen.last(), Some(&(11, 11)));
    }

    #[test]
    fn md5_sha1_sha512_match_known_vectors() {
        // echo -n "hello world" | md5sum / sha1sum / sha512sum
        let mut md5 = Md5::new();
        md5.update(b"hello world");
        assert_eq!(
            hex_encode(&md5.finalize()),
            "5eb63bbbe01eeed093cb22bb8f5acdc3"
        );
        let mut sha1 = Sha1::new();
        sha1.update(b"hello world");
        assert_eq!(
            hex_encode(&sha1.finalize()),
            "2aae6c35c94fcfb415dbe95f408b9ce91ee846ed"
        );
        // Empty-input vectors.
        let mut md5 = Md5::new();
        md5.update(b"");
        assert_eq!(
            hex_encode(&md5.finalize()),
            "d41d8cd98f00b204e9800998ecf8427e"
        );
        let mut sha1 = Sha1::new();
        sha1.update(b"");
        assert_eq!(
            hex_encode(&sha1.finalize()),
            "da39a3ee5e6b4b0d3255bfef95601890afd80709"
        );
    }

    #[test]
    fn md5_sha1_chunked_update_matches_one_shot() {
        // Feed byte-by-byte across block boundaries; must equal one-shot.
        let data = vec![0xABu8; 10_000];
        let mut one = Md5::new();
        one.update(&data);
        let one = hex_encode(&one.finalize());
        let mut chunked = Md5::new();
        for b in &data {
            chunked.update(std::slice::from_ref(b));
        }
        assert_eq!(hex_encode(&chunked.finalize()), one);
        let mut one = Sha1::new();
        one.update(&data);
        let one = hex_encode(&one.finalize());
        let mut chunked = Sha1::new();
        for chunk in data.chunks(7) {
            chunked.update(chunk);
        }
        assert_eq!(hex_encode(&chunked.finalize()), one);
    }

    #[test]
    fn checksums_file_computes_all_four_in_one_pass() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hello.txt");
        std::fs::write(&path, b"hello world").unwrap();
        let mut calls = 0u32;
        let set = checksums_file(&path, &mut |_, _| calls += 1).unwrap();
        assert_eq!(set.md5, "5eb63bbbe01eeed093cb22bb8f5acdc3");
        assert_eq!(set.sha1, "2aae6c35c94fcfb415dbe95f408b9ce91ee846ed");
        assert_eq!(
            set.sha256,
            "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9"
        );
        assert_eq!(
            set.sha512,
            "309ecc489c12d6eb4cc40f50c902f2b4d0ed77ee511a7c7a9bcd3ca86d4cd86f989dd35bc5ff499670da34255b45b0cfd830e81f605dcf7dc5542e93ae9cd76f"
        );
        assert_eq!(calls, 2); // (0,total) + one chunk
    }

    #[test]
    fn sha256_of_empty_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("empty.bin");
        File::create(&path).unwrap();
        let digest = sha256_file(&path, &mut |_, _| {}).unwrap();
        assert_eq!(
            digest,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn sha256_streams_large_file_in_chunks() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("big.bin");
        let mut f = File::create(&path).unwrap();
        let chunk = vec![0xABu8; CHUNK_SIZE];
        for _ in 0..3 {
            f.write_all(&chunk).unwrap();
        }
        drop(f);
        let mut calls = 0u32;
        let digest = sha256_file(&path, &mut |_, _| calls += 1).unwrap();
        // 1 initial + 3 chunk callbacks.
        assert_eq!(calls, 4);
        // Cross-check against a direct one-shot hash.
        let data = std::fs::read(&path).unwrap();
        let mut h = Sha256::new();
        h.update(&data);
        assert_eq!(digest, hex_encode(&h.finalize()));
    }
}
