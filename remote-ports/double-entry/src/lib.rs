//! A Rust port of the [`double_entry`](https://github.com/envato/double_entry) gem.
//!
//! A [`Ledger`] records transfers between accounts. Every transfer writes two
//! [`Line`] values, one negative on the source account and one positive on the
//! destination account, and keeps a running balance for each account.
//!
//! ```
//! use double_entry::{Account, Config, Ledger, TransferRequest};
//!
//! let config = Config::new()
//!     .account("checking", "USD", false)
//!     .account("savings", "USD", true)
//!     .transfer("checking", "savings", "deposit");
//! let mut ledger = Ledger::new(config);
//! let checking = Account::new("checking", "user:1");
//! let savings = Account::new("savings", "user:1");
//! ledger
//!     .transfer(TransferRequest::new(500, checking, savings, "deposit"))
//!     .expect("transfer");
//! assert_eq!(ledger.balance(&Account::new("savings", "user:1")), Ok(500));
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::fmt;

/// A configured account type, before it is scoped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountDef {
    /// The account identifier, such as `"savings"`.
    pub identifier: String,
    /// The currency code, such as `"USD"`.
    pub currency: String,
    /// When true, a transfer cannot make this account negative.
    pub positive_only: bool,
}

impl AccountDef {
    /// Creates an account definition that allows a negative balance.
    pub fn new(identifier: impl Into<String>, currency: impl Into<String>) -> Self {
        Self {
            identifier: identifier.into(),
            currency: currency.into(),
            positive_only: false,
        }
    }

    /// Makes this account refuse a transfer that would make it negative.
    pub fn positive_only(mut self) -> Self {
        self.positive_only = true;
        self
    }
}

/// One account: an account type plus a scope such as `"user:1"`.
///
/// An empty scope is an unscoped account.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Account {
    /// The configured account identifier.
    pub identifier: String,
    /// The scope key. Empty for an unscoped account.
    pub scope: String,
}

impl Account {
    /// Creates an account with a scope.
    pub fn new(identifier: impl Into<String>, scope: impl Into<String>) -> Self {
        Self {
            identifier: identifier.into(),
            scope: scope.into(),
        }
    }

    /// Creates an account with an empty scope.
    pub fn unscoped(identifier: impl Into<String>) -> Self {
        Self {
            identifier: identifier.into(),
            scope: String::new(),
        }
    }
}

/// One allowed transfer between account types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferDef {
    /// Source account identifier.
    pub from: String,
    /// Destination account identifier.
    pub to: String,
    /// Business code for this kind of transfer.
    pub code: String,
}

/// Account definitions and the transfers they allow.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Config {
    accounts: BTreeMap<String, AccountDef>,
    transfers: Vec<TransferDef>,
}

impl Config {
    /// Creates an empty configuration.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds or replaces an account definition.
    pub fn account(mut self, identifier: &str, currency: &str, positive_only: bool) -> Self {
        let def = AccountDef {
            identifier: identifier.to_string(),
            currency: currency.to_string(),
            positive_only,
        };
        let _ = self.accounts.insert(def.identifier.clone(), def);
        self
    }

    /// Allows a transfer from one account identifier to another under a code.
    pub fn transfer(mut self, from: &str, to: &str, code: &str) -> Self {
        self.transfers.push(TransferDef {
            from: from.to_string(),
            to: to.to_string(),
            code: code.to_string(),
        });
        self
    }

    /// Returns the definition for an account identifier.
    pub fn account_def(&self, identifier: &str) -> Option<&AccountDef> {
        self.accounts.get(identifier)
    }
}

/// One transfer to record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferRequest {
    /// Amount in minor units. It must be positive.
    pub amount: i64,
    /// Source account.
    pub from: Account,
    /// Destination account.
    pub to: Account,
    /// Business code. It must match a transfer in the [`Config`].
    pub code: String,
    /// Free-form labels copied to both lines.
    pub metadata: BTreeMap<String, String>,
}

