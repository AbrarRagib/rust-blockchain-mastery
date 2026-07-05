//! # Blockchain
//!
//! This ties everything together: an ordered list of blocks, a pool of pending
//! transactions (the *mempool*), account balances, and the rules that decide
//! whether a new block may be appended.
//!
//! ## The consensus rules we enforce
//!
//! A block is accepted only if:
//! 1. its `index` is exactly one more than the tip,
//! 2. its `prev_hash` equals the tip's hash,
//! 3. its stored merkle root matches its transactions,
//! 4. its hash meets the required difficulty (valid proof-of-work),
//! 5. every transaction is individually valid (signatures, addresses),
//! 6. exactly one coinbase transaction pays the correct reward,
//! 7. no sender spends more than their confirmed balance.

use crate::block::Block;
use crate::transaction::Transaction;
use std::collections::HashMap;

/// The block reward paid to whoever mines a block, in the smallest unit.
pub const MINING_REWARD: u64 = 50;

/// Recompute difficulty every `ADJUST_INTERVAL` blocks.
pub const ADJUST_INTERVAL: u64 = 10;

/// Target seconds between blocks. Difficulty adjusts to hit this pace.
pub const TARGET_BLOCK_TIME: i64 = 10;

/// Errors that can occur when validating or extending the chain.
#[derive(Debug, PartialEq)]
pub enum ChainError {
    WrongIndex { expected: u64, got: u64 },
    PrevHashMismatch,
    BadMerkleRoot,
    InsufficientWork,
    InvalidTransaction(String),
    BadCoinbase(String),
    InsufficientBalance { address: String, needed: u64, have: u64 },
}

impl std::fmt::Display for ChainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ChainError::WrongIndex { expected, got } => {
                write!(f, "wrong index: expected {expected}, got {got}")
            }
            ChainError::PrevHashMismatch => write!(f, "prev_hash does not match tip"),
            ChainError::BadMerkleRoot => write!(f, "merkle root mismatch"),
            ChainError::InsufficientWork => write!(f, "hash does not meet difficulty"),
            ChainError::InvalidTransaction(id) => write!(f, "invalid transaction {id}"),
            ChainError::BadCoinbase(why) => write!(f, "bad coinbase: {why}"),
            ChainError::InsufficientBalance { address, needed, have } => write!(
                f,
                "address {address} needs {needed} but only has {have}"
            ),
        }
    }
}

impl std::error::Error for ChainError {}

/// The in-memory blockchain.
pub struct Blockchain {
    /// The chain, oldest first. `blocks[0]` is always the genesis block.
    pub blocks: Vec<Block>,
    /// Transactions waiting to be mined into the next block.
    pub mempool: Vec<Transaction>,
    /// The current mining difficulty (leading zero bits required).
    pub difficulty: u32,
}

impl Blockchain {
    /// Create a new chain with a genesis block.
    ///
    /// The genesis block is special: it has no meaningful `prev_hash` (all
    /// zeros) and is defined by the protocol, not mined competitively.
    pub fn new(difficulty: u32) -> Self {
        let mut genesis = Block::new(0, "0".repeat(64), vec![], difficulty, 0);
        // Mine the genesis block so it, too, satisfies the difficulty rule.
        genesis.mine();
        Blockchain {
            blocks: vec![genesis],
            mempool: Vec::new(),
            difficulty,
        }
    }

    /// The most recent block (the chain tip). Genesis guarantees non-empty.
    pub fn tip(&self) -> &Block {
        self.blocks.last().expect("chain always has a genesis block")
    }

    /// The current height (index of the tip).
    pub fn height(&self) -> u64 {
        self.tip().header.index
    }

    /// Add a transaction to the mempool after validating it in isolation.
    pub fn add_transaction(&mut self, tx: Transaction) -> Result<(), ChainError> {
        if !tx.is_valid() {
            return Err(ChainError::InvalidTransaction(tx.id_hex()));
        }
        self.mempool.push(tx);
        Ok(())
    }

