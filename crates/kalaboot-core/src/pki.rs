//! PKCS#7 / X.509 signature parsing and verification — 1:1
//! behaviour port of Rufus `pki.c` (`GetSignatureName`,
//! `GetIssuerCertificateInfo`, `GetRFC3161TimeStamp`,
//! `GetNestedRFC3161TimeStamp`, `GetSignatureTimeStamp`,
//! `WinPKIErrorString`, `ValidateSignature`,
//! `ValidateOpensslSignature`).
//!
//! What is ported (pure parsing, no OS calls):
//! * DER TLV reader (short/long-form lengths, constructed/context
//!   tags) — the substrate `CryptQueryObject` / `CryptMsgGetParam`
//!   hide on Windows
//! * X.509 certificate parsing: subject/issuer CN + country, serial,
//!   validity, signature-algorithm OID, SHA-1 thumbprint
//!   (`CryptHashCertificate`, CALG_SHA1), RSA public key
//!   (subjectPublicKeyInfo), TBS bytes and signature value
//! * PKCS#7 SignedData parsing: certificates bag, signerInfos,
//!   signer lookup by issuer+serial (`CertFindCertificateInStore`,
//!   CERT_FIND_SUBJECT_CERT), encapsulated content
//! * certificate chain walk to the issuer (`CertGetCertificateChain`,
//!   first chain element after the signer) —
//!   `GetIssuerCertificateInfo` return values kept: 0 = unsigned,
//!   1 = signer only, 2 = issuer found
//! * RFC 3161 timestamp extraction from unauthenticated attributes
//!   (`signatureTimeStampToken`, OID 1.2.840.113549.1.9.16.2.14),
//!   including nested counter-signatures
//!   (`GetNestedRFC3161TimeStamp`)
//! * `WinPKIErrorString` error-code table
//!
//! What is implemented cryptographically (no stubs left):
//! * `verify_pkcs7_signature` — full CMS verification
//!   (`ValidateOpensslSignature`'s CMS side): message-digest
//!   check, RSA PKCS#1 v1.5 signature check over the signed
//!   attributes (or the content), and RSA verification of every
//!   certificate signature in the chain
//! * `validate_openssl_signature` — the Rufus server-key RSA
//!   verification (`ValidateOpensslSignature`): SHA-256 over the
//!   buffer, RSA PKCS#1 v1.5 with the hard-coded Rufus 2048-bit
//!   public key from `pki.c` (`rsa_pubkey_modulus`)
//! * `validate_file_signature` — `ValidateSignature`
//!   (`WinVerifyTrust`, `WINTRUST_ACTION_GENERIC_VERIFY_V2`,
//!   `WTD_UI_NONE`, `WTD_REVOKE_WHOLECHAIN`, MOTW flag) on
//!   Windows, with the signer-name / country / timestamp checks
//!   from `pki.c`; on other platforms the same checks run against
//!   the pure-Rust PKCS#7 verifier over the file's Authenticode
//!   digest (the OS trust store has no equivalent there)
//!
//! Pure `std` + the free `rsa` / `sha2` crates. GPLv3.

// ---------------------------------------------------------------------------
// SHA-1 (FIPS 180-1) — small pure-Rust implementation, needed for the
// SHA-1 certificate thumbprints (`CryptHashCertificate`, CALG_SHA1).
// ---------------------------------------------------------------------------

/// SHA-1 digest of `data`.
pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [
        0x6745_2301,
        0xEFCD_AB89,
        0x98BA_DCFE,
        0x1032_5476,
        0xC3D2_E1F0,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for block in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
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
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, w) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&w.to_be_bytes());
    }
    out
}

/// Lowercase hex encoding.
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
// DER reader
// ---------------------------------------------------------------------------

/// One DER TLV element.
#[derive(Debug, Clone, Copy)]
pub struct Tlv<'a> {
    /// Tag byte (single-byte tags only; multi-byte tags are rejected).
    pub tag: u8,
    /// `true` for constructed values (bit 0x20).
    pub constructed: bool,
    /// Tag class (bits 0xC0): 0 = universal, 2 = context-specific.
    pub class: u8,
    /// Total length of the element, header included.
    pub total_len: usize,
    /// Offset of the value within the element.
    pub header_len: usize,
    /// Value bytes.
    pub value: &'a [u8],
}

impl<'a> Tlv<'a> {
    /// The tag number (low 5 bits).
    pub fn tag_number(&self) -> u8 {
        self.tag & 0x1F
    }
    /// `true` for context-specific tag `n` (`[n]`).
    pub fn is_context(&self, n: u8) -> bool {
        self.class == 0x80 && self.tag_number() == n
    }
}

/// Read one DER TLV at `buf[pos..]`; returns the element and the
/// offset just past it, or `None` on malformed input.
pub fn read_tlv<'a>(buf: &'a [u8], pos: usize) -> Option<(Tlv<'a>, usize)> {
    if pos >= buf.len() {
        return None;
    }
    let tag = buf[pos];
    if tag & 0x1F == 0x1F {
        return None; // multi-byte tags unsupported
    }
    let mut p = pos + 1;
    if p >= buf.len() {
        return None;
    }
    let len_byte = buf[p];
    p += 1;
    let len: usize;
    if len_byte & 0x80 != 0 {
        let n = (len_byte & 0x7F) as usize;
        if n == 0 || n > 4 || p + n > buf.len() {
            return None;
        }
        let mut v = 0usize;
        for i in 0..n {
            v = (v << 8) | buf[p + i] as usize;
        }
        len = v;
        p += n;
    } else {
        len = len_byte as usize;
    }
    if p + len > buf.len() {
        return None;
    }
    let header_len = p - pos;
    Some((
        Tlv {
            tag,
            constructed: tag & 0x20 != 0,
            class: tag & 0xC0,
            total_len: header_len + len,
            header_len,
            value: &buf[p..p + len],
        },
        p + len,
    ))
}

/// Iterate over the children of a constructed TLV's value.
pub fn children<'a>(tlv: &Tlv<'a>) -> Vec<Tlv<'a>> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while let Some((child, next)) = read_tlv(tlv.value, pos) {
        out.push(child);
        if next <= pos {
            break;
        }
        pos = next;
    }
    out
}

/// The first child with the given universal tag, if any.
pub fn child_with_tag<'a>(tlv: &Tlv<'a>, tag: u8) -> Option<Tlv<'a>> {
    children(tlv).into_iter().find(|c| c.tag == tag)
}

/// OID value bytes as a dotted string (e.g. `"1.2.840.113549.1.7.2"`).
pub fn oid_to_string(value: &[u8]) -> Option<String> {
    if value.is_empty() {
        return None;
    }
    let mut arcs: Vec<u64> = vec![(value[0] / 40) as u64, (value[0] % 40) as u64];
    let mut i = 1;
    while i < value.len() {
        let mut v: u64 = 0;
        loop {
            if i >= value.len() {
                return None;
            }
            let b = value[i];
            i += 1;
            v = (v << 7) | (b & 0x7F) as u64;
            if b & 0x80 == 0 {
                break;
            }
        }
        arcs.push(v);
    }
    Some(
        arcs.iter()
            .map(|a| a.to_string())
            .collect::<Vec<_>>()
            .join("."),
    )
}

// ---------------------------------------------------------------------------
// Time — UTCTime / GeneralizedTime to Unix seconds
// ---------------------------------------------------------------------------

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Parse a UTCTime (`YYMMDDHHMMSSZ`) or GeneralizedTime
/// (`YYYYMMDDHHMMSSZ`) value to Unix seconds. Returns `None` on a
/// malformed value.
pub fn der_time_to_unix(tag: u8, value: &[u8]) -> Option<u64> {
    let s = std::str::from_utf8(value).ok()?;
    let digits: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
    let (year, rest) = match tag {
        0x17 => {
            // UTCTime: YY < 50 → 20YY, else 19YY.
            let yy: i64 = digits.get(0..2)?.parse().ok()?;
            (if yy < 50 { 2000 + yy } else { 1900 + yy }, &digits[2..])
        }
        0x18 => (digits.get(0..4)?.parse::<i64>().ok()?, &digits[4..]),
        _ => return None,
    };
    let month: u32 = rest.get(0..2)?.parse().ok()?;
    let day: u32 = rest.get(2..4)?.parse().ok()?;
    let hour: u32 = rest.get(4..6)?.parse().ok()?;
    let min: u32 = rest.get(6..8)?.parse().ok()?;
    let sec: u32 = rest.get(8..10).and_then(|v| v.parse().ok()).unwrap_or(0);
    if !(1..=12).contains(&month) || day == 0 || day > 31 || hour > 23 || min > 59 || sec > 60 {
        return None;
    }
    let days = days_from_civil(year, month, day);
    Some((days * 86_400 + hour as i64 * 3600 + min as i64 * 60 + sec as i64) as u64)
}

// ---------------------------------------------------------------------------
// X.509 certificates
// ---------------------------------------------------------------------------

/// A parsed X.509 certificate (`CERT_CONTEXT` / `pbCertEncoded`).
#[derive(Debug, Clone)]
pub struct Certificate {
    /// Full DER encoding.
    pub raw: Vec<u8>,
    /// Serial number bytes.
    pub serial: Vec<u8>,
    /// DER of the issuer Name.
    pub issuer_name_der: Vec<u8>,
    /// DER of the subject Name.
    pub subject_name_der: Vec<u8>,
    /// Issuer common name (OID 2.5.4.3), if present.
    pub issuer_cn: Option<String>,
    /// Subject common name, if present.
    pub subject_cn: Option<String>,
    /// Subject country (OID 2.5.4.6), if present.
    pub subject_country: Option<String>,
    /// `notBefore` as Unix seconds, if parseable.
    pub not_before: Option<u64>,
    /// `notAfter` as Unix seconds, if parseable.
    pub not_after: Option<u64>,
    /// Signature algorithm OID.
    pub signature_algorithm_oid: Option<String>,
    /// DER of the `tbsCertificate` (what the issuer signed).
    pub tbs_der: Vec<u8>,
    /// Signature value (BIT STRING contents minus the unused-bits
    /// byte) from the outer certificate SEQUENCE.
    pub signature_value: Vec<u8>,
    /// RSA public-key modulus (big-endian, leading zero stripped),
    /// when `subjectPublicKeyInfo` is `rsaEncryption`.
    pub rsa_modulus: Option<Vec<u8>>,
    /// RSA public-key exponent (big-endian).
    pub rsa_exponent: Option<Vec<u8>>,
    /// SHA-1 thumbprint of the DER encoding
    /// (`CryptHashCertificate`, CALG_SHA1).
    pub thumbprint_sha1: [u8; 20],
}

impl Certificate {
    /// `true` when this certificate issued itself (self-signed).
    pub fn is_self_signed(&self) -> bool {
        self.issuer_name_der == self.subject_name_der
    }
    /// Hex SHA-1 thumbprint.
    pub fn thumbprint_hex(&self) -> String {
        hex_encode(&self.thumbprint_sha1)
    }
}

fn decode_string_value(tag: u8, value: &[u8]) -> String {
    match tag {
        0x1E => {
            // BMPString: UTF-16BE.
            let units: Vec<u16> = value
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect();
            String::from_utf16_lossy(&units)
        }
        0x1C => {
            // UniversalString: UTF-32BE.
            let mut out = String::new();
            for c in value.as_chunks::<4>().0 {
                let cp = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
                out.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
            }
            out
        }
        _ => String::from_utf8_lossy(value).into_owned(),
    }
}

