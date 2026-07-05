# 📚 The Course

Welcome to **rust-blockchain-mastery**. This book takes you from *"what even is a hash?"* to *"I built a mining node."* Work through the chapters in order — each one builds on the last and maps to real, tested code in [`../src`](../src).

## How each chapter is structured

Every chapter follows the same template so you always know where to look:

1. **Theory** — the idea, explained from first principles. Why before how.
2. **Rust implementation** — the real, compiling code, line by line.
3. **Diagrams** — Mermaid flowcharts, sequence and state diagrams.
4. **Code explanation** — every syntax element demystified.
5. **Interview questions** — 20 questions with detailed answers.
6. **Common mistakes** — the traps and how to avoid them.
7. **Security notes** — what could go wrong in the real world.
8. **Performance** — cost, complexity, and trade-offs.
9. **Exercises** — practice problems (with hints).
10. **Mini project** — build something end to end.
11. **Further reading** — primary sources to go deeper.

## Chapter map

| # | Chapter | Backing code | Status |
|---|---------|--------------|--------|
| 01 | [Introduction](chapter-01-introduction/) | — | ✅ Full |
| 02 | [Cryptography](chapter-02-cryptography/) | `wallet.rs` | 🚧 Brief |
| 03 | [Hashing](chapter-03-hashing/) | `hashing.rs` | ✅ Full |
| 04 | [Merkle Tree](chapter-04-merkle-tree/) | `merkle.rs` | 🚧 Brief |
| 05 | [Block](chapter-05-block/) | `block.rs` | 🚧 Brief |
| 06 | [Blockchain](chapter-06-blockchain/) | `blockchain.rs` | 🚧 Brief |
| 07 | [Proof of Work](chapter-07-proof-of-work/) | `block.rs` | 🚧 Brief |
| 08 | [Proof of Stake](chapter-08-proof-of-stake/) | — | 🚧 Brief |
| 09 | [Networking](chapter-09-networking/) | — | 🚧 Brief |
| 10 | [Wallet](chapter-10-wallet/) | `wallet.rs` | 🚧 Brief |
| 11 | [Transactions](chapter-11-transactions/) | `transaction.rs` | 🚧 Brief |
| 12 | [Signatures](chapter-12-signatures/) | `wallet.rs` | 🚧 Brief |
| 13 | [Mining](chapter-13-mining/) | `blockchain.rs` | 🚧 Brief |
| 14 | [P2P](chapter-14-p2p/) | — | 🚧 Brief |
| 15 | [Consensus](chapter-15-consensus/) | `blockchain.rs` | 🚧 Brief |
| 16 | [Smart Contracts](chapter-16-smart-contracts/) | — | 🚧 Brief |
| 17 | [Security](chapter-17-security/) | — | 🚧 Brief |
| 18 | [Optimization](chapter-18-optimization/) | — | 🚧 Brief |
| 19 | [Testing](chapter-19-testing/) | `tests/` | 🚧 Brief |
| 20 | [Final Project](chapter-20-final-project/) | all | 🚧 Brief |

**Full** chapters are complete exemplars showing the target depth. **Brief** chapters contain a real chapter brief (objectives, prerequisites, key concepts, mapped code, and exercises) and are the natural next contributions — see [../CONTRIBUTING.md](../CONTRIBUTING.md).

## The mental model you are building

```mermaid
mindmap
  root((Blockchain))
    Cryptography
      Hashing
      Digital signatures
      Merkle trees
    Data structures
      Transactions
      Blocks
      The chain
    Consensus
      Proof of Work
      Proof of Stake
      BFT / Raft
    Networking
      P2P
      Mempool
      Sync
    Applications
      Wallets
      Smart contracts
      DeFi / NFT
```
