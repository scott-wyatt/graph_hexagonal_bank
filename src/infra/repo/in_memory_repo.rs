//! Implements the InMemoryRepo struct for in-memory account storage.
//!
//! InMemoryRepo provides a thread-safe, in-memory HashMap for Account entities.
//! Suitable for testing, prototyping, or scenarios where persistence is not required.
//! Implements the AccountRepository trait for integration with application services.
//! Uses Tokio synchronization primitives for async compatibility.

pub struct InMemoryRepo {
  data: tokio::sync::RwLock<std::collections::HashMap<String, crate::domain::account::Account>>,
}

impl InMemoryRepo {
  /// Creates a new, empty in-memory repository for accounts.
  pub fn new() -> Self {
    Self { data: tokio::sync::RwLock::new(std::collections::HashMap::new()) }
  }
}

#[async_trait::async_trait]
impl crate::domain::ports::account_repository::AccountRepository for InMemoryRepo {
  /// Finds an account by id in the in-memory repository.
  async fn find_by_id(&self, id: &str) -> Option<crate::domain::account::Account> {
    let data = self.data.read().await;
    data.get(id).cloned()
  }

  /// Saves the given account to the in-memory repository.
  async fn save(&self, account: &crate::domain::account::Account) {
    let mut data = self.data.write().await;
    data.insert(account.id.clone(), account.clone());
  }
}

#[cfg(test)]
mod tests {

  #[tokio::test]
  async fn test_save_and_find() {
    let repo = super::InMemoryRepo::new();
    let mut acc = crate::domain::account::Account::new(std::string::String::from("id1"), std::string::String::from("owner1"));
    acc.deposit(100, 1);
    <super::InMemoryRepo as crate::domain::ports::account_repository::AccountRepository>::save(&repo, &acc).await;
    let found = <super::InMemoryRepo as crate::domain::ports::account_repository::AccountRepository>::find_by_id(&repo, "id1").await;
    std::assert!(found.is_some());
    std::assert_eq!(found.unwrap().balance(), 100);
  }

  #[tokio::test]
  async fn test_find_missing() {
    let repo = super::InMemoryRepo::new();
    let found = <super::InMemoryRepo as crate::domain::ports::account_repository::AccountRepository>::find_by_id(&repo, "missing").await;
    std::assert!(found.is_none());
  }
}