/// Extract the first value for `oid` (e.g. `"2.5.4.3"`) from a Name
/// (RDNSequence) DER value.
fn name_attribute(name_der: &[u8], oid: &str) -> Option<String> {
    let (name, _) = read_tlv(name_der, 0)?;
    for rdn in children(&name) {
        for atv in children(&rdn) {
            let parts = children(&atv);
            if parts.len() >= 2
                && parts[0].tag == 0x06
                && oid_to_string(parts[0].value).as_deref() == Some(oid)
            {
                return Some(decode_string_value(parts[1].tag, parts[1].value));
            }
        }
    }
    None
}

/// Parse one DER certificate — the `pCertContext->pbCertEncoded`
/// side of `GetIssuerCertificateInfo`.
pub fn parse_certificate(der: &[u8]) -> Option<Certificate> {
    let (cert, _) = read_tlv(der, 0)?;
    if cert.tag != 0x30 {
        return None;
    }
    let cert_children = children(&cert);
    let tbs = cert_children.iter().find(|c| c.tag == 0x30)?;
    let tbs_children = children(tbs);
    let mut idx = 0usize;
    // Optional [0] EXPLICIT version.
    if idx < tbs_children.len() && tbs_children[idx].is_context(0) {
        idx += 1;
    }
    // Serial INTEGER.
    let serial = if idx < tbs_children.len() && tbs_children[idx].tag == 0x02 {
        let v = tbs_children[idx].value.to_vec();
        idx += 1;
        v
    } else {
        return None;
    };
    // Signature algorithm SEQUENCE.
    let sig_alg = if idx < tbs_children.len() && tbs_children[idx].tag == 0x30 {
        let alg_children = children(&tbs_children[idx]);
        idx += 1;
        alg_children
            .first()
            .filter(|c| c.tag == 0x06)
            .and_then(|c| oid_to_string(c.value))
    } else {
        None
    };
    // Issuer Name.
    let issuer = if idx < tbs_children.len() && tbs_children[idx].tag == 0x30 {
        let v = tbs_children[idx];
        idx += 1;
        v
    } else {
        return None;
    };
    // Validity SEQUENCE.
    let (not_before, not_after) = if idx < tbs_children.len() && tbs_children[idx].tag == 0x30 {
        let times = children(&tbs_children[idx]);
        idx += 1;
        let nb = times.first().and_then(|t| der_time_to_unix(t.tag, t.value));
        let na = times.get(1).and_then(|t| der_time_to_unix(t.tag, t.value));
        (nb, na)
    } else {
        (None, None)
    };
    // Subject Name.
    let subject = if idx < tbs_children.len() && tbs_children[idx].tag == 0x30 {
        let v = tbs_children[idx];
        idx += 1;
        v
    } else {
        return None;
    };
    // subjectPublicKeyInfo SEQUENCE (optional for parsing, but
    // needed for RSA verification): { algorithm SEQUENCE { OID
    // rsaEncryption }, subjectPublicKey BIT STRING }.
    let (rsa_modulus, rsa_exponent) = if idx < tbs_children.len() && tbs_children[idx].tag == 0x30 {
        let spki_children = children(&tbs_children[idx]);
        let mut modulus = None;
        let mut exponent = None;
        if spki_children.len() >= 2 && spki_children[0].tag == 0x30 {
            let alg_children = children(&spki_children[0]);
            let is_rsa = alg_children
                .first()
                .filter(|c| c.tag == 0x06)
                .and_then(|c| oid_to_string(c.value))
                .as_deref()
                == Some("1.2.840.113549.1.1.1");
            if is_rsa && spki_children[1].tag == 0x03 {
                let bit_string = spki_children[1].value;
                if !bit_string.is_empty() && bit_string[0] == 0 {
                    if let Some((rsa_key, _)) = read_tlv(&bit_string[1..], 0) {
                        if rsa_key.tag == 0x30 {
                            let key_parts = children(&rsa_key);
                            if key_parts.len() >= 2
                                && key_parts[0].tag == 0x02
                                && key_parts[1].tag == 0x02
                            {
                                let m = key_parts[0].value;
                                let m = if !m.is_empty() && m[0] == 0 {
                                    &m[1..]
                                } else {
                                    m
                                };
                                modulus = Some(m.to_vec());
                                exponent = Some(key_parts[1].value.to_vec());
                            }
                        }
                    }
                }
            }
        }
        (modulus, exponent)
    } else {
        (None, None)
    };
    // Full TBS DER (what the issuer signed) and the outer signature
    // value, for chain verification.
    let tbs_der = {
        let start = tbs.value.as_ptr() as usize - der.as_ptr() as usize - tbs.header_len;
        der[start..start + tbs.total_len].to_vec()
    };
    let signature_value = cert_children
        .iter()
        .find(|c| c.tag == 0x03)
        .map(|bit_string| {
            if bit_string.value.is_empty() || bit_string.value[0] != 0 {
                Vec::new()
            } else {
                bit_string.value[1..].to_vec()
            }
        })
        .unwrap_or_default();
    // Full Name DERs (tag + length + value) for identity comparison.
    let issuer_name_der = {
        let start = issuer.value.as_ptr() as usize - der.as_ptr() as usize - issuer.header_len;
        der[start..start + issuer.total_len].to_vec()
    };
    let subject_name_der = {
        let start = subject.value.as_ptr() as usize - der.as_ptr() as usize - subject.header_len;
        der[start..start + subject.total_len].to_vec()
    };
    Some(Certificate {
        raw: der.to_vec(),
        serial,
        issuer_cn: name_attribute(&issuer_name_der, "2.5.4.3"),
        subject_cn: name_attribute(&subject_name_der, "2.5.4.3"),
        subject_country: name_attribute(&subject_name_der, "2.5.4.6"),
        issuer_name_der,
        subject_name_der,
        not_before,
        not_after,
        signature_algorithm_oid: sig_alg,
        tbs_der,
        signature_value,
        rsa_modulus,
        rsa_exponent,
        thumbprint_sha1: sha1(der),
    })
}

// ---------------------------------------------------------------------------
// PKCS#7 SignedData
// ---------------------------------------------------------------------------

/// One signerInfo (`CMSG_SIGNER_INFO`).
#[derive(Debug, Clone)]
pub struct SignerInfo {
    /// Issuer Name DER of the signer certificate.
    pub issuer_name_der: Vec<u8>,
    /// Serial number of the signer certificate.
    pub serial: Vec<u8>,
    /// Message digest algorithm OID.
    pub digest_algorithm_oid: Option<String>,
    /// Authenticated attributes (raw Attribute SEQUENCEs).
    pub authenticated_attrs: Vec<Vec<u8>>,
    /// Unauthenticated attributes (raw Attribute SEQUENCEs).
    pub unauthenticated_attrs: Vec<Vec<u8>>,
    /// Encrypted digest bytes.
    pub encrypted_digest: Vec<u8>,
}

/// A parsed PKCS#7 SignedData blob (`HCERTSTORE` + `HCRYPTMSG`).
#[derive(Debug, Clone)]
pub struct Pkcs7SignedData {
    /// Certificates from the `[0]` bag.
    pub certificates: Vec<Certificate>,
    /// Signer infos.
    pub signers: Vec<SignerInfo>,
    /// Digest algorithm OIDs from the SignedData header.
    pub digest_algorithms: Vec<String>,
    /// Encapsulated content type OID, if present.
    pub content_type_oid: Option<String>,
    /// Encapsulated content octets (`eContent`), when present —
    /// the bytes the `messageDigest` attribute hashes (for
    /// Authenticode this is the `SPC_INDIRECT_DATA` DER).
    pub encapsulated_content: Option<Vec<u8>>,
}

fn parse_attribute_set(value: &[u8]) -> Vec<Vec<u8>> {
    // IMPLICIT [0]/[1]: the value holds Attribute SEQUENCEs directly.
    let mut out = Vec::new();
    let mut pos = 0usize;
    while let Some((tlv, next)) = read_tlv(value, pos) {
        if tlv.tag == 0x30 {
            out.push(value[pos..next].to_vec());
        }
        if next <= pos {
            break;
        }
        pos = next;
    }
    out
}

fn parse_signer_info(tlv: &Tlv) -> Option<SignerInfo> {
    let parts = children(tlv);
    if parts.len() < 5 {
        return None;
    }
    // parts[1] = issuerAndSerialNumber SEQUENCE { Name, INTEGER }.
    let issuer_and_serial = children(&parts[1]);
    if issuer_and_serial.len() < 2 {
        return None;
    }
    let issuer_name_der = {
        let t = &issuer_and_serial[0];
        // Reconstruct the full TLV from its position: the value
        // pointer is inside `tlv.value`; rebuild header manually.
        let mut der = Vec::with_capacity(t.total_len);
        der.push(t.tag);
        // Re-encode the length the same way it was encoded.
        let len = t.value.len();
        if len < 128 {
            der.push(len as u8);
        } else if len < 256 {
            der.push(0x81);
            der.push(len as u8);
        } else {
            der.push(0x82);
            der.extend_from_slice(&(len as u16).to_be_bytes());
        }
        der.extend_from_slice(t.value);
        der
    };
    let serial = issuer_and_serial[1].value.to_vec();
    let digest_algorithm_oid = children(&parts[2])
        .first()
        .filter(|c| c.tag == 0x06)
        .and_then(|c| oid_to_string(c.value));
    let mut idx = 3;
    let mut authenticated = Vec::new();
    if idx < parts.len() && parts[idx].is_context(0) {
        authenticated = parse_attribute_set(parts[idx].value);
        idx += 1;
    }
    // parts[idx] = digestEncryptionAlgorithm SEQUENCE.
    idx += 1;
    let encrypted_digest = if idx < parts.len() && parts[idx].tag == 0x04 {
        let v = parts[idx].value.to_vec();
        idx += 1;
        v
    } else {
        Vec::new()
    };
    let mut unauthenticated = Vec::new();
    if idx < parts.len() && parts[idx].is_context(1) {
        unauthenticated = parse_attribute_set(parts[idx].value);
    }
    Some(SignerInfo {
        issuer_name_der,
        serial,
        digest_algorithm_oid,
        authenticated_attrs: authenticated,
        unauthenticated_attrs: unauthenticated,
        encrypted_digest,
    })
}

