#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Service objects and organizers shaped like Ruby's
//! [interactor](https://github.com/collectiveidea/interactor) gem.
//!
//! An [`Interactor`] performs one step against a shared [`Context`]. A step
//! signals failure by returning an [`Error`] (normally from [`Context::fail`]),
//! and an [`Organizer`] runs several steps in order, rolling back the steps
//! that already succeeded (in reverse order) when one fails.
//!
//! ```
//! use interactor::{Context, Error, Interactor, Organizer};
//!
//! struct ValidateEmail;
//!
//! impl Interactor for ValidateEmail {
//!     fn call(&self, ctx: &mut Context) -> Result<(), Error> {
//!         if ctx.get_str("email").is_none() {
//!             return Err(ctx.fail("email", "is required"));
//!         }
//!         Ok(())
//!     }
//! }
//!
//! let mut ctx = Context::new();
//! ctx.set("email", "user@example.com");
//! let organizer = Organizer::new(vec![Box::new(ValidateEmail)]);
//! assert!(organizer.call(&mut ctx).is_ok());
//! assert!(!ctx.is_failure());
//! ```
//!
//! # Behaviour
//!
//! - `Context::fail(key, message)` records the failure on the context and
//!   returns it, so a step can write `return Err(ctx.fail("user", "missing"));`.
//! - `Organizer::call` clears any previous context failure, runs interactors
//!   in order, and on the first error calls `rollback(ctx)` on the previously
//!   succeeded interactors from last to first. The failing interactor and all
//!   later ones are not called or rolled back.
//! - The original error is returned and stored as the context failure; a
//!   rollback that calls `ctx.fail(...)` cannot replace it.
//!
//! # Limits
//!
//! - Context values are `serde_json::Value`, not arbitrary Rust objects. Use
//!   `set`, `get_str`, `get_i64` and `get_bool` helpers.
//! - Interactors are synchronous. Async service objects need a runtime wrapper
//!   or a separate crate.
//! - `rollback` returns `()`; rollback errors are not collected separately.
//! - No macros and no ORM/validation integration.

use std::collections::BTreeMap;

use serde_json::Value;

/// A failure raised by an interactor.
///
/// The optional key names the context field that failed (for example
/// `"email"`); the message is the human-readable reason.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{prefix}{message}", prefix = key.as_deref().map(|k| format!("{k}: ")).unwrap_or_default())]
pub struct Error {
    key: Option<String>,
    message: String,
}

impl Error {
    /// Create an error with no context key.
    pub fn new(message: impl Into<String>) -> Error {
        Error {
            key: None,
            message: message.into(),
        }
    }

    /// Create an error attached to a context key.
    pub fn with_key(key: &str, message: impl Into<String>) -> Error {
        Error {
            key: Some(key.to_string()),
            message: message.into(),
        }
    }

    /// The context key, when the error has one.
    pub fn key(&self) -> Option<&str> {
        self.key.as_deref()
    }

    /// The human-readable failure message.
    pub fn message(&self) -> &str {
        &self.message
    }
}

/// Shared state passed through an interactor and an organizer.
///
/// Values are stored by string key as JSON values. The context also holds the
/// most recent failure recorded through [`Context::fail`] or returned by an
/// [`Organizer`].
#[derive(Debug, Clone, Default)]
pub struct Context {
    values: BTreeMap<String, Value>,
    failure: Option<Error>,
}

impl Context {
    /// Create an empty context with no failure.
    pub fn new() -> Context {
        Context::default()
    }

    /// Store `value` under `key`, replacing any previous value.
    pub fn set(&mut self, key: &str, value: impl Into<Value>) {
        self.values.insert(key.to_string(), value.into());
    }

    /// Borrow the raw value stored under `key`.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.values.get(key)
    }

    /// Read `key` as a string slice when the stored value is a JSON string.
    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(Value::as_str)
    }

    /// Read `key` as an `i64` when the stored value is a JSON integer.
    pub fn get_i64(&self, key: &str) -> Option<i64> {
        self.get(key).and_then(Value::as_i64)
    }

    /// Read `key` as a `bool` when the stored value is a JSON boolean.
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.get(key).and_then(Value::as_bool)
    }

    /// Remove and return the value stored under `key`.
    pub fn remove(&mut self, key: &str) -> Option<Value> {
        self.values.remove(key)
    }

    /// Whether a value is stored under `key`.
    pub fn contains(&self, key: &str) -> bool {
        self.values.contains_key(key)
    }

    /// Record a failure with a context key and message, then return the error
    /// so callers can write `return Err(ctx.fail("email", "is invalid"));`.
    pub fn fail(&mut self, key: &str, message: impl Into<String>) -> Error {
        let error = Error::with_key(key, message);
        self.failure = Some(error.clone());
        error
    }

    /// The recorded failure, if any.
    pub fn failure(&self) -> Option<&Error> {
        self.failure.as_ref()
    }

    /// Whether a failure is recorded on this context.
    pub fn is_failure(&self) -> bool {
        self.failure.is_some()
    }
}

/// One step of a service object.
///
/// Implement `call`; override `rollback` when the step must undo side effects
/// after a later step fails.
pub trait Interactor {
    /// Run the step against the shared context.
    fn call(&self, ctx: &mut Context) -> Result<(), Error>;

    /// Undo this step. Called by an [`Organizer`] in reverse order for steps
    /// that succeeded before a failure. The default implementation does
    /// nothing.
    fn rollback(&self, _ctx: &mut Context) {}
}

/// Runs a list of interactors in order and rolls back prior steps on failure.
pub struct Organizer {
    interactors: Vec<Box<dyn Interactor>>,
}

impl Organizer {
    /// Create an organizer from interactors in execution order.
    pub fn new(interactors: Vec<Box<dyn Interactor>>) -> Organizer {
        Organizer { interactors }
    }

    /// Number of interactors in the organizer.
    pub fn len(&self) -> usize {
        self.interactors.len()
    }

    /// Whether the organizer contains no interactors.
    pub fn is_empty(&self) -> bool {
        self.interactors.is_empty()
    }

    /// Run every interactor in order.
    ///
    /// Any previous context failure is cleared first. When an interactor
    /// returns an error at index `i`, rollback runs on the successful
    /// interactors `i-1 ..= 0` in reverse; the failing step and later steps
    /// are not rolled back. The original error is returned and recorded as the
    /// context failure (even if the step did not use [`Context::fail`], and
    /// even if a rollback recorded another failure).
    ///
    /// # Errors
    ///
    /// Returns the first error produced by an interactor.
    pub fn call(&self, ctx: &mut Context) -> Result<(), Error> {
        ctx.failure = None;
        for (index, interactor) in self.interactors.iter().enumerate() {
            if let Err(error) = interactor.call(ctx) {
                for previous in self.interactors[..index].iter().rev() {
                    previous.rollback(ctx);
                }
                if ctx.failure.as_ref() != Some(&error) {
                    ctx.failure = Some(error.clone());
                }
                return Err(error);
            }
        }
        Ok(())
    }
}
