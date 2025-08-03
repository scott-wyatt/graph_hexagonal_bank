//! Tests for the BankService struct and related components.
//!
//! These tests verify deposit and withdrawal logic, including notifications and error handling.
//! Uses test implementations of repository and notifier traits for isolation.
//! Ensures correct balance updates and notification delivery for account operations.
//! Includes checks for insufficient funds and expected error messages.

struct TestRepo {
  accounts: std::sync::Arc<tokio::sync::Mutex<Vec<my_bank::domain::account::Account>>>,
}

#[async_trait::async_trait]
impl my_bank::domain::ports::account_repository::AccountRepository for TestRepo {
  async fn find_by_id(&self, id: &str) -> Option<my_bank::domain::account::Account> {
    let data = self.accounts.lock().await;
    data.iter().find(|a| a.id == id).cloned()
  }

  async fn save(&self, account: &my_bank::domain::account::Account) {
    let mut data = self.accounts.lock().await;
    if let Some(existing) = data.iter_mut().find(|a| a.id == account.id) {
      *existing = account.clone();
    } else {
      data.push(account.clone());
    }
  }
}

struct TestNotifier {
  pub notifications: std::sync::Arc<tokio::sync::Mutex<Vec<String>>>,
}

#[async_trait::async_trait]
impl my_bank::domain::ports::notification_port::NotificationPort for TestNotifier {
  async fn notify(&self, account: &my_bank::domain::account::Account, message: &str) {
    let mut notif = self.notifications.lock().await;
    notif.push(format!("{}: {}", account.id, message));
  }
}

/// Tests deposit and withdrawal operations on an account.
/// Verifies that the balance is updated correctly and notifications are sent.
#[tokio::test]
async fn test_deposit_and_withdrawal() {
  let mut account = my_bank::domain::account::Account::new("acc001".into(), "Test User".into());
  account.deposit(100, 1);
  let accounts = std::sync::Arc::new(tokio::sync::Mutex::new(vec![account.clone()]));
  let notifications = std::sync::Arc::new(tokio::sync::Mutex::new(vec![]));

  let repo = TestRepo { accounts: accounts.clone() };
  let notifier = TestNotifier { notifications: notifications.clone() };

  let service = my_bank::application::bank_service::BankService::new(repo, notifier);

  service.deposit("acc001", 100, 2).await.unwrap();
  service.withdraw("acc001", 40, 3).await.unwrap();

  let final_account = accounts.lock().await.iter().find(|a| a.id == "acc001").unwrap().clone();
  assert_eq!(final_account.balance(), 160); // 100 + 100 - 40

  let logs = notifications.lock().await.clone();
  assert_eq!(logs.len(), 2);
  assert!(logs[0].contains("Deposit successful"));
  assert!(logs[1].contains("Withdrawal successful"));
}

/// Tests withdrawal with insufficient funds.
/// Verifies that an error is returned and no withdrawal occurs.
#[tokio::test]
async fn test_withdraw_insufficient_funds() {
  let mut account = my_bank::domain::account::Account::new("acc002".into(), "Poor User".into());
  account.deposit(10, 1);
  let accounts = std::sync::Arc::new(tokio::sync::Mutex::new(vec![account.clone()]));
  let notifications = std::sync::Arc::new(tokio::sync::Mutex::new(vec![]));

  let repo = TestRepo { accounts };
  let notifier = TestNotifier { notifications };

  let service = my_bank::application::bank_service::BankService::new(repo, notifier);

  let result = service.withdraw("acc002", 100, 2).await;
  assert!(result.is_err());
  assert_eq!(result.unwrap_err(), "Insufficient funds");
}
