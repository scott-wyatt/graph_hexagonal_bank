//! Implements the ConsoleNotifier struct for notification via stdout.
//!
//! ConsoleNotifier is a simple implementation of NotificationPort.
//! It prints notification messages to the standard output for demonstration or debugging.
//! Used in development or testing environments where persistent notification is not required.
//! Integrates with the domain layer via trait implementation.

pub struct ConsoleNotifier;

#[async_trait::async_trait]
impl crate::domain::ports::notification_port::NotificationPort for ConsoleNotifier {
  /// Prints a notification message for the given account to standard output.
  async fn notify(&self, account: &crate::domain::account::Account, message: &str) {
    std::println!("[NOTIFY] Account {}: {}", account.id, message);
  }
}

#[cfg(test)]
mod tests {

  #[tokio::test]
  async fn test_notify_prints() {
    let notifier = super::ConsoleNotifier;
    let acc = crate::domain::account::Account::new(std::string::String::from("id1"), std::string::String::from("owner1"));
    // Fully qualified trait method call for notify
    <super::ConsoleNotifier as crate::domain::ports::notification_port::NotificationPort>::notify(&notifier, &acc, "Test message").await;
    // No assertion: just ensures no panic and println! executes.
  }
}
