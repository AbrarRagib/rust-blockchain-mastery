# Chapter 3 — Hashing

> **Goal:** understand cryptographic hash functions and implement SHA-256 helpers that the entire blockchain will depend on.

**Prerequisites:** Chapter 1 (Introduction), Chapter 2 (Cryptography). Basic Rust from *The Book* chapters 1–4 helps but isn't required — we explain every line.

**Backing code:** [`src/hashing.rs`](../../src/hashing.rs)

---

## 1. Theory

### 1.1 What is a hash function?

A **hash function** takes any input (one byte or a gigabyte) and returns a fixed-size output — for SHA-256, always **32 bytes (256 bits)**. Think of it as a blender that turns any document into a fixed-length smoothie: you can always make the smoothie, but you can never reconstruct the fruit.

### 1.2 The three properties we depend on

A *cryptographic* hash function must be:

1. **Deterministic** — the same input always yields the same output. Without this, verification would be impossible.
2. **Pre-image resistant (one-way)** — given an output `h`, you cannot feasibly find an input `x` with `hash(x) = h`. This protects secrets committed by their hash.
3. **Collision resistant** — you cannot feasibly find two different inputs with the same output. This is what makes a hash a reliable fingerprint.

A closely related, visible property is the **avalanche effect**: flipping a single input bit flips about half the output bits, unpredictably.

### 1.3 Why blockchains live and die by hashing

- Blocks are linked by storing the **previous block's hash**.
- Transactions are summarised by a **Merkle root** (Chapter 4), itself built from hashes.
- **Proof-of-work** (Chapter 7) is a search for an input whose hash has a special shape.
- **Addresses** (Chapter 10) are derived from the hash of a public key.

If SHA-256 lacked any of the three properties above, every one of these would break.

### 1.4 Why "double hashing"?

Bitcoin often computes `SHA-256(SHA-256(x))`. Historically this guarded against a theoretical *length-extension* attack on the raw construction. We implement it (`sha256d`) so you can follow Bitcoin's exact scheme.

---

## 2. Rust implementation

Here is the heart of [`src/hashing.rs`](../../src/hashing.rs):

```rust
use sha2::{Digest, Sha256};

/// A 32-byte SHA-256 digest.
pub type Hash = [u8; 32];

/// Compute the SHA-256 hash of `data`.
pub fn sha256(data: &[u8]) -> Hash {
    let mut hasher = Sha256::new(); // fresh hasher state
    hasher.update(data);            // feed bytes in (can be called repeatedly)
    let result = hasher.finalize(); // 32-byte GenericArray
    result.into()                   // convert into [u8; 32]
}

/// Double SHA-256: sha256(sha256(data)).
pub fn sha256d(data: &[u8]) -> Hash {
    sha256(&sha256(data))
}
```

And the display helpers that turn raw bytes into readable hex and back:

```rust
/// Render a hash as a lowercase hex string (64 characters).
pub fn to_hex(hash: &Hash) -> String {
    hex::encode(hash)
}

/// Parse a 64-character hex string back into a Hash.
pub fn from_hex(s: &str) -> Result<Hash, String> {
    let bytes = hex::decode(s).map_err(|e| format!("invalid hex: {e}"))?;
    bytes
        .try_into()
        .map_err(|v: Vec<u8>| format!("expected 32 bytes, got {}", v.len()))
}
```

Try it live:

```bash
cargo run --example hash_demo
```

---

## 3. Diagrams

The hashing pipeline:

```mermaid
flowchart LR
    IN[Any input bytes] --> H[SHA-256 engine]
    H --> OUT[32-byte digest]
    OUT --> HEX[64-char hex string]
```

The avalanche effect:

```mermaid
flowchart TB
    A["blockchain"] --> HA["ef77...34d1"]
    B["Blockchain"] --> HB["625d...57e1"]
    note["One capital letter → a totally different digest"]
```

---

## 4. Code explanation

Every element, demystified:

- `use sha2::{Digest, Sha256};` — brings two names into scope: the `Sha256` type and the `Digest` **trait** that provides `new`, `update`, and `finalize`.
- `pub type Hash = [u8; 32];` — a **type alias**. `[u8; 32]` is a fixed-size array of 32 unsigned bytes. Naming it `Hash` documents intent everywhere it appears.
- `data: &[u8]` — a **borrowed slice** of bytes. Borrowing (`&`) means the function reads the data without taking ownership, so the caller keeps using it afterward.
- `let mut hasher` — `mut` makes the binding **mutable**; `update` needs to change the hasher's internal state.
- `result.into()` — the `Into` trait converts the library's `GenericArray<u8, 32>` into a plain `[u8; 32]`. It compiles only because the sizes match.
- `Result<Hash, String>` — Rust's way of returning **either** success (`Ok(Hash)`) **or** an error (`Err(String)`). No exceptions.
- `?` (in other files) and `.map_err(...)` — convert or propagate errors; `map_err` rewrites the error type into a friendly `String`.
- `try_into()` — a fallible conversion. Converting a `Vec<u8>` to `[u8; 32]` fails if the length is wrong, which is why it returns a `Result`.

---

## 5. Interview questions

