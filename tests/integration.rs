//! End-to-end integration tests that drive the library exactly as an external
//! user would (only through its public API). Unit tests live inside each module;
//! these verify the pieces work *together*.

use blockchain::blockchain::{Blockchain, ChainError, MINING_REWARD};
use blockchain::transaction::Transaction;
use blockchain::wallet::Wallet;

/// A multi-party scenario: three wallets, several transfers, integrity checks.
#[test]
fn multi_party_ledger_stays_consistent() {
    let mut chain = Blockchain::new(8);
    let alice = Wallet::new();
    let bob = Wallet::new();
    let carol = Wallet::new();

    // Round 1: Alice mines (earns 50).
    chain.mine_pending(&alice.address(), 100).unwrap();
    assert_eq!(chain.balance_of(&alice.address()), 50);

    // Round 2: Alice pays Bob 20 and Bob pays Carol nothing yet; Bob mines.
    chain
        .add_transaction(Transaction::new_signed(&alice, &bob.address(), 20, 0))
        .unwrap();
    chain.mine_pending(&bob.address(), 110).unwrap();
    assert_eq!(chain.balance_of(&alice.address()), 30);
    assert_eq!(chain.balance_of(&bob.address()), 50 + 20);

    // Round 3: Bob pays Carol 25; Carol mines.
    chain
        .add_transaction(Transaction::new_signed(&bob, &carol.address(), 25, 0))
        .unwrap();
    chain.mine_pending(&carol.address(), 120).unwrap();

    assert_eq!(chain.balance_of(&bob.address()), 70 - 25);
    assert_eq!(chain.balance_of(&carol.address()), 50 + 25);

    // The total money in existence must equal 3 block rewards (nothing minted
    // or destroyed by transfers).
    let total: u64 = chain.balances().values().sum();
    assert_eq!(total, 3 * MINING_REWARD);

    assert!(chain.is_valid_chain());
}

/// A double-spend attempt within one block must be rejected.
#[test]
fn double_spend_in_one_block_is_rejected() {
    let mut chain = Blockchain::new(8);
    let alice = Wallet::new();
    let bob = Wallet::new();
    let carol = Wallet::new();

    chain.mine_pending(&alice.address(), 100).unwrap(); // Alice has 50

    // Alice tries to spend the same 40 twice with two different nonces.
    chain
        .add_transaction(Transaction::new_signed(&alice, &bob.address(), 40, 0))
        .unwrap();
    chain
        .add_transaction(Transaction::new_signed(&alice, &carol.address(), 40, 1))
        .unwrap();

    // Mining must fail: the second spend exceeds Alice's remaining balance.
    let result = chain.mine_pending(&bob.address(), 110);
    assert!(matches!(result, Err(ChainError::InsufficientBalance { .. })));
}

/// Rewriting a confirmed block must break full-chain validation.
#[test]
fn history_is_immutable() {
    let mut chain = Blockchain::new(8);
    let miner = Wallet::new();
    for t in 0..3 {
        chain.mine_pending(&miner.address(), 100 + t).unwrap();
    }
    assert!(chain.is_valid_chain());

    // Tamper with block #2's coinbase amount.
    chain.blocks[2].transactions[0].amount = 1_000_000;
    assert!(!chain.is_valid_chain());
}