/// Parse a PKCS#7 SignedData blob — the `CryptQueryObject`
/// (CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED) side of `pki.c`.
/// Accepts either the bare SignedData content or the full
/// ContentInfo wrapper.
pub fn parse_pkcs7(data: &[u8]) -> Option<Pkcs7SignedData> {
    let (outer, _) = read_tlv(data, 0)?;
    if outer.tag != 0x30 {
        return None;
    }
    let outer_children = children(&outer);
    if outer_children.len() < 2 || outer_children[0].tag != 0x06 {
        return None;
    }
    let content_oid = oid_to_string(outer_children[0].value)?;
    if content_oid != "1.2.840.113549.1.7.2" {
        return None; // not signedData
    }
    // [0] EXPLICIT wraps the SignedData SEQUENCE.
    let explicit = outer_children.get(1)?;
    if !explicit.is_context(0) {
        return None;
    }
    let (signed_data, _) = read_tlv(explicit.value, 0)?;
    if signed_data.tag != 0x30 {
        return None;
    }
    let sd = children(&signed_data);
    if sd.len() < 4 {
        return None;
    }
    let digest_algorithms = sd
        .get(1)
        .map(|set| {
            children(set)
                .iter()
                .filter_map(|alg| {
                    children(alg)
                        .first()
                        .filter(|c| c.tag == 0x06)
                        .and_then(|c| oid_to_string(c.value))
                })
                .collect()
        })
        .unwrap_or_default();
    let content_type_oid = sd.get(2).and_then(|ci| {
        children(ci)
            .first()
            .filter(|c| c.tag == 0x06)
            .and_then(|c| oid_to_string(c.value))
    });
    // eContent: contentInfo [1] is [0] EXPLICIT wrapping an OCTET
    // STRING whose value is the encapsulated content.
    let encapsulated_content = sd.get(2).and_then(|ci| {
        let ci_children = children(ci);
        let explicit = ci_children.get(1)?;
        if !explicit.is_context(0) {
            return None;
        }
        let (octet, _) = read_tlv(explicit.value, 0)?;
        if octet.tag != 0x04 {
            return None;
        }
        Some(octet.value.to_vec())
    });
    let mut certificates = Vec::new();
    let mut signers = Vec::new();
    for part in sd.iter().skip(3) {
        if part.is_context(0) {
            // Certificates bag: concatenated cert SEQUENCEs.
            let mut pos = 0usize;
            while let Some((cert_tlv, next)) = read_tlv(part.value, pos) {
                if cert_tlv.tag == 0x30 {
                    if let Some(cert) = parse_certificate(&part.value[pos..next]) {
                        certificates.push(cert);
                    }
                }
                if next <= pos {
                    break;
                }
                pos = next;
            }
        } else if part.tag == 0x31 {
            // signerInfos SET.
            for si in children(part) {
                if let Some(signer) = parse_signer_info(&si) {
                    signers.push(signer);
                }
            }
        }
    }
    Some(Pkcs7SignedData {
        certificates,
        signers,
        digest_algorithms,
        content_type_oid,
        encapsulated_content,
    })
}

/// Find the signer certificate by issuer + serial —
/// `CertFindCertificateInStore` (CERT_FIND_SUBJECT_CERT).
pub fn find_signer_certificate<'a>(
    pkcs7: &'a Pkcs7SignedData,
    signer: &SignerInfo,
) -> Option<&'a Certificate> {
    pkcs7
        .certificates
        .iter()
        .find(|c| c.issuer_name_der == signer.issuer_name_der && c.serial == signer.serial)
}

/// Walk the chain from `leaf` following issuer → subject links —
/// the `CertGetCertificateChain` side of
/// `GetIssuerCertificateInfo`. Returns the chain starting at the
/// leaf; a self-signed cert ends the walk.
pub fn build_chain<'a>(certs: &'a [Certificate], leaf: &'a Certificate) -> Vec<&'a Certificate> {
    let mut chain = vec![leaf];
    let mut current = leaf;
    for _ in 0..8 {
        if current.is_self_signed() {
            break;
        }
        let Some(issuer) = certs
            .iter()
            .find(|c| c.subject_name_der == current.issuer_name_der && !std::ptr::eq(*c, current))
        else {
            break;
        };
        if chain
            .iter()
            .any(|c: &&Certificate| std::ptr::eq(*c, issuer))
        {
            break; // loop in the chain
        }
        chain.push(issuer);
        current = issuer;
    }
    chain
}

// ---------------------------------------------------------------------------
// GetIssuerCertificateInfo / GetSignatureName
// ---------------------------------------------------------------------------

/// Signer/issuer info — `cert_info_t` (`rufus.h`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CertInfo {
    /// Common name of the chosen certificate (signer, or issuer
    /// when one was found).
    pub name: String,
    /// SHA-1 thumbprint of the chosen certificate.
    pub thumbprint: [u8; 20],
    /// `true` when the info is about the issuer (return value 2),
    /// `false` when it is about the signer (return value 1).
    pub is_issuer: bool,
}

/// Fill the certificate's name and thumbprint —
/// `GetIssuerCertificateInfo`. Tries the issuer first (second
/// certificate in the chain) and falls back to the signer.
/// Returns `(0, None)` for unsigned input, `(1, Some(info))` for
/// the signer, `(2, Some(info))` for the issuer — exactly the C
/// return codes. `win_cert` is the `WIN_CERTIFICATE` blob from
/// `GetPeSignatureData` (header + PKCS#7).
pub fn get_issuer_certificate_info(win_cert: &[u8]) -> (i32, Option<CertInfo>) {
    if win_cert.len() <= 8 {
        return (0, None);
    }
    let dw_length =
        u32::from_le_bytes([win_cert[0], win_cert[1], win_cert[2], win_cert[3]]) as usize;
    let w_cert_type = u16::from_le_bytes([win_cert[6], win_cert[7]]);
    if dw_length <= 8 || dw_length > win_cert.len() || w_cert_type != 0x0002 {
        return (0, None);
    }
    let pkcs7 = &win_cert[8..dw_length];
    let signed = match parse_pkcs7(pkcs7) {
        Some(s) => s,
        None => return (0, None),
    };
    let signer = match signed.signers.first() {
        Some(s) => s,
        None => return (0, None),
    };
    let cert = match find_signer_certificate(&signed, signer) {
        Some(c) => c,
        None => return (0, None),
    };
    let chain = build_chain(&signed.certificates, cert);
    let (chosen, is_issuer) = if chain.len() > 1 {
        (chain[1], true)
    } else {
        (chain[0], false)
    };
    let name = match &chosen.subject_cn {
        Some(cn) => cn.clone(),
        None => return (0, None),
    };
    (
        if is_issuer { 2 } else { 1 },
        Some(CertInfo {
            name,
            thumbprint: chosen.thumbprint_sha1,
            is_issuer,
        }),
    )
}

/// The signer's common name, SHA-1 thumbprint and (optionally)
/// country, from a PKCS#7 blob — the pure-parsing core of
/// `GetSignatureName` (the Windows version also resolves the file
/// path and talks to the CryptoAPI store; the country check is the
/// caller's job: compare `country` with the expected code).
pub fn get_signature_name(pkcs7: &[u8]) -> Option<(String, [u8; 20], Option<String>)> {
    let signed = parse_pkcs7(pkcs7)?;
    let signer = signed.signers.first()?;
    let cert = find_signer_certificate(&signed, signer)?;
    Some((
        cert.subject_cn.clone()?,
        cert.thumbprint_sha1,
        cert.subject_country.clone(),
    ))
}

// ---------------------------------------------------------------------------
// RFC 3161 timestamps — `GetRFC3161TimeStamp`,
// `GetNestedRFC3161TimeStamp`, `GetSignatureTimeStamp`
// ---------------------------------------------------------------------------

/// OID of the RFC 3161 timestamp token attribute.
pub const OID_TIMESTAMP_TOKEN: &str = "1.2.840.113549.1.9.16.2.14";
/// OID of the counter-signature attribute.
pub const OID_COUNTER_SIGNATURE: &str = "1.2.840.113549.1.9.6";

/// Extract `genTime` from a TimeStampToken (TSTInfo) — the
/// `get_data_from_asn1` walk inside `GetRFC3161TimeStamp`.
/// `token` is the ContentInfo of the timestamp token.
fn timestamp_token_time(token: &[u8]) -> Option<u64> {
    let (outer, _) = read_tlv(token, 0)?;
    if outer.tag != 0x30 {
        return None;
    }
    let parts = children(&outer);
    if parts.len() < 2 || parts[0].tag != 0x06 {
        return None;
    }
    // [0] EXPLICIT → SignedData → encapsulated content [0] EXPLICIT
    // → OCTET STRING holding the TSTInfo SEQUENCE.
    let explicit = parts.get(1)?;
    if !explicit.is_context(0) {
        return None;
    }
    let (sd, _) = read_tlv(explicit.value, 0)?;
    let sd_children = children(&sd);
    // Encapsulated contentInfo is element 2.
    let content_info = sd_children.get(2)?;
    let ci_children = children(content_info);
    if ci_children.len() < 2 {
        return None;
    }
    let content = ci_children.get(1)?;
    if !content.is_context(0) {
        return None;
    }
    let (octet, _) = read_tlv(content.value, 0)?;
    if octet.tag != 0x04 {
        return None;
    }
    // TSTInfo SEQUENCE: version, policy, messageImprint, serial,
    // genTime (GeneralizedTime).
    let (tst, _) = read_tlv(octet.value, 0)?;
    if tst.tag != 0x30 {
        return None;
    }
    let tst_children = children(&tst);
    if tst_children.len() < 5 {
        return None;
    }
    let gen_time = &tst_children[4];
    if gen_time.tag != 0x18 && gen_time.tag != 0x17 {
        return None;
    }
    der_time_to_unix(gen_time.tag, gen_time.value)
}

/// Look for a timestamp token in one attribute list — the
/// attribute scan of `GetRFC3161TimeStamp`.
fn timestamp_from_attrs(attrs: &[Vec<u8>]) -> Option<u64> {
    for attr_der in attrs {
        let (attr, _) = read_tlv(attr_der, 0)?;
        if attr.tag != 0x30 {
            continue;
        }
        let parts = children(&attr);
        if parts.len() < 2 || parts[0].tag != 0x06 {
            continue;
        }
        if oid_to_string(parts[0].value).as_deref() != Some(OID_TIMESTAMP_TOKEN) {
            continue;
        }
        // SET OF values: first value is the token ContentInfo.
        let values = children(&parts[1]);
        for v in &values {
            let token_der = &attr_der[0..0];
            let _ = token_der;
            // Rebuild the value's full DER from the attribute bytes:
            // the value TLV sits inside `parts[1].value`.
            let start = v.value.as_ptr() as usize - attr_der.as_ptr() as usize - v.header_len;
            if start + v.total_len <= attr_der.len() {
                if let Some(t) = timestamp_token_time(&attr_der[start..start + v.total_len]) {
                    return Some(t);
                }
            }
        }
    }
    None
}

/// Look for a timestamp in a signerInfo's unauthenticated
/// attributes, then in nested counter-signatures —
/// `GetRFC3161TimeStamp` + `GetNestedRFC3161TimeStamp`.
fn timestamp_from_signer(signer: &SignerInfo, depth: usize) -> Option<u64> {
    if let Some(t) = timestamp_from_attrs(&signer.unauthenticated_attrs) {
        return Some(t);
    }
    if depth >= 4 {
        return None;
    }
    // Counter-signature attributes hold a full SignerInfo.
    for attr_der in &signer.unauthenticated_attrs {
        let (attr, _) = read_tlv(attr_der, 0)?;
        if attr.tag != 0x30 {
            continue;
        }
        let parts = children(&attr);
        if parts.len() < 2 || parts[0].tag != 0x06 {
            continue;
        }
        if oid_to_string(parts[0].value).as_deref() != Some(OID_COUNTER_SIGNATURE) {
            continue;
        }
        for v in children(&parts[1]) {
            if let Some(nested) = parse_signer_info(&v) {
                if let Some(t) = timestamp_from_signer(&nested, depth + 1) {
                    return Some(t);
                }
            }
        }
    }
    None
}

