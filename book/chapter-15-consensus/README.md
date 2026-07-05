# Chapter 15 — Consensus

> **Chapter brief.** This chapter follows the standard course template. The exemplar chapters ([01](../chapter-01-introduction/) and [03](../chapter-03-hashing/)) show the full target depth; this brief gives you the objectives, key concepts, mapped code, and exercises so it can be studied now and expanded by contributors (see [../../CONTRIBUTING.md](../../CONTRIBUTING.md)).

## Why this chapter matters

Consensus is the heart of decentralization. Here you compare PoW, PoS, and classical BFT algorithms (PBFT, Raft, Paxos) and when each fits.

## Learning objectives

By the end you will be able to:

- Explain the core ideas of **Consensus** from first principles.
- Connect the theory to the working code in `src/blockchain.rs (validation rules); conceptual for BFT`.
- Reason about the security and performance trade-offs involved.
- Complete the exercises and extend the implementation.

## Key concepts

- Byzantine fault tolerance
- PBFT
- Raft and Paxos
- safety vs liveness
- the CAP theorem
- finality

## Backing code

`src/blockchain.rs (validation rules); conceptual for BFT`

Read the source alongside this chapter — it is heavily commented, every public function has a doc comment, and the tests run with `cargo test`.

## Chapter sections (standard template)

A full write-up includes, in order: **Theory → Rust implementation → Diagrams → Code explanation → Interview questions (20) → Common mistakes → Security notes → Performance → Exercises → Mini project → Further reading.**

## Exercises to start now

1. Read `src/blockchain.rs (validation rules); conceptual for BFT` and summarise in one paragraph what each public function does.
2. Run `cargo test` and identify which tests correspond to this chapter's concepts.
3. Pick one key concept above and draw a Mermaid diagram explaining it — then contribute it back.

---

⬅️ **Previous:** [Chapter 14](../chapter-14-p2p/) · ➡️ **Next:** [Chapter 16](../chapter-16-smart-contracts/)
