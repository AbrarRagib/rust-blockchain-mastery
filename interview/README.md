# Interview Question Bank

Every chapter ships **20 interview questions with answers** in its own `README.md`. This folder collects cross-cutting questions that span multiple chapters — the kind asked in system-design rounds.

## Cross-cutting questions

1. **Walk me through what happens from clicking "send" to a confirmed transaction.**
   Wallet signs the transaction → broadcast to nodes → each node verifies signature and address → it enters the mempool → a miner selects it, adds a coinbase, and searches for a valid nonce → the mined block is validated by peers against all consensus rules → appended to the chain → balances update once it is deep enough to be considered final.

2. **Why can't Alice spend the same coin twice?**
   Nodes agree on a single ordered history; the second spend either exceeds her balance in the agreed state or conflicts with the first and is rejected during block validation.

3. **What stops someone from forging a transaction from your account?**
   Every non-coinbase transaction must carry an ECDSA signature that verifies against a public key which hashes to the sender's address. Without the private key you cannot produce a valid signature.

4. **How does a light client verify a transaction without the whole chain?**
   Using a Merkle proof: O(log n) sibling hashes reconstruct the block's Merkle root, which the header commits to.

5. **What is the 51% attack and what does it let an attacker do — and not do?**
   Controlling a majority of hash power lets an attacker reorder or censor recent blocks and double-spend their own coins; it does **not** let them steal others' coins or forge signatures.

6. **PoW vs PoS in one comparison.**
   PoW spends energy to make history expensive to rewrite; PoS locks up capital and slashes misbehaviour. PoW is battle-tested and simple; PoS is energy-efficient with faster finality but more complex incentive design.

7. **Where does trust ultimately live in a blockchain?**
   In cryptographic assumptions (hash and signature hardness), an honest majority of validators, and correct client software.

## Preparing effectively

Read each chapter's 20 questions, then close the file and answer aloud. Being able to *teach* the answer — not just recognise it — is the goal.
