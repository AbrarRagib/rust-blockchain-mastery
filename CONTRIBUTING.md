# Contributing to rust-blockchain-mastery

Thank you for helping make this the best place to learn blockchain with Rust. Every contribution — a typo fix, a new exercise, a diagram, a whole chapter — is valued.

## Ways to contribute

- **Teaching content:** improve explanations, add diagrams, write quiz questions or interview answers.
- **Code:** improve the library, add tests, fix bugs, extend the CLI.
- **Translations:** localise chapters into other languages.
- **Review:** comment on open pull requests.

## Development setup

```bash
git clone https://github.com/your-username/rust-blockchain-mastery.git
cd rust-blockchain-mastery
cargo build
cargo test
```

## Before you open a pull request

Run the same checks CI runs:

```bash
cargo fmt --all              # format
cargo clippy -- -D warnings  # lint, warnings as errors
cargo test                   # unit + integration + doc tests
```

## Style guide

- **Explain why before how.** Assume the reader is new to blockchain.
- **Comment every non-obvious line of Rust.** No magic.
- Keep functions small and named for what they do.
- Chapters follow the standard section order: Theory → Rust implementation → Diagrams → Code explanation → Interview questions → Common mistakes → Security notes → Performance → Exercises → Mini project → Further reading.

## Commit messages

Use clear, imperative present tense: `add merkle proof verification`, not `added` or `adds`.

## Code of conduct

By participating you agree to abide by our [Code of Conduct](CODE_OF_CONDUCT.md).
