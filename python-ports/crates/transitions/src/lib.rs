#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Finite state machines with triggers, guards and callbacks, shaped like
//! Python's `transitions` package.
//!
//! A [`Machine`] is built from a [`MachineBuilder`]: declare states and
//! transitions, attach callbacks (`prepare`, `condition`, `unless`, `before`,
//! `on_exit`, `on_enter`, `after`), then drive a model that implements
//! [`StateMachineModel`]. The state lives on the model, not on the machine, so
//! one machine can drive many models.
//!
//! ```
//! use serde_json::json;
//! use transitions::{Machine, StateRecord};
//!
//! let mut machine = Machine::<StateRecord>::builder()
//!     .state("idle")
//!     .transition("start", "idle", "running")
//!     .transition("stop", "running", "idle")
//!     .condition("start", |model, data| {
//!         model.extra.get("ready").and_then(|v| v.as_bool()).unwrap_or(false)
//!             && data.get("force") != Some(&json!(true))
//!     })
//!     .build()
//!     .unwrap();
//!
//! let mut model = StateRecord::new("idle");
//! assert_eq!(machine.get_triggers(&model), vec!["start"]);
//! assert_eq!(machine.trigger("start", &mut model, &json!({})), Ok(false));
//! model.extra.insert("ready".to_owned(), json!(true));
//! assert_eq!(machine.trigger("start", &mut model, &json!({})), Ok(true));
//! assert_eq!(model.state, "running");
//! assert_eq!(machine.get_triggers(&model), vec!["stop"]);
//! ```
//!
//! # Behaviour
//!
//! - Transitions are declared per `(trigger, source) -> destination`; the last
//!   declaration for the same trigger and source wins.
//! - Trigger callbacks (`prepare`, `condition`, `unless`, `before`, `after`)
//!   apply to every transition of that trigger. State callbacks (`on_exit`,
//!   `on_enter`) apply whenever that state is left or entered.
//! - A successful trigger runs callbacks in this order: `prepare`, every
//!   `condition` (all must return `true`), every `unless` (none may return
//!   `true`), every `before` (all must return `true`), `on_exit` of the current
//!   state, `set_state(destination)`, `on_enter` of the destination, `after`.
//! - A rejected trigger returns `Ok(false)` without changing the state and
//!   without running exit, enter or after callbacks. Side effects made by
//!   `prepare` and earlier `before` callbacks remain.
//! - Triggering an unknown trigger returns [`TriggerError::UnknownTrigger`];
//!   a model whose current state is not registered returns
//!   [`TriggerError::InvalidState`]. A known trigger with no transition from
//!   the current state returns `Ok(false)` and runs no callbacks.
//!
//! # Limits
//!
//! - No hierarchical (nested) states, parallel states, history states or
//!   timeouts.
//! - `ordered_transitions` and `add_ordered_transitions` are not provided;
//!   declare transitions explicitly with [`MachineBuilder::transition`].
//! - Callbacks are `Fn` (not `FnMut`) and must be `Send + Sync + 'static`;
//!   state shared with the caller goes through `Arc<Mutex<_>>` or model fields.
//! - The model is passed separately to every `trigger` call; the machine does
//!   not store models or auto-transitions.

use std::collections::BTreeMap;

use serde_json::Value;
use thiserror::Error;

/// A model whose state can be read and written by a [`Machine`].
pub trait StateMachineModel {
    /// Returns the model's current state name.
    fn get_state(&self) -> &str;
    /// Sets the model's current state name.
    fn set_state(&mut self, state: &str);
}

/// A ready-made model that stores the state name and arbitrary extra data.
///
/// ```
/// use transitions::{StateMachineModel, StateRecord};
///
/// let mut record = StateRecord::new("idle");
/// assert_eq!(record.get_state(), "idle");
/// record.set_state("running");
/// assert_eq!(record.state, "running");
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct StateRecord {
    /// The current state name.
    pub state: String,
    /// Extra data callbacks can read or write.
    pub extra: BTreeMap<String, Value>,
}

impl StateRecord {
    /// Creates a record in state `initial` with empty `extra`.
    pub fn new(initial: &str) -> StateRecord {
        StateRecord {
            state: initial.to_owned(),
            extra: BTreeMap::new(),
        }
    }
}

impl StateMachineModel for StateRecord {
    fn get_state(&self) -> &str {
        &self.state
    }

    fn set_state(&mut self, state: &str) {
        self.state = state.to_owned();
    }
}

/// Event payload passed to callbacks and triggers.
pub type EventData = Value;