    /// Compute confirmed balances by replaying every transaction in every block.
    ///
    /// This is the simplest correct approach: fold the whole history. Real nodes
    /// keep an incremental "state" so they do not recompute from scratch.
    pub fn balances(&self) -> HashMap<String, u64> {
        let mut ledger: HashMap<String, u64> = HashMap::new();
        for block in &self.blocks {
            for tx in &block.transactions {
                // Credit the recipient.
                *ledger.entry(tx.to.clone()).or_insert(0) += tx.amount;
                // Debit the sender, unless this is minted (coinbase) money.
                if !tx.is_coinbase() {
                    let entry = ledger.entry(tx.from.clone()).or_insert(0);
                    // Saturating just in case; consensus rules prevent overspend.
                    *entry = entry.saturating_sub(tx.amount);
                }
            }
        }
        ledger
    }

    /// The confirmed balance of a single address.
    pub fn balance_of(&self, address: &str) -> u64 {
        self.balances().get(address).copied().unwrap_or(0)
    }

    /// Take pending transactions, prepend a coinbase paying `miner_address`, mine
    /// the block, and append it to the chain.
    pub fn mine_pending(
        &mut self,
        miner_address: &str,
        timestamp: i64,
    ) -> Result<Block, ChainError> {
        let index = self.height() + 1;

        // The coinbase must be the first transaction. It pays the reward.
        let mut txs = vec![Transaction::coinbase(miner_address, MINING_REWARD, index)];
        // Drain the mempool into this block.
        txs.append(&mut self.mempool);

        let prev = self.tip().hash_hex();
        let mut block = Block::new(index, prev, txs, self.difficulty, timestamp);
        block.mine();

        // Run the block through the same rules a peer would, then append.
        self.add_block(block.clone())?;
        Ok(block)
    }

    /// Validate a block against the current tip and, if valid, append it.
    ///
    /// This is the function a node calls when it receives a block from a peer.
    pub fn add_block(&mut self, block: Block) -> Result<(), ChainError> {
        self.validate_block(&block)?;
        self.blocks.push(block);
        self.maybe_adjust_difficulty();
        Ok(())
    }

    /// Check every consensus rule for a candidate block. Does not mutate state.
    pub fn validate_block(&self, block: &Block) -> Result<(), ChainError> {
        let tip = self.tip();

        // Rule 1: sequential index.
        if block.header.index != tip.header.index + 1 {
            return Err(ChainError::WrongIndex {
                expected: tip.header.index + 1,
                got: block.header.index,
            });
        }

        // Rule 2: links to the current tip.
        if block.header.prev_hash != tip.hash_hex() {
            return Err(ChainError::PrevHashMismatch);
        }

        // Rule 3: merkle root commits to the included transactions.
        if !block.merkle_root_matches() {
            return Err(ChainError::BadMerkleRoot);
        }

        // Rule 4: valid proof-of-work.
        if !block.meets_difficulty() {
            return Err(ChainError::InsufficientWork);
        }

        // Rule 6: exactly one coinbase, in first position, paying the reward.
        validate_coinbase(block)?;

        // Rule 5 + 7: each non-coinbase tx is valid and senders can afford them.
        // We simulate balances starting from confirmed state so multiple spends
        // in the same block are checked in order.
        let mut working = self.balances();
        for tx in block.transactions.iter().skip(1) {
            if !tx.is_valid() {
                return Err(ChainError::InvalidTransaction(tx.id_hex()));
            }
            let have = working.get(&tx.from).copied().unwrap_or(0);
            if have < tx.amount {
                return Err(ChainError::InsufficientBalance {
                    address: tx.from.clone(),
                    needed: tx.amount,
                    have,
                });
            }
            *working.entry(tx.from.clone()).or_insert(0) -= tx.amount;
            *working.entry(tx.to.clone()).or_insert(0) += tx.amount;
        }

        Ok(())
    }

    /// Validate the entire chain from genesis. Used on load or when importing a
    /// competing chain.
    pub fn is_valid_chain(&self) -> bool {
        for i in 1..self.blocks.len() {
            let current = &self.blocks[i];
            let previous = &self.blocks[i - 1];

            if current.header.prev_hash != previous.hash_hex() {
                return false;
            }
            if !current.merkle_root_matches() {
                return false;
            }
            if !current.meets_difficulty() {
                return false;
            }
        }
        true
    }

