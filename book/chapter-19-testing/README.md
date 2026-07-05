# Chapter 19 — Testing

> **Chapter brief.** This chapter follows the standard course template. The exemplar chapters ([01](../chapter-01-introduction/) and [03](../chapter-03-hashing/)) show the full target depth; this brief gives you the objectives, key concepts, mapped code, and exercises so it can be studied now and expanded by contributors (see [../../CONTRIBUTING.md](../../CONTRIBUTING.md)).

## Why this chapter matters

Money software must be tested ruthlessly. This chapter covers unit, integration, property, and security tests, using the suite already in this repo as a model.

## Learning objectives

By the end you will be able to:

- Explain the core ideas of **Testing** from first principles.
- Connect the theory to the working code in `tests/integration.rs and the cfg(test) modules in src/`.
- Reason about the security and performance trade-offs involved.
- Complete the exercises and extend the implementation.

## Key concepts

- unit vs integration tests
- doc tests
- property-based testing (proptest)
- fuzzing
- test vectors / known-answer tests

## Backing code

`tests/integration.rs and the cfg(test) modules in src/`

Read the source alongside this chapter — it is heavily commented, every public function has a doc comment, and the tests run with `cargo test`.

## Chapter sections (standard template)

A full write-up includes, in order: **Theory → Rust implementation → Diagrams → Code explanation → Interview questions (20) → Common mistakes → Security notes → Performance → Exercises → Mini project → Further reading.**

## Exercises to start now

1. Read `tests/integration.rs and the cfg(test) modules in src/` and summarise in one paragraph what each public function does.
2. Run `cargo test` and identify which tests correspond to this chapter's concepts.
3. Pick one key concept above and draw a Mermaid diagram explaining it — then contribute it back.

---

⬅️ **Previous:** [Chapter 18](../chapter-18-optimization/) · ➡️ **Next:** [Chapter 20](../chapter-20-final-project/)
