# Chapter 05 — Block

> **Chapter brief.** This chapter follows the standard course template. The exemplar chapters ([01](../chapter-01-introduction/) and [03](../chapter-03-hashing/)) show the full target depth; this brief gives you the objectives, key concepts, mapped code, and exercises so it can be studied now and expanded by contributors (see [../../CONTRIBUTING.md](../../CONTRIBUTING.md)).

## Why this chapter matters

The block is the unit that gets mined and chained. Here you learn the header fields, why each exists, and how a block commits to its transactions.

## Learning objectives

By the end you will be able to:

- Explain the core ideas of **Block** from first principles.
- Connect the theory to the working code in `src/block.rs`.
- Reason about the security and performance trade-offs involved.
- Complete the exercises and extend the implementation.

## Key concepts

- block header
- index/height
- timestamp
- prev_hash link
- merkle_root
- difficulty
- nonce
- canonical serialization

## Backing code

`src/block.rs`

Read the source alongside this chapter — it is heavily commented, every public function has a doc comment, and the tests run with `cargo test`.

## Chapter sections (standard template)

A full write-up includes, in order: **Theory → Rust implementation → Diagrams → Code explanation → Interview questions (20) → Common mistakes → Security notes → Performance → Exercises → Mini project → Further reading.**

## Exercises to start now

1. Read `src/block.rs` and summarise in one paragraph what each public function does.
2. Run `cargo test` and identify which tests correspond to this chapter's concepts.
3. Pick one key concept above and draw a Mermaid diagram explaining it — then contribute it back.

---

⬅️ **Previous:** [Chapter 04](../chapter-04-merkle-tree/) · ➡️ **Next:** [Chapter 06](../chapter-06-blockchain/)
