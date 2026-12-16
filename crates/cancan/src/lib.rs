//! Authorization rules shaped like the [`cancancan`](https://github.com/CanCanCommunity/cancancan)
//! gem.
//!
//! An [`Ability`] is a list of allow and deny rules. Each rule names an action
//! and a subject, and may carry a condition (a closure over a JSON record).
//! Rules are evaluated from the last declared to the first, so a later rule
//! overrides an earlier one. `manage` matches every action and `all` matches
//! every subject.
//!
//! ```
//! use cancan::Ability;
//! use serde_json::json;
//!
//! let ability = Ability::new()
//!     .allow("read", "Post")
//!     .allow_when("update", "Post", |post| post["user_id"] == json!(1))
//!     .deny("destroy", "Post");
//!
//! assert!(ability.can("read", "Post"));
//! assert!(!ability.can("read", "User"));
//! assert!(ability.can_record("update", "Post", &json!({ "user_id": 1 })));
//! assert!(!ability.can_record("update", "Post", &json!({ "user_id": 2 })));
//! assert!(!ability.can_record("destroy", "Post", &json!({ "user_id": 1 })));
//! ```
//!
//! Class-level checks (`can`, `authorize`) ignore conditions: they return the
//! behaviour of the last rule whose action and subject match. Record checks
//! (`can_record`, `authorize_record`, `accessible_by`) evaluate conditions
//! against the record, skipping a conditional rule whose condition returns
//! `false` so that earlier rules can still apply.
//!
//! # Limits
//!
//! - Records are [`serde_json::Value`] objects and subjects are caller-provided
//!   strings; there is no model registry or SQL scope generation.
//! - `accessible_by` filters an in-memory slice and preserves its order.
//! - There are no action aliases (such as `read` covering `index`/`show`) and
//!   no `cannot` block DSL beyond `deny` / `deny_when`.
//! - Rules are immutable once built; clone an `Ability` before adding more
//!   rules to branch from a shared base.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::sync::Arc;

use serde_json::Value;
use thiserror::Error;

/// The error returned by [`Ability::authorize`] and
/// [`Ability::authorize_record`] when a rule denies the request.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("not authorized to {action} {subject}")]
pub struct Unauthorized {
    /// The action that was checked.
    pub action: String,
    /// The subject that was checked.
    pub subject: String,
}

type Condition = Arc<dyn Fn(&Value) -> bool + Send + Sync + 'static>;

#[derive(Clone)]
struct Rule {
    action: String,
    subject: String,
    allow: bool,
    condition: Option<Condition>,
}

impl Rule {
    fn matches(&self, action: &str, subject: &str) -> bool {
        (self.action == action || self.action == "manage")
            && (self.subject == subject || self.subject == "all")
    }

    fn passes(&self, record: &Value) -> bool {
        match &self.condition {
            Some(condition) => condition(record),
            None => true,
        }
    }
}

/// A set of allow and deny rules.
///
/// Cloning an `Ability` is cheap: the rules live behind an `Arc` and are only
/// copied when a clone is extended with more rules.
#[derive(Clone)]
pub struct Ability {
    rules: Arc<Vec<Rule>>,
}

impl Default for Ability {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for Ability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ability")
            .field("rules", &self.rules.len())
            .finish()
    }
}

impl Ability {
    /// Create an ability with no rules. Every check fails until a rule allows
    /// it.
    pub fn new() -> Ability {
        Ability {
            rules: Arc::new(Vec::new()),
        }
    }

    /// Allow `action` on `subject` without a condition.
    pub fn allow(mut self, action: &str, subject: &str) -> Ability {
        self.push(Rule {
            action: action.to_string(),
            subject: subject.to_string(),
            allow: true,
            condition: None,
        });
        self
    }

    /// Allow `action` on `subject` when `condition` returns `true` for the
    /// record.
    pub fn allow_when<F>(mut self, action: &str, subject: &str, condition: F) -> Ability
    where
        F: Fn(&Value) -> bool + Send + Sync + 'static,
    {
        self.push(Rule {
            action: action.to_string(),
            subject: subject.to_string(),
            allow: true,
            condition: Some(Arc::new(condition)),
        });
        self
    }

    /// Deny `action` on `subject` without a condition.
    pub fn deny(mut self, action: &str, subject: &str) -> Ability {
        self.push(Rule {
            action: action.to_string(),
            subject: subject.to_string(),
            allow: false,
            condition: None,
        });
        self
    }

    /// Deny `action` on `subject` when `condition` returns `true` for the
    /// record.
    pub fn deny_when<F>(mut self, action: &str, subject: &str, condition: F) -> Ability
    where
        F: Fn(&Value) -> bool + Send + Sync + 'static,
    {
        self.push(Rule {
            action: action.to_string(),
            subject: subject.to_string(),
            allow: false,
            condition: Some(Arc::new(condition)),
        });
        self
    }

    fn push(&mut self, rule: Rule) {
        Arc::make_mut(&mut self.rules).push(rule);
    }

    /// Class-level check without a record. Conditions are ignored: the result
    /// is the behaviour of the last rule matching `action` and `subject`.
    pub fn can(&self, action: &str, subject: &str) -> bool {
        self.rules
            .iter()
            .rev()
            .find(|rule| rule.matches(action, subject))
            .is_some_and(|rule| rule.allow)
    }

    /// Record-level check. Walks rules from last to first and returns the
    /// behaviour of the first matching rule whose condition passes. Returns
    /// `false` when no rule applies.
    pub fn can_record(&self, action: &str, subject: &str, record: &Value) -> bool {
        self.rules
            .iter()
            .rev()
            .find(|rule| rule.matches(action, subject) && rule.passes(record))
            .is_some_and(|rule| rule.allow)
    }

    /// Class-level authorization. Returns [`Unauthorized`] when [`Self::can`]
    /// is `false`.
    pub fn authorize(&self, action: &str, subject: &str) -> Result<(), Unauthorized> {
        if self.can(action, subject) {
            Ok(())
        } else {
            Err(Unauthorized {
                action: action.to_string(),
                subject: subject.to_string(),
            })
        }
    }

    /// Record-level authorization. Returns [`Unauthorized`] when
    /// [`Self::can_record`] is `false`.
    pub fn authorize_record(
        &self,
        action: &str,
        subject: &str,
        record: &Value,
    ) -> Result<(), Unauthorized> {
        if self.can_record(action, subject, record) {
            Ok(())
        } else {
            Err(Unauthorized {
                action: action.to_string(),
                subject: subject.to_string(),
            })
        }
    }

    /// Return the records for which `action` on `subject` is allowed,
    /// preserving their original order.
    pub fn accessible_by<'a>(
        &self,
        action: &str,
        subject: &str,
        records: &'a [Value],
    ) -> Vec<&'a Value> {
        records
            .iter()
            .filter(|record| self.can_record(action, subject, record))
            .collect()
    }
}
