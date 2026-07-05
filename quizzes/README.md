# Quizzes

Each chapter has a quiz: **10 multiple-choice questions**, one **coding challenge**, and one **debugging exercise**. Below is a complete worked example for Chapter 3 (Hashing) that shows the format; contribute quizzes for other chapters using the same template.

## Chapter 3 — Hashing (sample quiz)

### Multiple choice (answers at the bottom)

1. SHA-256 output size is always: (a) 128 bits (b) 256 bits (c) depends on input (d) 512 bits
2. Which property means you cannot reverse a hash? (a) determinism (b) pre-image resistance (c) avalanche (d) speed
3. The avalanche effect means: (a) hashes grow with input (b) one bit change flips ~half the output (c) hashing is slow (d) outputs are sorted
4. `sha256d(x)` equals: (a) `sha256(x)` (b) `sha256(sha256(x))` (c) `x` (d) two different hashes concatenated
5. Hashing is a form of: (a) reversible encryption (b) compression you can undo (c) a one-way function (d) a random number generator
6. Two different inputs sharing a hash is called a: (a) fork (b) collision (c) nonce (d) salt
7. Why not store passwords with plain SHA-256? (a) it is too slow (b) it is too fast and unsalted (c) it is reversible (d) it is illegal
8. In a block, the previous block is referenced by its: (a) index (b) hash (c) timestamp (d) size
9. Hex encoding a 32-byte hash yields how many characters? (a) 16 (b) 32 (c) 64 (d) 128
10. Which crate provides SHA-256 here? (a) `ring` (b) `sha2` (c) `md5` (d) `blake3`

### Coding challenge

Write a function `fn count_leading_zero_bits(hash: &[u8; 32]) -> u32` that returns how many leading bits of a hash are zero. Test it against `blockchain::block::has_leading_zero_bits`.

### Debugging exercise

The snippet below always prints the same hash for different inputs. Find and fix the bug.

```rust
use sha2::{Digest, Sha256};
fn broken_hash(data: &[u8]) -> Vec<u8> {
    let hasher = Sha256::new();   // <-- something is wrong here
    hasher.finalize().to_vec()    // data is never fed in!
}
```

*Fix:* make `hasher` mutable and call `hasher.update(data);` before `finalize()`.

### Answers
1‑b, 2‑b, 3‑b, 4‑b, 5‑c, 6‑b, 7‑b, 8‑b, 9‑c, 10‑b
