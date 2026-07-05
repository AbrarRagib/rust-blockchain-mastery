//! # `rbm` — the demo command-line interface
//!
//! A tiny CLI that drives the library so you can *watch* a blockchain being
//! built. It is intentionally simple: no persistence, no networking — those are
//! later chapters. Run `cargo run -- demo` for a full walkthrough.

use blockchain::blockchain::Blockchain;
use blockchain::transaction::Transaction;
use blockchain::wallet::Wallet;
use std::time::{SystemTime, UNIX_EPOCH};

/// Current UNIX time in seconds, used as block timestamps.
fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before 1970")
        .as_secs() as i64
}

fn main() {
    // `std::env::args` yields the program name first, then the arguments.
    let command = std::env::args().nth(1).unwrap_or_else(|| "demo".to_string());

    match command.as_str() {
        "demo" => run_demo(),
        "wallet" => run_wallet(),
        _ => {
            eprintln!("Unknown command: {command}");
            eprintln!("Usage: rbm [demo|wallet]");
            std::process::exit(1);
        }
    }
}

/// Generate and print one fresh wallet.
fn run_wallet() {
    let w = Wallet::new();
    println!("New wallet");
    println!("  address    : {}", w.address());
    println!("  public key : {}", w.public_key_hex());
    println!("  PRIVATE key : {}  (keep secret!)", w.private_key_hex());
}

/// Build a small chain end to end and print each step.
fn run_demo() {
    // Difficulty 12 bits mines in well under a second on any machine.
    let difficulty = 12;
    let mut chain = Blockchain::new(difficulty);
    println!("Genesis block mined: {}", chain.tip().hash_hex());

    let alice = Wallet::new();
    let bob = Wallet::new();
    println!("\nAlice: {}", alice.address());
    println!("Bob:   {}", bob.address());

    // 1. Alice mines block #1 and earns the reward.
    println!("\n[1] Alice mines an empty block for the reward…");
    let b1 = chain.mine_pending(&alice.address(), now()).unwrap();
    println!("    block #{} hash {}", b1.header.index, b1.hash_hex());
    println!("    Alice balance: {}", chain.balance_of(&alice.address()));

    // 2. Alice pays Bob 30 coins; Bob mines it in.
    println!("\n[2] Alice sends 30 to Bob…");
    let tx = Transaction::new_signed(&alice, &bob.address(), 30, 0);
    println!("    tx id: {}", tx.id_hex());
    chain.add_transaction(tx).unwrap();
    let b2 = chain.mine_pending(&bob.address(), now()).unwrap();
    println!("    Bob mined block #{} ({} txs)", b2.header.index, b2.transactions.len());

    // 3. Final balances and integrity check.
    println!("\n[3] Final state");
    println!("    Alice: {}", chain.balance_of(&alice.address()));
    println!("    Bob:   {}", chain.balance_of(&bob.address()));
    println!("    height: {}", chain.height());
    println!(
        "    chain valid: {}",
        if chain.is_valid_chain() { "YES" } else { "NO" }
    );
}