/// Errors returned when building a [`Machine`].
///
/// `EmptyState` and `EmptyTrigger` carry a short description of the problem.
/// `MissingTransitionState` names the offending trigger or state (the other
/// field is empty): an unknown trigger callback has `state == ""`, an unknown
/// state callback has `trigger == ""`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MachineBuildError {
    /// No states were declared, or a state name is empty.
    #[error("invalid state: {0}")]
    EmptyState(String),
    /// A trigger name is empty.
    #[error("invalid trigger: {0}")]
    EmptyTrigger(String),
    /// A callback references a trigger without transitions or an unregistered
    /// state.
    #[error(
        "callback references an unknown trigger or state (trigger: {trigger:?}, state: {state:?})"
    )]
    MissingTransitionState {
        /// The trigger name for an unknown-trigger callback, else empty.
        trigger: String,
        /// The state name for an unknown-state callback, else empty.
        state: String,
    },
    /// Reserved for ordered-transition helpers; not produced by this port's
    /// builder.
    #[error("ordered transitions mismatch: {0}")]
    OrderedMismatch(String),
}

/// Errors returned when firing a trigger.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TriggerError {
    /// The trigger has no transitions in this machine.
    #[error("unknown trigger {0:?}")]
    UnknownTrigger(String),
    /// The model's current state is not registered in this machine.
    #[error("model state {0:?} is not registered in the machine")]
    InvalidState(String),
}

type ConditionFn<M> = Box<dyn Fn(&M, &EventData) -> bool + Send + Sync>;
type BeforeFn<M> = Box<dyn Fn(&mut M, &EventData) -> bool + Send + Sync>;
type RefActionFn<M> = Box<dyn Fn(&M, &EventData) + Send + Sync>;
type MutActionFn<M> = Box<dyn Fn(&mut M, &EventData) + Send + Sync>;

struct TriggerCallbacks<M: StateMachineModel> {
    prepare: Vec<MutActionFn<M>>,
    conditions: Vec<ConditionFn<M>>,
    unless: Vec<ConditionFn<M>>,
    before: Vec<BeforeFn<M>>,
    after: Vec<RefActionFn<M>>,
}

impl<M: StateMachineModel> TriggerCallbacks<M> {
    fn new() -> Self {
        TriggerCallbacks {
            prepare: Vec::new(),
            conditions: Vec::new(),
            unless: Vec::new(),
            before: Vec::new(),
            after: Vec::new(),
        }
    }
}

struct StateCallbacks<M: StateMachineModel> {
    enter: Vec<RefActionFn<M>>,
    exit: Vec<RefActionFn<M>>,
}

