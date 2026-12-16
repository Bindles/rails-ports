#![forbid(unsafe_code)]
//! Migration safety checker shaped like the strong_migrations gem.
//!
//! ```
//! use strong_migrations::{Checker, Operation, Safety};
//!
//! let checker = Checker::new();
//! let safe = checker.check(&Operation::AddColumn {
//!     table: "users".to_string(),
//!     column: "bio".to_string(),
//!     default: None,
//!     nullable: true,
//! });
//! assert_eq!(safe.safety, Safety::Safe);
//! let dangerous = checker.check(&Operation::RemoveColumn {
//!     table: "users".to_string(),
//!     column: "bio".to_string(),
//! });
//! assert_eq!(dangerous.safety, Safety::Dangerous);
//! assert!(dangerous.safer_alternative.is_some());
//! ```

/// One migration operation to check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    AddColumn {
        table: String,
        column: String,
        default: Option<String>,
        nullable: bool,
    },
    RemoveColumn {
        table: String,
        column: String,
    },
    RenameColumn {
        table: String,
        from: String,
        to: String,
    },
    ChangeColumn {
        table: String,
        column: String,
    },
    AddIndex {
        table: String,
        columns: Vec<String>,
        concurrently: bool,
        algorithm: Option<String>,
    },
    RemoveIndex {
        table: String,
        columns: Vec<String>,
        concurrently: bool,
    },
    AddReference {
        table: String,
        column: String,
        foreign_key: bool,
    },
    Execute {
        sql: String,
    },
}

impl Operation {
    /// The name used by [`Checker::allow`].
    pub fn name(&self) -> &'static str {
        match self {
            Self::AddColumn { .. } => "add_column",
            Self::RemoveColumn { .. } => "remove_column",
            Self::RenameColumn { .. } => "rename_column",
            Self::ChangeColumn { .. } => "change_column",
            Self::AddIndex { .. } => "add_index",
            Self::RemoveIndex { .. } => "remove_index",
            Self::AddReference { .. } => "add_reference",
            Self::Execute { .. } => "execute",
        }
    }
}

/// Safety level for one operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Safety {
    Safe,
    Dangerous,
}

/// Result of checking one operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub operation: Operation,
    pub safety: Safety,
    pub reason: &'static str,
    pub safer_alternative: Option<&'static str>,
    pub allowlisted: bool,
}

/// Checker with an allowlist of operation names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Checker {
    pub allowlist: Vec<String>,
}

impl Checker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn allow(mut self, operation: &str) -> Self {
        self.allowlist.push(operation.to_string());
        self
    }

    pub fn allow_all(&mut self, operations: &[&str]) {
        self.allowlist
            .extend(operations.iter().map(|name| (*name).to_string()));
    }

    pub fn check(&self, operation: &Operation) -> Finding {
        if self.allowlist.iter().any(|name| name == operation.name()) {
            return Finding {
                operation: operation.clone(),
                safety: Safety::Safe,
                reason: "allowed by the caller's allowlist",
                safer_alternative: None,
                allowlisted: true,
            };
        }
        let (safety, reason, safer_alternative) = match operation {
            Operation::AddColumn { default, nullable, .. } => {
                if default.is_some() {
                    (
                        Safety::Dangerous,
                        "adding a column with a default can lock the table for a rewrite",
                        Some("add the column without a default, then backfill in batches"),
                    )
                } else if !nullable {
                    (
                        Safety::Dangerous,
                        "adding a NOT NULL column without a default fails on existing rows",
                        Some("add the column as nullable, backfill, then add the constraint"),
                    )
                } else {
                    (
                        Safety::Safe,
                        "adding a nullable column without a default is safe",
                        None,
                    )
                }
            }
            Operation::RemoveColumn { .. } => (
                Safety::Dangerous,
                "removing a column breaks running code that still reads it",
                Some("ignore the column in the application first, deploy, then remove it"),
            ),
            Operation::RenameColumn { .. } => (
                Safety::Dangerous,
                "renaming a column breaks running code during deploy",
                Some("add the new column, write to both, backfill, then drop the old one"),
            ),
            Operation::ChangeColumn { .. } => (
                Safety::Dangerous,
                "changing a column type can lock the table",
                Some("add a new column, backfill, switch reads and writes, then remove the old one"),
            ),
            Operation::AddIndex {
                concurrently,
                algorithm,
                ..
            } => {
                let safe_concurrently = *concurrently
                    || algorithm
                        .as_deref()
                        .is_some_and(|name| name.eq_ignore_ascii_case("concurrently"));
                if safe_concurrently {
                    (
                        Safety::Safe,
                        "the index is built concurrently",
                        None,
                    )
                } else {
                    (
                        Safety::Dangerous,
                        "adding an index without concurrently locks writes",
                        Some("build the index concurrently outside a transaction"),
                    )
                }
            }
            Operation::RemoveIndex { concurrently, .. } => {
                if *concurrently {
                    (
                        Safety::Safe,
                        "the index is removed concurrently",
                        None,
                    )
                } else {
                    (
                        Safety::Dangerous,
                        "removing an index without concurrently locks writes",
                        Some("remove the index concurrently outside a transaction"),
                    )
                }
            }
            Operation::AddReference { foreign_key, .. } => {
                if *foreign_key {
                    (
                        Safety::Dangerous,
                        "adding a foreign key validates all rows and locks writes",
                        Some("add the column without a foreign key, then add the constraint later"),
                    )
                } else {
                    (
                        Safety::Safe,
                        "adding a plain reference without a foreign key is safe",
                        None,
                    )
                }
            }
            Operation::Execute { .. } => (
                Safety::Dangerous,
                "arbitrary SQL can lock tables or break running code",
                Some("review the SQL and allowlist execute only when it is safe"),
            ),
        };
        Finding {
            operation: operation.clone(),
            safety,
            reason,
            safer_alternative,
            allowlisted: false,
        }
    }

    pub fn check_all(&self, operations: &[Operation]) -> Vec<Finding> {
        operations.iter().map(|operation| self.check(operation)).collect()
    }

    pub fn is_safe(&self, operation: &Operation) -> bool {
        self.check(operation).safety == Safety::Safe
    }
}
