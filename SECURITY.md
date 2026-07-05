# Security Policy

## This is educational software

`rust-blockchain-mastery` is a **teaching** implementation. It is written for clarity, not for protecting real value. Do **not** use it to secure real assets.

Known, intentional simplifications:

- Private keys are held in memory in plaintext (no encrypted keystore).
- The transaction format is a human-readable string, not a hardened binary encoding.
- There is no peer-to-peer networking or Sybil resistance in the core library.
- Difficulty and reward parameters are tuned for fast local demos.
- No protection against timing side-channels beyond what the underlying crates provide.

Each of these is discussed in the relevant chapter's **Security notes** section.

## Reporting a vulnerability

If you find a security problem in the *code or dependencies* (for example, a way the validation logic can be bypassed that contradicts what a chapter teaches), please open a private security advisory via GitHub, or email the maintainers. Do not open a public issue for security-sensitive reports.

We aim to acknowledge reports within 7 days.

## Supported versions

The latest `main` branch is supported. This project follows semantic versioning once it reaches 1.0.
