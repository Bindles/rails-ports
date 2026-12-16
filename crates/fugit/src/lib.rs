//! Cron, duration and natural-language schedule parsing shaped like Ruby's
//! [`fugit`](https://github.com/floraison/fugit) gem.
//!
//! - [`Cron`] parses 5-field (`minute hour dom month dow`) and 6-field
//!   (`second minute hour dom month dow`) cron expressions, computes the next
//!   and previous matching times, and tests whether an instant matches.
//! - [`Duration`] parses compact and verbose human durations (`1d12h30m`,
//!   `1.5h`, `2 days 3 hours`) and prints them in a compact canonical form.
//! - [`EtOrbi`] turns a documented subset of natural-language schedules
//!   (`every weekday at 9:00`, `every 5 minutes`) into a [`Cron`].
//!
//! All schedule arithmetic is in UTC. Timezone- and DST-aware scheduling is a
//! documented limit of this crate; convert with a timezone-aware layer if you
//! need wall-clock schedules across DST shifts.
//!
//! ```
//! use chrono::{TimeZone, Utc};
//! use fugit::{Cron, Duration, EtOrbi};
//!
//! let cron = Cron::parse("*/15 9-17 * * 1-5").unwrap();
//! let after = Utc.with_ymd_and_hms(2026, 12, 18, 16, 50, 0).unwrap();
//! assert_eq!(
//!     cron.next_time(after).unwrap(),
//!     Utc.with_ymd_and_hms(2026, 12, 18, 17, 0, 0).unwrap()
//! );
//!
//! assert_eq!(Duration::parse("1h30m").unwrap().seconds(), 5400.0);
//! assert_eq!(Duration::parse("90m").unwrap().to_string(), "1h30m");
//!
//! let daily = EtOrbi::parse("every weekday at 9:00").unwrap();
//! assert_eq!(
//!     daily
//!         .next_time(Utc.with_ymd_and_hms(2026, 12, 18, 9, 0, 0).unwrap())
//!         .unwrap(),
//!     Utc.with_ymd_and_hms(2026, 12, 21, 9, 0, 0).unwrap()
//! );
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod cron;
mod duration;
mod et_orbi;

pub use crate::cron::Cron;
pub use crate::duration::Duration;
pub use crate::et_orbi::EtOrbi;

use thiserror::Error;

/// Errors from cron, duration and natural-language parsing.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FugitError {
    /// The cron expression itself is malformed (empty, wrong field count,
    /// unknown macro, ...).
    #[error("invalid cron expression: {0}")]
    InvalidCron(String),
    /// One field of a cron expression could not be parsed.
    #[error("invalid {field} field `{value}`: {reason}")]
    InvalidField {
        /// Field name, e.g. `minute` or `day-of-week`.
        field: &'static str,
        /// The raw field text.
        value: String,
        /// What was wrong with it.
        reason: String,
    },
    /// A duration string could not be parsed.
    #[error("invalid duration `{input}`: {reason}")]
    InvalidDuration {
        /// The raw input.
        input: String,
        /// What was wrong with it.
        reason: String,
    },
    /// Natural-language input is outside the supported EtOrbi subset or is
    /// malformed.
    #[error("invalid natural language schedule `{input}`: {reason}")]
    InvalidNaturalLanguage {
        /// The raw input.
        input: String,
        /// What was wrong with it.
        reason: String,
    },
}

impl FugitError {
    pub(crate) fn field(field: &'static str, value: &str, reason: impl Into<String>) -> Self {
        Self::InvalidField {
            field,
            value: value.to_string(),
            reason: reason.into(),
        }
    }
}