1. **What output size does SHA-256 always produce?** 256 bits / 32 bytes, regardless of input size.
2. **Define pre-image resistance.** Given `h`, it is infeasible to find any `x` with `hash(x) = h`.
3. **Define collision resistance.** It is infeasible to find `x ≠ y` with `hash(x) = hash(y)`.
4. **What is the avalanche effect?** A tiny input change flips roughly half the output bits unpredictably.
5. **Why must a hash be deterministic?** So anyone can independently recompute and verify it.
6. **Is hashing encryption?** No. Encryption is reversible with a key; hashing is one-way and keyless.
7. **What is a length-extension attack?** Given `hash(secret‖msg)` and lengths, an attacker can compute `hash(secret‖msg‖extra)` for some constructions; double hashing mitigates it.
8. **Why does Bitcoin double-hash?** Historically to guard against length-extension and add margin.
9. **Can two files ever share a SHA-256 hash?** In principle yes (pigeonhole), but finding such a pair is computationally infeasible.
10. **What is a Merkle root and how does it relate to hashing?** A single hash committing to many items, built by hashing pairs up a tree (Chapter 4).
11. **Why not just use CRC32 for blocks?** CRC is for accidental error detection, not adversarial resistance; it is trivially forgeable.
12. **What makes SHA-256 "cryptographic" vs. a normal hash map hash?** The three security properties plus resistance to deliberate attack.
13. **How is a hash used to link blocks?** Each block stores the previous block's hash in its header.
14. **What happens to a block's hash if one transaction changes?** It changes completely (via the Merkle root, then the header).
15. **What is `sha256d`?** `SHA-256` applied twice.
16. **Why represent hashes as hex?** For human readability; comparison is always done on raw bytes.
17. **Is SHA-256 quantum-safe?** Grover's algorithm weakens pre-image search to ~2^128 work — still enormous; SHA-256 remains considered safe against pre-image attacks in the near term.
18. **What is a "nonce" in the context of hashing?** A value varied to change a hash's output when searching for a target (Chapter 7).
19. **Why do we hash the header rather than the whole block for proof-of-work?** The header already commits to the transactions via the Merkle root; hashing it is cheaper and sufficient.
20. **What Rust crate implements SHA-256 here and why trust it?** `sha2` — a widely used, audited, pure-Rust implementation from the RustCrypto project.

---

## 6. Common mistakes

- **Comparing hashes as strings** instead of bytes — works, but slower and error-prone with casing; compare `[u8; 32]` directly.
- **Reusing a hasher** without resetting — each logical hash needs a fresh `Sha256::new()` (or a single `update` stream).
- **Assuming hashing hides data reversibly** — you cannot "decrypt" a hash. If the input space is small (e.g., a 4-digit PIN), an attacker can just hash all possibilities.
- **Forgetting the input encoding** — `sha256(b"1")` and `sha256("1".as_bytes())` are identical, but hashing a number vs. its text form gives different results. Fix your encoding.

---

## 7. Security notes

- **Never hash secrets alone as a password store.** Use a slow, salted KDF (argon2, bcrypt). Plain SHA-256 is too fast for password hashing.
- **Salt is irrelevant for block hashing** but essential for password hashing — know which problem you are solving.
- **A broken hash breaks everything downstream.** MD5 and SHA-1 are broken (practical collisions exist); do not use them for integrity in adversarial settings.

---

## 8. Performance

- SHA-256 processes data in **512-bit blocks**; cost is **O(n)** in input length.
- Modern CPUs have SHA extensions; the `sha2` crate uses them automatically via `cpufeatures`.
- `sha256d` costs roughly **2×** a single hash. For mining, the hot path is hashing the small fixed-size *header*, so the constant matters more than asymptotics.
- Micro-optimisation tip: avoid allocating a fresh `Vec` per hash in tight loops; reuse a buffer where possible.

---

## 9. Exercises

1. **Known-answer test.** Without running it, predict: is `sha256(b"")` the same every time? Then verify with the test `known_answer_test` in `hashing.rs`.
2. **Avalanche measurement.** Write a small program that hashes `"cat"` and `"car"` and counts how many of the 256 output bits differ. *(Hint: XOR the two byte arrays and count set bits.)*
3. **Round-trip.** Use `to_hex` then `from_hex` and assert you recover the original hash. What error do you get if you truncate the hex string by one character?
4. **Double vs. single.** Show that `sha256(x)` and `sha256d(x)` differ for some `x`.

---

## 10. Mini project — "File integrity checker"

Build a tiny CLI that:

1. Takes a file path.
2. Reads its bytes.
3. Prints `to_hex(sha256(&bytes))`.
4. Optionally compares against an expected hash and prints `MATCH` / `MISMATCH`.

This is exactly how software downloads are verified. Add it under `projects/` and reuse `blockchain::hashing`. Skeleton:

```rust
use blockchain::hashing::{sha256, to_hex};
use std::fs;

fn main() {
    let path = std::env::args().nth(1).expect("usage: checker <file> [expected]");
    let bytes = fs::read(&path).expect("could not read file");
    let digest = to_hex(&sha256(&bytes));
    println!("{digest}  {path}");
    if let Some(expected) = std::env::args().nth(2) {
        println!("{}", if expected == digest { "MATCH" } else { "MISMATCH" });
    }
}
```

---

## 11. Further reading

- NIST FIPS 180-4, *Secure Hash Standard* — the official SHA specification.
- RustCrypto [`sha2`](https://crates.io/crates/sha2) crate documentation.
- Boneh & Shoup, *A Graduate Course in Applied Cryptography*, chapter on hash functions.

---

⬅️ **Previous:** [Chapter 2 — Cryptography](../chapter-02-cryptography/) · ➡️ **Next:** [Chapter 4 — Merkle Tree](../chapter-04-merkle-tree/)
