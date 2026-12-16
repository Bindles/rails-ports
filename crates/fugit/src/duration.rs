use std::fmt;

use crate::FugitError;

/// A parsed human duration, stored as seconds.
///
/// Units: seconds (`s`, `sec`, `second`, `seconds`), minutes (`m`, `min`,
/// `minute`, `minutes`), hours (`h`, `hr`, `hour`, `hours`), days (`d`, `day`,
/// `days`), weeks (`w`, `wk`, `week`, `weeks`), months (`mo`, `month`,
/// `months` = 30 days) and years (`y`, `yr`, `year`, `years` = 365 days).
/// Decimal values and combined segments are allowed (`1.5h`, `1d12h30m`,
/// `1h 30m`).
///
/// `Display` renders a compact canonical form using years, months, weeks,
/// days, hours, minutes and seconds, largest units first, dropping zero units:
/// `90m` parses to 5400 seconds and prints as `1h30m`; `1.5h` prints as
/// `1h30m`; `400d` prints as `1y1mo5d`. Display precision is one microsecond.
///
/// ```
/// use fugit::Duration;
///
/// let duration = Duration::parse("1d12h30m").unwrap();
/// assert_eq!(duration.seconds(), 131_400.0);
/// assert_eq!(duration.to_string(), "1d12h30m");
/// assert!(Duration::parse("-1h").is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Duration {
    seconds: f64,
}

impl Duration {
    /// Parse a duration string into seconds.
    ///
    /// A duration is one or more `<number><unit>` segments, with optional
    /// whitespace between segments and between a number and its unit. The
    /// sign is not accepted: durations are non-negative.
    ///
    /// # Errors
    ///
    /// Returns [`FugitError::InvalidDuration`] for empty input, negative
    /// values, missing or unknown units, malformed numbers, and totals that
    /// overflow to a non-finite value.
    pub fn parse(input: &str) -> Result<Duration, FugitError> {
        let text = input.trim();
        if text.is_empty() {
            return Err(invalid(input, "duration is empty"));
        }
        if text.starts_with('-') || text.starts_with('+') {
            return Err(invalid(input, "signed durations are not supported"));
        }

        let chars: Vec<char> = text.chars().collect();
        let mut index = 0;
        let mut total = 0.0_f64;
        let mut saw_segment = false;

        while index < chars.len() {
            while index < chars.len() && chars[index].is_whitespace() {
                index += 1;
            }
            if index >= chars.len() {
                break;
            }

            // Number: digits with at most one decimal point.
            let number_start = index;
            let mut saw_digit = false;
            let mut saw_dot = false;
            while index < chars.len() {
                let c = chars[index];
                if c.is_ascii_digit() {
                    saw_digit = true;
                    index += 1;
                } else if c == '.' && !saw_dot {
                    saw_dot = true;
                    index += 1;
                } else {
                    break;
                }
            }
            if !saw_digit {
                return Err(invalid(input, "expected a number"));
            }
            let number_text: String = chars[number_start..index].iter().collect();
            let value: f64 = number_text
                .parse()
                .map_err(|_| invalid(input, format!("invalid number `{number_text}`")))?;
            if !value.is_finite() {
                return Err(invalid(input, "number is not finite"));
            }

            while index < chars.len() && chars[index].is_whitespace() {
                index += 1;
            }

            // Unit: one or more ASCII letters, looked up as a whole token.
            let unit_start = index;
            while index < chars.len() && chars[index].is_ascii_alphabetic() {
                index += 1;
            }
            if unit_start == index {
                return Err(invalid(input, "missing unit after number"));
            }
            let unit_text: String = chars[unit_start..index]
                .iter()
                .collect::<String>()
                .to_ascii_lowercase();
            let multiplier = unit_multiplier(&unit_text)
                .ok_or_else(|| invalid(input, format!("unknown unit `{unit_text}`")))?;

            total += value * multiplier;
            if !total.is_finite() {
                return Err(invalid(input, "duration is not finite"));
            }
            saw_segment = true;
        }

        if !saw_segment {
            return Err(invalid(input, "duration has no segments"));
        }
        Ok(Duration { seconds: total })
    }

    /// The duration in seconds.
    pub fn seconds(&self) -> f64 {
        self.seconds
    }
}

impl fmt::Display for Duration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const UNITS: [(&str, f64); 7] = [
            ("y", 31_536_000.0),
            ("mo", 2_592_000.0),
            ("w", 604_800.0),
            ("d", 86_400.0),
            ("h", 3_600.0),
            ("m", 60.0),
            ("s", 1.0),
        ];

        let negative = self.seconds < 0.0;
        if negative {
            write!(f, "-")?;
        }

        // Round to microseconds so floating-point dust does not produce
        // "59m60s".
        let mut remaining = (self.seconds.abs() * 1_000_000.0).round() / 1_000_000.0;
        if remaining == 0.0 {
            return write!(f, "0s");
        }

        let mut wrote = false;
        for (index, (suffix, size)) in UNITS.iter().enumerate() {
            let is_last = index == UNITS.len() - 1;
            if is_last {
                if remaining > 0.0 {
                    write!(f, "{}{}", format_number(remaining), suffix)?;
                } else if !wrote {
                    write!(f, "0s")?;
                }
                break;
            }
            let count = (remaining / size).floor();
            if count >= 1.0 {
                write!(f, "{}{}", count as i64, suffix)?;
                remaining = (remaining - count * size).max(0.0);
                wrote = true;
            }
        }
        Ok(())
    }
}

fn unit_multiplier(unit: &str) -> Option<f64> {
    match unit {
        "s" | "sec" | "secs" | "second" | "seconds" => Some(1.0),
        "m" | "min" | "mins" | "minute" | "minutes" => Some(60.0),
        "h" | "hr" | "hrs" | "hour" | "hours" => Some(3_600.0),
        "d" | "day" | "days" => Some(86_400.0),
        "w" | "wk" | "wks" | "week" | "weeks" => Some(604_800.0),
        "mo" | "month" | "months" => Some(2_592_000.0),
        "y" | "yr" | "yrs" | "year" | "years" => Some(31_536_000.0),
        _ => None,
    }
}

fn format_number(value: f64) -> String {
    if (value - value.round()).abs() < 1e-9 {
        format!("{}", value.round() as i64)
    } else {
        let text = format!("{value:.6}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn invalid(input: &str, reason: impl Into<String>) -> FugitError {
    FugitError::InvalidDuration {
        input: input.to_string(),
        reason: reason.into(),
    }
}
