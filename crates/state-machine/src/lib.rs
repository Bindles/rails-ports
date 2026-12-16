#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! State machines shaped like Ruby's [AASM](https://github.com/aasm/aasm) gem.
//!
//! A machine is built from an initial state, named states, events with one or
//! more guarded transitions, and lifecycle callbacks. An [`Instance`] tracks
//! the current state and a [`TransitionRecord`] history.
//!
//! ```
//! use state_machine::StateMachine;
//!
//! let machine = StateMachine::<()>::builder("draft")
//!     .state("published")
//!     .state("archived")
//!     .event("publish", &["draft"], "published")
//!     .event("archive", &["published"], "archived")
//!     .build()
//!     .unwrap();
//!
//! let mut post = machine.instance();
//! assert_eq!(post.state(), "draft");
//! assert!(post.may("publish", &()));
//! post.fire("publish", &()).unwrap();
//! assert_eq!(post.state(), "published");
//! assert_eq!(post.history().len(), 1);
//! ```
//!
//! # Behaviour
//!
//! - `fire` picks the first enabled transition for the event from the current
//!   state, in declaration order.
//! - Callbacks run in this order: `before_all`, `before(event)`,
//!   `on_exit(from)`, state change, `on_enter(to)`, `after(event)`,
//!   `after_all`.
//! - A failed `fire` (`UnknownEvent`, `InvalidTransition` or `GuardFailed`)
//!   changes no state, runs no callbacks and adds no history.
//! - `build` rejects transitions or callbacks that name undeclared states or
//!   events, empty names, and events with no transitions.
//!
//! # Limits
//!
//! - States and events are strings. The crate does not generate a Rust enum or
//!   `may_<event>` methods.
//! - Guards and callbacks are synchronous and infallible: a callback cannot
//!   abort a transition.
//! - No persistence, no async hooks, no state machine inheritance, no wildcard
//!   events.

use thiserror::Error;

type Guard<C> = Box<dyn Fn(&C) -> bool + Send + Sync + 'static>;
type CallbackFn<C> = Box<dyn Fn(&C, &TransitionRecord) + Send + Sync + 'static>;

/// One completed transition: the event name, the state left and the state
/// entered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionRecord {
    /// Name of the event that fired.
    pub event: String,
    /// State before the transition.
    pub from: String,
    /// State after the transition.
    pub to: String,
}

/// Errors returned while building or firing a state machine.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StateMachineError {
    /// The builder received an invalid state, event, transition or callback.
    #[error("invalid state machine: {0}")]
    Builder(String),
    /// The event name is not declared on the machine.
    #[error("unknown event `{0}`")]
    UnknownEvent(String),
    /// The event exists, but it has no transition from the current state.
    #[error("event `{event}` cannot transition from state `{state}`")]
    InvalidTransition {
        /// The event that was fired.
        event: String,
        /// The current state.
        state: String,
    },
    /// The event has transitions from the current state, but every guard
    /// returned `false`.
    #[error("event `{event}` cannot transition from state `{state}`: guard failed")]
    GuardFailed {
        /// The event that was fired.
        event: String,
        /// The current state.
        state: String,
    },
}

struct TransitionDef<C> {
    from: String,
    to: String,
    guard: Option<Guard<C>>,
}

struct EventDef<C> {
    name: String,
    transitions: Vec<TransitionDef<C>>,
}

enum CallbackKind {
    BeforeAll,
    AfterAll,
    Before(String),
    After(String),
    OnEnter(String),
    OnExit(String),
}

struct CallbackDef<C> {
    kind: CallbackKind,
    func: CallbackFn<C>,
}

