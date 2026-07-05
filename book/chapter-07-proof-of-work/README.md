# Chapter 07 — Proof of Work

> **Chapter brief.** This chapter follows the standard course template. The exemplar chapters ([01](../chapter-01-introduction/) and [03](../chapter-03-hashing/)) show the full target depth; this brief gives you the objectives, key concepts, mapped code, and exercises so it can be studied now and expanded by contributors (see [../../CONTRIBUTING.md](../../CONTRIBUTING.md)).

## Why this chapter matters

Proof-of-work is how an open network throttles block creation and makes rewriting history expensive. You will implement the nonce search and bit-level difficulty.

## Learning objectives

By the end you will be able to:

- Explain the core ideas of **Proof of Work** from first principles.
- Connect the theory to the working code in `src/block.rs (mine, has_leading_zero_bits) and src/blockchain.rs (maybe_adjust_difficulty)`.
- Reason about the security and performance trade-offs involved.
- Complete the exercises and extend the implementation.

## Key concepts

- the mining puzzle
- target vs difficulty
- leading-zero-bits
- nonce search
- difficulty adjustment
- hash rate

## Backing code

`src/block.rs (mine, has_leading_zero_bits) and src/blockchain.rs (maybe_adjust_difficulty)`

Read the source alongside this chapter — it is heavily commented, every public function has a doc comment, and the tests run with `cargo test`.

## Chapter sections (standard template)

A full write-up includes, in order: **Theory → Rust implementation → Diagrams → Code explanation → Interview questions (20) → Common mistakes → Security notes → Performance → Exercises → Mini project → Further reading.**

## Exercises to start now

1. Read `src/block.rs (mine, has_leading_zero_bits) and src/blockchain.rs (maybe_adjust_difficulty)` and summarise in one paragraph what each public function does.
2. Run `cargo test` and identify which tests correspond to this chapter's concepts.
3. Pick one key concept above and draw a Mermaid diagram explaining it — then contribute it back.

---

⬅️ **Previous:** [Chapter 06](../chapter-06-blockchain/) · ➡️ **Next:** [Chapter 08](../chapter-08-proof-of-stake/)
