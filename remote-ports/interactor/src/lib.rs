//! A Rust port of the [`interactor`](https://github.com/collectiveidea/interactor) gem.
//!
//! An interactor is one small unit of work. Interactors share a [`Context`],
//! run hooks, and can be composed by an [`Organizer`]. If a step fails, the
//! organizer stops and calls `rollback` on the steps that already completed,
//! in reverse order. The failing step is not rolled back.
//!
//! ```
//! use interactor::{Context, Failure, Interactor};
//!
//! struct AddOne;
//!
//! impl Interactor for AddOne {
//!     type State = i32;
//!
//!     fn call(&self, ctx: &mut Context<Self::State>) -> Result<(), Failure> {
//!         *ctx.state_mut() += 1;
//!         Ok(())
//!     }
//! }
//!
//! let ctx = interactor::invoke(&AddOne, 1);
//! assert!(ctx.success());
//! assert_eq!(ctx.into_state(), 2);
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;

/// A failed interactor step.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Failure {
    /// A short error key, like `"out_of_stock"`.
    pub error: Option<String>,
    /// A human-readable message.
    pub message: Option<String>,
}

impl Failure {
    /// Creates an empty failure.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a failure with an error key.
    pub fn error(error: impl Into<String>) -> Self {
        Self {
            error: Some(error.into()),
            message: None,
        }
    }

    /// Creates a failure with a message.
    pub fn message(message: impl Into<String>) -> Self {
        Self {
            error: None,
            message: Some(message.into()),
        }
    }

    /// Adds an error key.
    pub fn with_error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Adds a message.
    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }
}

impl From<&str> for Failure {
    fn from(value: &str) -> Self {
        Self::error(value)
    }
}

impl From<String> for Failure {
    fn from(value: String) -> Self {
        Self::error(value)
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (&self.error, &self.message) {
            (Some(error), Some(message)) => write!(f, "{error}: {message}"),
            (Some(error), None) => write!(f, "{error}"),
            (None, Some(message)) => write!(f, "{message}"),
            (None, None) => f.write_str("interactor failed"),
        }
    }
}

impl std::error::Error for Failure {}

/// State shared by the steps of one call, plus the failure state.
#[derive(Clone, Debug)]
pub struct Context<S> {
    state: S,
    failure: Option<Failure>,
}

impl<S> Context<S> {
    /// Creates a context around `state`.
    pub fn new(state: S) -> Self {
        Self {
            state,
            failure: None,
        }
    }

    /// Borrows the state.
    pub fn state(&self) -> &S {
        &self.state
    }

    /// Mutably borrows the state.
    pub fn state_mut(&mut self) -> &mut S {
        &mut self.state
    }

    /// Returns the state and drops the context.
    pub fn into_state(self) -> S {
        self.state
    }

    /// Returns true when no step has failed.
    pub fn success(&self) -> bool {
        self.failure.is_none()
    }

    /// Returns the failure, if any.
    pub fn failure(&self) -> Option<&Failure> {
        self.failure.as_ref()
    }

    /// Marks the context as failed and returns the failure.
    ///
    /// Use it with `return Err(ctx.fail(...))`.
    pub fn fail(&mut self, failure: impl Into<Failure>) -> Failure {
        let failure = failure.into();
        self.failure = Some(failure.clone());
        failure
    }

    fn record_failure(&mut self, failure: Failure) {
        if self.failure.is_none() {
            self.failure = Some(failure);
        }
    }
}

/// The continuation that an [`Interactor::around`] wrapper calls.
///
/// Calling it runs `before`, `call` and, on success, `after`.
pub type Next<'a, S> = dyn FnMut(&mut Context<S>) -> Result<(), Failure> + 'a;

/// One step of work over a shared state.
///
/// Hooks run in this order: `around` starts first and calls `next`, which runs
/// `before`, then `call`, then `after` (only when `call` succeeds). An
/// `around` implementation wraps that whole sequence.
pub trait Interactor {
    /// The state shared by every step in the call.
    type State;

    /// Does the work. Return `Err(ctx.fail(...))` to stop.
    fn call(&self, ctx: &mut Context<Self::State>) -> Result<(), Failure>;

    /// Runs before `call`.
    fn before(&self, _ctx: &mut Context<Self::State>) {}

    /// Runs after `call` only when `call` succeeds.
    fn after(&self, _ctx: &mut Context<Self::State>) {}

    /// Wraps `before`, `call` and `after`.
    ///
    /// Call `next(ctx)` to continue the step.
    fn around(
        &self,
        ctx: &mut Context<Self::State>,
        next: &mut Next<'_, Self::State>,
    ) -> Result<(), Failure> {
        next(ctx)
    }

    /// Undoes a completed step when a later step in an [`Organizer`] fails.
    fn rollback(&self, _ctx: &mut Context<Self::State>) {}
}

fn run_step<I: Interactor + ?Sized>(step: &I, ctx: &mut Context<I::State>) -> Result<(), Failure> {
    step.around(ctx, &mut |ctx| {
        step.before(ctx);
        let result = step.call(ctx);
        if result.is_ok() {
            step.after(ctx);
        }
        result
    })
}

/// Runs one interactor on a new context and returns the context.
///
/// This is the closest shape to the gem's `Interactor.call(...)`: it always
/// returns a context, and `ctx.success()` tells you what happened.
pub fn invoke<I: Interactor>(step: &I, state: I::State) -> Context<I::State> {
    let mut ctx = Context::new(state);
    if let Err(failure) = run_step(step, &mut ctx) {
        ctx.record_failure(failure);
    }
    ctx
}

/// Runs interactors in order and rolls back completed steps on failure.
pub struct Organizer<S> {
    steps: Vec<Box<dyn Interactor<State = S>>>,
}

impl<S> Organizer<S> {
    /// Creates an empty organizer.
    pub fn new() -> Self {
        Self { steps: Vec::new() }
    }

    /// Adds a step at the end of the organizer.
    pub fn with<I>(mut self, step: I) -> Self
    where
        I: Interactor<State = S> + 'static,
    {
        self.steps.push(Box::new(step));
        self
    }

    /// Returns the number of steps.
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Returns true when the organizer has no steps.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Runs every step on one context, then returns that context.
    ///
    /// On failure the organizer stops, records the failure, and calls
    /// `rollback` on the completed steps in reverse order.
    pub fn call(&self, mut ctx: Context<S>) -> Context<S> {
        for (index, step) in self.steps.iter().enumerate() {
            let step_ref: &dyn Interactor<State = S> = step.as_ref();
            if let Err(failure) = run_step(step_ref, &mut ctx) {
                ctx.record_failure(failure);
                for previous in self.steps[..index].iter().rev() {
                    previous.rollback(&mut ctx);
                }
                return ctx;
            }
        }
        ctx
    }
}

impl<S> Default for Organizer<S> {
    fn default() -> Self {
        Self::new()
    }
}
