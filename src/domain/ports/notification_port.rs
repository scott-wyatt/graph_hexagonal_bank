//! Defines the NotificationPort trait for sending notifications.
//!
//! This trait abstracts notification delivery mechanisms for accounts.
//! Implementations may send notifications via console, email, or other channels.
//! All methods are asynchronous to support non-blocking operations.
//! Used by application services to inform users about account events.

use crate::domain::account::Account;

#[async_trait::async_trait]
pub trait NotificationPort: Send + Sync {
  /// Sends a notification message for the given account.
  /// Implementations may deliver the message via various channels.
  async fn notify(&self, account: &Account, message: &str);
}

#[cfg(test)]
mod tests {

  struct TestNotifier {
    pub last_message: std::sync::Mutex<std::string::String>,
  }

  #[async_trait::async_trait]
  impl super::NotificationPort for TestNotifier {
    async fn notify(&self, account: &super::super::super::account::Account, message: &str) {
      let mut msg = self.last_message.lock().unwrap();
      *msg = std::format!("{}: {}", account.id, message);
    }
  }

  #[tokio::test]
  async fn test_notify() {
    let notifier = TestNotifier { last_message: std::sync::Mutex::new(std::string::String::new()) };
    let acc = super::super::super::account::Account::new(std::string::String::from("id1"), std::string::String::from("owner1"));
    <TestNotifier as super::NotificationPort>::notify(&notifier, &acc, "Hello!").await;
    let msg = notifier.last_message.lock().unwrap().clone();
    std::assert_eq!(msg, "id1: Hello!");
  }
}
