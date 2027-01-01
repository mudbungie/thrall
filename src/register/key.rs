//! **The key this box makes, and the word both ends show** (REMOTE §15.1).
//!
//! The private key is generated here and never leaves: what is posted is the
//! public half, and what comes back is a leaf the operator's CA signed for
//! it. That is the whole difference from the carried pair this replaces —
//! a copy of the registration URL is not the device.
//!
//! **`ring` and `rustls`, and nothing else.** An ML-DSA-87 private key is 32
//! random bytes, which `ring` draws and which are wrapped here as the PKCS#8
//! `rustls` reads a client key in; `rustls` then answers its public half as a
//! `SubjectPublicKeyInfo`. `ring` also hashes the word. Neither writes PEM,
//! and base64 in 64-column lines is small enough to state here rather than
//! link a crate for.

use ring::rand::{SecureRandom, SystemRandom};
use rustls::crypto::aws_lc_rs::sign::any_supported_type;
use rustls::pki_types::PrivateKeyDer;

/// The PEM label of a `SubjectPublicKeyInfo`.
pub(super) const PUBLIC: &str = "PUBLIC KEY";
/// The PEM label of a PKCS#8 private key.
const PRIVATE: &str = "PRIVATE KEY";

/// What the PKCS#8 of an ML-DSA-87 private key says ahead of its seed: version
/// 0, `id-ml-dsa-87`, and the seed form of the key (RFC 9881). The 32 bytes
/// after it are the whole private key.
const SEED_HEAD: [u8; 22] = [
    0x30, 0x34, 0x02, 0x01, 0x00, 0x30, 0x0b, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04,
    0x03, 0x13, 0x04, 0x22, 0x80, 0x20,
];

/// The alphabet a code and a word are written in: capitals and digits
/// without `I`, `O`, `0` and `1`, because a person reads them.
const WORD: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
/// How many symbols a confirmation word has — thirty bits, five at a time.
const SYMBOLS: usize = 6;

/// The base64 alphabet (RFC 4648 §4).
const BASE64: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
/// How wide a PEM body line is (RFC 7468).
const COLUMNS: usize = 64;

/// A key pair made on this box.
pub(super) struct Made {
    /// The private key, PKCS#8, PEM — what the entry's `client.key` holds.
    pub(super) private: String,
    /// The public key, DER `SubjectPublicKeyInfo` — what is posted, and the
    /// first half of what the word is hashed over.
    pub(super) spki: Vec<u8>,
}

/// Make an ML-DSA-87 key pair from the system's random source: 32 random bytes
/// are the whole private key, and the TLS stack that will sign with it derives
/// the public half.
pub(super) fn make() -> Result<Made, String> {
    let unmade = || "this box could not make a key".to_owned();
    let mut seed = [0u8; 32];
    SystemRandom::new().fill(&mut seed).map_err(|_| unmade())?;
    let pkcs8 = [SEED_HEAD.as_slice(), &seed].concat();
    let private = pem(PRIVATE, &pkcs8);
    let spki = any_supported_type(&PrivateKeyDer::Pkcs8(pkcs8.into()))
        .ok()
        .and_then(|signer| Some(signer.public_key()?.to_vec()))
        .ok_or_else(unmade)?;
    Ok(Made { private, spki })
}

/// **The confirmation word**: SHA-256 over the device's public key (DER
/// `SubjectPublicKeyInfo`) followed by the CA certificate (DER), its first
/// thirty bits read five at a time, most significant first, each an index
/// into [`WORD`]. The server computes the same from what it signed and what
/// it holds; an impostor between the two cannot make them agree.
pub(super) fn word(spki: &[u8], ca: &[u8]) -> String {
    let digest = ring::digest::digest(&ring::digest::SHA256, &[spki, ca].concat());
    let head = digest.as_ref().iter().take(4);
    let bits = head.fold(0_usize, |bits, byte| (bits << 8) | usize::from(*byte));
    let symbol = |at: usize| WORD.chars().nth((bits >> (27 - 5 * at)) & 31);
    (0..SYMBOLS).filter_map(symbol).collect()
}

/// `der` as one PEM block under `label`.
pub(super) fn pem(label: &str, der: &[u8]) -> String {
    let symbols: Vec<char> = base64(der).chars().collect();
    let lines: Vec<String> = symbols
        .chunks(COLUMNS)
        .map(|l| l.iter().collect())
        .collect();
    format!(
        "-----BEGIN {label}-----\n{}\n-----END {label}-----\n",
        lines.join("\n")
    )
}

/// Base64, padded.
fn base64(bytes: &[u8]) -> String {
    let mut said = String::new();
    for group in bytes.chunks(3) {
        let short = 3 - group.len();
        let held = group
            .iter()
            .fold(0_usize, |held, byte| (held << 8) | usize::from(*byte));
        let bits = held << (8 * short);
        let symbol = |at: usize| BASE64.chars().nth((bits >> (18 - 6 * at)) & 63);
        said.extend((0..4 - short).filter_map(symbol));
        said.push_str(&"=".repeat(short));
    }
    said
}

#[cfg(test)]
mod tests;
