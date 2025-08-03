//! Defines the BankService struct for account operations.
//!
//! BankService coordinates deposit and withdrawal actions for accounts.
//! It interacts with repository and notification ports to persist changes and inform users.
//! All operations are asynchronous and return Result for error handling.
//! Intended for use as the main application service for banking logic.

pub struct BankService<R: crate::domain::ports::account_repository::AccountRepository, N: crate::domain::ports::notification_port::NotificationPort> {
  pub(crate) repo: R,
  notifier: N,
}

impl<R: crate::domain::ports::account_repository::AccountRepository, N: crate::domain::ports::notification_port::NotificationPort> BankService<R, N> {
  /// Constructs a new BankService with the provided repository and notifier.
  pub fn new(repo: R, notifier: N) -> Self {
    Self { repo, notifier }
  }

  /// Deposits the specified amount into the account with the given id and timestamp.
  /// Notifies the account owner upon success.
  /// Returns an error if the account is not found.
  pub async fn deposit(&self, account_id: &str, amount: u64, timestamp: u64) -> Result<(), String> {
    let mut account = self.repo.find_by_id(account_id).await.ok_or("Not found")?;
    account.deposit(amount, timestamp);
    self.repo.save(&account).await;
    self.notifier.notify(&account, "Deposit successful").await;
    Ok(())
  }

  /// Withdraws the specified amount from the account with the given id and timestamp.
  /// Notifies the account owner upon success.
  /// Returns an error if the account is not found or if withdrawal fails.
  pub async fn withdraw(&self, account_id: &str, amount: u64, timestamp: u64) -> Result<(), String> {
    let mut account = self.repo.find_by_id(account_id).await.ok_or("Not found")?;
    account.withdraw(amount, timestamp)?;
    self.repo.save(&account).await;
    self.notifier.notify(&account, "Withdrawal successful").await;
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  struct TestRepo {
    account: std::sync::Mutex<crate::domain::account::Account>,
  }

  #[async_trait::async_trait]
  impl crate::domain::ports::account_repository::AccountRepository for TestRepo {
    async fn find_by_id(&self, id: &str) -> Option<crate::domain::account::Account> {
      let acc = self.account.lock().unwrap();
      if acc.id == id { Some(acc.clone()) } else { None }
    }
    async fn save(&self, account: &crate::domain::account::Account) {
      let mut acc = self.account.lock().unwrap();
      *acc = account.clone();
    }
  }

  struct TestNotifier {
    pub last_message: std::sync::Mutex<std::string::String>,
  }

  #[async_trait::async_trait]
  impl crate::domain::ports::notification_port::NotificationPort for TestNotifier {
    async fn notify(&self, account: &crate::domain::account::Account, message: &str) {
      let mut msg = self.last_message.lock().unwrap();
      *msg = format!("{}: {}", account.id, message);
    }
  }

  #[tokio::test]
  async fn test_deposit_and_withdraw() {
    let acc = crate::domain::account::Account::new(std::string::String::from("id1"), std::string::String::from("owner1"));
    let repo = TestRepo { account: std::sync::Mutex::new(acc.clone()) };
    let notifier = TestNotifier { last_message: std::sync::Mutex::new(std::string::String::new()) };
    let service = super::BankService::new(repo, notifier);

    service.deposit("id1", 100, 1).await.unwrap();
    service.withdraw("id1", 40, 2).await.unwrap();

    let acc = <TestRepo as crate::domain::ports::account_repository::AccountRepository>::find_by_id(&service.repo, "id1").await.unwrap();
    std::assert_eq!(acc.balance(), 60);

    let msg = service.notifier.last_message.lock().unwrap().clone();
    std::assert!(msg.contains("Withdrawal successful"));
  }

  #[tokio::test]
  async fn test_withdraw_insufficient_funds() {
    let acc = crate::domain::account::Account::new(std::string::String::from("id2"), std::string::String::from("owner2"));
    let repo = TestRepo { account: std::sync::Mutex::new(acc.clone()) };
    let notifier = TestNotifier { last_message: std::sync::Mutex::new(std::string::String::new()) };
    let service = super::BankService::new(repo, notifier);

    let result = service.withdraw("id2", 100, 1).await;
    std::assert!(result.is_err());
    std::assert_eq!(result.unwrap_err(), "Insufficient funds");
  }
}
