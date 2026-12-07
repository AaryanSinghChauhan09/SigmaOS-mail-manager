//! SigmaOS mail-manager — email client configuration.
//!
//! Manages email accounts (IMAP/SMTP), signatures, filters, and
//! account settings with JSON persistence.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MailError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Account not found: {0}")]
    AccountNotFound(String),
}

/// Connection security.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Security {
    None,
    Tls,
    StartTls,
}

/// Email account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    /// Account ID.
    pub id: String,
    /// Account name.
    pub name: String,
    /// Email address.
    pub email: String,
    /// IMAP server.
    pub imap_server: String,
    /// IMAP port.
    pub imap_port: u16,
    /// IMAP security.
    pub imap_security: Security,
    /// SMTP server.
    pub smtp_server: String,
    /// SMTP port.
    pub smtp_port: u16,
    /// SMTP security.
    pub smtp_security: Security,
    /// Enabled.
    pub enabled: bool,
    /// Signature.
    pub signature: Option<String>,
}

/// Email filter rule.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Filter {
    /// Filter ID.
    pub id: String,
    /// Account ID.
    pub account_id: String,
    /// Filter name.
    pub name: String,
    /// Condition (subject/from/body).
    pub condition: String,
    /// Action (move/tag/delete).
    pub action: String,
    /// Enabled.
    pub enabled: bool,
}

/// Mail manager state.
pub struct MailManager {
    /// Accounts.
    pub accounts: HashMap<String, Account>,
    /// Filters.
    pub filters: Vec<Filter>,
    /// Default account ID.
    pub default_account: Option<String>,
    /// State file path.
    pub state_path: PathBuf,
}

impl MailManager {
    pub fn new(state_path: PathBuf) -> Result<Self, MailError> {
        let mut accounts = HashMap::new();
        let mut filters = Vec::new();
        let mut default_account = None;

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                accounts: Vec<Account>,
                filters: Vec<Filter>,
                default_account: Option<String>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for a in p.accounts {
                    accounts.insert(a.id.clone(), a);
                }
                filters = p.filters;
                default_account = p.default_account;
            }
        }

        Ok(Self {
            accounts,
            filters,
            default_account,
            state_path,
        })
    }

    pub fn save(&self) -> Result<(), MailError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            accounts: Vec<&'a Account>,
            filters: &'a [Filter],
            default_account: &'a Option<String>,
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            accounts: self.accounts.values().collect(),
            filters: &self.filters,
            default_account: &self.default_account,
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    pub fn add_account(&mut self, account: Account) {
        self.accounts.insert(account.id.clone(), account);
    }

    pub fn remove_account(&mut self, id: &str) -> Result<(), MailError> {
        self.accounts
            .remove(id)
            .ok_or_else(|| MailError::AccountNotFound(id.to_string()))?;
        self.filters.retain(|f| f.account_id != id);
        if self.default_account.as_ref() == Some(&id.to_string()) {
            self.default_account = None;
        }
        Ok(())
    }

    pub fn set_default_account(&mut self, id: &str) -> Result<(), MailError> {
        if !self.accounts.contains_key(id) {
            return Err(MailError::AccountNotFound(id.to_string()));
        }
        self.default_account = Some(id.to_string());
        Ok(())
    }

    pub fn add_filter(&mut self, filter: Filter) {
        self.filters.push(filter);
    }

    pub fn remove_filter(&mut self, id: &str) {
        self.filters.retain(|f| f.id != id);
    }

    pub fn get_account(&self, id: &str) -> Option<&Account> {
        self.accounts.get(id)
    }

    pub fn filters_for_account(&self, account_id: &str) -> Vec<&Filter> {
        self.filters
            .iter()
            .filter(|f| f.account_id == account_id)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("mail-manager.json");
        let mgr = MailManager::new(path).unwrap();
        assert_eq!(mgr.accounts.len(), 0);
    }

    #[test]
    fn test_add_account() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("mail-manager.json");
        let mut mgr = MailManager::new(path).unwrap();
        let account = Account {
            id: "user@example.com".to_string(),
            name: "User".to_string(),
            email: "user@example.com".to_string(),
            imap_server: "imap.example.com".to_string(),
            imap_port: 993,
            imap_security: Security::Tls,
            smtp_server: "smtp.example.com".to_string(),
            smtp_port: 587,
            smtp_security: Security::StartTls,
            enabled: true,
            signature: None,
        };
        mgr.add_account(account);
        assert_eq!(mgr.accounts.len(), 1);
    }

    #[test]
    fn test_set_default() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("mail-manager.json");
        let mut mgr = MailManager::new(path).unwrap();
        mgr.add_account(Account {
            id: "user@example.com".to_string(),
            name: "User".to_string(),
            email: "user@example.com".to_string(),
            imap_server: "imap.example.com".to_string(),
            imap_port: 993,
            imap_security: Security::Tls,
            smtp_server: "smtp.example.com".to_string(),
            smtp_port: 587,
            smtp_security: Security::StartTls,
            enabled: true,
            signature: None,
        });
        mgr.set_default_account("user@example.com").unwrap();
        assert_eq!(mgr.default_account, Some("user@example.com".to_string()));
    }

    #[test]
    fn test_add_filter() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("mail-manager.json");
        let mut mgr = MailManager::new(path).unwrap();
        mgr.add_filter(Filter {
            id: "filter1".to_string(),
            account_id: "user@example.com".to_string(),
            name: "Spam filter".to_string(),
            condition: "subject:spam".to_string(),
            action: "delete".to_string(),
            enabled: true,
        });
        assert_eq!(mgr.filters.len(), 1);
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("mail-manager.json");
        let mut mgr = MailManager::new(path.clone()).unwrap();
        mgr.add_account(Account {
            id: "user@example.com".to_string(),
            name: "User".to_string(),
            email: "user@example.com".to_string(),
            imap_server: "imap.example.com".to_string(),
            imap_port: 993,
            imap_security: Security::Tls,
            smtp_server: "smtp.example.com".to_string(),
            smtp_port: 587,
            smtp_security: Security::StartTls,
            enabled: true,
            signature: None,
        });
        mgr.save().unwrap();
        let loaded = MailManager::new(path).unwrap();
        assert_eq!(loaded.accounts.len(), 1);
    }
}
