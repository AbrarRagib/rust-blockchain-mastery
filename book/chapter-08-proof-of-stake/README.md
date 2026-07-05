# Chapter 08 — Proof of Stake

> **Chapter brief.** This chapter follows the standard course template. The exemplar chapters ([01](../chapter-01-introduction/) and [03](../chapter-03-hashing/)) show the full target depth; this brief gives you the objectives, key concepts, mapped code, and exercises so it can be studied now and expanded by contributors (see [../../CONTRIBUTING.md](../../CONTRIBUTING.md)).

## Why this chapter matters

Proof-of-work burns energy. Proof-of-stake instead selects block producers in proportion to the coins they lock up. This chapter contrasts the two and their trade-offs.

## Learning objectives

By the end you will be able to:

- Explain the core ideas of **Proof of Stake** from first principles.
- Connect the theory to the working code in `conceptual (extension: a pos.rs module — see ROADMAP)`.
- Reason about the security and performance trade-offs involved.
- Complete the exercises and extend the implementation.

## Key concepts

- validators and staking
- slashing
- the nothing-at-stake problem
- finality
- PoW vs PoS trade-offs
- delegated PoS

## Backing code

`conceptual (extension: a pos.rs module — see ROADMAP)`

Read the source alongside this chapter — it is heavily commented, every public function has a doc comment, and the tests run with `cargo test`.

## Chapter sections (standard template)

A full write-up includes, in order: **Theory → Rust implementation → Diagrams → Code explanation → Interview questions (20) → Common mistakes → Security notes → Performance → Exercises → Mini project → Further reading.**

## Exercises to start now

1. Read `conceptual (extension: a pos.rs module — see ROADMAP)` and summarise in one paragraph what each public function does.
2. Run `cargo test` and identify which tests correspond to this chapter's concepts.
3. Pick one key concept above and draw a Mermaid diagram explaining it — then contribute it back.

---

⬅️ **Previous:** [Chapter 07](../chapter-07-proof-of-work/) · ➡️ **Next:** [Chapter 09](../chapter-09-networking/)
