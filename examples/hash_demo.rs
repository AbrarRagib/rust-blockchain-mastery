//! Run with: `cargo run --example hash_demo`
//!
//! Demonstrates the avalanche effect: a one-character change produces a
//! completely different SHA-256 hash.

use blockchain::hashing::{sha256, to_hex};

fn main() {
    let inputs = ["blockchain", "Blockchain", "blockchain."];

    println!("SHA-256 avalanche demo\n");
    for input in inputs {
        // `as_bytes` turns the &str into the &[u8] the hasher expects.
        let hash = sha256(input.as_bytes());
        println!("{:>13} -> {}", format!("\"{input}\""), to_hex(&hash));
    }

    println!("\nNotice how tiny input changes scramble the entire output.");
}
