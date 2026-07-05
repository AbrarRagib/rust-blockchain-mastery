# Frequently Asked Questions

### Do I need blockchain experience?
No. The course starts from zero. Chapter 1 assumes nothing.

### Do I need to know Rust?
Helpful but not required. Every syntax element is explained the first time it appears. If you have programmed in any language, you can follow along.

### Why Rust for blockchain?
Rust gives you memory safety without a garbage collector, fearless concurrency, and predictable performance — exactly what a system holding money needs. Major projects (Solana, Polkadot/Substrate, Near) are built in Rust.

### Is this a real cryptocurrency?
No. It is a learning implementation. It has no network, no economic value, and intentionally simplified security. See [SECURITY.md](SECURITY.md).

### Why does mining finish instantly?
The default difficulty is tiny (a handful of leading zero bits) so demos run fast. Real networks require astronomically more work. You can raise the difficulty parameter to feel the difference.

### secp256k1 vs. ed25519 — why secp256k1?
Because Bitcoin and Ethereum use it, so learning it maps directly to those systems. The `k256` crate gives us a pure-Rust implementation with no C toolchain.

### How is an "address" computed here?
`0x` + the first 40 hex characters of `SHA-256(public_key)`. Real chains use richer schemes (Base58Check, Keccak-256, bech32), but the principle — an address is a short commitment to a public key — is identical.

### Can I use this in production?
Please do not. Use audited frameworks like Substrate for real systems. Use this to *understand* what those frameworks do for you.

### The build failed on an old Rust version. What do I do?
Install Rust 1.75 or newer via [rustup](https://rustup.rs). Some transitive crates require recent editions; we pin compatible versions in `Cargo.toml`.