/// Get the RFC 3161 timestamp of a PKCS#7 signature, as Unix
/// seconds — `GetSignatureTimeStamp`. Returns `None` when the
/// signature carries no timestamp token.
pub fn get_signature_timestamp(pkcs7: &[u8]) -> Option<u64> {
    let signed = parse_pkcs7(pkcs7)?;
    for signer in &signed.signers {
        if let Some(t) = timestamp_from_signer(signer, 0) {
            return Some(t);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Cryptographic verification — `ValidateOpensslSignature`,
// `ValidateSignature` (CMS_verify / WinVerifyTrust)
// ---------------------------------------------------------------------------

/// Error from the signature-verification functions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PkiError {
    /// Input is not a PKCS#7 SignedData blob.
    NotPkcs7SignedData,
    /// The PKCS#7 blob has no signerInfo.
    NoSigner,
    /// No certificate matches the signer (issuer + serial).
    NoCertificate,
    /// The signer (or certificate) uses a digest algorithm we do
    /// not support.
    UnsupportedDigestAlgorithm(String),
    /// The signer certificate carries no RSA public key.
    MissingRsaKey,
    /// The `messageDigest` attribute does not match the content.
    DigestMismatch,
    /// The RSA signature does not verify.
    BadSignature,
    /// A certificate signature in the chain does not verify.
    ChainVerificationFailed(String),
    /// `WinVerifyTrust` failed on Windows (the LONG error code).
    OsTrustFailed(i32),
    /// The signer name is not one of the expected names
    /// (`ValidateSignature`'s `cert_name` check).
    UnexpectedSigner(String),
    /// The signer country is not the expected one.
    UnexpectedCountry(Option<String>),
    /// The file's signature timestamp is older than the reference
    /// timestamp (downgrade protection in `ValidateSignature`).
    TimestampTooOld { update: u64, current: u64 },
    /// No RFC 3161 timestamp is present when one is required.
    NoTimestamp,
    /// The file could not be read.
    Io(String),
    /// The file is not a signed PE image.
    InvalidPe,
}

impl std::fmt::Display for PkiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PkiError::NotPkcs7SignedData => write!(f, "not a PKCS#7 SignedData blob"),
            PkiError::NoSigner => write!(f, "PKCS#7 blob has no signer"),
            PkiError::NoCertificate => {
                write!(f, "no certificate matches the signer")
            }
            PkiError::UnsupportedDigestAlgorithm(o) => {
                write!(f, "unsupported digest algorithm {o}")
            }
            PkiError::MissingRsaKey => {
                write!(f, "signer certificate has no RSA public key")
            }
            PkiError::DigestMismatch => {
                write!(f, "messageDigest attribute does not match the content")
            }
            PkiError::BadSignature => write!(f, "RSA signature does not verify"),
            PkiError::ChainVerificationFailed(c) => {
                write!(f, "certificate chain verification failed: {c}")
            }
            PkiError::OsTrustFailed(code) => {
                write!(
                    f,
                    "WinVerifyTrust failed: {}",
                    pki_error_string(*code as u32)
                )
            }
            PkiError::UnexpectedSigner(n) => {
                write!(f, "unexpected signer name '{n}'")
            }
            PkiError::UnexpectedCountry(c) => {
                write!(f, "unexpected signer country {c:?}")
            }
            PkiError::TimestampTooOld { update, current } => write!(
                f,
                "signature timestamp {update} is older than the reference {current}"
            ),
            PkiError::NoTimestamp => write!(f, "no signature timestamp present"),
            PkiError::Io(e) => write!(f, "I/O error: {e}"),
            PkiError::InvalidPe => write!(f, "not a signed PE image"),
        }
    }
}

impl std::error::Error for PkiError {}

/// Digest algorithm OIDs we verify.
pub const OID_SHA1: &str = "1.3.14.3.2.26";
/// OID of SHA-256 (`2.16.840.1.101.3.4.2.1`).
pub const OID_SHA256: &str = "2.16.840.1.101.3.4.2.1";
/// OID of SHA-384 (`2.16.840.1.101.3.4.2.2`).
pub const OID_SHA384: &str = "2.16.840.1.101.3.4.2.2";
/// OID of SHA-512 (`2.16.840.1.101.3.4.2.3`).
pub const OID_SHA512: &str = "2.16.840.1.101.3.4.2.3";
/// OID of the `messageDigest` authenticated attribute.
pub const OID_MESSAGE_DIGEST: &str = "1.2.840.113549.1.9.4";

/// DigestInfo prefixes (RFC 8017) for EMSA-PKCS1-v1_5 encoding.
const SHA1_DIGESTINFO_PREFIX: &[u8] = &[
    0x30, 0x21, 0x30, 0x09, 0x06, 0x05, 0x2b, 0x0e, 0x03, 0x02, 0x1a, 0x05, 0x00, 0x04, 0x14,
];
const SHA256_DIGESTINFO_PREFIX: &[u8] = &[
    0x30, 0x31, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01, 0x05,
    0x00, 0x04, 0x20,
];
const SHA384_DIGESTINFO_PREFIX: &[u8] = &[
    0x30, 0x41, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x02, 0x05,
    0x00, 0x04, 0x30,
];
const SHA512_DIGESTINFO_PREFIX: &[u8] = &[
    0x30, 0x51, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x03, 0x05,
    0x00, 0x04, 0x40,
];

/// DigestInfo prefix (RFC 8017) for a digest algorithm OID, or
/// `None` for an unsupported OID.
pub fn digestinfo_prefix(oid: &str) -> Option<&'static [u8]> {
    match oid {
        OID_SHA1 => Some(SHA1_DIGESTINFO_PREFIX),
        OID_SHA256 => Some(SHA256_DIGESTINFO_PREFIX),
        OID_SHA384 => Some(SHA384_DIGESTINFO_PREFIX),
        OID_SHA512 => Some(SHA512_DIGESTINFO_PREFIX),
        _ => None,
    }
}

/// Hash `data` with the algorithm named by `oid`; returns
/// `(digest, DigestInfo prefix)`, or `None` for an unsupported OID.
pub fn hash_with_oid(oid: &str, data: &[u8]) -> Option<(Vec<u8>, &'static [u8])> {
    use sha2::Digest;
    match oid {
        OID_SHA1 => Some((sha1(data).to_vec(), SHA1_DIGESTINFO_PREFIX)),
        OID_SHA256 => Some((
            sha2::Sha256::digest(data).to_vec(),
            SHA256_DIGESTINFO_PREFIX,
        )),
        OID_SHA384 => Some((
            sha2::Sha384::digest(data).to_vec(),
            SHA384_DIGESTINFO_PREFIX,
        )),
        OID_SHA512 => Some((
            sha2::Sha512::digest(data).to_vec(),
            SHA512_DIGESTINFO_PREFIX,
        )),
        _ => None,
    }
}

/// Verify an RSA PKCS#1 v1.5 signature: `signature` must be the
/// RSA encryption of `EMSA-PKCS1-v1_5(digest)` under the public key
/// (`modulus`, `exponent`, big-endian). Delegated to the `rsa`
/// crate's own verifier (rsa 0.10, constant-time modular
/// exponentiation — the manual `modpow` + DigestInfo comparison
/// this replaced was vulnerable to the Marvin Attack,
/// RUSTSEC-2023-0071). `digest_oid` selects the digest algorithm
/// (SHA-1/256/384/512) — the same maths `CryptVerifySignature` /
/// OpenSSL `RSA_verify` perform.
pub fn verify_rsa_pkcs1v15(
    modulus: &[u8],
    exponent: &[u8],
    digest_oid: &str,
    digest: &[u8],
    signature: &[u8],
) -> bool {
    use rsa::pkcs1v15::Pkcs1v15Sign;
    use rsa::{BoxedUint, PublicKey};
    let Ok(key) = PublicKey::new(
        BoxedUint::from_be_slice_vartime(modulus),
        BoxedUint::from_be_slice_vartime(exponent),
    ) else {
        return false;
    };
    // The digest inputs are public (hashes / signatures), so
    // variable-time precision selection is acceptable here.
    // NOTE: the scheme is built by hand instead of
    // `Pkcs1v15Sign::new::<D>()` because rsa 0.10's digest traits
    // are digest 0.11 while this crate's sha2/sha1 are digest 0.10
    // — the two trait versions do not mix. The prefix + hash length
    // are exactly what `new::<D>()` would have produced.
    let (hash_len, prefix) = match digest_oid {
        OID_SHA1 => (20, SHA1_DIGESTINFO_PREFIX),
        OID_SHA256 => (32, SHA256_DIGESTINFO_PREFIX),
        OID_SHA384 => (48, SHA384_DIGESTINFO_PREFIX),
        OID_SHA512 => (64, SHA512_DIGESTINFO_PREFIX),
        _ => return false,
    };
    let scheme = Pkcs1v15Sign {
        hash_len: Some(hash_len),
        prefix: prefix.into(),
    };
    key.verify(scheme, digest, signature).is_ok()
}

/// Verify `signature` over `buffer` with an RSA public key —
/// the shared core of `ValidateOpensslSignature` (SHA-256 over the
/// buffer, RSA PKCS#1 v1.5). `modulus` is big-endian; a leading
/// `0x00` (the OpenSSL sign byte, see `pki.c`) is stripped.
pub fn verify_rsa_sha256_with_key(
    modulus: &[u8],
    exponent: &[u8],
    buffer: &[u8],
    signature: &[u8],
) -> bool {
    use sha2::Digest;
    let modulus = if !modulus.is_empty() && modulus[0] == 0 {
        &modulus[1..]
    } else {
        modulus
    };
    let digest = sha2::Sha256::digest(buffer);
    verify_rsa_pkcs1v15(modulus, exponent, OID_SHA256, &digest, signature)
}

/// The RSA public-key modulus for the private key Rufus uses to
/// sign files on the server — `rsa_pubkey_modulus` from `pki.c`,
/// verbatim (a public key). NOTE 1 from the C source: this OpenSSL
/// modulus must be *REVERSED* to be usable with Microsoft APIs.
/// NOTE 2: it is 2052 bits, not 2048, because OpenSSL adds an extra
/// `0x00` at the beginning to force an integer sign; the extra 8
/// bits *MUST* be removed (done by
/// [`verify_rsa_sha256_with_key`]).
pub const RUFUS_SERVER_RSA_MODULUS_HEX: &str = concat!(
    "00b6407dd1987b819ebe230f325d55",
    "60c6bfb441bb431bf1e1e6f92bd6dd",
    "1150e8b93f19975ea78b4a30c67658",
    "721cacffa1f8966c515d1311e35b11",
    "82f59a69e428970fca1f02ea1f7ddc",
    "f9fc792f61ff8e456065ba379bde49",
    "056aa8fd70d00c79b6d781aa54c3c6",
    "4a87a045eecad5d5c5c2ac8642b358",
    "27d243b937f2e675661753d038d0c6",
    "57c25536a24387ea24f096ec34dd79",
    "4d80549d8481a7cf0ca57cd663fa7a",
    "6630a950eef0e5f8a22dacfc2421fe",
    "efe8d36f0e27b06422953e6da66697",
    "c698c247b398694db1b5d36f43f5d7",
    "a5135e8c284f624e01480a6389e7ca",
    "34aa7d2fbb70e031bb3949a3d2c92e",
    "a630549a5c4d5817d9fc3a43e68e2a",
    "18e9",
);
/// Exponent of the Rufus server RSA key (65537).
pub const RUFUS_SERVER_RSA_EXPONENT: &[u8] = &[0x01, 0x00, 0x01];

/// Decode a hex string to bytes (test + key helpers).
pub fn hex_decode(hex: &str) -> Option<Vec<u8>> {
    let hex = hex.as_bytes();
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(hex.len() / 2);
    for pair in hex.as_chunks::<2>().0 {
        let hi = (pair[0] as char).to_digit(16)?;
        let lo = (pair[1] as char).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
    }
    Some(out)
}

/// Validate a buffer against a signature made with the Rufus
/// server private key — `ValidateOpensslSignature` (`pki.c`).
/// SHA-256 over `buffer`, RSA PKCS#1 v1.5 with the hard-coded
/// 2048-bit Rufus public key. Returns `false` on any failure (the
/// C version also zeroes the buffer on failure; callers that need
/// that behaviour should clear it themselves).
pub fn validate_openssl_signature(buffer: &[u8], signature: &[u8]) -> bool {
    let Some(modulus) = hex_decode(RUFUS_SERVER_RSA_MODULUS_HEX) else {
        return false;
    };
    verify_rsa_sha256_with_key(&modulus, RUFUS_SERVER_RSA_EXPONENT, buffer, signature)
}

