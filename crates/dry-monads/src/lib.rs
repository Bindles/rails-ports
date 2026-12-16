#![forbid(unsafe_code)]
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
    Some(T),
    None,
}

impl<T> Maybe<T> {
    pub fn some(value: T) -> Self {
        Self::Some(value)
    }

    pub fn none() -> Self {
        Self::None
    }

    pub fn is_some(&self) -> bool {
        matches!(self, Self::Some(_))
    }

    pub fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Maybe<U> {
        match self {
            Self::Some(value) => Maybe::Some(f(value)),
            Self::None => Maybe::None,
        }
    }

    pub fn and_then<U>(self, f: impl FnOnce(T) -> Maybe<U>) -> Maybe<U> {
        match self {
            Self::Some(value) => f(value),
            Self::None => Maybe::None,
        }
    }

    pub fn or_else(self, f: impl FnOnce() -> Maybe<T>) -> Maybe<T> {
        match self {
            Self::Some(value) => Maybe::Some(value),
            Self::None => f(),
        }
    }

    pub fn unwrap_or(self, default: T) -> T {
        match self {
            Self::Some(value) => value,
            Self::None => default,
        }
    }

    pub fn unwrap_or_else(self, f: impl FnOnce() -> T) -> T {
        match self {
            Self::Some(value) => value,
            Self::None => f(),
        }
    }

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
    Ok(T),
    Err(E),
}

impl<T, E> DryResult<T, E> {
    pub fn ok(value: T) -> Self {
        Self::Ok(value)
    }

    pub fn err(error: E) -> Self {
        Self::Err(error)
    }

    pub fn is_ok(&self) -> bool {
        matches!(self, Self::Ok(_))
    }

    pub fn is_err(&self) -> bool {
        matches!(self, Self::Err(_))
    }

    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> DryResult<U, E> {
        match self {
            Self::Ok(value) => DryResult::Ok(f(value)),
            Self::Err(error) => DryResult::Err(error),
        }
    }

    pub fn map_err<F>(self, f: impl FnOnce(E) -> F) -> DryResult<T, F> {
        match self {
            Self::Ok(value) => DryResult::Ok(value),
            Self::Err(error) => DryResult::Err(f(error)),
        }
    }

    pub fn and_then<U>(self, f: impl FnOnce(T) -> DryResult<U, E>) -> DryResult<U, E> {
        match self {
            Self::Ok(value) => f(value),
            Self::Err(error) => DryResult::Err(error),
        }
    }

    pub fn or_else<F>(self, f: impl FnOnce(E) -> DryResult<T, F>) -> DryResult<T, F> {
        match self {
            Self::Ok(value) => DryResult::Ok(value),
            Self::Err(error) => f(error),
        }
    }

    pub fn unwrap_or(self, default: T) -> T {
        match self {
            Self::Ok(value) => value,
            Self::Err(_) => default,
        }
    }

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
    let mut values = Vec::new();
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
