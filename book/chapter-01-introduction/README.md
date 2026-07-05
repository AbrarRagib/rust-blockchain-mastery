# Chapter 1 — Introduction

> **Goal:** understand what a blockchain *is*, what problem it solves, and why anyone bothered to invent it — before you write a single line of code.

**Prerequisites:** none. If you can read, you can start here.

---

## 1. Theory

### 1.1 The problem: agreeing without a boss

Imagine ten friends share a spreadsheet that tracks who owes whom money. If everyone can edit it, chaos follows: someone erases a debt, someone adds money they don't have, and there is no way to tell whose copy is correct.

The usual fix is a **trusted third party** — a bank. Everyone trusts the bank's copy. But that means:

- the bank can freeze or reverse your entries,
- the bank is a single point of failure,
- you must trust the bank not to cheat.

The question blockchain answers is:

> **Can a group of strangers who don't trust each other agree on a shared history — with no central authority — such that no one can secretly rewrite the past?**

The answer is yes, and the tools are: **cryptographic hashing**, **digital signatures**, and a **consensus rule**.

### 1.2 The core idea in one paragraph

A blockchain is an append-only list of **blocks**. Each block contains some data (transactions) and the **hash of the previous block**. Because a hash is a tamper-evident fingerprint, changing any old block changes its hash, which breaks the link stored in the next block, which breaks the next, and so on. To rewrite history you would have to redo the work for every block after your change — faster than everyone else combined. That is economically impossible on a healthy network. The result: a shared ledger everyone can verify and no one can quietly edit.

### 1.3 A tiny bit of history

- **1991** — Haber & Stornetta describe cryptographically chaining timestamps.
- **2008** — Satoshi Nakamoto publishes the Bitcoin whitepaper, combining hashing, proof-of-work, and peer-to-peer networking into the first working digital cash without a central authority.
- **2009** — The Bitcoin network goes live.
- **2015** — Ethereum launches, adding a programmable virtual machine ("smart contracts").
- **Today** — Rust powers a large share of modern chains (Solana, Polkadot/Substrate, Near) because it offers safety and speed.

### 1.4 Bitcoin vs. Ethereum in one line each

- **Bitcoin:** digital gold — a secure, simple ledger of coin ownership.
- **Ethereum:** a world computer — a ledger that also runs programs.

Both rest on the same foundations you will build in this course.

---

## 2. Rust implementation

There is no new code in Chapter 1 — but let's confirm your toolchain works by running the project's demo. This is the whole system you will understand by the end.

```bash
# From the repository root:
cargo run -- demo
```

You should see a genesis block hash, two wallet addresses, a mined block, a signed transaction, and a final "chain valid: YES". Every part of that output is a chapter in this book.

---

## 3. Diagrams

How blocks link together:

```mermaid
flowchart LR
    G[Genesis<br/>prev = 0000...] --> B1[Block 1<br/>prev = hash of Genesis]
    B1 --> B2[Block 2<br/>prev = hash of Block 1]
    B2 --> B3[Block 3<br/>prev = hash of Block 2]
```

Why tampering is detectable:

```mermaid
flowchart LR
    subgraph Before
      A1[Block 1] --> A2[Block 2] --> A3[Block 3]
    end
    subgraph After_tampering
      T1[Block 1 EDITED<br/>hash changed] -. broken link .-> T2[Block 2<br/>prev no longer matches]
    end
```

---

## 4. Code explanation

The command you ran, decoded:

- `cargo` — Rust's build tool and package manager.
- `run` — compile the binary crate and execute it.
- `--` — everything after this is passed to *your program*, not to cargo.
- `demo` — the argument our `main.rs` reads to choose the demo routine.

You will meet the real code starting in Chapter 3.

---

## 5. Interview questions

1. **What is a blockchain in one sentence?**
   An append-only, tamper-evident ledger replicated across many nodes that agree on its contents through a consensus rule, with no central authority.

2. **Why is it called a "chain"?**
   Each block stores the hash of the previous block, cryptographically linking them in order.

3. **What makes history hard to change?**
   Editing an old block changes its hash, invalidating every later block's back-link; redoing all that work faster than the rest of the network is infeasible.