enum Phase<'a> {
    BeforeAll,
    AfterAll,
    Before(&'a str),
    After(&'a str),
    OnEnter(&'a str),
    OnExit(&'a str),
}

/// Builder for a [`StateMachine`].
///
/// `C` is the context type passed to guards and callbacks. Use `C = ()` when
/// no context is needed: `StateMachine::<()>::builder("draft")`.
pub struct StateMachineBuilder<C = ()> {
    initial: String,
    states: Vec<String>,
    events: Vec<EventDef<C>>,
    callbacks: Vec<CallbackDef<C>>,
}

impl<C> StateMachineBuilder<C> {
    fn push_transition(&mut self, event: &str, from: &str, to: &str, guard: Option<Guard<C>>) {
        if let Some(existing) = self.events.iter_mut().find(|e| e.name == event) {
            existing.transitions.push(TransitionDef {
                from: from.to_string(),
                to: to.to_string(),
                guard,
            });
        } else {
            self.events.push(EventDef {
                name: event.to_string(),
                transitions: vec![TransitionDef {
                    from: from.to_string(),
                    to: to.to_string(),
                    guard,
                }],
            });
        }
    }

    fn push_callback(mut self, kind: CallbackKind, func: CallbackFn<C>) -> Self {
        self.callbacks.push(CallbackDef { kind, func });
        self
    }

    /// Declare a state. Declaring the same state twice keeps one entry.
    pub fn state(mut self, name: &str) -> Self {
        if !self.states.iter().any(|s| s == name) {
            self.states.push(name.to_string());
        }
        self
    }

    /// Add unconditional transitions for `name` from every state in `from` to
    /// `to`. Calling this again with the same event name adds transitions to
    /// the existing event.
    pub fn event(mut self, name: &str, from: &[&str], to: &str) -> Self {
        if from.is_empty() && !self.events.iter().any(|e| e.name == name) {
            // Register the event so `build` can report that it has no
            // transitions instead of silently dropping it.
            self.events.push(EventDef {
                name: name.to_string(),
                transitions: Vec::new(),
            });
        }
        for from_state in from {
            self.push_transition(name, from_state, to, None);
        }
        self
    }

    /// Add a guarded transition for `name` from `from` to `to`. The guard
    /// receives the context and must return `true` for the transition to be
    /// enabled.
    pub fn guarded_event<F>(self, name: &str, from: &str, to: &str, guard: F) -> Self
    where
        F: Fn(&C) -> bool + Send + Sync + 'static,
    {
        let mut builder = self;
        builder.push_transition(name, from, to, Some(Box::new(guard)));
        builder
    }

    /// Callback that runs before every transition.
    pub fn before_all<F>(self, f: F) -> Self
    where
        F: Fn(&C, &TransitionRecord) + Send + Sync + 'static,
    {
        self.push_callback(CallbackKind::BeforeAll, Box::new(f))
    }

    /// Callback that runs after every transition.
    pub fn after_all<F>(self, f: F) -> Self
    where
        F: Fn(&C, &TransitionRecord) + Send + Sync + 'static,
    {
        self.push_callback(CallbackKind::AfterAll, Box::new(f))
    }

    /// Callback that runs before the named event.
    pub fn before<F>(self, event: &str, f: F) -> Self
    where
        F: Fn(&C, &TransitionRecord) + Send + Sync + 'static,
    {
        self.push_callback(CallbackKind::Before(event.to_string()), Box::new(f))
    }

    /// Callback that runs after the named event.
    pub fn after<F>(self, event: &str, f: F) -> Self
    where
        F: Fn(&C, &TransitionRecord) + Send + Sync + 'static,
    {
        self.push_callback(CallbackKind::After(event.to_string()), Box::new(f))
    }

    /// Callback that runs when the named state is entered.
    pub fn on_enter<F>(self, state: &str, f: F) -> Self
    where
        F: Fn(&C, &TransitionRecord) + Send + Sync + 'static,
    {
        self.push_callback(CallbackKind::OnEnter(state.to_string()), Box::new(f))
    }

    /// Callback that runs when the named state is exited.
    pub fn on_exit<F>(self, state: &str, f: F) -> Self
    where
        F: Fn(&C, &TransitionRecord) + Send + Sync + 'static,
    {
        self.push_callback(CallbackKind::OnExit(state.to_string()), Box::new(f))
    }

    /// Validate the builder and produce the machine.
    ///
    /// # Errors
    ///
    /// Returns [`StateMachineError::Builder`] when the initial state or any
    /// state/event name is empty, when an event has no transitions, when a
    /// transition names an undeclared state, or when a callback names an
    /// undeclared event or state.
    pub fn build(self) -> Result<StateMachine<C>, StateMachineError> {
        if self.initial.is_empty() {
            return Err(StateMachineError::Builder(
                "initial state must not be empty".to_string(),
            ));
        }
        if let Some(empty) = self.states.iter().find(|s| s.is_empty()) {
            return Err(StateMachineError::Builder(format!(
                "state name must not be empty (got `{empty}`)"
            )));
        }
        for event in &self.events {
            if event.name.is_empty() {
                return Err(StateMachineError::Builder(
                    "event name must not be empty".to_string(),
                ));
            }
            if event.transitions.is_empty() {
                return Err(StateMachineError::Builder(format!(
                    "event `{}` has no transitions",
                    event.name
                )));
            }
            for transition in &event.transitions {
                if !self.states.iter().any(|s| s == &transition.from) {
                    return Err(StateMachineError::Builder(format!(
                        "event `{}` references unknown from state `{}`",
                        event.name, transition.from
                    )));
                }
                if !self.states.iter().any(|s| s == &transition.to) {
                    return Err(StateMachineError::Builder(format!(
                        "event `{}` references unknown to state `{}`",
                        event.name, transition.to
                    )));
                }
            }
        }
        for callback in &self.callbacks {
            match &callback.kind {
                CallbackKind::BeforeAll | CallbackKind::AfterAll => {}
                CallbackKind::Before(event) | CallbackKind::After(event) => {
                    if !self.events.iter().any(|e| &e.name == event) {
                        return Err(StateMachineError::Builder(format!(
                            "callback references unknown event `{event}`"
                        )));
                    }
                }
                CallbackKind::OnEnter(state) | CallbackKind::OnExit(state) => {
                    if !self.states.iter().any(|s| s == state) {
                        return Err(StateMachineError::Builder(format!(
                            "callback references unknown state `{state}`"
                        )));
                    }
                }
            }
        }
        Ok(StateMachine {
            initial: self.initial,
            states: self.states,
            events: self.events,
            callbacks: self.callbacks,
        })
    }
}

/// A validated state machine. Create instances with [`StateMachine::instance`].
pub struct StateMachine<C = ()> {
    initial: String,
    states: Vec<String>,
    events: Vec<EventDef<C>>,
    callbacks: Vec<CallbackDef<C>>,
}

impl<C> StateMachine<C> {
    /// Start building a machine whose initial state is `initial`.
    pub fn builder(initial: &str) -> StateMachineBuilder<C> {
        StateMachineBuilder {
            initial: initial.to_string(),
            states: vec![initial.to_string()],
            events: Vec::new(),
            callbacks: Vec::new(),
        }
    }

    /// The state every new instance starts in.
    pub fn initial_state(&self) -> &str {
        &self.initial
    }

    /// All declared states in declaration order. The initial state is first.
    pub fn states(&self) -> &[String] {
        &self.states
    }

    /// Event names in insertion order.
    pub fn events(&self) -> Vec<&str> {
        self.events.iter().map(|e| e.name.as_str()).collect()
    }

    /// Create a new instance in the initial state with an empty history.
    pub fn instance(&self) -> Instance<'_, C> {
        Instance {
            machine: self,
            state: self.initial.clone(),
            history: Vec::new(),
        }
    }
}

/// A live state machine instance: current state plus the transition history.
pub struct Instance<'a, C> {
    machine: &'a StateMachine<C>,
    state: String,
    history: Vec<TransitionRecord>,
}

impl<C> Instance<'_, C> {
    /// The current state.
    pub fn state(&self) -> &str {
        &self.state
    }

    /// Completed transitions in the order they fired.
    pub fn history(&self) -> &[TransitionRecord] {
        &self.history
    }

    /// Whether `event` has at least one enabled transition from the current
    /// state. Unknown events return `false`.
    pub fn may(&self, event: &str, ctx: &C) -> bool {
        let Some(event_def) = self.machine.events.iter().find(|e| e.name == event) else {
            return false;
        };
        event_def
            .transitions
            .iter()
            .filter(|t| t.from == self.state)
            .any(|t| match &t.guard {
                Some(guard) => guard(ctx),
                None => true,
            })
    }

    /// Events that are enabled from the current state, in insertion order.
    pub fn available_events(&self, ctx: &C) -> Vec<&str> {
        self.machine
            .events
            .iter()
            .filter(|event| self.may(&event.name, ctx))
            .map(|event| event.name.as_str())
            .collect()
    }

    /// Fire `event` with `ctx`.
    ///
    /// The first enabled transition from the current state (in declaration
    /// order) is taken. Callbacks run in the contract order, the state
    /// changes, and the new [`TransitionRecord`] is pushed to history and
    /// returned.
    ///
    /// # Errors
    ///
    /// Returns [`StateMachineError::UnknownEvent`] when the event is not
    /// declared, [`StateMachineError::InvalidTransition`] when the event has
    /// no transition from the current state, and
    /// [`StateMachineError::GuardFailed`] when every transition from the
    /// current state has a guard that returned `false`. On error nothing
    /// changes and no callbacks run.
    pub fn fire(&mut self, event: &str, ctx: &C) -> Result<&TransitionRecord, StateMachineError> {
        let from = self.state.clone();
        let to = match self.machine.events.iter().find(|e| e.name == event) {
            None => return Err(StateMachineError::UnknownEvent(event.to_string())),
            Some(event_def) => {
                let mut had_transition = false;
                let mut enabled: Option<&str> = None;
                for transition in &event_def.transitions {
                    if transition.from != from {
                        continue;
                    }
                    had_transition = true;
                    let allowed = match &transition.guard {
                        Some(guard) => guard(ctx),
                        None => true,
                    };
                    if allowed {
                        enabled = Some(transition.to.as_str());
                        break;
                    }
                }
                match enabled {
                    Some(to) => to.to_string(),
                    None if had_transition => {
                        return Err(StateMachineError::GuardFailed {
                            event: event.to_string(),
                            state: from,
                        });
                    }
                    None => {
                        return Err(StateMachineError::InvalidTransition {
                            event: event.to_string(),
                            state: from,
                        });
                    }
                }
            }
        };

        let record = TransitionRecord {
            event: event.to_string(),
            from: from.clone(),
            to,
        };
        self.run_phase(Phase::BeforeAll, ctx, &record);
        self.run_phase(Phase::Before(event), ctx, &record);
        self.run_phase(Phase::OnExit(&record.from), ctx, &record);
        self.state = record.to.clone();
        self.run_phase(Phase::OnEnter(&record.to), ctx, &record);
        self.run_phase(Phase::After(event), ctx, &record);
        self.run_phase(Phase::AfterAll, ctx, &record);
        self.history.push(record);
        self.history
            .last()
            .ok_or_else(|| StateMachineError::Builder("history push failed".to_string()))
    }

    fn run_phase(&self, phase: Phase<'_>, ctx: &C, record: &TransitionRecord) {
        for callback in &self.machine.callbacks {
            let active = match (&callback.kind, &phase) {
                (CallbackKind::BeforeAll, Phase::BeforeAll)
                | (CallbackKind::AfterAll, Phase::AfterAll) => true,
                (CallbackKind::Before(a), Phase::Before(b)) => a.as_str() == *b,
                (CallbackKind::After(a), Phase::After(b)) => a.as_str() == *b,
                (CallbackKind::OnEnter(a), Phase::OnEnter(b)) => a.as_str() == *b,
                (CallbackKind::OnExit(a), Phase::OnExit(b)) => a.as_str() == *b,
                _ => false,
            };
            if active {
                (callback.func)(ctx, record);
            }
        }
    }
}
