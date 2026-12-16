#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Result and Maybe monads shaped like the dry-monads gem.
//!
//! ```
//! use dry_monads::{DryResult, Maybe};
//!
//! let doubled = DryResult::<i32, &str>::ok(21).map(|value| value * 2);
//! assert_eq!(doubled, DryResult::ok(42));
//! let found = Maybe::some(3).and_then(|value| {
//!     if value > 2 {
//!         Maybe::some(value + 1)
//!     } else {
//!         Maybe::none()
//!     }
//! });
//! assert_eq!(found.unwrap_or(0), 4);
//! ```

/// An optional value with chainable helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Maybe<T> {
    /// A present value.
    Some(T),
    /// No value.
    None,
}

impl<T> Maybe<T> {
    /// Wrap a value as `Some`.
    pub fn some(value: T) -> Self {
        Self::Some(value)
    }

    /// Create an empty `None` value.
    pub fn none() -> Self {
        Self::None
    }

    /// Return `true` when this value is `Some`.
    pub fn is_some(&self) -> bool {
        matches!(self, Self::Some(_))
    }

    /// Return `true` when this value is `None`.
    pub fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    /// Apply `f` to a present value and leave `None` unchanged.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Maybe<U> {
        match self {
            Self::Some(value) => Maybe::Some(f(value)),
            Self::None => Maybe::None,
        }
    }

    /// Chain a fallible step that returns another `Maybe`, skipping `None`.
    pub fn and_then<U>(self, f: impl FnOnce(T) -> Maybe<U>) -> Maybe<U> {
        match self {
            Self::Some(value) => f(value),
            Self::None => Maybe::None,
        }
    }

    /// Return this value when present, or call `f` to build a replacement for `None`.
    pub fn or_else(self, f: impl FnOnce() -> Maybe<T>) -> Maybe<T> {
        match self {
            Self::Some(value) => Maybe::Some(value),
            Self::None => f(),
        }
    }

    /// Return the present value, or `default` when `None`.
    pub fn unwrap_or(self, default: T) -> T {
        match self {
            Self::Some(value) => value,
            Self::None => default,
        }
    }

    /// Return the present value, or call `f` to produce a default when `None`.
    pub fn unwrap_or_else(self, f: impl FnOnce() -> T) -> T {
        match self {
            Self::Some(value) => value,
            Self::None => f(),
        }
    }

    /// Convert to a [`DryResult`], using `error` when this value is `None`.
    pub fn ok_or<E>(self, error: E) -> DryResult<T, E> {
        match self {
            Self::Some(value) => DryResult::Ok(value),
            Self::None => DryResult::Err(error),
        }
    }
}

/// A success or failure value with chainable helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DryResult<T, E> {
    /// A successful value.
    Ok(T),
    /// A failure value.
    Err(E),
}

impl<T, E> DryResult<T, E> {
    /// Create a successful result.
    pub fn ok(value: T) -> Self {
        Self::Ok(value)
    }

    /// Create a failure result.
    pub fn err(error: E) -> Self {
        Self::Err(error)
    }

    /// Return `true` when this result is `Ok`.
    pub fn is_ok(&self) -> bool {
        matches!(self, Self::Ok(_))
    }

    /// Return `true` when this result is `Err`.
    pub fn is_err(&self) -> bool {
        matches!(self, Self::Err(_))
    }

    /// Apply `f` to a successful value and keep any error unchanged.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> DryResult<U, E> {
        match self {
            Self::Ok(value) => DryResult::Ok(f(value)),
            Self::Err(error) => DryResult::Err(error),
        }
    }

    /// Apply `f` to an error and keep any successful value unchanged.
    pub fn map_err<F>(self, f: impl FnOnce(E) -> F) -> DryResult<T, F> {
        match self {
            Self::Ok(value) => DryResult::Ok(value),
            Self::Err(error) => DryResult::Err(f(error)),
        }
    }

    /// Chain a step that returns another `DryResult`, skipping `Err`.
    pub fn and_then<U>(self, f: impl FnOnce(T) -> DryResult<U, E>) -> DryResult<U, E> {
        match self {
            Self::Ok(value) => f(value),
            Self::Err(error) => DryResult::Err(error),
        }
    }

    /// Return a successful value, or call `f` on an error to recover with a new result.
    pub fn or_else<F>(self, f: impl FnOnce(E) -> DryResult<T, F>) -> DryResult<T, F> {
        match self {
            Self::Ok(value) => DryResult::Ok(value),
            Self::Err(error) => f(error),
        }
    }

    /// Return the successful value, or `default` on error.
    pub fn unwrap_or(self, default: T) -> T {
        match self {
            Self::Ok(value) => value,
            Self::Err(_) => default,
        }
    }

    /// Return the successful value, or call `f` with the error to make a default.
    pub fn unwrap_or_else(self, f: impl FnOnce(E) -> T) -> T {
        match self {
            Self::Ok(value) => value,
            Self::Err(error) => f(error),
        }
    }
}

/// Collect all `Ok` values or stop at the first `Err`.
pub fn collect_results<T, E>(
    items: impl IntoIterator<Item = DryResult<T, E>>,
) -> DryResult<Vec<T>, E> {
    let items = items.into_iter();
    let mut values = Vec::with_capacity(items.size_hint().0);
    for item in items {
        match item {
            DryResult::Ok(value) => values.push(value),
            DryResult::Err(error) => return DryResult::Err(error),
        }
    }
    DryResult::Ok(values)
}

/// Lift a standard `Result` into a [`DryResult`].
pub fn try_fn<T, E>(f: impl FnOnce() -> Result<T, E>) -> DryResult<T, E> {
    match f() {
        Ok(value) => DryResult::Ok(value),
        Err(error) => DryResult::Err(error),
    }
}
