//! Entry point for the banking application.
//!
//! Initializes repository, notifier, and service components.
//! Demonstrates basic account creation, deposit, and withdrawal operations.
//! Uses fully qualified paths for all items per coding standards.
//! All operations are asynchronous and executed in the Tokio runtime.

mod domain;
mod application;
mod infra;

#[tokio::main]
async fn main() {
  // Create a new in-memory repository for accounts.
  let repo = infra::repo::in_memory_repo::InMemoryRepo::new();
  // Create a console notifier for notifications.
  let notifier = infra::notifier::console_notifier::ConsoleNotifier;
  // Initialize the bank service with the repository and notifier.
  let service = application::bank_service::BankService::new(repo, notifier);

  // Create a new account for Alice.
  let account = domain::account::Account::new(std::string::String::from("acc123"), std::string::String::from("Alice"));
  // Save the account to the repository.
  <infra::repo::in_memory_repo::InMemoryRepo as domain::ports::account_repository::AccountRepository>::save(&service.repo, &account).await;

  // Deposit funds into Alice's account.
  service.deposit("acc123", 100, 1).await.unwrap();
  // Withdraw funds from Alice's account.
  service.withdraw("acc123", 30, 1).await.unwrap();
}
