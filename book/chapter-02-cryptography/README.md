# Chapter 02 — Cryptography

> **Chapter brief.** This chapter follows the standard course template. The exemplar chapters ([01](../chapter-01-introduction/) and [03](../chapter-03-hashing/)) show the full target depth; this brief gives you the objectives, key concepts, mapped code, and exercises so it can be studied now and expanded by contributors (see [../../CONTRIBUTING.md](../../CONTRIBUTING.md)).

## Why this chapter matters

Blockchains replace trust with math. This chapter surveys the cryptographic primitives — hash functions, symmetric vs. asymmetric keys, and digital signatures — that every later chapter relies on.

## Learning objectives

By the end you will be able to:

- Explain the core ideas of **Cryptography** from first principles.
- Connect the theory to the working code in `src/wallet.rs (uses secp256k1)`.
- Reason about the security and performance trade-offs involved.
- Complete the exercises and extend the implementation.

## Key concepts

- symmetric vs asymmetric encryption
- public/private key pairs
- one-way functions
- digital signatures
- the discrete-log problem
- elliptic curves at a high level

## Backing code

`src/wallet.rs (uses secp256k1)`

Read the source alongside this chapter — it is heavily commented, every public function has a doc comment, and the tests run with `cargo test`.

## Chapter sections (standard template)

A full write-up includes, in order: **Theory → Rust implementation → Diagrams → Code explanation → Interview questions (20) → Common mistakes → Security notes → Performance → Exercises → Mini project → Further reading.**

## Exercises to start now

1. Read `src/wallet.rs (uses secp256k1)` and summarise in one paragraph what each public function does.
2. Run `cargo test` and identify which tests correspond to this chapter's concepts.
3. Pick one key concept above and draw a Mermaid diagram explaining it — then contribute it back.

---

⬅️ **Previous:** [Chapter 01](../chapter-01-introduction/) · ➡️ **Next:** [Chapter 03](../chapter-03-hashing/)
