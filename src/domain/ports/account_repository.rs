//! Defines the AccountRepository trait for account persistence operations.
//!
//! This trait abstracts the storage and retrieval of Account entities.
//! It is intended to be implemented by infrastructure layers such as databases or in-memory stores.
//! All methods are asynchronous to support non-blocking IO.
//! Used by application services to interact with account data.

use crate::domain::account::Account;

#[async_trait::async_trait]
pub trait AccountRepository: Send + Sync {
  /// Finds an account by its id.
  /// Returns Some(Account) if found, or None if not found.
  async fn find_by_id(&self, id: &str) -> Option<Account>;

  /// Saves the given account to the repository.
  /// Overwrites any existing account with the same id.
  async fn save(&self, account: &Account);
}

#[cfg(test)]
mod tests {
  struct TestRepo {
    accounts: std::collections::HashMap<std::string::String, super::super::super::account::Account>,
  }

  #[async_trait::async_trait]
  impl super::AccountRepository for TestRepo {
    async fn find_by_id(&self, id: &str) -> Option<super::super::super::account::Account> {
      self.accounts.get(id).cloned()
    }
    async fn save(&self, _account: &super::super::super::account::Account) {
      // Not actually mutating, just for trait compliance in test.
    }
  }

  #[tokio::test]
  async fn test_find_by_id() {
    let mut map = std::collections::HashMap::new();
    let mut acc = super::super::super::account::Account::new(std::string::String::from("id1"), std::string::String::from("owner1"));
    acc.deposit(100, 1);
    map.insert(std::string::String::from("id1"), acc.clone());
    let repo = TestRepo { accounts: map };
    let found = <TestRepo as super::AccountRepository>::find_by_id(&repo, "id1").await;
    std::assert!(found.is_some());
    std::assert_eq!(found.unwrap().balance(), 100);
  }
}
