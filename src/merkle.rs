//! # Merkle Tree
//!
//! A block can contain thousands of transactions. We need one short value that
//! commits to *all* of them, so that changing any single transaction changes
//! that value. A naive approach — hashing the concatenation of everything —
//! works, but a **Merkle tree** does something more powerful: it lets you prove
//! that one transaction is included using only `log2(n)` hashes, without
//! revealing the others.
//!
//! ## Construction
//!
//! ```text
//!            Root = H(H12 || H34)
//!           /                    \
//!     H12 = H(H1||H2)      H34 = H(H3||H4)
//!      /        \             /        \
//!    H1=H(tx1) H2=H(tx2)   H3=H(tx3) H4=H(tx4)
//! ```
//!
//! If the number of leaves is odd, we duplicate the last leaf (the classic
//! Bitcoin rule) so every level has an even count.

use crate::hashing::{sha256d, Hash};

/// Build the Merkle root for a slice of already-hashed leaves.
///
/// * Empty input returns the all-zero hash (a reasonable sentinel for an empty
///   block).
/// * A single leaf returns that leaf unchanged.
pub fn merkle_root(leaves: &[Hash]) -> Hash {
    if leaves.is_empty() {
        return [0u8; 32];
    }

    // `current` holds the hashes at the level we are currently combining.
    // We start at the leaf level and walk upward until one hash remains.
    let mut current: Vec<Hash> = leaves.to_vec();

    while current.len() > 1 {
        // If odd, duplicate the final element so pairs are always complete.
        if current.len() % 2 == 1 {
            let last = *current.last().unwrap(); // safe: len >= 1 here
            current.push(last);
        }

        // Combine adjacent pairs into the parent level.
        // `chunks(2)` yields non-overlapping windows of length 2.
        let mut next = Vec::with_capacity(current.len() / 2);
        for pair in current.chunks(2) {
            // Concatenate the two child hashes (64 bytes) then hash them.
            let mut buf = Vec::with_capacity(64);
            buf.extend_from_slice(&pair[0]);
            buf.extend_from_slice(&pair[1]);
            next.push(sha256d(&buf));
        }
        current = next;
    }

    // Exactly one hash remains: the root.
    current[0]
}

/// Hash a raw transaction blob into a leaf hash.
///
/// Separated out so callers use the *same* leaf-hashing rule the tree expects.
pub fn hash_leaf(data: &[u8]) -> Hash {
    sha256d(data)
}

/// One step in a Merkle proof: a sibling hash and which side it sits on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofStep {
    /// The sibling hash to combine with the running hash.
    pub sibling: Hash,
    /// `true` if the sibling is on the *left*, so we hash `sibling || running`.
    pub sibling_is_left: bool,
}

/// Produce a Merkle proof that the leaf at `index` is part of `leaves`.
///
/// Returns `None` if `index` is out of range. The proof is the list of sibling
/// hashes needed to recompute the root from the target leaf alone.
pub fn merkle_proof(leaves: &[Hash], index: usize) -> Option<Vec<ProofStep>> {
    if index >= leaves.len() {
        return None;
    }

    let mut proof = Vec::new();
    let mut idx = index;
    let mut level: Vec<Hash> = leaves.to_vec();

    while level.len() > 1 {
        if level.len() % 2 == 1 {
            let last = *level.last().unwrap();
            level.push(last);
        }

        // The sibling of position `idx` is the other element of its pair.
        let sibling_index = if idx % 2 == 0 { idx + 1 } else { idx - 1 };
        proof.push(ProofStep {
            sibling: level[sibling_index],
            // If our index is odd, the sibling is to our left.
            sibling_is_left: idx % 2 == 1,
        });

        // Build the parent level and move `idx` up to the parent position.
        let mut next = Vec::with_capacity(level.len() / 2);
        for pair in level.chunks(2) {
            let mut buf = Vec::with_capacity(64);
            buf.extend_from_slice(&pair[0]);
            buf.extend_from_slice(&pair[1]);
            next.push(sha256d(&buf));
        }
        idx /= 2;
        level = next;
    }

    Some(proof)
}

/// Verify a Merkle proof: does `leaf` + `proof` reconstruct `root`?
pub fn verify_proof(leaf: Hash, proof: &[ProofStep], root: Hash) -> bool {
    // Start from the leaf and fold each proof step into a running hash.
    let mut running = leaf;
    for step in proof {
        let mut buf = Vec::with_capacity(64);
        if step.sibling_is_left {
            buf.extend_from_slice(&step.sibling);
            buf.extend_from_slice(&running);
        } else {
            buf.extend_from_slice(&running);
            buf.extend_from_slice(&step.sibling);
        }
        running = sha256d(&buf);
    }
    running == root
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaves(n: usize) -> Vec<Hash> {
        (0..n)
            .map(|i| hash_leaf(format!("tx{i}").as_bytes()))
            .collect()
    }

    #[test]
    fn empty_root_is_zero() {
        assert_eq!(merkle_root(&[]), [0u8; 32]);
    }

    #[test]
    fn single_leaf_is_itself() {
        let l = leaves(1);
        assert_eq!(merkle_root(&l), l[0]);
    }

    #[test]
    fn root_is_stable() {
        // Same inputs must always give the same root.
        assert_eq!(merkle_root(&leaves(4)), merkle_root(&leaves(4)));
    }

    #[test]
    fn changing_a_leaf_changes_root() {
        let mut l = leaves(4);
        let original = merkle_root(&l);
        l[2] = hash_leaf(b"tampered");
        assert_ne!(merkle_root(&l), original);
    }

    #[test]
    fn proofs_verify_for_every_leaf() {
        // Odd count exercises the duplicate-last-leaf branch.
        let l = leaves(5);
        let root = merkle_root(&l);
        for (i, leaf) in l.iter().enumerate() {
            let proof = merkle_proof(&l, i).expect("valid index");
            assert!(verify_proof(*leaf, &proof, root), "leaf {i} failed");
        }
    }

    #[test]
    fn forged_leaf_is_rejected() {
        let l = leaves(4);
        let root = merkle_root(&l);
        let proof = merkle_proof(&l, 0).unwrap();
        let forged = hash_leaf(b"not in tree");
        assert!(!verify_proof(forged, &proof, root));
    }
}
