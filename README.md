<div align="center">

# 🦀 rust-blockchain-mastery

### The Complete Blockchain Guide in Rust — Beginner to Advanced with Real Projects

Learn how a blockchain *actually* works by building one from scratch in Rust — from a single SHA-256 hash all the way to a mining node with signed transactions, Merkle proofs, and proof-of-work.

[![CI](https://github.com/your-username/rust-blockchain-mastery/actions/workflows/ci.yml/badge.svg)](https://github.com/your-username/rust-blockchain-mastery/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen.svg)](CONTRIBUTING.md)
[![Made with Rust](https://img.shields.io/badge/made%20with-Rust-000000.svg?logo=rust)](https://www.rust-lang.org)

**Keywords:** blockchain · rust · learn blockchain · blockchain tutorial · rust blockchain · rust course · proof of work · cryptography · ECDSA · Merkle tree

</div>

---

## 📑 Table of Contents

- [Why this repo](#-why-this-repo)
- [What you will build](#-what-you-will-build)
- [Learning path](#-learning-path)
- [Features](#-features)
- [Requirements](#-requirements)
- [Installation](#-installation)
- [Quick start](#-quick-start)
- [Course timeline](#-course-timeline)
- [Projects](#-projects)
- [Examples](#-examples)
- [Folder structure](#-folder-structure)
- [Architecture](#-architecture)
- [Testing](#-testing)
- [Contributing](#-contributing)
- [FAQ](#-faq)
- [Community](#-community)
- [License](#-license)
- [Acknowledgements](#-acknowledgements)

---

## 🎯 Why this repo

Most blockchain tutorials do one of two things: they hand-wave the cryptography, or they drown you in an existing framework. This project does neither.

- **First principles.** Every concept is explained *why* before *how*.
- **Real, compiling code.** The [`src/`](src/) library is a working blockchain. `cargo test` passes; `cargo run -- demo` builds a chain in front of you.
- **University-depth theory** paired with **production-grade Rust** — the style of *The Rust Book* mixed with MIT lecture notes.
- **Every Rust line is commented.** No magic.

> If you have **zero** blockchain knowledge, start at [Chapter 1](book/chapter-01-introduction/). By the end you will have built your own chain.

---

## 🏗️ What you will build

A blockchain that supports:

| Capability | Where |
|---|---|
| SHA-256 hashing + double hashing | [`src/hashing.rs`](src/hashing.rs) |
| Merkle tree + inclusion proofs | [`src/merkle.rs`](src/merkle.rs) |
| secp256k1 wallets, addresses, ECDSA signing | [`src/wallet.rs`](src/wallet.rs) |
| Signed transactions + coinbase rewards | [`src/transaction.rs`](src/transaction.rs) |
| Block headers + proof-of-work mining | [`src/block.rs`](src/block.rs) |
| Chain validation, balances, mempool, difficulty adjustment | [`src/blockchain.rs`](src/blockchain.rs) |
| CLI demo (`rbm demo`, `rbm wallet`) | [`src/main.rs`](src/main.rs) |

---

## 🧭 Learning path

```mermaid
flowchart TD
    A[01 · Introduction] --> B[02 · Cryptography]
    B --> C[03 · Hashing]
    C --> D[04 · Merkle Tree]
    D --> E[05 · Block]
    E --> F[06 · Blockchain]
    F --> G[07 · Proof of Work]
    G --> H[08 · Proof of Stake]
    H --> I[09 · Networking]
    I --> J[10 · Wallet]
    J --> K[11 · Transactions]
    K --> L[12 · Signatures]
    L --> M[13 · Mining]
    M --> N[14 · P2P]
    N --> O[15 · Consensus]
    O --> P[16 · Smart Contracts]
    P --> Q[17 · Security]
    Q --> R[18 · Optimization]
    R --> S[19 · Testing]
    S --> T[20 · Final Project]
```

---

## ✨ Features

- ✅ 20-chapter guided course under [`book/`](book/)
- ✅ Working Rust library + CLI you can extend
- ✅ Mermaid diagrams, flowcharts, and sequence diagrams throughout
- ✅ Interview questions, common mistakes, and security notes per chapter
- ✅ Unit, integration, and property-style tests
- ✅ GitHub Actions CI (build, test, fmt, clippy)
- ✅ Beginner friendly — every syntax element is explained

---

## 🧰 Requirements

- **Rust 1.75+** (install via [rustup](https://rustup.rs))
- No C toolchain required — cryptography is pure Rust (`k256`, `sha2`)
- Works on Linux, macOS, and Windows

---

## 📦 Installation

```bash
# 1. Clone
git clone https://github.com/your-username/rust-blockchain-mastery.git
cd rust-blockchain-mastery

# 2. Build (fetches dependencies)
cargo build

# 3. Run the whole test suite
cargo test
```

---

## 🚀 Quick start

Run the built-in demo — it mines a genesis block, pays a reward, sends a signed transaction, and verifies the chain:

```bash
cargo run -- demo
```

Generate a fresh wallet:

```bash
cargo run -- wallet
```

Use the library in your own code:

```rust
use blockchain::blockchain::Blockchain;
use blockchain::wallet::Wallet;
use blockchain::transaction::Transaction;

let mut chain = Blockchain::new(12);      // 12 leading zero bits of difficulty
let alice = Wallet::new();
let bob = Wallet::new();

chain.mine_pending(&alice.address(), 0).unwrap();          // Alice earns 50
let tx = Transaction::new_signed(&alice, &bob.address(), 20, 0);
chain.add_transaction(tx).unwrap();
chain.mine_pending(&bob.address(), 10).unwrap();           // Bob mines it in

assert_eq!(chain.balance_of(&bob.address()), 70);          // 50 reward + 20
assert!(chain.is_valid_chain());
```

---

## 🗓️ Course timeline

A suggested pace for self-study. Adjust freely.

| Week | Chapters | Focus |
|---|---|---|
| 1 | 01–03 | Foundations, cryptography, hashing |
| 2 | 04–06 | Merkle trees, blocks, the chain |
| 3 | 07–09 | Proof of work, proof of stake, networking basics |
| 4 | 10–12 | Wallets, transactions, digital signatures |
| 5 | 13–15 | Mining, P2P, consensus |
| 6 | 16–18 | Smart contracts, security, optimization |
| 7 | 19–20 | Testing and the final project |

---

## 🛠️ Projects

Progressive mini-projects live under [`projects/`](projects/):

1. **Build SHA-256 usage** — hash files and verify integrity
2. **Merkle tree** — prove a transaction is in a block
3. **Wallet** — generate keys, sign, verify
4. **Miner** — search for a valid nonce
5. **Explorer** — print blocks and balances
6. **Blockchain API** — expose the chain over HTTP *(stretch)*
7. **Blockchain CLI** — the `rbm` binary in this repo
8. **P2P network** — sync chains between nodes *(stretch)*

---

## 💡 Examples

Runnable snippets live under [`examples/`](examples/) and are invoked with:

```bash
cargo run --example hash_demo
cargo run --example merkle_proof
```

---

## 🗂️ Folder structure

```
rust-blockchain-mastery/
├── src/                    # the working blockchain library + CLI
│   ├── hashing.rs
│   ├── merkle.rs
│   ├── wallet.rs
│   ├── transaction.rs
│   ├── block.rs
│   ├── blockchain.rs
│   ├── lib.rs
│   └── main.rs
├── tests/                  # integration tests
├── examples/               # small runnable examples
├── book/                   # the 20-chapter course
│   ├── chapter-01-introduction/
│   ├── ...
│   └── chapter-20-final-project/
├── projects/               # progressive mini-projects
├── interview/              # curated interview question bank
├── quizzes/                # MCQs + coding challenges
├── images/diagrams/        # exported diagrams
├── .github/                # CI, issue/PR templates, dependabot
├── README.md
├── LICENSE
├── CONTRIBUTING.md
├── CODE_OF_CONDUCT.md
├── SECURITY.md
├── CHANGELOG.md
├── ROADMAP.md
├── FAQ.md
└── RESOURCES.md
```

---

## 🧩 Architecture

```mermaid
flowchart LR
    W[Wallet<br/>secp256k1 keys] -->|signs| T[Transaction]
    T -->|enters| MP[Mempool]
    MP -->|selected| B[Block]
    CB[Coinbase reward] --> B
    B -->|leaves hashed into| MR[Merkle Root]
    MR --> H[Block Header]
    PH[Previous block hash] --> H
    H -->|proof-of-work| MINE{nonce s.t.<br/>hash &lt; target?}
    MINE -->|yes| CHAIN[(Blockchain)]
    CHAIN -->|prev_hash of next| PH
```

The lifecycle of a transaction:

```mermaid
sequenceDiagram
    participant U as User (Wallet)
    participant N as Node (Mempool)
    participant M as Miner
    participant C as Chain
    U->>U: sign(tx) with private key
    U->>N: submit signed tx
    N->>N: verify signature + address
    M->>N: pull pending txs
    M->>M: add coinbase, search nonce (PoW)
    M->>C: validate_block() then append
    C-->>U: balances updated, tx confirmed
```

---

## ✅ Testing

```bash
cargo test              # unit + integration + doc tests
cargo test --doc        # documentation examples only
cargo run -- demo       # visual end-to-end sanity check
```

The suite covers hashing known-answer vectors, Merkle proof soundness, signature forgery rejection, double-spend prevention, and history immutability.

---

## 🤝 Contributing

Contributions are very welcome — new chapters, exercises, diagrams, translations, and code improvements. Read [CONTRIBUTING.md](CONTRIBUTING.md) and our [Code of Conduct](CODE_OF_CONDUCT.md) first.

Good first issues: add an example, write quiz questions for a chapter, or improve a diagram.

---

## ❓ FAQ

**Do I need to know Rust first?**
No. Every syntax element is explained as it appears. Prior programming experience helps.

**Is this production software?**
No — it is a *teaching* implementation. It is deliberately simple and clearly commented. See [SECURITY.md](SECURITY.md) for what is and isn't hardened.

More answers in [FAQ.md](FAQ.md).

---

## 🌍 Community

- Open an [issue](https://github.com/your-username/rust-blockchain-mastery/issues) for bugs or ideas
- Start a [discussion](https://github.com/your-username/rust-blockchain-mastery/discussions) for questions
- Star ⭐ the repo if it helps you learn

---

## 📄 License

Licensed under the [MIT License](LICENSE). Use it, fork it, teach with it.

---

## 🙏 Acknowledgements

Inspired by *The Rust Programming Language* book, the Bitcoin and Ethereum whitepapers, and countless open-source cryptography crates — especially [`sha2`](https://crates.io/crates/sha2) and [`k256`](https://crates.io/crates/k256).