impl TransferRequest {
    /// Creates a request with no metadata.
    pub fn new(amount: i64, from: Account, to: Account, code: impl Into<String>) -> Self {
        Self {
            amount,
            from,
            to,
            code: code.into(),
            metadata: BTreeMap::new(),
        }
    }

    /// Adds one metadata entry.
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        let _ = self.metadata.insert(key.into(), value.into());
        self
    }
}

/// One side of a transfer, with the running balance after this line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The transfer that produced this line.
    pub transfer_id: u64,
    /// The account this line belongs to.
    pub account: Account,
    /// Signed amount: negative on the source, positive on the destination.
    pub amount: i64,
    /// Running balance of the account after this line.
    pub balance: i64,
    /// Currency code of the account.
    pub currency: String,
    /// Business code of the transfer.
    pub code: String,
    /// Free-form labels of the transfer.
    pub metadata: BTreeMap<String, String>,
}

/// A recorded transfer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transfer {
    /// Transfer number, starting at 1.
    pub id: u64,
    /// Amount in minor units.
    pub amount: i64,
    /// Currency code shared by both accounts.
    pub currency: String,
    /// Source account.
    pub from: Account,
    /// Destination account.
    pub to: Account,
    /// Business code.
    pub code: String,
    /// Free-form labels.
    pub metadata: BTreeMap<String, String>,
}

/// Why a transfer was rejected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LedgerError {
    /// The amount is zero or negative.
    InvalidAmount,
    /// Source and destination are the same account.
    SameAccount,
    /// The account identifier is not in the [`Config`].
    UnknownAccount(String),
    /// The configuration does not allow this source, destination and code.
    TransferNotAllowed {
        /// Source account identifier.
        from: String,
        /// Destination account identifier.
        to: String,
        /// Requested business code.
        code: String,
    },
    /// The two accounts use different currencies.
    CurrencyMismatch {
        /// Currency of the source account.
        from: String,
        /// Currency of the destination account.
        to: String,
    },
    /// A positive-only source account would go below zero.
    InsufficientFunds {
        /// The source account.
        account: Account,
        /// Balance before the transfer.
        balance: i64,
        /// Requested amount.
        amount: i64,
    },
    /// A balance would leave the `i64` range.
    Overflow,
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAmount => f.write_str("transfer amount must be positive"),
            Self::SameAccount => f.write_str("from and to are the same account"),
            Self::UnknownAccount(id) => write!(f, "account type {id:?} is not configured"),
            Self::TransferNotAllowed { from, to, code } => {
                write!(
                    f,
                    "transfer {code:?} from {from:?} to {to:?} is not allowed"
                )
            }
            Self::CurrencyMismatch { from, to } => {
                write!(f, "currencies differ: {from} and {to}")
            }
            Self::InsufficientFunds {
                account,
                balance,
                amount,
            } => {
                let name = format!("{}:{}", account.identifier, account.scope);
                write!(f, "account {name} has {balance} and cannot send {amount}")
            }
            Self::Overflow => f.write_str("balance overflow"),
        }
    }
}

impl std::error::Error for LedgerError {}

/// An in-memory double-entry ledger.
#[derive(Clone, Debug)]
pub struct Ledger {
    config: Config,
    balances: BTreeMap<Account, i64>,
    lines: Vec<Line>,
    line_indices: BTreeMap<Account, Vec<usize>>,
    transfers: Vec<Transfer>,
    next_transfer_id: u64,
}

impl Ledger {
    /// Creates an empty ledger for a configuration.
    pub fn new(config: Config) -> Self {
        Self {
            config,
            balances: BTreeMap::new(),
            lines: Vec::new(),
            line_indices: BTreeMap::new(),
            transfers: Vec::new(),
            next_transfer_id: 1,
        }
    }

    /// Returns the configuration.
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Returns the current balance of a configured account.
    ///
    /// A configured account with no lines has balance 0.
    pub fn balance(&self, account: &Account) -> Result<i64, LedgerError> {
        let _ = self.def(&account.identifier)?;
        Ok(self.balances.get(account).copied().unwrap_or(0))
    }

