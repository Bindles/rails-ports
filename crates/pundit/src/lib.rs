//! Authorization policies and scopes shaped like the
//! [`pundit`](https://github.com/varvet/pundit) gem.
//!
//! `pundit` gives Ruby applications policy objects: one object per record type
//! answers whether a user may run an action, and can narrow a list of records to
//! the ones the user may see. This crate keeps the same shape in Rust. A
//! [`Policy`] implementation supplies `can` for one record type and may override
//! `scope`; [`Pundit`] wraps a policy, tracks whether authorization and policy
//! scoping were verified, and returns explicit errors instead of raising
//! exceptions.
//!
//! ```
//! use pundit::{Policy, Pundit};
//!
//! struct Article {
//!     published: bool,
//!     author: &'static str,
//! }
//!
//! struct ArticlePolicy;
//!
//! impl Policy for ArticlePolicy {
//!     type Record = Article;
//!
//!     fn can(&self, action: &str, article: &Article) -> bool {
//!         match action {
//!             "show" => article.published,
//!             "edit" => article.author == "ada",
//!             _ => false,
//!         }
//!     }
//!
//!     fn scope<'a>(&self, records: &'a [Article]) -> Vec<&'a Article> {
//!         records.iter().filter(|article| article.published).collect()
//!     }
//! }
//!
//! let mut pundit = Pundit::new(ArticlePolicy);
//! let draft = Article { published: false, author: "ada" };
//! let live = Article { published: true, author: "grace" };
//!
//! assert!(!pundit.can("show", &draft));
//! assert!(pundit.can("edit", &draft));
//! let error = pundit.authorize("show", &draft).unwrap_err();
//! assert!(matches!(error, pundit::PolicyError::NotAuthorized { .. }));
//!
//! pundit.authorize("edit", &draft).unwrap();
//! pundit.verify_authorized().unwrap();
//!
//! let records = [draft, live];
//! let visible = pundit.scope(&records);
//! assert_eq!(visible.len(), 1);
//! pundit.verify_policy_scoped().unwrap();
//! ```
//!
//! ## Verification flags
//!
//! Pundit's Rails integration asks controllers to call `verify_authorized` and
//! `verify_policy_scoped` after an action. This crate keeps that state on each
//! [`Pundit`] value:
//!
//! - [`Pundit::authorize`] sets the authorized flag only when the policy allows
//!   the action. A denied action returns [`PolicyError::NotAuthorized`] and
//!   leaves the flags unchanged.
//! - [`Pundit::scope`] always sets the policy-scoped flag, including for an empty
//!   slice.
//! - [`Pundit::can`] does not change either flag.
//!
//! ## Limits
//!
//! - One policy type handles one record type through the associated
//!   [`Policy::Record`] type. There is no policy-name lookup or string-keyed
//!   registry; choose the policy type when you construct [`Pundit`].
//! - Policies are plain data and callbacks are not stored internally. The crate
//!   has no Rails controller, view helper, or `policy_scope` class lookup.
//! - Verification flags are per `Pundit` value and are not global or
//!   thread-local. Clone-free sharing across threads is left to the caller.
//! - Action and record values are passed through unchanged; empty action strings
//!   are legal and are given to the policy.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// A policy backed by a closure over [`serde_json::Value`] records.
///
/// This is a convenience for API-style records that are already JSON values.
/// It uses the default scope (all records). Implement [`Policy`] directly when
/// you need a custom scope or a typed record.
///
pub struct JsonPolicy<F> {
    decide: F,
}

impl<F> JsonPolicy<F>
where
    F: Fn(&str, &serde_json::Value) -> bool,
{
    /// Build a JSON policy from a closure `(action, record) -> allowed`.
    pub fn new(decide: F) -> Self {
        Self { decide }
    }
}

impl<F> JsonPolicy<F> {
    /// Consume the policy and return the closure.
    pub fn into_inner(self) -> F {
        self.decide
    }
}

impl<F> Policy for JsonPolicy<F>
where
    F: Fn(&str, &serde_json::Value) -> bool,
{
    type Record = serde_json::Value;

    fn can(&self, action: &str, record: &Self::Record) -> bool {
        (self.decide)(action, record)
    }
}

