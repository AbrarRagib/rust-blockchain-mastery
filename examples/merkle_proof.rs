//! Run with: `cargo run --example merkle_proof`
//!
//! Builds a Merkle tree over a handful of "transactions", then proves that one
//! specific transaction is included — using only O(log n) sibling hashes.

use blockchain::hashing::to_hex;
use blockchain::merkle::{hash_leaf, merkle_proof, merkle_root, verify_proof};

fn main() {
    // Pretend these strings are serialized transactions.
    let txs = ["alice->bob:10", "bob->carol:5", "carol->dave:2", "dave->eve:1"];

    // Hash each transaction into a leaf.
    let leaves: Vec<_> = txs.iter().map(|t| hash_leaf(t.as_bytes())).collect();
    let root = merkle_root(&leaves);
    println!("Merkle root: {}\n", to_hex(&root));

    // Prove that transaction #1 ("bob->carol:5") is in the tree.
    let index = 1;
    let proof = merkle_proof(&leaves, index).expect("index in range");

    println!("Proving inclusion of tx[{index}] = \"{}\"", txs[index]);
    println!("Proof length: {} sibling hashes", proof.len());
    for (i, step) in proof.iter().enumerate() {
        let side = if step.sibling_is_left { "left " } else { "right" };
        println!("  step {i}: sibling on {side} = {}", to_hex(&step.sibling));
    }

    let ok = verify_proof(leaves[index], &proof, root);
    println!("\nVerification result: {}", if ok { "VALID ✅" } else { "INVALID ❌" });
}