4. **What problem does blockchain solve that a normal database does not?**
   Agreement among mutually distrusting parties without a trusted central operator.

5. **Is a blockchain always decentralized?**
   No. Private/permissioned chains exist. Decentralization is a property of the network, not the data structure.

6. **What is the "double-spending" problem?**
   Spending the same digital coin twice. Blockchains prevent it by having the network agree on a single transaction order.

7. **What did Bitcoin add over earlier timestamping schemes?**
   Proof-of-work plus a peer-to-peer network and incentives, enabling open, permissionless consensus.

8. **How does Ethereum differ from Bitcoin?**
   Ethereum adds a Turing-complete virtual machine so the ledger can run arbitrary programs (smart contracts).

9. **What is a node?**
   A computer that stores a copy of the chain and follows the protocol rules to validate and relay blocks and transactions.

10. **What is consensus?**
    The mechanism by which nodes agree on the one true chain (e.g., proof-of-work, proof-of-stake).

11. **Does blockchain require cryptocurrency?**
    No. The data structure and consensus can track anything; a native coin is common but not mandatory.

12. **What is immutability, really?**
    Not "impossible to change" but "prohibitively expensive to change" — economic, not absolute.

13. **What is a genesis block?**
    The first block, hard-coded by the protocol, with no meaningful predecessor.

14. **Why do we hash the previous block rather than store its whole contents?**
    A hash is a fixed-size, tamper-evident summary; storing full contents would be wasteful and pointless.

15. **What is a fork?**
    A temporary or permanent divergence in the chain when nodes see different valid blocks.

16. **Public vs. private blockchain?**
    Public: anyone can join and validate. Private: participation is restricted by an authority.

17. **What role does game theory play?**
    Consensus relies on making honest behaviour more profitable than cheating.

18. **Why is decentralization valuable?**
    It removes single points of control and failure and reduces the need to trust any one party.

19. **What is a distributed ledger?**
    A database replicated and synchronized across multiple sites; a blockchain is one kind.

20. **Why learn to build one from scratch?**
    Because using a framework hides the mechanics; building it makes the guarantees (and their limits) concrete.

---

## 6. Common mistakes

- **Thinking blockchain = Bitcoin.** Bitcoin is one application of the idea.
- **Believing data is literally unchangeable.** It is *expensive* to change, not impossible.
- **Assuming decentralization is automatic.** It depends on how many independent nodes participate.
- **Confusing "the chain" with "the coin".** The ledger structure and the currency are separate concepts.

---

## 7. Security notes

The security of a blockchain is not magic — it comes from assumptions:

- **Honest majority.** Consensus assumes most of the network (hash power or stake) is honest.
- **Hard cryptography.** If the hash or signature scheme breaks, so do the guarantees.
- **Correct implementation.** A bug in validation can let invalid blocks through. This is why we test every rule.

Every later chapter has a Security notes section examining a specific attack (51%, double-spend, Sybil, replay, and more).

---

## 8. Performance

There is a fundamental tension known as the **blockchain trilemma**: it is hard to maximise *decentralization*, *security*, and *scalability* at the same time. Designs trade one for another. Keep this in mind — every performance choice later is a point on this triangle.

---

## 9. Exercises

1. In your own words, explain to a friend why you cannot secretly edit block #5 of a 100-block chain. *(Hint: what does block #6 store?)*
2. List three real-world systems that use a trusted third party and imagine what removing it would require.
3. Name one thing a blockchain is *bad* at compared to a normal database. *(Hint: think about speed and storage.)*

---

## 10. Mini project

**"Explain it back."** Write a one-page document (or a diagram) that explains blockchain to someone non-technical, using only ideas from this chapter. If you can teach it, you understand it. Add it to `projects/` and open a pull request — teaching materials are welcome contributions.

---

## 11. Further reading

- Satoshi Nakamoto, *Bitcoin: A Peer-to-Peer Electronic Cash System* (2008) — read the first three sections.
- Haber & Stornetta, *How to Time-Stamp a Digital Document* (1991).
- The [Ethereum Whitepaper](https://ethereum.org/en/whitepaper/) introduction.

---

➡️ **Next:** [Chapter 2 — Cryptography](../chapter-02-cryptography/)