/// A Pundit-style authorization policy for one record type.
///
/// Implement `can` for allow/deny decisions. Override `scope` to filter a slice
/// of records; the default returns every record in input order.
pub trait Policy {
    /// Record type this policy authorizes.
    type Record;

    /// Return `true` when `action` is allowed on `record`.
    fn can(&self, action: &str, record: &Self::Record) -> bool;

    /// Return the records in `records` visible to the current actor, in the
    /// order the policy chooses. The default keeps all records in input order.
    fn scope<'a>(&self, records: &'a [Self::Record]) -> Vec<&'a Self::Record> {
        records.iter().collect()
    }
}

/// Errors returned by [`Pundit`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PolicyError {
    /// The policy denied `action` on a record of the named type.
    #[error("not authorized for `{action}` on {record}")]
    NotAuthorized {
        /// Action that was checked.
        action: String,
        /// `std::any::type_name` of the policy's record type.
        record: String,
    },
    /// No successful authorization check has happened on this [`Pundit`] value.
    #[error("authorization was not verified")]
    NotVerified,
    /// No policy scope call has happened on this [`Pundit`] value.
    #[error("policy scope was not verified")]
    NotScoped,
}

/// A policy wrapper with Pundit-style verification flags.
///
/// `Pundit<P>` delegates allow/deny and scope decisions to `P`. It remembers
/// whether at least one `authorize` call succeeded and whether `scope` was
/// called. State belongs to this value only.
#[derive(Debug)]
pub struct Pundit<P: Policy> {
    policy: P,
    authorized: bool,
    policy_scoped: bool,
}

impl<P: Policy> Pundit<P> {
    /// Wrap `policy`; both verification flags start as `false`.
    pub fn new(policy: P) -> Self {
        Self {
            policy,
            authorized: false,
            policy_scoped: false,
        }
    }

    /// Borrow the wrapped policy.
    pub fn policy(&self) -> &P {
        &self.policy
    }

    /// Mutably borrow the wrapped policy. Changing the policy does not change
    /// the verification flags.
    pub fn policy_mut(&mut self) -> &mut P {
        &mut self.policy
    }

    /// Consume the wrapper and return the policy. Verification flags are
    /// discarded.
    pub fn into_policy(self) -> P {
        self.policy
    }

    /// Ask the policy whether `action` is allowed on `record`, without changing
    /// the verification flags.
    pub fn can(&self, action: &str, record: &P::Record) -> bool {
        self.policy.can(action, record)
    }

    /// Authorize `action` on `record`.
    ///
    /// On success the authorized flag becomes `true` and `Ok(())` is returned.
    /// On denial the flags are left unchanged and
    /// [`PolicyError::NotAuthorized`] is returned with the exact action string
    /// and the record type name.
    pub fn authorize(&mut self, action: &str, record: &P::Record) -> Result<(), PolicyError> {
        if self.policy.can(action, record) {
            self.authorized = true;
            Ok(())
        } else {
            Err(PolicyError::NotAuthorized {
                action: action.to_owned(),
                record: std::any::type_name::<P::Record>().to_owned(),
            })
        }
    }

    /// Return the records visible through the policy's scope and mark policy
    /// scoping as verified.
    ///
    /// Calling `scope` with an empty slice still sets the flag.
    pub fn scope<'a>(&mut self, records: &'a [P::Record]) -> Vec<&'a P::Record> {
        self.policy_scoped = true;
        self.policy.scope(records)
    }

    /// Whether an `authorize` call has succeeded on this value.
    pub fn is_authorized(&self) -> bool {
        self.authorized
    }

    /// Whether `scope` has been called on this value.
    pub fn is_policy_scoped(&self) -> bool {
        self.policy_scoped
    }

    /// Require a successful `authorize` call; otherwise return
    /// [`PolicyError::NotVerified`].
    pub fn verify_authorized(&self) -> Result<(), PolicyError> {
        if self.authorized {
            Ok(())
        } else {
            Err(PolicyError::NotVerified)
        }
    }

    /// Require a `scope` call; otherwise return [`PolicyError::NotScoped`].
    pub fn verify_policy_scoped(&self) -> Result<(), PolicyError> {
        if self.policy_scoped {
            Ok(())
        } else {
            Err(PolicyError::NotScoped)
        }
    }
}