    /// Returns the lines of an account in the order they were recorded.
    pub fn lines(&self, account: &Account) -> Vec<&Line> {
        match self.line_indices.get(account) {
            Some(indices) => indices.iter().map(|&index| &self.lines[index]).collect(),
            None => Vec::new(),
        }
    }

    /// Returns every line in the order it was recorded.
    pub fn all_lines(&self) -> &[Line] {
        &self.lines
    }

    /// Returns every recorded transfer in order.
    pub fn transfers(&self) -> &[Transfer] {
        &self.transfers
    }

    fn def(&self, identifier: &str) -> Result<&AccountDef, LedgerError> {
        self.config
            .accounts
            .get(identifier)
            .ok_or_else(|| LedgerError::UnknownAccount(identifier.to_string()))
    }

    /// Validates and records a transfer.
    ///
    /// On error the ledger is unchanged. A positive-only source account refuses
    /// a transfer that would make its balance negative.
    pub fn transfer(&mut self, request: TransferRequest) -> Result<Transfer, LedgerError> {
        if request.amount <= 0 {
            return Err(LedgerError::InvalidAmount);
        }
        if request.from == request.to {
            return Err(LedgerError::SameAccount);
        }
        let from_def = self.def(&request.from.identifier)?;
        let to_def = self.def(&request.to.identifier)?;
        if from_def.currency != to_def.currency {
            return Err(LedgerError::CurrencyMismatch {
                from: from_def.currency.clone(),
                to: to_def.currency.clone(),
            });
        }
        let allowed = self.config.transfers.iter().any(|def| {
            def.from == request.from.identifier
                && def.to == request.to.identifier
                && def.code == request.code
        });
        if !allowed {
            return Err(LedgerError::TransferNotAllowed {
                from: request.from.identifier.clone(),
                to: request.to.identifier.clone(),
                code: request.code.clone(),
            });
        }
        let currency = from_def.currency.clone();
        let positive_only = from_def.positive_only;
        let from_balance = self.balances.get(&request.from).copied().unwrap_or(0);
        let to_balance = self.balances.get(&request.to).copied().unwrap_or(0);
        let new_from = from_balance
            .checked_sub(request.amount)
            .ok_or(LedgerError::Overflow)?;
        let new_to = to_balance
            .checked_add(request.amount)
            .ok_or(LedgerError::Overflow)?;
        if positive_only && new_from < 0 {
            return Err(LedgerError::InsufficientFunds {
                account: request.from.clone(),
                balance: from_balance,
                amount: request.amount,
            });
        }
        let transfer_id = self.next_transfer_id;
        self.next_transfer_id += 1;
        let source_line = Line {
            transfer_id,
            account: request.from.clone(),
            amount: -request.amount,
            balance: new_from,
            currency: currency.clone(),
            code: request.code.clone(),
            metadata: request.metadata.clone(),
        };
        let target_line = Line {
            transfer_id,
            account: request.to.clone(),
            amount: request.amount,
            balance: new_to,
            currency: currency.clone(),
            code: request.code.clone(),
            metadata: request.metadata.clone(),
        };
        let transfer = Transfer {
            id: transfer_id,
            amount: request.amount,
            currency,
            from: request.from.clone(),
            to: request.to.clone(),
            code: request.code.clone(),
            metadata: request.metadata,
        };
        let source_index = self.lines.len();
        let target_index = source_index + 1;
        self.line_indices
            .entry(source_line.account.clone())
            .or_default()
            .push(source_index);
        self.line_indices
            .entry(target_line.account.clone())
            .or_default()
            .push(target_index);
        let _ = self.balances.insert(request.from, new_from);
        let _ = self.balances.insert(request.to, new_to);
        self.lines.push(source_line);
        self.lines.push(target_line);
        self.transfers.push(transfer.clone());
        Ok(transfer)
    }
}