/// Extract the `messageDigest` authenticated attribute of a
/// signerInfo (OID 1.2.840.113549.1.9.4), if present.
pub fn message_digest_attr(signer: &SignerInfo) -> Option<Vec<u8>> {
    for attr_der in &signer.authenticated_attrs {
        let (attr, _) = read_tlv(attr_der, 0)?;
        if attr.tag != 0x30 {
            continue;
        }
        let parts = children(&attr);
        if parts.len() < 2 || parts[0].tag != 0x06 {
            continue;
        }
        if oid_to_string(parts[0].value).as_deref() != Some(OID_MESSAGE_DIGEST) {
            continue;
        }
        // SET OF values: first value is the OCTET STRING digest.
        for v in children(&parts[1]) {
            if v.tag == 0x04 {
                return Some(v.value.to_vec());
            }
        }
    }
    None
}

/// DER-encode the SET OF authenticated attributes — the exact
/// bytes the signature covers (RFC 2315: the signature is over
/// the DER encoding of the `SET OF Attribute`, i.e. tag `0x31`
/// + length + the attribute SEQUENCEs as they appear in the
///   message, which are already DER-sorted).
pub fn signed_attributes_der(signer: &SignerInfo) -> Option<Vec<u8>> {
    if signer.authenticated_attrs.is_empty() {
        return None;
    }
    let mut content: Vec<u8> = Vec::new();
    for attr in &signer.authenticated_attrs {
        content.extend_from_slice(attr);
    }
    let mut out = Vec::with_capacity(content.len() + 4);
    out.push(0x31);
    let len = content.len();
    if len < 128 {
        out.push(len as u8);
    } else if len < 256 {
        out.push(0x81);
        out.push(len as u8);
    } else if len < 65536 {
        out.push(0x82);
        out.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        out.push(0x83);
        out.extend_from_slice(&(len as u32).to_be_bytes()[1..]);
    }
    out.extend_from_slice(&content);
    Some(out)
}

/// Digest algorithm OID for a signature algorithm OID:
/// `sha1WithRSAEncryption` → SHA-1, `sha256WithRSAEncryption` →
/// SHA-256, `sha384WithRSAEncryption` → SHA-384,
/// `sha512WithRSAEncryption` → SHA-512. `None` for anything else
/// (e.g. MD5, SHA-224, ECDSA — not verified here).
pub fn digest_oid_for_signature_algorithm(sig_oid: &str) -> Option<&'static str> {
    match sig_oid {
        "1.2.840.113549.1.1.5" => Some(OID_SHA1),
        "1.2.840.113549.1.1.11" => Some(OID_SHA256),
        "1.2.840.113549.1.1.12" => Some(OID_SHA384),
        "1.2.840.113549.1.1.13" => Some(OID_SHA512),
        _ => None,
    }
}
/// certificate's `signature_value` must verify against its
/// issuer's RSA key over its `tbs_der` (the CMS_verify chain
/// check). Self-signed (root) certificates verify against their
/// own key. Certificates whose issuer is not in `certs` are
/// skipped (they are roots the caller trusts by other means,
/// e.g. the OS store / `WinVerifyTrust`).
pub fn verify_certificate_chain(certs: &[Certificate]) -> Result<(), PkiError> {
    for cert in certs {
        let issuer = certs
            .iter()
            .find(|c| c.subject_name_der == cert.issuer_name_der);
        let Some(issuer) = issuer else {
            continue;
        };
        let (Some(modulus), Some(exponent)) = (&issuer.rsa_modulus, &issuer.rsa_exponent) else {
            return Err(PkiError::MissingRsaKey);
        };
        let Some(sig_oid) = &cert.signature_algorithm_oid else {
            return Err(PkiError::UnsupportedDigestAlgorithm(
                "missing signature algorithm".to_string(),
            ));
        };
        let Some(oid) = digest_oid_for_signature_algorithm(sig_oid) else {
            return Err(PkiError::UnsupportedDigestAlgorithm(sig_oid.clone()));
        };
        let Some((digest, _)) = hash_with_oid(oid, &cert.tbs_der) else {
            return Err(PkiError::UnsupportedDigestAlgorithm(oid.to_string()));
        };
        if !verify_rsa_pkcs1v15(modulus, exponent, oid, &digest, &cert.signature_value) {
            return Err(PkiError::ChainVerificationFailed(
                cert.subject_cn.clone().unwrap_or_default(),
            ));
        }
    }
    Ok(())
}

/// Verify a PKCS#7 signature cryptographically — the CMS_verify
/// side of `ValidateOpensslSignature` (OpenSSL `CMS_verify`).
/// `content` is the signed content: for a detached signature the
/// caller's data; for Authenticode the encapsulated content
/// (`eContent`, usually `SPC_INDIRECT_DATA`). Checks, for every
/// signer: the `messageDigest` attribute against `content`, the
/// RSA PKCS#1 v1.5 signature over the signed attributes (or over
/// `content` when there are none), and every certificate
/// signature in the chain.
pub fn verify_pkcs7_signature(pkcs7: &[u8], content: &[u8]) -> Result<(), PkiError> {
    let signed = parse_pkcs7(pkcs7).ok_or(PkiError::NotPkcs7SignedData)?;
    if signed.signers.is_empty() {
        return Err(PkiError::NoSigner);
    }
    for signer in &signed.signers {
        let cert = find_signer_certificate(&signed, signer).ok_or(PkiError::NoCertificate)?;
        let oid = signer
            .digest_algorithm_oid
            .clone()
            .ok_or_else(|| PkiError::UnsupportedDigestAlgorithm("missing".to_string()))?;
        let (digest, _) = hash_with_oid(&oid, content)
            .ok_or(PkiError::UnsupportedDigestAlgorithm(oid.clone()))?;
        // Authenticated attributes present: the signature covers
        // their DER SET OF, and messageDigest must match content.

        let signed_data: Vec<u8> = if !signer.authenticated_attrs.is_empty() {
            let expected = message_digest_attr(signer).ok_or(PkiError::DigestMismatch)?;
            if expected != digest {
                return Err(PkiError::DigestMismatch);
            }
            signed_attributes_der(signer).ok_or(PkiError::DigestMismatch)?
        } else {
            content.to_vec()
        };
        let (signed_digest, _) = hash_with_oid(&oid, &signed_data)
            .ok_or(PkiError::UnsupportedDigestAlgorithm(oid.clone()))?;
        let (Some(modulus), Some(exponent)) = (&cert.rsa_modulus, &cert.rsa_exponent) else {
            return Err(PkiError::MissingRsaKey);
        };
        if signer.encrypted_digest.is_empty()
            || !verify_rsa_pkcs1v15(
                modulus,
                exponent,
                &oid,
                &signed_digest,
                &signer.encrypted_digest,
            )
        {
            return Err(PkiError::BadSignature);
        }
    }
    verify_certificate_chain(&signed.certificates)
}

/// Parse the digest out of an `SPC_INDIRECT_DATA` value (the
/// Authenticode encapsulated content): returns
/// `(digest_algorithm_oid, digest)`. `SPC_INDIRECT_DATA` is
/// `SEQUENCE { data (OID SPC_PE_IMAGE_DATA), messageDigest
/// SEQUENCE { digestAlgorithm, digest OCTET STRING } }`.
pub fn spc_indirect_data_digest(econtent: &[u8]) -> Option<(String, Vec<u8>)> {
    let (outer, _) = read_tlv(econtent, 0)?;
    if outer.tag != 0x30 {
        return None;
    }
    let parts = children(&outer);
    if parts.len() < 2 || parts[1].tag != 0x30 {
        return None;
    }
    let digest_info = children(&parts[1]);
    if digest_info.len() < 2 {
        return None;
    }
    let alg = children(&digest_info[0])
        .first()
        .filter(|c| c.tag == 0x06)
        .and_then(|c| oid_to_string(c.value))?;
    if digest_info[1].tag != 0x04 {
        return None;
    }
    Some((alg, digest_info[1].value.to_vec()))
}

/// Signer names `ValidateSignature` accepts (`cert_name` in
/// `pki.c`). KalaBoot inherits the Rufus list for the 1:1 port;
/// callers validating their own binaries pass their own list to
/// [`validate_file_signature`].
pub const RUFUS_SIGNER_NAMES: &[&str] = &["Akeo Consulting", "Akeo Systems", "Pete Batard"];
/// Expected signer country (`cert_country` in `pki.c`).
pub const RUFUS_SIGNER_COUNTRY: &str = "IE";

/// Validate a file's signature — `ValidateSignature` (`pki.c`).
///
/// * On Windows: `WinVerifyTrustEx`
///   (`WINTRUST_ACTION_GENERIC_VERIFY_V2`, `WTD_UI_NONE`,
///   `WTD_REVOKE_WHOLECHAIN`, `WTD_REVOCATION_CHECK_CHAIN |
///   WTD_MOTW`), exactly like the C code, then the signer-name
///   (`expected_signer_names`), country (`expected_country`) and
///   timestamp checks. `current_timestamp` is the RFC 3161
///   timestamp of the reference binary (the running KalaBoot);
///   when `None`, the downgrade check is skipped (the C code
///   skips it when validating the FIDO script).
/// * On other platforms there is no OS trust store, so the same
///   checks run against the pure-Rust verifier: the PE
///   Authenticode digest is computed and checked against the
///   `SPC_INDIRECT_DATA` digest, the PKCS#7 signature and chain
///   are verified cryptographically, and the signer name /
///   country / timestamp checks are applied identically.
///
/// Returns `Ok(())` only when the signature is valid.
pub fn validate_file_signature(
    path: &std::path::Path,
    expected_signer_names: &[&str],
    expected_country: &str,
    current_timestamp: Option<u64>,
) -> Result<(), PkiError> {
    let data = std::fs::read(path).map_err(|e| PkiError::Io(e.to_string()))?;
    #[cfg(windows)]
    {
        validate_file_signature_windows(
            path,
            &data,
            expected_signer_names,
            expected_country,
            current_timestamp,
        )
    }
    #[cfg(not(windows))]
    {
        validate_file_signature_pure(
            &data,
            expected_signer_names,
            expected_country,
            current_timestamp,
        )
    }
}

