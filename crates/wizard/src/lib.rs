#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! In-memory wizard step tracking shaped like the
//! [`wicked`](https://github.com/zombocom/wicked) gem.
//!
//! A [`Wizard`] holds an ordered list of step names, the current step, the
//! steps that were visited and a finished flag. It is framework-neutral: the
//! caller maps the current step to a route or response and keeps form data.
//!
//! ```
//! use wizard::Wizard;
//!
//! let mut wizard = Wizard::new(&["address", "payment", "review"]).unwrap();
//! assert_eq!(wizard.current(), "address");
//! assert_eq!(wizard.next().unwrap(), "payment");
//! wizard.go_to("review").unwrap();
//! wizard.finish().unwrap();
//! assert!(wizard.is_finished());
//! ```
//!
//! # Limits
//!
//! - No HTTP controller, redirects, sessions or forms. Store form values in
//!   your own type next to the `Wizard`.
//! - Step names are matched exactly after trimming. They are not symbols or
//!   model attributes like the gem's wizard steps can be.
//! - `go_to` jumps freely to any known step. The gem's SQL/ActiveRecord state
//!   persistence and per-step validations are not included.

use std::collections::HashMap;
use std::fmt;

/// Errors returned by [`Wizard`] operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WizardError {
    /// The step list passed to [`Wizard::new`] was empty.
    EmptySteps,
    /// A step name was empty or whitespace only.
    EmptyStep,
    /// The same step name appeared more than once.
    DuplicateStep(String),
    /// The requested step name is not in this wizard.
    UnknownStep(String),
    /// [`Wizard::previous`] was called on the first step.
    AtFirstStep,
    /// [`Wizard::next`] was called on the last step.
    AtLastStep,
    /// [`Wizard::finish`] was called before reaching the last step.
    NotAtLastStep,
    /// Navigation was requested after [`Wizard::finish`].
    AlreadyFinished,
}

impl fmt::Display for WizardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptySteps => write!(f, "a wizard needs at least one step"),
            Self::EmptyStep => write!(f, "step names must not be empty"),
            Self::DuplicateStep(name) => write!(f, "duplicate step `{name}`"),
            Self::UnknownStep(name) => write!(f, "unknown step `{name}`"),
            Self::AtFirstStep => write!(f, "already at the first step"),
            Self::AtLastStep => write!(f, "already at the last step"),
            Self::NotAtLastStep => write!(f, "can only finish from the last step"),
            Self::AlreadyFinished => write!(f, "the wizard is already finished"),
        }
    }
}

impl std::error::Error for WizardError {}

/// Step tracker for a linear multi-step form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wizard {
    steps: Vec<String>,
    index_by_name: HashMap<String, usize>,
    index: usize,
    visited_flags: Vec<bool>,
    visited: Vec<usize>,
    finished: bool,
}

impl Wizard {
    /// Create a wizard from an ordered list of step names.
    ///
    /// Names are trimmed and must be non-empty and unique. The first step is
    /// the current step and counts as visited.
    ///
    /// ```
    /// use wizard::Wizard;
    ///
    /// let wizard = Wizard::new(&["one", "two"]).unwrap();
    /// assert_eq!(wizard.current(), "one");
    /// assert_eq!(Wizard::new(&["one", " one "]), Err(wizard::WizardError::DuplicateStep("one".into())));
    /// ```
    pub fn new<S: AsRef<str>>(steps: &[S]) -> Result<Self, WizardError> {
        if steps.is_empty() {
            return Err(WizardError::EmptySteps);
        }
        let mut names: Vec<String> = Vec::with_capacity(steps.len());
        let mut index_by_name = HashMap::with_capacity(steps.len());
        for raw in steps {
            let name = raw.as_ref().trim();
            if name.is_empty() {
                return Err(WizardError::EmptyStep);
            }
            if index_by_name.contains_key(name) {
                return Err(WizardError::DuplicateStep(name.to_string()));
            }
            let index = names.len();
            let owned = name.to_string();
            index_by_name.insert(owned.clone(), index);
            names.push(owned);
        }
        let mut visited_flags = vec![false; names.len()];
        visited_flags[0] = true;
        Ok(Self {
            steps: names,
            index_by_name,
            index: 0,
            visited_flags,
            visited: vec![0],
            finished: false,
        })
    }