impl<M: StateMachineModel> StateCallbacks<M> {
    fn new() -> Self {
        StateCallbacks {
            enter: Vec::new(),
            exit: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
struct Transition {
    trigger: String,
    source: String,
    dest: String,
}

/// Builder for a [`Machine`].
///
/// Methods take and return `self` so calls can be chained. Registration order
/// is kept: states in the order first seen, triggers in the order first seen
/// through [`MachineBuilder::transition`].
pub struct MachineBuilder<M: StateMachineModel> {
    states: Vec<String>,
    triggers: Vec<String>,
    transitions: Vec<Transition>,
    trigger_callbacks: Vec<(String, TriggerCallbacks<M>)>,
    state_callbacks: Vec<(String, StateCallbacks<M>)>,
}

impl<M: StateMachineModel> Default for MachineBuilder<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: StateMachineModel> MachineBuilder<M> {
    /// Creates an empty builder.
    pub fn new() -> MachineBuilder<M> {
        MachineBuilder {
            states: Vec::new(),
            triggers: Vec::new(),
            transitions: Vec::new(),
            trigger_callbacks: Vec::new(),
            state_callbacks: Vec::new(),
        }
    }

    /// Registers a state if it is not registered already.
    pub fn state(mut self, name: &str) -> Self {
        self.register_state(name);
        self
    }

    /// Adds a transition `(trigger, source) -> dest`.
    ///
    /// `source` and `dest` are registered as states if needed, and `trigger`
    /// is registered if this is its first transition. When the same trigger
    /// and source are declared more than once, the last declaration wins.
    pub fn transition(mut self, trigger: &str, source: &str, dest: &str) -> Self {
        self.register_state(source);
        self.register_state(dest);
        if !self.triggers.iter().any(|known| known.as_str() == trigger) {
            self.triggers.push(trigger.to_owned());
        }
        self.transitions.push(Transition {
            trigger: trigger.to_owned(),
            source: source.to_owned(),
            dest: dest.to_owned(),
        });
        self
    }

    /// Adds a guard for every transition of `trigger`: it must return `true`.
    pub fn condition<F>(mut self, trigger: &str, f: F) -> Self
    where
        F: Fn(&M, &EventData) -> bool + Send + Sync + 'static,
    {
        self.trigger_entry(trigger).conditions.push(Box::new(f));
        self
    }

    /// Adds a negative guard for every transition of `trigger`: it must return
    /// `false`, otherwise the transition is rejected.
    pub fn unless<F>(mut self, trigger: &str, f: F) -> Self
    where
        F: Fn(&M, &EventData) -> bool + Send + Sync + 'static,
    {
        self.trigger_entry(trigger).unless.push(Box::new(f));
        self
    }

    /// Adds a `before` callback for every transition of `trigger`: it runs
    /// after all guards and must return `true`, otherwise the transition is
    /// rejected.
    pub fn before<F>(mut self, trigger: &str, f: F) -> Self
    where
        F: Fn(&mut M, &EventData) -> bool + Send + Sync + 'static,
    {
        self.trigger_entry(trigger).before.push(Box::new(f));
        self
    }

    /// Adds an `after` callback for every transition of `trigger`. It runs
    /// after the destination state's `on_enter` callbacks.
    pub fn after<F>(mut self, trigger: &str, f: F) -> Self
    where
        F: Fn(&M, &EventData) + Send + Sync + 'static,
    {
        self.trigger_entry(trigger).after.push(Box::new(f));
        self
    }

    /// Adds a callback that runs when `state` is entered.
    ///
    /// `state` must be registered (with [`MachineBuilder::state`] or as a
    /// transition endpoint) or `build` fails.
    pub fn on_enter<F>(mut self, state: &str, f: F) -> Self
    where
        F: Fn(&M, &EventData) + Send + Sync + 'static,
    {
        self.state_entry(state).enter.push(Box::new(f));
        self
    }

    /// Adds a callback that runs when `state` is left, before the state
    /// changes (so the model still reports `state`).
    pub fn on_exit<F>(mut self, state: &str, f: F) -> Self
    where
        F: Fn(&M, &EventData) + Send + Sync + 'static,
    {
        self.state_entry(state).exit.push(Box::new(f));
        self
    }

    /// Adds a `prepare` callback for every transition of `trigger`. It runs
    /// first, on every trigger attempt that has a transition from the current
    /// state, and may modify the model.
    pub fn prepare<F>(mut self, trigger: &str, f: F) -> Self
    where
        F: Fn(&mut M, &EventData) + Send + Sync + 'static,
    {
        self.trigger_entry(trigger).prepare.push(Box::new(f));
        self
    }

    /// Validates the definition and returns a [`Machine`].
    ///
    /// # Errors
    ///
    /// - [`MachineBuildError::EmptyState`] when no state is declared, a state
    ///   name is empty, or a state callback uses an empty name.
    /// - [`MachineBuildError::EmptyTrigger`] when a trigger name is empty.
    /// - [`MachineBuildError::MissingTransitionState`] when a trigger callback
    ///   names a trigger with no transitions, or a state callback names a
    ///   state that was never registered.
    pub fn build(self) -> Result<Machine<M>, MachineBuildError> {
        if self.states.is_empty() {
            return Err(MachineBuildError::EmptyState(
                "a machine needs at least one state".to_owned(),
            ));
        }
        if self.states.iter().any(String::is_empty) {
            return Err(MachineBuildError::EmptyState(
                "state names must not be empty".to_owned(),
            ));
        }
        if self.triggers.iter().any(String::is_empty) {
            return Err(MachineBuildError::EmptyTrigger(
                "trigger names must not be empty".to_owned(),
            ));
        }
        for (state, _) in &self.state_callbacks {
            if state.is_empty() {
                return Err(MachineBuildError::EmptyState(
                    "state names must not be empty".to_owned(),
                ));
            }
            if !self.states.contains(state) {
                return Err(MachineBuildError::MissingTransitionState {
                    trigger: String::new(),
                    state: state.clone(),
                });
            }
        }
        for (trigger, _) in &self.trigger_callbacks {
            if trigger.is_empty() {
                return Err(MachineBuildError::EmptyTrigger(
                    "trigger names must not be empty".to_owned(),
                ));
            }
            if !self.triggers.contains(trigger) {
                return Err(MachineBuildError::MissingTransitionState {
                    trigger: trigger.clone(),
                    state: String::new(),
                });
            }
        }

        Ok(Machine {
            states: self.states,
            triggers: self.triggers,
            transitions: self.transitions,
            trigger_callbacks: self.trigger_callbacks,
            state_callbacks: self.state_callbacks,
        })
    }

    fn register_state(&mut self, name: &str) {
        if !self.states.iter().any(|known| known.as_str() == name) {
            self.states.push(name.to_owned());
        }
    }

    fn trigger_entry(&mut self, trigger: &str) -> &mut TriggerCallbacks<M> {
        if let Some(index) = self
            .trigger_callbacks
            .iter()
            .position(|(name, _)| name.as_str() == trigger)
        {
            return &mut self.trigger_callbacks[index].1;
        }
        let index = self.trigger_callbacks.len();
        self.trigger_callbacks
            .push((trigger.to_owned(), TriggerCallbacks::new()));
        &mut self.trigger_callbacks[index].1
    }

    fn state_entry(&mut self, state: &str) -> &mut StateCallbacks<M> {
        if let Some(index) = self
            .state_callbacks
            .iter()
            .position(|(name, _)| name.as_str() == state)
        {
            return &mut self.state_callbacks[index].1;
        }
        let index = self.state_callbacks.len();
        self.state_callbacks
            .push((state.to_owned(), StateCallbacks::new()));
        &mut self.state_callbacks[index].1
    }
}

/// A compiled state machine that can fire triggers on models.
///
/// Build one with [`Machine::builder`] or [`Machine::builder`]-style chaining
/// through [`MachineBuilder`].
pub struct Machine<M: StateMachineModel> {
    states: Vec<String>,
    triggers: Vec<String>,
    transitions: Vec<Transition>,
    trigger_callbacks: Vec<(String, TriggerCallbacks<M>)>,
    state_callbacks: Vec<(String, StateCallbacks<M>)>,
}

impl<M: StateMachineModel> Machine<M> {
    /// Starts a new machine builder.
    pub fn builder() -> MachineBuilder<M> {
        MachineBuilder::new()
    }

    /// Returns all registered states in registration order.
    pub fn states(&self) -> Vec<&str> {
        self.states.iter().map(String::as_str).collect()
    }

    /// Returns all triggers in first-seen order.
    pub fn triggers(&self) -> Vec<&str> {
        self.triggers.iter().map(String::as_str).collect()
    }

    /// Returns the triggers that have a transition from the model's current
    /// state, in first-seen trigger order.
    pub fn get_triggers(&self, model: &M) -> Vec<&str> {
        let current = model.get_state();
        self.triggers
            .iter()
            .filter(|trigger| {
                self.transitions
                    .iter()
                    .any(|t| t.trigger == **trigger && t.source == current)
            })
            .map(String::as_str)
            .collect()
    }

    /// Fires `trigger` on `model` with event payload `data`.
    ///
    /// Returns `Ok(true)` when the state changed, `Ok(false)` when the
    /// transition was missing or rejected by a guard or `before` callback.
    ///
    /// # Errors
    ///
    /// - [`TriggerError::UnknownTrigger`] if `trigger` is not a trigger of this
    ///   machine.
    /// - [`TriggerError::InvalidState`] if the model's current state is not a
    ///   registered state.
    pub fn trigger(
        &self,
        trigger: &str,
        model: &mut M,
        data: &EventData,
    ) -> Result<bool, TriggerError> {
        if !self.triggers.iter().any(|known| known.as_str() == trigger) {
            return Err(TriggerError::UnknownTrigger(trigger.to_owned()));
        }

        let current = model.get_state().to_owned();
        if !self.states.iter().any(|known| known == &current) {
            return Err(TriggerError::InvalidState(current));
        }

        // Last declaration for (trigger, source) wins.
        let dest = match self
            .transitions
            .iter()
            .rev()
            .find(|t| t.trigger.as_str() == trigger && t.source == current)
        {
            Some(transition) => transition.dest.clone(),
            None => return Ok(false),
        };

        let trigger_callbacks = self
            .trigger_callbacks
            .iter()
            .find(|(name, _)| name.as_str() == trigger)
            .map(|(_, callbacks)| callbacks);

        if let Some(callbacks) = trigger_callbacks {
            for callback in &callbacks.prepare {
                callback(model, data);
            }
            for callback in &callbacks.conditions {
                if !callback(model, data) {
                    return Ok(false);
                }
            }
            for callback in &callbacks.unless {
                if callback(model, data) {
                    return Ok(false);
                }
            }
            for callback in &callbacks.before {
                if !callback(model, data) {
                    return Ok(false);
                }
            }
        }

        if let Some(callbacks) = self.state_callbacks_for(&current) {
            for callback in &callbacks.exit {
                callback(model, data);
            }
        }

        model.set_state(&dest);

        if let Some(callbacks) = self.state_callbacks_for(&dest) {
            for callback in &callbacks.enter {
                callback(model, data);
            }
        }

        if let Some(callbacks) = trigger_callbacks {
            for callback in &callbacks.after {
                callback(model, data);
            }
        }

        Ok(true)
    }

    fn state_callbacks_for(&self, state: &str) -> Option<&StateCallbacks<M>> {
        self.state_callbacks
            .iter()
            .find(|(name, _)| name.as_str() == state)
            .map(|(_, callbacks)| callbacks)
    }
}

/// A `Machine` keeps the model type only in callback signatures, so it is
/// `Send + Sync` whenever its callbacks are (they always are).
impl<M: StateMachineModel> std::fmt::Debug for Machine<M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Machine")
            .field("states", &self.states)
            .field("triggers", &self.triggers)
            .field("transitions", &self.transitions)
            .finish_non_exhaustive()
    }
}