/// Windows half of [`validate_file_signature`]: the
/// `WinVerifyTrustEx` call plus the `pki.c` name/country/
/// timestamp checks (the pure-Rust checks run first so a
/// mismatched signer is reported before the OS call, like the C
/// code, which calls `GetSignatureName` first).
#[cfg(windows)]
fn validate_file_signature_windows(
    path: &std::path::Path,
    data: &[u8],
    expected_signer_names: &[&str],
    expected_country: &str,
    current_timestamp: Option<u64>,
) -> Result<(), PkiError> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::Foundation::{HANDLE, HWND};
    use windows::Win32::Security::WinTrust::{
        WinVerifyTrustEx, WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0,
        WINTRUST_DATA_PROVIDER_FLAGS, WINTRUST_DATA_STATE_ACTION, WINTRUST_DATA_UICONTEXT,
        WINTRUST_FILE_INFO, WTD_CHOICE_FILE, WTD_REVOCATION_CHECK_CHAIN, WTD_REVOKE_WHOLECHAIN,
        WTD_UI_NONE,
    };

    // Signer name / country check first, like the C code.
    check_signer_identity(data, expected_signer_names, expected_country)?;

    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);
    let mut file_info = WINTRUST_FILE_INFO {
        cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR::from_raw(wide.as_ptr()),
        hFile: HANDLE::default(),
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut trust_data = WINTRUST_DATA {
        cbStruct: std::mem::size_of::<WINTRUST_DATA>() as u32,
        pPolicyCallbackData: std::ptr::null_mut(),
        pSIPClientData: std::ptr::null_mut(),
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_WHOLECHAIN,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 {
            pFile: &mut file_info,
        },
        dwStateAction: WINTRUST_DATA_STATE_ACTION(0), // WTD_STATEACTION_IGNORE
        hWVTStateData: HANDLE::default(),
        pwszURLReference: PWSTR::null(),
        // WTD_REVOCATION_CHECK_CHAIN | 0x400 (WTD_MOTW, Windows 8.1+).
        dwProvFlags: WINTRUST_DATA_PROVIDER_FLAGS(WTD_REVOCATION_CHECK_CHAIN.0 | 0x400),
        dwUIContext: WINTRUST_DATA_UICONTEXT(0),
        pSignatureSettings: std::ptr::null_mut(),
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // NB (pki.c): calling this API creates DLL sideloading issues
    // through 'msasn1.dll' — Rufus delay-loads 'wintrust.dll'.
    // HWND(-1) in the C code = INVALID_HANDLE_VALUE: no parent window.
    let r = unsafe {
        WinVerifyTrustEx(
            HWND(-1isize as *mut core::ffi::c_void),
            &mut action as *mut _,
            &mut trust_data as *mut _,
        )
    };
    if r != 0 {
        return Err(PkiError::OsTrustFailed(r));
    }
    check_timestamp_freshness(data, current_timestamp)
}

/// Non-Windows half of [`validate_file_signature`]: the same
/// checks, verified with the pure-Rust PKCS#7 verifier over the
/// file's Authenticode digest.
#[cfg(not(windows))]
fn validate_file_signature_pure(
    data: &[u8],
    expected_signer_names: &[&str],
    expected_country: &str,
    current_timestamp: Option<u64>,
) -> Result<(), PkiError> {
    check_signer_identity(data, expected_signer_names, expected_country)?;
    let (offset, size) =
        crate::pe_parser::get_pe_signature_data(data).ok_or(PkiError::InvalidPe)?;
    let end = offset.saturating_add(size as usize);
    if end > data.len() || size < 8 {
        return Err(PkiError::InvalidPe);
    }
    let win_cert = &data[offset..end];
    let dw_length =
        u32::from_le_bytes([win_cert[0], win_cert[1], win_cert[2], win_cert[3]]) as usize;
    let w_cert_type = u16::from_le_bytes([win_cert[6], win_cert[7]]);
    if dw_length <= 8 || dw_length > win_cert.len() || w_cert_type != 0x0002 {
        return Err(PkiError::InvalidPe);
    }
    let pkcs7 = &win_cert[8..dw_length];
    let signed = parse_pkcs7(pkcs7).ok_or(PkiError::NotPkcs7SignedData)?;
    // Authenticode: messageDigest is over the encapsulated
    // SPC_INDIRECT_DATA, whose digest must equal the PE
    // Authenticode digest for the signer's algorithm.
    let econtent = signed
        .encapsulated_content
        .clone()
        .ok_or(PkiError::NotPkcs7SignedData)?;
    let (spc_oid, spc_digest) =
        spc_indirect_data_digest(&econtent).ok_or(PkiError::NotPkcs7SignedData)?;
    let authenticode = match spc_oid.as_str() {
        OID_SHA1 => crate::secureboot::pe_sha1(data)
            .map(|d| d.to_vec())
            .ok_or(PkiError::InvalidPe)?,
        OID_SHA256 => crate::secureboot::pe256(data)
            .map(|d| d.to_vec())
            .ok_or(PkiError::InvalidPe)?,
        _ => return Err(PkiError::UnsupportedDigestAlgorithm(spc_oid)),
    };
    if spc_digest != authenticode {
        return Err(PkiError::DigestMismatch);
    }
    verify_pkcs7_signature(pkcs7, &econtent)?;
    check_timestamp_freshness(data, current_timestamp)
}

/// The signer-name / country checks at the top of
/// `ValidateSignature` (`pki.c`): the signature name must be one
/// of `expected_signer_names` and the signer country must be
/// `expected_country`.
fn check_signer_identity(
    pe: &[u8],
    expected_signer_names: &[&str],
    expected_country: &str,
) -> Result<(), PkiError> {
    let (offset, size) = crate::pe_parser::get_pe_signature_data(pe).ok_or(PkiError::InvalidPe)?;
    let end = offset.saturating_add(size as usize);
    if end > pe.len() || size < 8 {
        return Err(PkiError::InvalidPe);
    }
    let win_cert = &pe[offset..end];
    let dw_length =
        u32::from_le_bytes([win_cert[0], win_cert[1], win_cert[2], win_cert[3]]) as usize;
    if dw_length <= 8 || dw_length > win_cert.len() {
        return Err(PkiError::InvalidPe);
    }
    let (name, _, country) =
        get_signature_name(&win_cert[8..dw_length]).ok_or(PkiError::InvalidPe)?;
    if !expected_signer_names.contains(&name.as_str()) {
        return Err(PkiError::UnexpectedSigner(name));
    }
    if country.as_deref() != Some(expected_country) {
        return Err(PkiError::UnexpectedCountry(country));
    }
    Ok(())
}

/// The timestamp-downgrade check at the end of
/// `ValidateSignature`: the file's signature timestamp must not
/// be older than `current_timestamp` (the reference binary's
/// timestamp). `None` skips the check.
fn check_timestamp_freshness(pe: &[u8], current_timestamp: Option<u64>) -> Result<(), PkiError> {
    let Some(current) = current_timestamp else {
        return Ok(());
    };
    let (offset, size) = crate::pe_parser::get_pe_signature_data(pe).ok_or(PkiError::InvalidPe)?;
    let end = offset.saturating_add(size as usize);
    if end > pe.len() || size < 8 {
        return Err(PkiError::InvalidPe);
    }
    let win_cert = &pe[offset..end];
    let dw_length =
        u32::from_le_bytes([win_cert[0], win_cert[1], win_cert[2], win_cert[3]]) as usize;
    if dw_length <= 8 || dw_length > win_cert.len() {
        return Err(PkiError::InvalidPe);
    }
    let update = get_signature_timestamp(&win_cert[8..dw_length]).ok_or(PkiError::NoTimestamp)?;
    if update < current {
        return Err(PkiError::TimestampTooOld { update, current });
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// WinPKIErrorString
// ---------------------------------------------------------------------------

/// Map a Windows PKI error code to its message —
/// `WinPKIErrorString` (`pki.c`). Unknown codes produce the
/// `Unknown PKI error 0x........` form (returned as a formatted
/// string here since the C version uses a static buffer).
pub fn pki_error_string(error_code: u32) -> String {
    let msg: Option<&str> = match error_code {
        0x8009_0003 => Some("Bad UID."),
        0x8009_0004 => Some("Key does not exist."),
        0x8009_0005 => Some("Keyset does not exist."),
        0x8009_0006 => Some("Invalid algorithm specified."),
        0x8009_0007 => Some("Bad version of provider."),
        0x8009_0008 => Some("Invalid Signature."),
        0x8009_3003 => Some("An error occurred while performing an operation on a cryptographic message."),
        0x8009_3004 => Some("Unknown cryptographic algorithm."),
        0x8009_3005 => Some("Invalid cryptographic message type."),
        0x8009_3006 => Some("The hash value is not correct"),
        0x8009_3007 => Some("Invalid issuer and/or serial number."),
        0x8009_3008 => Some("The length specified for the output data was insufficient."),
        0x8009_3009 => Some("An error occurred during encode or decode operation."),
        0x8009_300A => Some("An error occurred while reading or writing to a file."),
        0x8009_300B => Some("Cannot find object or property."),
        0x8009_300C => Some("The object or property already exists."),
        0x8009_300D => Some("No provider was specified for the store or object."),
        0x8009_300E => Some("The previous certificate or CRL context was deleted."),
        0x8009_300F => Some("Cannot find the requested object."),
        0x8009_3010..=0x8009_3012 => Some("Private key or certificate issue"),
        0x8009_3013 => Some("Not a cryptographic message."),
        0x8009_3014 => Some("The signed cryptographic message does not have a signer for the specified signer index."),
        0x8009_3015 => Some("The certificate is revoked."),
        0x8009_3016..=0x8009_3019 => {
            Some("Cannot check certificate revocation.")
        }
        0x8009_301A..=0x8009_301E => {
            Some("Invalid string.")
        }
        0x8009_301F => Some("The cryptographic operation failed due to a local security option setting."),
        0x8009_3020 | 0x8009_3021 => Some("Cannot complete usage check."),
        0x8009_3022 => Some("None of the signers of the cryptographic message or certificate trust list is trusted."),
        0x800B_0109 => Some("The root certificate is not trusted."),
        0x800B_0100 => Some("A system-level error occurred while verifying trust."),
        0x800B_0101 => Some("The certificate for the signer of the message is invalid or not found."),
        0x800B_0102 => Some("One of the counter signatures was invalid."),
        0x800B_0103 => Some("The signature of the certificate cannot be verified."),
        0x800B_0104 => Some("The timestamp could not be verified."),
        0x800B_0105 => Some("The file content has been altered."),
        0x800B_0106 => Some("A certificate's basic constraint extension has not been observed."),
        0x800B_0107 => Some("Not digitally signed."),
        0x800B_0108 => Some("One of the certificates used was marked as untrusted by the user."),
        _ => None,
    };
    match msg {
        Some(m) => m.to_string(),
        None => format!("Unknown PKI error 0x{error_code:08X}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn der_len(len: usize) -> Vec<u8> {
        if len < 128 {
            vec![len as u8]
        } else if len < 256 {
            vec![0x81, len as u8]
        } else {
            vec![0x82, (len >> 8) as u8, len as u8]
        }
    }
    fn tlv(tag: u8, value: &[u8]) -> Vec<u8> {
        let mut out = vec![tag];
        out.extend_from_slice(&der_len(value.len()));
        out.extend_from_slice(value);
        out
    }
    fn seq(children: &[Vec<u8>]) -> Vec<u8> {
        let mut v = Vec::new();
        for c in children {
            v.extend_from_slice(c);
        }
        tlv(0x30, &v)
    }
    fn oid_tlv(dotted: &str) -> Vec<u8> {
        // Encode a dotted OID to DER value bytes.
        let arcs: Vec<u64> = dotted.split('.').map(|a| a.parse().unwrap()).collect();
        let mut value = vec![(arcs[0] * 40 + arcs[1]) as u8];
        for &a in &arcs[2..] {
            let mut groups = vec![(a & 0x7F) as u8];
            let mut rest = a >> 7;
            while rest > 0 {
                groups.push((rest & 0x7F) as u8 | 0x80);
                rest >>= 7;
            }
            groups.reverse();
            // Set continuation bits on all but the last.
            for i in 0..groups.len() - 1 {
                groups[i] |= 0x80;
            }
            value.extend_from_slice(&groups);
        }
        tlv(0x06, &value)
    }
    fn name_tlv(cn: &str) -> Vec<u8> {
        let atv = seq(&[oid_tlv("2.5.4.3"), tlv(0x0C, cn.as_bytes())]);
        let set = tlv(0x31, &atv);
        seq(&[set])
    }
    fn time_tlv(tag: u8, s: &str) -> Vec<u8> {
        tlv(tag, s.as_bytes())
    }

    /// Minimal self-signed certificate: tbs{ [0]{2}, serial 1,
    /// sigAlg sha256WithRSAEncryption, issuer CN=Test CA, validity,
    /// subject CN=Test CA } + sigAlg + BIT STRING.
    fn build_test_cert() -> Vec<u8> {
        let version = tlv(0xA0, &tlv(0x02, &[2]));
        let serial = tlv(0x02, &[1]);
        let sigalg = seq(&[oid_tlv("1.2.840.113549.1.1.11")]);
        let issuer = name_tlv("Test CA");
        let validity = seq(&[
            time_tlv(0x17, "230101000000Z"),
            time_tlv(0x17, "330101000000Z"),
        ]);
        let subject = name_tlv("Test CA");
        let spki = seq(&[seq(&[oid_tlv("1.2.840.113549.1.1.1")]), tlv(0x03, &[0])]);
        let tbs = seq(&[
            version,
            serial,
            sigalg.clone(),
            issuer,
            validity,
            subject,
            spki,
        ]);
        seq(&[tbs, sigalg, tlv(0x03, &[0])])
    }

    /// Wrap a pre-built TBS + signature into a certificate
    /// SEQUENCE. The caller must have built `tbs` with the same
    /// helpers so the signature matches it byte-for-byte.
    fn build_test_cert_with_key(tbs: &[u8], signature: &[u8]) -> Vec<u8> {
        let sigalg = seq(&[oid_tlv("1.2.840.113549.1.1.11")]);
        let mut sig_bit_string = vec![0u8];
        sig_bit_string.extend_from_slice(signature);
        seq(&[tbs.to_vec(), sigalg, tlv(0x03, &sig_bit_string)])
    }

    /// Deterministic test RNG (SplitMix64): rsa 0.10 key generation
    /// needs a `rand_core` 0.10 `TryCryptoRng`, which `rand` 0.8's
    /// `ThreadRng` does not implement and `rand_core` 0.10 does not
    /// ship as `OsRng`. Test keys need no real entropy, and a fixed
    /// seed keeps the generated key reproducible.
    struct TestRng(u64);

    impl TestRng {
        fn next_u64(&mut self) -> u64 {
            // SplitMix64.
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }
    }

    impl rsa::rand_core::TryRng for TestRng {
        type Error = std::convert::Infallible;

        fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
            Ok(self.next_u64() as u32)
        }

        fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
            Ok(self.next_u64())
        }

        fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), Self::Error> {
            for chunk in dest.chunks_mut(8) {
                let v = self.next_u64().to_le_bytes();
                chunk.copy_from_slice(&v[..chunk.len()]);
            }
            Ok(())
        }
    }

    impl rsa::rand_core::TryCryptoRng for TestRng {}

    /// Sign `data` with RSA PKCS#1 v1.5 / SHA-256 using a generated
    /// test key; returns `(private_key, public_modulus, public_exponent)`.
    fn generate_test_key() -> (rsa::PrivateKey, Vec<u8>, Vec<u8>) {
        use rsa::traits::PublicKeyParts;
        let mut rng = TestRng(0x0123_4567_89ab_cdef);
        let priv_key = rsa::PrivateKey::new(&mut rng, 1024).unwrap();
        let modulus = priv_key.n_bytes().to_vec();
        let exponent = priv_key.e_bytes().to_vec();
        (priv_key, modulus, exponent)
    }

    fn rsa_sign(priv_key: &rsa::PrivateKey, data: &[u8]) -> Vec<u8> {
        use sha2::Digest;
        rsa_sign_digest(priv_key, OID_SHA256, &sha2::Sha256::digest(data))
    }

    /// Raw RSA PKCS#1 v1.5 signature for tests: EMSA-encode
    /// (`0x00 || 0x01 || 0xFF.. || 0x00 || DigestInfo`) and apply
    /// the private operation (`s = m^d mod n`) by hand. The
    /// `rsa::pkcs1v15` signing feature is not enabled, so the test
    /// cannot use `rsa::pkcs1v15::SigningKey`.
    fn rsa_sign_digest(priv_key: &rsa::PrivateKey, oid: &str, digest: &[u8]) -> Vec<u8> {
        use rsa::traits::PrivateKeyParts;
        use rsa::traits::PublicKeyParts;
        let prefix = digestinfo_prefix(oid).expect("test uses a known digest OID");
        let k = priv_key.size();
        let t_len = prefix.len() + digest.len();
        assert!(k >= t_len + 11, "key too small for PKCS#1 v1.5 encoding");
        let mut em = vec![0xffu8; k];
        em[0] = 0x00;
        em[1] = 0x01;
        em[k - t_len - 1] = 0x00;
        em[k - t_len..k - digest.len()].copy_from_slice(prefix);
        em[k - digest.len()..].copy_from_slice(digest);
        let m = rsa::BoxedUint::from_be_slice_vartime(&em);
        let Some(odd_n) = priv_key.n().to_odd().into_option() else {
            panic!("test key modulus is even");
        };
        let s = m.pow_mod(priv_key.d(), &odd_n);
        let mut sig = s.to_be_bytes().into_vec();
        if sig.len() < k {
            let mut padded = vec![0u8; k - sig.len()];
            padded.append(&mut sig);
            sig = padded;
        }
        sig
    }

    /// A PKCS#7 SignedData whose signerInfo carries a real RSA
    /// signature over the signed attributes (messageDigest =
    /// SHA-256(content)), and whose certificate is really signed
    /// by the same key (self-signed). Returns `(pkcs7, content)`.
    fn build_signed_pkcs7() -> (Vec<u8>, Vec<u8>) {
        use sha2::Digest;
        let (priv_key, modulus, exponent) = generate_test_key();
        let content = b"kalaboot signed content".to_vec();
        let content_digest = sha2::Sha256::digest(&content).to_vec();
        // Certificate: TBS signed with the test key.
        let version = tlv(0xA0, &tlv(0x02, &[2]));
        let serial = tlv(0x02, &[1]);
        let sigalg = seq(&[oid_tlv("1.2.840.113549.1.1.11")]);
        let issuer = name_tlv("Test CA");
        let validity = seq(&[
            time_tlv(0x17, "230101000000Z"),
            time_tlv(0x17, "330101000000Z"),
        ]);
        let subject = name_tlv("Test CA");
        let rsa_key = seq(&[tlv(0x02, &modulus), tlv(0x02, &exponent)]);
        let mut bit_string = vec![0u8];
        bit_string.extend_from_slice(&rsa_key);
        let spki = seq(&[
            seq(&[oid_tlv("1.2.840.113549.1.1.1")]),
            tlv(0x03, &bit_string),
        ]);
        let tbs = seq(&[
            version,
            serial,
            sigalg.clone(),
            issuer.clone(),
            validity,
            subject,
            spki,
        ]);
        let cert_sig = rsa_sign(&priv_key, &tbs);
        let cert = build_test_cert_with_key(&tbs, &cert_sig);
        // SignerInfo with authenticated attributes.
        let digest_attr = seq(&[
            oid_tlv("1.2.840.113549.1.9.4"),
            tlv(0x31, &tlv(0x04, &content_digest)),
        ]);
        let mut auth_attrs = Vec::new();
        auth_attrs.extend_from_slice(&digest_attr);
        // The signature covers the DER SET OF the attributes.
        let mut signed_attrs_der = vec![0x31u8];
        if auth_attrs.len() < 128 {
            signed_attrs_der.push(auth_attrs.len() as u8);
        } else {
            signed_attrs_der.push(0x81);
            signed_attrs_der.push(auth_attrs.len() as u8);
        }
        signed_attrs_der.extend_from_slice(&auth_attrs);
        let encrypted_digest = rsa_sign(&priv_key, &signed_attrs_der);
        let issuer_and_serial = seq(&[name_tlv("Test CA"), tlv(0x02, &[1])]);
        let digest_alg = seq(&[oid_tlv("2.16.840.1.101.3.4.2.1")]);
        let enc_alg = seq(&[oid_tlv("1.2.840.113549.1.1.1")]);
        let mut auth_wrapped = vec![0xA0u8];
        if auth_attrs.len() < 128 {
            auth_wrapped.push(auth_attrs.len() as u8);
        } else {
            auth_wrapped.push(0x81);
            auth_wrapped.push(auth_attrs.len() as u8);
        }
        auth_wrapped.extend_from_slice(&auth_attrs);
        let signer_info = seq(&[
            tlv(0x02, &[1]),
            issuer_and_serial,
            digest_alg,
            auth_wrapped,
            enc_alg,
            tlv(0x04, &encrypted_digest),
        ]);
        let signer_infos = tlv(0x31, &signer_info);
        let digest_algs = tlv(0x31, &[]);
        let content_info = seq(&[oid_tlv("1.2.840.113549.1.7.1")]);
        let certs_bag = tlv(0xA0, &cert);
        let signed_data = seq(&[
            tlv(0x02, &[1]),
            digest_algs,
            content_info,
            certs_bag,
            signer_infos,
        ]);
        let pkcs7 = seq(&[oid_tlv("1.2.840.113549.1.7.2"), tlv(0xA0, &signed_data)]);
        (pkcs7, content)
    }

    fn build_test_pkcs7() -> Vec<u8> {
        let cert = build_test_cert();
        let digest_algs = tlv(0x31, &[]); // empty SET
        let content_info = seq(&[oid_tlv("1.2.840.113549.1.7.1")]);
        let certs_bag = tlv(0xA0, &cert);
        // SignerInfo: version 1, issuerAndSerial { issuer, serial 1 },
        // digestAlgorithm sha256, digestEncryptionAlgorithm rsaEncryption,
        // encryptedDigest.
        let issuer_and_serial = seq(&[name_tlv("Test CA"), tlv(0x02, &[1])]);
        let digest_alg = seq(&[oid_tlv("2.16.840.1.101.3.4.2.1")]);
        let enc_alg = seq(&[oid_tlv("1.2.840.113549.1.1.1")]);
        let signer_info = seq(&[
            tlv(0x02, &[1]),
            issuer_and_serial,
            digest_alg,
            enc_alg,
            tlv(0x04, &[0xDE, 0xAD]),
        ]);
        let signer_infos = tlv(0x31, &signer_info);
        let signed_data = seq(&[
            tlv(0x02, &[1]),
            digest_algs,
            content_info,
            certs_bag,
            signer_infos,
        ]);

        seq(&[oid_tlv("1.2.840.113549.1.7.2"), tlv(0xA0, &signed_data)])
    }

    #[test]
    fn sha1_vectors() {
        assert_eq!(
            hex_encode(&sha1(b"")),
            "da39a3ee5e6b4b0d3255bfef95601890afd80709"
        );
        assert_eq!(
            hex_encode(&sha1(b"hello world")),
            "2aae6c35c94fcfb415dbe95f408b9ce91ee846ed"
        );
        assert_eq!(
            hex_encode(&sha1(b"abc")),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
    }

    #[test]
    fn der_tlv_reader() {
        let (t, next) = read_tlv(&[0x30, 0x03, 0x02, 0x01, 0x05], 0).unwrap();
        assert_eq!(t.tag, 0x30);
        assert!(t.constructed);
        assert_eq!(t.value, &[0x02, 0x01, 0x05]);
        assert_eq!(next, 5);
        // Long-form length.
        let mut long = vec![0x04, 0x81, 0x82];
        long.extend(std::iter::repeat_n(0xAA, 130));
        let (t, next) = read_tlv(&long, 0).unwrap();
        assert_eq!(t.value.len(), 130);
        assert_eq!(next, long.len());
        // Truncated input is rejected.
        assert!(read_tlv(&[0x30, 0x05, 0x02], 0).is_none());
        assert!(read_tlv(&[0x1F, 0x01, 0x00], 0).is_none());
    }

    #[test]
    fn oid_roundtrip() {
        for oid in ["1.2.840.113549.1.7.2", "2.5.4.3", "2.16.840.1.101.3.4.2.1"] {
            let der = oid_tlv(oid);
            let (t, _) = read_tlv(&der, 0).unwrap();
            assert_eq!(oid_to_string(t.value).unwrap(), oid);
        }
    }

    #[test]
    fn certificate_parses() {
        let der = build_test_cert();
        let cert = parse_certificate(&der).unwrap();
        assert_eq!(cert.subject_cn.as_deref(), Some("Test CA"));
        assert_eq!(cert.issuer_cn.as_deref(), Some("Test CA"));
        assert_eq!(cert.serial, vec![1]);
        assert_eq!(
            cert.signature_algorithm_oid.as_deref(),
            Some("1.2.840.113549.1.1.11")
        );
        assert!(cert.is_self_signed());
        assert_eq!(cert.thumbprint_sha1, sha1(&der));
        assert_eq!(cert.thumbprint_hex().len(), 40);
        // notBefore 2023-01-01T00:00:00Z.
        assert_eq!(cert.not_before, Some(1_672_531_200));
        assert_eq!(cert.not_after, Some(1_988_150_400)); // 2033-01-01
        assert!(parse_certificate(b"garbage").is_none());
    }

    #[test]
    fn der_time_parsing() {
        assert_eq!(
            der_time_to_unix(0x17, b"230101000000Z"),
            Some(1_672_531_200)
        );
        assert_eq!(der_time_to_unix(0x17, b"991231235959Z"), Some(946_684_799));
        assert_eq!(
            der_time_to_unix(0x18, b"20230101000000Z"),
            Some(1_672_531_200)
        );
        assert_eq!(der_time_to_unix(0x17, b"bogus"), None);
        assert_eq!(der_time_to_unix(0x17, b"991332000000Z"), None);
    }

    #[test]
    fn pkcs7_parses_and_signer_found() {
        let blob = build_test_pkcs7();
        let signed = parse_pkcs7(&blob).unwrap();
        assert_eq!(signed.certificates.len(), 1);
        assert_eq!(signed.signers.len(), 1);
        let signer = &signed.signers[0];
        assert_eq!(signer.serial, vec![1]);
        assert_eq!(
            signer.digest_algorithm_oid.as_deref(),
            Some("2.16.840.1.101.3.4.2.1")
        );
        let cert = find_signer_certificate(&signed, signer).unwrap();
        assert_eq!(cert.subject_cn.as_deref(), Some("Test CA"));
        // Self-signed chain has length 1.
        assert_eq!(build_chain(&signed.certificates, cert).len(), 1);
    }

    #[test]
    fn issuer_certificate_info_self_signed() {
        let blob = build_test_pkcs7();
        let mut win_cert = Vec::new();
        win_cert.extend_from_slice(&(blob.len() as u32 + 8).to_le_bytes());
        win_cert.extend_from_slice(&0u16.to_le_bytes()); // wRevision
        win_cert.extend_from_slice(&0x0002u16.to_le_bytes()); // PKCS_SIGNED_DATA
        win_cert.extend_from_slice(&blob);
        let (ret, info) = get_issuer_certificate_info(&win_cert);
        // Self-signed: no separate issuer, so return 1 (signer).
        assert_eq!(ret, 1);
        let info = info.unwrap();
        assert_eq!(info.name, "Test CA");
        assert!(!info.is_issuer);
        assert_eq!(info.thumbprint, sha1(&build_test_cert()));
        // Unsigned / garbage input returns 0.
        assert_eq!(get_issuer_certificate_info(&[]).0, 0);
        assert_eq!(get_issuer_certificate_info(b"short").0, 0);
    }

    #[test]
    fn signature_name_from_pkcs7() {
        let blob = build_test_pkcs7();
        let (name, thumb, country) = get_signature_name(&blob).unwrap();
        assert_eq!(name, "Test CA");
        assert_eq!(thumb, sha1(&build_test_cert()));
        assert_eq!(country, None);
        assert!(get_signature_name(b"garbage").is_none());
    }

    #[test]
    fn no_timestamp_without_token() {
        assert_eq!(get_signature_timestamp(&build_test_pkcs7()), None);
    }

    #[test]
    fn rsa_pkcs1v15_verify_round_trip() {
        use sha2::Digest;
        let (priv_key, modulus, exponent) = generate_test_key();
        let data = b"verify me, please";
        let digest = sha2::Sha256::digest(data);
        let sig = rsa_sign(&priv_key, data);
        assert_eq!(sig.len(), 128); // 1024-bit key
        assert!(verify_rsa_pkcs1v15(
            &modulus, &exponent, OID_SHA256, &digest, &sig
        ));
        assert!(verify_rsa_sha256_with_key(&modulus, &exponent, data, &sig));
        // Tampered digest / signature / key all fail.
        let mut bad_digest = digest.to_vec();
        bad_digest[0] ^= 1;
        assert!(!verify_rsa_pkcs1v15(
            &modulus,
            &exponent,
            OID_SHA256,
            &bad_digest,
            &sig
        ));
        let mut bad_sig = sig.clone();
        bad_sig[10] ^= 0xFF;
        assert!(!verify_rsa_pkcs1v15(
            &modulus, &exponent, OID_SHA256, &digest, &bad_sig
        ));
        assert!(!verify_rsa_pkcs1v15(
            &modulus,
            &exponent,
            OID_SHA256,
            &digest,
            &sig[..64]
        ));
        assert!(!verify_rsa_pkcs1v15(
            &modulus, &exponent, "9.9.9.9", &digest, &sig
        ));
        // SHA-1 path works too (Authenticode still uses it).
        let digest1 = sha1(data);
        let sig1 = rsa_sign_digest(&priv_key, OID_SHA1, &digest1);
        assert!(verify_rsa_pkcs1v15(
            &modulus, &exponent, OID_SHA1, &digest1, &sig1
        ));
    }

    #[test]
    fn rufus_server_key_shape_and_rejection() {
        // The hard-coded Rufus modulus is exactly the 257 bytes
        // from pki.c (leading 0x00 + 2048-bit modulus).
        let modulus = hex_decode(RUFUS_SERVER_RSA_MODULUS_HEX).unwrap();
        assert_eq!(modulus.len(), 257);
        assert_eq!(modulus[0], 0);
        assert_eq!(RUFUS_SERVER_RSA_EXPONENT, &[0x01, 0x00, 0x01]);
        // No signature made by the Rufus private key is available
        // in this repo (by design), so the function is tested by
        // rejection: garbage / empty / wrong-length signatures fail.
        assert!(!validate_openssl_signature(b"hello", &[0u8; 256]));
        assert!(!validate_openssl_signature(b"hello", &[]));
        assert!(!validate_openssl_signature(b"hello", &[0xABu8; 128]));
        assert!(!validate_openssl_signature(b"", &[0u8; 256]));
    }

    #[test]
    fn pkcs7_real_signature_verifies() {
        let (pkcs7, content) = build_signed_pkcs7();
        // The test cert now carries a real RSA key.
        let signed = parse_pkcs7(&pkcs7).unwrap();
        assert!(signed.certificates[0].rsa_modulus.is_some());
        assert_eq!(signed.encapsulated_content, None);
        assert!(verify_pkcs7_signature(&pkcs7, &content).is_ok());
        // Chain verification passes (self-signed cert, real TBS
        // signature).
        assert!(verify_certificate_chain(&signed.certificates).is_ok());
        // Tampered content → messageDigest mismatch.
        let mut bad_content = content.clone();
        bad_content[0] ^= 1;
        assert_eq!(
            verify_pkcs7_signature(&pkcs7, &bad_content),
            Err(PkiError::DigestMismatch)
        );
        // Tampered signature → BadSignature.
        let mut bad_pkcs7 = pkcs7.clone();
        let last = bad_pkcs7.len() - 1;
        bad_pkcs7[last] ^= 0xFF;
        assert_eq!(
            verify_pkcs7_signature(&bad_pkcs7, &content),
            Err(PkiError::BadSignature)
        );
        // Garbage is not PKCS#7.
        assert_eq!(
            verify_pkcs7_signature(b"garbage", &content),
            Err(PkiError::NotPkcs7SignedData)
        );
        // A blob with no signer is rejected.
        let empty_signed = seq(&[
            tlv(0x02, &[1]),
            tlv(0x31, &[]),
            seq(&[oid_tlv("1.2.840.113549.1.7.1")]),
            tlv(0x31, &[]),
        ]);
        let empty_pkcs7 = seq(&[oid_tlv("1.2.840.113549.1.7.2"), tlv(0xA0, &empty_signed)]);
        assert_eq!(
            verify_pkcs7_signature(&empty_pkcs7, &content),
            Err(PkiError::NoSigner)
        );
    }

    #[test]
    fn signed_attributes_der_and_spc_digest() {
        let (pkcs7, content) = build_signed_pkcs7();
        let signed = parse_pkcs7(&pkcs7).unwrap();
        let signer = &signed.signers[0];
        // messageDigest attribute == SHA-256(content).
        use sha2::Digest;
        let expected = sha2::Sha256::digest(&content).to_vec();
        assert_eq!(message_digest_attr(signer), Some(expected));
        // Signed-attributes DER starts with the SET tag and holds
        // the attribute.
        let der = signed_attributes_der(signer).unwrap();
        assert_eq!(der[0], 0x31);
        assert_eq!(&der[2..], &signer.authenticated_attrs[0][..]);
        // SPC_INDIRECT_DATA: SEQUENCE { OID, SEQUENCE { alg, digest } }.
        let digest = sha2::Sha256::digest(b"pe bytes");
        let spc = seq(&[
            oid_tlv("1.3.6.1.4.1.311.2.1.15"),
            seq(&[
                seq(&[oid_tlv("2.16.840.1.101.3.4.2.1")]),
                tlv(0x04, &digest),
            ]),
        ]);
        assert_eq!(
            spc_indirect_data_digest(&spc),
            Some((OID_SHA256.to_string(), digest.to_vec()))
        );
        assert!(spc_indirect_data_digest(b"garbage").is_none());
    }

    #[test]
    fn file_signature_rejects_unsigned_and_wrong_signer() {
        // An unsigned file is rejected on every platform (no PE
        // signature directory at all).
        let dir = std::env::temp_dir();
        let path = dir.join("kalaboot-unsigned-test.exe");
        std::fs::write(&path, b"MZ fake pe").unwrap();
        let r = validate_file_signature(&path, RUFUS_SIGNER_NAMES, RUFUS_SIGNER_COUNTRY, None);
        assert_eq!(r, Err(PkiError::InvalidPe));
        std::fs::remove_file(&path).unwrap();
        assert!(matches!(
            validate_file_signature(
                dir.join("kalaboot-does-not-exist.exe").as_path(),
                RUFUS_SIGNER_NAMES,
                RUFUS_SIGNER_COUNTRY,
                None
            ),
            Err(PkiError::Io(_))
        ));
    }

    #[test]
    fn pki_error_strings() {
        assert_eq!(
            pki_error_string(0x8009_3006),
            "The hash value is not correct"
        );
        assert_eq!(
            pki_error_string(0x800B_0109),
            "The root certificate is not trusted."
        );
        assert_eq!(pki_error_string(0x800B_0107), "Not digitally signed.");
        assert_eq!(
            pki_error_string(0xDEAD_BEEF),
            "Unknown PKI error 0xDEADBEEF"
        );
    }
}
