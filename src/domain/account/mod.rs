//! Defines the Account struct, Transaction enum, and associated methods.
//!
//! The Account struct models a bank account with an owner, id, and a transaction ledger.
//! Transactions are recorded as credits and debits with timestamps.
//! Provides methods for creating accounts, depositing, withdrawing, and computing balance.
//! Used throughout the domain and application layers for account operations.
//! Includes error handling for invalid transactions and insufficient funds.

pub mod transaction;

#[derive(Debug, Clone)]
pub struct Account {
  pub id: String,
  pub owner: String,
  /// Ledger of transactions, each with a timestamp.
  pub ledger: Vec<(transaction::Transaction, u64)>,
}

impl Account {
  /// Creates a new Account with the given id and owner, and an empty ledger.
  pub fn new(id: String, owner: String) -> Self {
    Self { id, owner, ledger: Vec::new() }
  }

  /// Returns the owner of the account.
  /// This function provides read-only access to the account's owner field.
  pub fn owner(&self) -> &String {
    &self.owner
  }

  /// Deposits a positive amount into the account, recording a credit transaction with the given timestamp.
  /// Panics if the amount is not positive.
  pub fn deposit(&mut self, amount: u64, timestamp: u64) {
    assert!(amount > 0);
    self.ledger.push((transaction::Transaction::Credit(amount), timestamp));
  }

  /// Attempts to withdraw a positive amount from the account, recording a debit transaction with the given timestamp.
  /// Returns an error if the amount is not positive or if insufficient funds.
  pub fn withdraw(&mut self, amount: u64, timestamp: u64) -> Result<(), String> {
    if amount == 0 {
      return Err("Amount must be positive".into());
    }
    if self.balance() < amount {
      return Err("Insufficient funds".into());
    }
    self.ledger.push((transaction::Transaction::Debit(amount), timestamp));
    Ok(())
  }

  /// Computes and returns the current balance by summing credits and debits in the ledger.
  pub fn balance(&self) -> u64 {
    self.ledger.iter().fold(0u64, |acc, (tx, _)| match tx {
      transaction::Transaction::Credit(v) => acc + v,
      transaction::Transaction::Debit(v) => acc.saturating_sub(*v),
    })
  }
}