    /// All step names in order.
    pub fn steps(&self) -> &[String] {
        &self.steps
    }

    /// Number of steps. Always at least one.
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Always `false`; a wizard has at least one step.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// Current zero-based step index.
    pub fn current_index(&self) -> usize {
        self.index
    }

    /// Name of the current step.
    pub fn current(&self) -> &str {
        &self.steps[self.index]
    }

    /// One-based `(position, total)` pair.
    pub fn position(&self) -> (usize, usize) {
        (self.index + 1, self.steps.len())
    }

    /// Return the index of `step`, if it exists.
    pub fn step_index(&self, step: &str) -> Option<usize> {
        self.index_by_name.get(step.trim()).copied()
    }

    /// True on the first step.
    pub fn is_first(&self) -> bool {
        self.index == 0
    }

    /// True on the last step.
    pub fn is_last(&self) -> bool {
        self.index + 1 == self.steps.len()
    }

    /// True after [`Wizard::finish`] succeeds.
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// Names of steps that were visited, in first-visit order. Moving with
    /// [`Wizard::next`], [`Wizard::previous`] or [`Wizard::go_to`] records the
    /// destination step.
    pub fn visited(&self) -> Vec<&str> {
        self.visited
            .iter()
            .map(|index| self.steps[*index].as_str())
            .collect()
    }

    /// The next step name, or `None` on the last step.
    pub fn next_step(&self) -> Option<&str> {
        self.steps.get(self.index + 1).map(String::as_str)
    }

    /// The previous step name, or `None` on the first step.
    pub fn previous_step(&self) -> Option<&str> {
        self.index
            .checked_sub(1)
            .map(|index| self.steps[index].as_str())
    }

    /// Move to the next step and return its name.
    #[allow(clippy::should_implement_trait)] // wizard navigation, not an iterator
    pub fn next(&mut self) -> Result<&str, WizardError> {
        if self.finished {
            return Err(WizardError::AlreadyFinished);
        }
        if self.is_last() {
            return Err(WizardError::AtLastStep);
        }
        self.index += 1;
        self.mark_visited();
        Ok(self.current())
    }

    /// Move to the previous step and return its name.
    ///
    /// Landing on a step that an earlier jump skipped records it in
    /// [`Wizard::visited`].
    pub fn previous(&mut self) -> Result<&str, WizardError> {
        if self.finished {
            return Err(WizardError::AlreadyFinished);
        }
        if self.is_first() {
            return Err(WizardError::AtFirstStep);
        }
        self.index -= 1;
        self.mark_visited();
        Ok(self.current())
    }

    /// Jump to any known step and return its name.
    ///
    /// Revisiting the current step is allowed. Visiting a step again does not
    /// duplicate its entry in [`Wizard::visited`].
    pub fn go_to(&mut self, step: &str) -> Result<&str, WizardError> {
        if self.finished {
            return Err(WizardError::AlreadyFinished);
        }
        let index = self
            .step_index(step)
            .ok_or_else(|| WizardError::UnknownStep(step.trim().to_string()))?;
        self.index = index;
        self.mark_visited();
        Ok(self.current())
    }

    /// Mark the wizard finished. This is only valid on the last step.
    pub fn finish(&mut self) -> Result<(), WizardError> {
        if self.finished {
            return Err(WizardError::AlreadyFinished);
        }
        if !self.is_last() {
            return Err(WizardError::NotAtLastStep);
        }
        self.finished = true;
        Ok(())
    }

    /// Return to the first step and clear the finished flag and visit history.
    pub fn restart(&mut self) {
        self.index = 0;
        self.finished = false;
        self.visited_flags.fill(false);
        self.visited_flags[0] = true;
        self.visited.clear();
        self.visited.push(0);
    }

    fn mark_visited(&mut self) {
        if !self.visited_flags[self.index] {
            self.visited_flags[self.index] = true;
            self.visited.push(self.index);
        }
    }
}
