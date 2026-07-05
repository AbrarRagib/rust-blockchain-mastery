//! # Block
//!
//! A block bundles a batch of transactions plus a small **header**. The header
//! is what actually gets hashed and mined. It contains:
//!
//! * `index`      — the block's height in the chain (genesis = 0),
//! * `timestamp`  — when it was mined,
//! * `prev_hash`  — the hash of the previous block's header (the "chain" link),
//! * `merkle_root`— a commitment to all transactions in the block,
//! * `difficulty` — how many leading zero *bits* the block hash must have,
//! * `nonce`      — the number miners vary to search for a valid hash.
//!
//! Because `prev_hash` is part of the header, rewriting an old block forces you
//! to redo the proof-of-work for it *and every block after it*. That is what
//! makes history expensive to change.

use crate::hashing::{sha256d, to_hex, Hash};
use crate::merkle::{hash_leaf, merkle_root};
use crate::transaction::Transaction;
use serde::{Deserialize, Serialize};

/// The mined part of a block. Kept separate from the transaction list so we can
/// hash exactly these fields.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BlockHeader {
    pub index: u64,
    pub timestamp: i64,
    pub prev_hash: String,
    pub merkle_root: String,
    pub difficulty: u32,
    pub nonce: u64,
}

/// A full block: header + the transactions it commits to.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Block {
    pub header: BlockHeader,
    pub transactions: Vec<Transaction>,
}

impl Block {
    /// Assemble an *unmined* block. The nonce starts at 0 and the merkle root
    /// is computed from the given transactions.
    pub fn new(
        index: u64,
        prev_hash: String,
        transactions: Vec<Transaction>,
        difficulty: u32,
        timestamp: i64,
    ) -> Self {
        let root = compute_merkle_root(&transactions);
        Block {
            header: BlockHeader {
                index,
                timestamp,
                prev_hash,
                merkle_root: to_hex(&root),
                difficulty,
                nonce: 0,
            },
            transactions,
        }
    }

    /// Hash the header deterministically.
    ///
    /// We serialize the header to canonical JSON and double-SHA-256 it. Serde
    /// guarantees a stable field order for a given struct, so the same header
    /// always yields the same hash.
    pub fn hash(&self) -> Hash {
        let encoded = serde_json::to_vec(&self.header)
            .expect("header serialization cannot fail");
        sha256d(&encoded)
    }

    /// The block hash as hex.
    pub fn hash_hex(&self) -> String {
        to_hex(&self.hash())
    }

    /// Does this block's hash satisfy its difficulty target?
    ///
    /// We treat `difficulty` as the number of leading zero *bits* required.
    pub fn meets_difficulty(&self) -> bool {
        has_leading_zero_bits(&self.hash(), self.header.difficulty)
    }

    /// Mine the block: increment the nonce until the hash meets difficulty.
    ///
    /// This is the raw proof-of-work loop. On real networks the difficulty is
    /// far higher and mining is distributed across the world.
    pub fn mine(&mut self) {
        while !self.meets_difficulty() {
            // `wrapping_add` avoids a panic if we ever exhausted u64 (we won't
            // at teaching difficulties, but it documents intent).
            self.header.nonce = self.header.nonce.wrapping_add(1);
        }
    }

    /// Recompute the merkle root from the current transactions and compare it to
    /// the value stored in the header. Detects transaction tampering.
    pub fn merkle_root_matches(&self) -> bool {
        to_hex(&compute_merkle_root(&self.transactions)) == self.header.merkle_root
    }
}

/// Compute the merkle root over a transaction list, hashing each transaction id.
pub fn compute_merkle_root(transactions: &[Transaction]) -> Hash {
    let leaves: Vec<Hash> = transactions
        .iter()
        // Each leaf is the double-hash of the transaction's id bytes.
        .map(|tx| hash_leaf(&tx.id()))
        .collect();
    merkle_root(&leaves)
}

/// Check that the first `bits` bits of `hash` are all zero.
///
/// Working at *bit* granularity (rather than whole hex zeros) gives smooth,
/// fine-grained difficulty control, which we need for difficulty adjustment.
pub fn has_leading_zero_bits(hash: &Hash, bits: u32) -> bool {
    let full_bytes = (bits / 8) as usize; // whole zero bytes required
    let remaining = bits % 8; // leftover bits in the next byte

    // Every full byte must be exactly zero.
    for &byte in hash.iter().take(full_bytes) {
        if byte != 0 {
            return false;
        }
    }

    // The partial byte must have its top `remaining` bits zero.
    if remaining > 0 {
        if full_bytes >= hash.len() {
            return false;
        }
        // e.g. remaining=3 -> mask 0b1110_0000. Those bits must be zero.
        let mask = 0xFFu8 << (8 - remaining);
        if hash[full_bytes] & mask != 0 {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leading_zero_bits_logic() {
        let mut h = [0u8; 32];
        // All zero -> satisfies any small requirement.
        assert!(has_leading_zero_bits(&h, 16));
        // Set the very first bit; now zero-bit count is 0.
        h[0] = 0b1000_0000;
        assert!(!has_leading_zero_bits(&h, 1));
        // 0b0000_1111 has 4 leading zero bits.
        h[0] = 0b0000_1111;
        assert!(has_leading_zero_bits(&h, 4));
        assert!(!has_leading_zero_bits(&h, 5));
    }

    #[test]
    fn mining_produces_valid_hash() {
        // Low difficulty so the test is fast.
        let mut block = Block::new(1, "0".repeat(64), vec![], 12, 0);
        assert!(!block.meets_difficulty() || block.header.nonce == 0);
        block.mine();
        assert!(block.meets_difficulty());
    }

    #[test]
    fn tampering_transactions_breaks_merkle_root() {
        let tx = Transaction::coinbase("0xminer", 50, 1);
        let mut block = Block::new(1, "0".repeat(64), vec![tx], 8, 0);
        assert!(block.merkle_root_matches());
        // Inject an extra transaction without updating the header root.
        block
            .transactions
            .push(Transaction::coinbase("0xattacker", 999, 1));
        assert!(!block.merkle_root_matches());
    }
}
