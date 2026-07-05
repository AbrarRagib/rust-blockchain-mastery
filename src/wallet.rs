//! # Wallet
//!
//! A wallet is not a place where coins live — it is a **key pair**. Ownership on
//! a blockchain means "I hold the private key that controls this address."
//!
//! We use **secp256k1**, the same elliptic curve as Bitcoin and Ethereum, and
//! **ECDSA** signatures. The flow:
//!
//! 1. Generate a random 32-byte *private key*.
//! 2. Derive the *public key* from it (one-way; you cannot go back).
//! 3. Derive a short *address* by hashing the public key.
//! 4. To spend, *sign* a message with the private key. Anyone can *verify* the
//!    signature using only the public key.

use crate::hashing::sha256;
use k256::ecdsa::signature::{Signer, Verifier};
use k256::ecdsa::{Signature, SigningKey, VerifyingKey};
use rand_core::OsRng;

/// A key pair plus its derived address.
///
/// The private key is the secret. In a real product it would be encrypted at
/// rest; here we keep it in memory for teaching clarity.
pub struct Wallet {
    signing_key: SigningKey,
    verifying_key: VerifyingKey,
}

impl Wallet {
    /// Create a brand-new wallet backed by operating-system randomness.
    ///
    /// `OsRng` pulls entropy from the OS CSPRNG — never use a predictable RNG
    /// for keys.
    pub fn new() -> Self {
        let signing_key = SigningKey::random(&mut OsRng);
        let verifying_key = *signing_key.verifying_key();
        Wallet {
            signing_key,
            verifying_key,
        }
    }

    /// Reconstruct a wallet from a 32-byte private key (hex).
    ///
    /// Useful for restoring a wallet or writing deterministic tests.
    pub fn from_private_hex(hex_key: &str) -> Result<Self, String> {
        let bytes = hex::decode(hex_key).map_err(|e| format!("bad hex: {e}"))?;
        let signing_key =
            SigningKey::from_slice(&bytes).map_err(|e| format!("bad key: {e}"))?;
        let verifying_key = *signing_key.verifying_key();
        Ok(Wallet {
            signing_key,
            verifying_key,
        })
    }

    /// Export the private key as hex. Handle with extreme care.
    pub fn private_key_hex(&self) -> String {
        hex::encode(self.signing_key.to_bytes())
    }

    /// Export the compressed public key (33 bytes) as hex.
    pub fn public_key_hex(&self) -> String {
        hex::encode(self.verifying_key.to_sec1_bytes())
    }

    /// The wallet address: `0x` + first 40 hex chars of `sha256(pubkey)`.
    ///
    /// Real chains use richer schemes (Base58Check, Keccak, bech32) but the
    /// principle is identical: an address is a short commitment to a public key.
    pub fn address(&self) -> String {
        let pubkey = self.verifying_key.to_sec1_bytes();
        let digest = sha256(&pubkey);
        format!("0x{}", &hex::encode(digest)[..40])
    }

    /// Sign a message and return the signature as hex (64-byte compact form).
    ///
    /// ECDSA in k256 hashes the message with SHA-256 internally, then signs the
    /// digest deterministically (RFC 6979), so no RNG is needed here.
    pub fn sign(&self, message: &[u8]) -> String {
        let signature: Signature = self.signing_key.sign(message);
        hex::encode(signature.to_bytes())
    }
}

// `Default` lets callers write `Wallet::default()`; it just makes a new wallet.
impl Default for Wallet {
    fn default() -> Self {
        Self::new()
    }
}

/// Verify a signature *without* needing the wallet — only the public key.
///
/// This is what every node does when validating a transaction: it checks that
/// the signature over the transaction was produced by the claimed public key.
pub fn verify_signature(
    public_key_hex: &str,
    message: &[u8],
    signature_hex: &str,
) -> Result<bool, String> {
    // Rebuild the public key from its compressed SEC1 bytes.
    let pub_bytes =
        hex::decode(public_key_hex).map_err(|e| format!("bad pubkey hex: {e}"))?;
    let verifying_key = VerifyingKey::from_sec1_bytes(&pub_bytes)
        .map_err(|e| format!("bad pubkey: {e}"))?;

    // Rebuild the signature from its 64-byte compact form.
    let sig_bytes =
        hex::decode(signature_hex).map_err(|e| format!("bad sig hex: {e}"))?;
    let signature = Signature::from_slice(&sig_bytes)
        .map_err(|e| format!("bad signature: {e}"))?;

    // `verify` returns Ok(()) on success, Err on mismatch.
    Ok(verifying_key.verify(message, &signature).is_ok())
}

/// Compute the address that corresponds to a given public key hex.
///
/// A validator uses this to check that a transaction's `from` address really is
/// controlled by the public key attached to the signature.
pub fn address_from_public_key(public_key_hex: &str) -> Result<String, String> {
    let pub_bytes =
        hex::decode(public_key_hex).map_err(|e| format!("bad pubkey hex: {e}"))?;
    // Validate that it really is a curve point before trusting it.
    VerifyingKey::from_sec1_bytes(&pub_bytes)
        .map_err(|e| format!("bad pubkey: {e}"))?;
    let digest = sha256(&pub_bytes);
    Ok(format!("0x{}", &hex::encode(digest)[..40]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_is_deterministic_from_key() {
        let key = "0000000000000000000000000000000000000000000000000000000000000001";
        let a = Wallet::from_private_hex(key).unwrap();
        let b = Wallet::from_private_hex(key).unwrap();
        assert_eq!(a.address(), b.address());
    }

    #[test]
    fn sign_and_verify_roundtrip() {
        let w = Wallet::new();
        let msg = b"send 10 coins to Alice";
        let sig = w.sign(msg);
        let ok = verify_signature(&w.public_key_hex(), msg, &sig).unwrap();
        assert!(ok);
    }

    #[test]
    fn tampered_message_fails_verification() {
        let w = Wallet::new();
        let sig = w.sign(b"send 10 coins to Alice");
        // Verify against a *different* message: must fail.
        let ok = verify_signature(&w.public_key_hex(), b"send 10 coins to Eve", &sig)
            .unwrap();
        assert!(!ok);
    }

    #[test]
    fn address_matches_derivation() {
        let w = Wallet::new();
        let derived = address_from_public_key(&w.public_key_hex()).unwrap();
        assert_eq!(w.address(), derived);
    }
}
