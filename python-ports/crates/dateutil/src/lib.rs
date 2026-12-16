#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! `dateutil`: relative deltas, flexible date parsing and RFC 5545 recurrence
//! rules, shaped like the core of python-dateutil.
//!
//! Three modules are exposed both by name and at the crate root:
//!
//! - [`relativedelta`]: calendar-aware offsets via [`Relativedelta`]
//!   (month-end clamping, weekday rules, time offsets).
//! - [`parser`]: flexible date parsing via [`parse`] and [`DateutilError`].
//! - [`rrule`]: RFC 5545 recurrences via [`RRule`], [`Frequency`] and
//!   [`RRuleError`].
//!
//! ```
//! use chrono::NaiveDate;
//! use dateutil::{parse, Frequency, RRule, Relativedelta};
//!
//! // Calendar-aware offsets with month-end clamping.
//! let jan31 = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
//! assert_eq!(
//!     Relativedelta::new().months(1).apply_date(jan31),
//!     NaiveDate::from_ymd_opt(2024, 2, 29)
//! );
//!
//! // Flexible parsing; missing offsets mean UTC.
//! let parsed = parse("15 Dec 2026 9:30 PM").unwrap();
//! assert_eq!(parsed.to_rfc3339(), "2026-12-15T21:30:00+00:00");
//!
//! // Recurrence rules.
//! let dtstart = NaiveDate::from_ymd_opt(2024, 1, 31)
//!     .unwrap()
//!     .and_hms_opt(9, 0, 0)
//!     .unwrap();
//! let rule = RRule::new(dtstart).frequency(Frequency::Monthly).count(3);
//! let dates: Vec<String> = rule
//!     .occurrences(10)
//!     .iter()
//!     .map(|dt| dt.format("%Y-%m-%d").to_string())
//!     .collect();
//! assert_eq!(dates, ["2024-01-31", "2024-03-31", "2024-05-31"]);
//! ```
//!
//! # Limits and divergences
//!
//! - Time zones are fixed offsets; there is no IANA zone database and no
//!   daylight-saving handling. Parsed values without an offset are UTC.
//! - [`parse`] accepts the shapes listed in the [`parser`] module docs. It
//!   rejects time-only input, `MM/DD/YYYY` month-first slash dates, two-digit
//!   years, weekday/date mismatch checks, and zone abbreviations other than
//!   `UTC`/`GMT`.
//! - [`Relativedelta`] preserves the last day of the month when adding years
//!   or months, applies weekdays after days, and applies time fields after the
//!   weekday rule. [`Relativedelta::apply_date`] ignores time fields.
//! - [`RRule`] supports the rule parts listed in the [`rrule`] module docs.
//!   `BYWEEKNO` is unsupported; fractional seconds are ignored; `COUNT` limits
//!   generated instances before `EXDATE` removal. Searches are bounded
//!   (400 years, 1,000,000 sub-daily periods and 2,000,000 candidates) and
//!   return the collected occurrences when a bound is reached.
//! - No `tzutil`, `easter`, `BYEASTER` or `rruleset` support.

pub mod parser;
pub mod relativedelta;
pub mod rrule;

pub use parser::{parse, DateutilError};
pub use relativedelta::Relativedelta;
pub use rrule::{Frequency, RRule, RRuleError};