    /// Every `ADJUST_INTERVAL` blocks, nudge difficulty toward the target block
    /// time. Faster-than-target blocks raise difficulty; slower lower it.
    fn maybe_adjust_difficulty(&mut self) {
        let height = self.height();
        if height == 0 || height % ADJUST_INTERVAL != 0 {
            return;
        }
        let window_start = self.blocks[(height - ADJUST_INTERVAL) as usize].header.timestamp;
        let window_end = self.tip().header.timestamp;
        let actual = window_end - window_start;
        let expected = TARGET_BLOCK_TIME * ADJUST_INTERVAL as i64;

        if actual < expected / 2 {
            // Blocks came in too fast: make mining harder.
            self.difficulty += 1;
        } else if actual > expected * 2 && self.difficulty > 1 {
            // Too slow: make mining easier (never below 1).
            self.difficulty -= 1;
        }
    }
}

/// Coinbase-specific rules, split out for readability.
fn validate_coinbase(block: &Block) -> Result<(), ChainError> {
    // The genesis block may legitimately have no transactions.
    if block.header.index == 0 {
        return Ok(());
    }
    let first = block
        .transactions
        .first()
        .ok_or_else(|| ChainError::BadCoinbase("missing coinbase".into()))?;

    if !first.is_coinbase() {
        return Err(ChainError::BadCoinbase("first tx is not coinbase".into()));
    }
    if first.amount != MINING_REWARD {
        return Err(ChainError::BadCoinbase(format!(
            "reward must be {MINING_REWARD}, got {}",
            first.amount
        )));
    }
    // Only the first transaction may be a coinbase.
    if block.transactions.iter().skip(1).any(|t| t.is_coinbase()) {
        return Err(ChainError::BadCoinbase("multiple coinbase txs".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wallet::Wallet;

    #[test]
    fn genesis_chain_is_valid() {
        let chain = Blockchain::new(8);
        assert_eq!(chain.height(), 0);
        assert!(chain.is_valid_chain());
    }

    #[test]
    fn mining_pays_the_reward() {
        let mut chain = Blockchain::new(8);
        let miner = Wallet::new();
        chain.mine_pending(&miner.address(), 10).unwrap();
        assert_eq!(chain.balance_of(&miner.address()), MINING_REWARD);
        assert_eq!(chain.height(), 1);
    }

    #[test]
    fn end_to_end_transfer() {
        let mut chain = Blockchain::new(8);
        let alice = Wallet::new();
        let bob = Wallet::new();

        // Alice mines a block to earn 50.
        chain.mine_pending(&alice.address(), 10).unwrap();
        assert_eq!(chain.balance_of(&alice.address()), 50);

        // Alice sends 30 to Bob.
        let tx = Transaction::new_signed(&alice, &bob.address(), 30, 0);
        chain.add_transaction(tx).unwrap();

        // Bob mines the next block (earns 50 + receives 30).
        chain.mine_pending(&bob.address(), 20).unwrap();

        assert_eq!(chain.balance_of(&alice.address()), 20);
        assert_eq!(chain.balance_of(&bob.address()), 80);
        assert!(chain.is_valid_chain());
    }

    #[test]
    fn overspending_is_rejected() {
        let mut chain = Blockchain::new(8);
        let alice = Wallet::new();
        let bob = Wallet::new();
        chain.mine_pending(&alice.address(), 10).unwrap(); // Alice has 50

        // Alice tries to send 1000 she does not have.
        let tx = Transaction::new_signed(&alice, &bob.address(), 1000, 0);
        chain.add_transaction(tx).unwrap(); // mempool accepts (isolated valid)

        // But the block containing it must be rejected on balance grounds.
        let result = chain.mine_pending(&bob.address(), 20);
        assert!(matches!(
            result,
            Err(ChainError::InsufficientBalance { .. })
        ));
    }

    #[test]
    fn tampered_history_is_detected() {
        let mut chain = Blockchain::new(8);
        let miner = Wallet::new();
        chain.mine_pending(&miner.address(), 10).unwrap();
        // Corrupt a confirmed block.
        chain.blocks[1].transactions[0].amount = 999_999;
        assert!(!chain.is_valid_chain());
    }
}
