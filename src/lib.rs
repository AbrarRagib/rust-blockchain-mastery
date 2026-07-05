//! # rust-blockchain-mastery
//!
//! A from-scratch blockchain, built module by module for learning. Each module
//! maps to a chapter in the course under `book/`:
//!
//! | Module        | Chapter                         | What it teaches                  |
//! |---------------|---------------------------------|----------------------------------|
//! | [`hashing`]   | 03 – Hashing                    | SHA-256, tamper evidence         |
//! | [`merkle`]    | 04 – Merkle Tree                | inclusion proofs                 |
//! | [`wallet`]    | 10, 12 – Wallets & Signatures   | secp256k1 keys, ECDSA            |
//! | [`transaction`]| 11 – Transactions              | signed transfers                 |
//! | [`block`]     | 05, 07 – Block & Proof of Work  | headers, mining                  |
//! | [`blockchain`]| 06, 13, 15 – Chain, Mining, Consensus | validation, balances     |
//!
//! ## Quick tour
//!
//! ```
//! use blockchain::blockchain::Blockchain;
//! use blockchain::wallet::Wallet;
//! use blockchain::transaction::Transaction;
//!
//! // Start a chain with a low difficulty so the example runs instantly.
//! let mut chain = Blockchain::new(8);
//! let alice = Wallet::new();
//! let bob = Wallet::new();
//!
//! // Alice mines a block and earns the reward.
//! chain.mine_pending(&alice.address(), 10).unwrap();
//!
//! // Alice pays Bob 20 coins.
//! let tx = Transaction::new_signed(&alice, &bob.address(), 20, 0);
//! chain.add_transaction(tx).unwrap();
//! chain.mine_pending(&bob.address(), 20).unwrap();
//!
//! assert_eq!(chain.balance_of(&alice.address()), 30);
//! assert_eq!(chain.balance_of(&bob.address()), 70);
//! ```

// Re-export every teaching module so users can `use blockchain::hashing::…`.
pub mod block;
pub mod blockchain;
pub mod hashing;
pub mod merkle;
pub mod transaction;
pub mod wallet;
