# Mini Projects

Progressive, self-contained projects. Each reuses the `blockchain` library so you focus on the new idea, not boilerplate. Difficulty rises top to bottom.

| # | Project | You will practise | Uses |
|---|---------|-------------------|------|
| 1 | **File integrity checker** | hashing, CLI args, file IO | `hashing` |
| 2 | **Merkle proof tool** | inclusion proofs | `merkle` |
| 3 | **Wallet generator** | key generation, signing | `wallet` |
| 4 | **Standalone miner** | proof-of-work loop | `block` |
| 5 | **Chain explorer** | iterating blocks, balances | `blockchain` |
| 6 | **Blockchain REST API** *(stretch)* | axum/HTTP, serialization | `blockchain`, `serde_json` |
| 7 | **Blockchain CLI** | the `rbm` binary (already built) | all |
| 8 | **P2P sync** *(stretch)* | tokio, TCP, longest-chain rule | all |

## How to add a project

Create a new binary under `projects/`, for example `projects/miner/`, with its own `Cargo.toml` that depends on this crate via a path dependency:

```toml
[dependencies]
blockchain = { path = "../.." }
```

Then run it with `cargo run` from that folder. See the mini-project sections in [Chapter 3](../book/chapter-03-hashing/) for a complete worked example (the file integrity checker).
