//! # Transactions
//!
//! A transaction is a signed instruction to move value from one address to
//! another. Our model is a simple **account model** (like Ethereum): each
//! transaction names a `from`, a `to`, an `amount`, and a `nonce`.
//!
//! The critical rule: a transaction is only valid if it carries a signature
//! that (a) verifies against the sender's public key, and (b) the sender's
//! public key hashes to the `from` address. Together these prove the sender
//! authorized this exact transfer and nobody tampered with the fields.

use crate::hashing::{sha256d, to_hex, Hash};
use crate::wallet::{address_from_public_key, verify_signature, Wallet};
use serde::{Deserialize, Serialize};

/// A value transfer. `#[derive(Serialize, Deserialize)]` lets serde turn this
/// into JSON and back, which we use both for hashing and for the network.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Transaction {
    /// Sender address (`0x…`). For the coinbase reward this is `"COINBASE"`.
    pub from: String,
    /// Recipient address (`0x…`).
    pub to: String,
    /// Amount to transfer, in the smallest unit.
    pub amount: u64,
    /// Per-sender counter that prevents replaying the same transaction twice.
    pub nonce: u64,
    /// Sender's compressed public key (hex). Empty for coinbase.
    pub public_key: String,
    /// ECDSA signature over the canonical bytes (hex). Empty for coinbase.
    pub signature: String,
}

impl Transaction {
    /// Build the *canonical, unsigned* byte representation used for signing and
    /// hashing.
    ///
    /// Signature and public key are deliberately excluded: you cannot sign over
    /// your own signature, and the signed content must be identical on the
    /// signer and verifier sides.
    fn signing_bytes(&self) -> Vec<u8> {
        // A plain, fixed-order string keeps the encoding canonical and easy to
        // reason about. Real chains use a strict binary format.
        format!("{}:{}:{}:{}", self.from, self.to, self.amount, self.nonce).into_bytes()
    }

    /// The transaction id (hash). Includes the signature so the id changes if
    /// anything about the tx changes.
    pub fn id(&self) -> Hash {
        let mut buf = self.signing_bytes();
        buf.extend_from_slice(self.signature.as_bytes());
        sha256d(&buf)
    }

    /// Convenience: the transaction id as a hex string.
    pub fn id_hex(&self) -> String {
        to_hex(&self.id())
    }

    /// Create and sign a normal transfer using the sender's `wallet`.
    pub fn new_signed(wallet: &Wallet, to: &str, amount: u64, nonce: u64) -> Self {
        // Start with an unsigned transaction whose `from` is the wallet address.
        let mut tx = Transaction {
            from: wallet.address(),
            to: to.to_string(),
            amount,
            nonce,
            public_key: wallet.public_key_hex(),
            signature: String::new(),
        };
        // Sign the canonical bytes and attach the signature.
        tx.signature = wallet.sign(&tx.signing_bytes());
        tx
    }

    /// Create a coinbase transaction: the block reward paid to the miner.
    ///
    /// Coinbase transactions are minted by the protocol, not signed by a user,
    /// so they carry the special sender `"COINBASE"` and no signature.
    pub fn coinbase(to: &str, reward: u64, height: u64) -> Self {
        Transaction {
            from: "COINBASE".to_string(),
            to: to.to_string(),
            amount: reward,
            // Use the block height as the nonce so each coinbase id is unique.
            nonce: height,
            public_key: String::new(),
            signature: String::new(),
        }
    }

    /// Is this the protocol-minted block reward?
    pub fn is_coinbase(&self) -> bool {
        self.from == "COINBASE"
    }

    /// Fully validate a transaction in isolation (not against balances).
    ///
    /// Checks performed:
    /// * coinbase transactions are accepted as-is (they have no signature);
    /// * the signature verifies against the attached public key;
    /// * the public key actually hashes to the claimed `from` address.
    pub fn is_valid(&self) -> bool {
        if self.is_coinbase() {
            // A coinbase must not carry a signature or public key.
            return self.signature.is_empty() && self.public_key.is_empty();
        }

        // 1. The signature must verify over the canonical bytes.
        let sig_ok = matches!(
            verify_signature(&self.public_key, &self.signing_bytes(), &self.signature),
            Ok(true)
        );
        if !sig_ok {
            return false;
        }

        // 2. The public key must correspond to the `from` address. Without this
        //    check, an attacker could sign with their own key but claim to be
        //    someone else.
        match address_from_public_key(&self.public_key) {
            Ok(addr) => addr == self.from,
            Err(_) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_transaction_is_valid() {
        let alice = Wallet::new();
        let tx = Transaction::new_signed(&alice, "0xbob", 50, 0);
        assert!(tx.is_valid());
    }

    #[test]
    fn tampering_with_amount_invalidates() {
        let alice = Wallet::new();
        let mut tx = Transaction::new_signed(&alice, "0xbob", 50, 0);
        // Attacker bumps the amount after signing.
        tx.amount = 5_000;
        assert!(!tx.is_valid());
    }

    #[test]
    fn spoofed_from_address_is_rejected() {
        let alice = Wallet::new();
        let mut tx = Transaction::new_signed(&alice, "0xbob", 50, 0);
        // Attacker keeps a valid signature but claims to be someone else.
        tx.from = "0xdeadbeef".to_string();
        assert!(!tx.is_valid());
    }

    #[test]
    fn coinbase_is_valid_without_signature() {
        let tx = Transaction::coinbase("0xminer", 50, 1);
        assert!(tx.is_valid());
        assert!(tx.is_coinbase());
    }

    #[test]
    fn id_changes_when_fields_change() {
        let alice = Wallet::new();
        let tx1 = Transaction::new_signed(&alice, "0xbob", 10, 0);
        let tx2 = Transaction::new_signed(&alice, "0xbob", 11, 0);
        assert_ne!(tx1.id(), tx2.id());
    }
}
