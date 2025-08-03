//! Defines the Transaction enum for account ledger entries.
//!
//! Transaction represents either a credit or debit operation on an account.
//! Used to record individual changes to account balances in the ledger.
//! Enables accurate tracking of account history and supports balance computation.
//! Intended for use by Account and related domain logic.

/// Represents a single transaction in the account ledger.
#[derive(Debug, Clone)]
pub enum Transaction {
  /// A credit increases the account balance.
  Credit(u64),
  /// A debit decreases the account balance.
  Debit(u64),
}
