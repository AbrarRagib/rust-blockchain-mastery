//! # Hashing
//!
//! Every blockchain is glued together by a *cryptographic hash function*.
//! A hash function takes an arbitrary amount of bytes in and returns a
//! fixed-size fingerprint out (32 bytes / 256 bits for SHA-256).
//!
//! The three properties we rely on:
//!
//! 1. **Deterministic** — same input always gives the same output.
//! 2. **Pre-image resistant** — given a hash, you cannot feasibly find the input.
//! 3. **Collision resistant** — you cannot feasibly find two inputs with the
//!    same hash.
//!
//! Because of these properties, a hash acts as a tamper-evident seal: change
//! one bit of a block and its hash changes completely (the "avalanche effect").

use sha2::{Digest, Sha256};

/// A 32-byte SHA-256 digest.
///
/// We wrap the raw `[u8; 32]` in a type alias so the intent is obvious wherever
/// a hash is expected, and so we could later swap the underlying representation.
pub type Hash = [u8; 32];

/// Compute the SHA-256 hash of `data`.
///
/// # Example
/// ```
/// use blockchain::hashing::sha256;
/// let h = sha256(b"hello");
/// assert_eq!(h.len(), 32); // always 32 bytes, no matter the input size
/// ```
pub fn sha256(data: &[u8]) -> Hash {
    // `Sha256::new()` creates a fresh hasher state.
    let mut hasher = Sha256::new();
    // `update` feeds bytes in. It can be called many times to stream data.
    hasher.update(data);
    // `finalize` consumes the hasher and returns a GenericArray of 32 bytes.
    let result = hasher.finalize();
    // Convert the GenericArray into a plain `[u8; 32]`.
    // `.into()` works because the sizes match at compile time.
    result.into()
}

/// Double SHA-256: `sha256(sha256(data))`.
///
/// Bitcoin hashes almost everything twice. The historical reason was extra
/// safety against length-extension attacks; we expose it so learners can see
/// the exact construction Bitcoin uses for block and transaction IDs.
pub fn sha256d(data: &[u8]) -> Hash {
    sha256(&sha256(data))
}

/// Render a hash as a lowercase hex string (64 characters).
///
/// This is purely for display/logging. Hashes are compared as bytes, never as
/// strings, but humans read them as hex.
pub fn to_hex(hash: &Hash) -> String {
    hex::encode(hash)
}

/// Parse a 64-character hex string back into a `Hash`.
///
/// Returns `Err` if the string is not valid hex or not exactly 32 bytes.
pub fn from_hex(s: &str) -> Result<Hash, String> {
    // `hex::decode` yields a `Vec<u8>`; map its error into a readable String.
    let bytes = hex::decode(s).map_err(|e| format!("invalid hex: {e}"))?;
    // `try_into` converts `Vec<u8>` into `[u8; 32]`, failing if the length wrong.
    bytes
        .try_into()
        .map_err(|v: Vec<u8>| format!("expected 32 bytes, got {}", v.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_answer_test() {
        // The SHA-256 of the empty string is a well-known constant. If our
        // wiring is correct, we must reproduce it exactly.
        let h = sha256(b"");
        assert_eq!(
            to_hex(&h),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn avalanche_effect() {
        // Flipping a single character must change the hash drastically.
        let a = sha256(b"blockchain");
        let b = sha256(b"blockchaiN");
        assert_ne!(a, b);
    }

    #[test]
    fn hex_roundtrip() {
        let h = sha256(b"roundtrip");
        let s = to_hex(&h);
        assert_eq!(from_hex(&s).unwrap(), h);
    }

    #[test]
    fn double_hash_differs_from_single() {
        assert_ne!(sha256(b"x"), sha256d(b"x"));
    }
}
