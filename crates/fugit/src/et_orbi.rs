use crate::{Cron, FugitError};

/// Natural-language schedule parsing, a subset of the `EtOrbi` parser that
/// ships with the fugit gem.
///
/// Accepted phrases (case-insensitive, whitespace collapsed):
///
/// - `every second`, `every N seconds` / `every Ns` (N = 1..=59)
/// - `every minute`, `every N minutes` / `every Nm` (N = 1..=59)
/// - `every hour`, `every N hours` / `every Nh` (N = 1..=23)
/// - `every day at noon`, `every day at midnight`
/// - `every day at HH:MM`, `daily at HH:MM`, `at HH:MM`
/// - `every weekday at HH:MM` (Monday-Friday)
/// - `every <weekday> at HH:MM` (`monday`..`sunday`, `mon`..`sun`)
/// - `every month on the Nth at HH:MM` (ordinal day `1st`..`31st`)
///
/// Anything else is rejected with [`FugitError::InvalidNaturalLanguage`]; the
/// error message names the input.
///
/// ```
/// use chrono::{TimeZone, Utc};
/// use fugit::EtOrbi;
///
/// let cron = EtOrbi::parse("every month on the 1st at 00:00").unwrap();
/// let after = Utc.with_ymd_and_hms(2026, 12, 15, 12, 0, 0).unwrap();
/// assert_eq!(
///     cron.next_time(after).unwrap(),
///     Utc.with_ymd_and_hms(2027, 1, 1, 0, 0, 0).unwrap()
/// );
/// assert!(EtOrbi::parse("sometimes").is_err());
/// ```
pub struct EtOrbi;

impl EtOrbi {
    /// Parse one of the supported natural-language phrases into a [`Cron`].
    ///
    /// # Errors
    ///
    /// Returns [`FugitError::InvalidNaturalLanguage`] when the phrase is not
    /// in the supported subset or contains an invalid time, weekday, ordinal
    /// or count.
    pub fn parse(input: &str) -> Result<Cron, FugitError> {
        let normalized = input
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_lowercase();

        let error = |reason: &str| FugitError::InvalidNaturalLanguage {
            input: input.to_string(),
            reason: reason.to_string(),
        };

        if normalized.is_empty() {
            return Err(error("input is empty"));
        }

        let expression: String = if normalized == "every second" {
            "* * * * * *".to_string()
        } else if normalized == "every minute" {
            "* * * * *".to_string()
        } else if normalized == "every hour" {
            "0 * * * *".to_string()
        } else if normalized == "every day at noon" {
            "0 12 * * *".to_string()
        } else if normalized == "every day at midnight" {
            "0 0 * * *".to_string()
        } else if let Some(rest) = normalized.strip_prefix("every day at ") {
            let (hour, minute) =
                parse_hhmm(rest).ok_or_else(|| error("invalid time; expected HH:MM"))?;
            format!("{minute} {hour} * * *")
        } else if let Some(rest) = normalized.strip_prefix("daily at ") {
            let (hour, minute) =
                parse_hhmm(rest).ok_or_else(|| error("invalid time; expected HH:MM"))?;
            format!("{minute} {hour} * * *")
        } else if let Some(rest) = normalized.strip_prefix("at ") {
            let (hour, minute) =
                parse_hhmm(rest).ok_or_else(|| error("invalid time; expected HH:MM"))?;
            format!("{minute} {hour} * * *")
        } else if let Some(rest) = normalized.strip_prefix("every weekday at ") {
            let (hour, minute) =
                parse_hhmm(rest).ok_or_else(|| error("invalid time; expected HH:MM"))?;
            format!("{minute} {hour} * * 1-5")
        } else if let Some(rest) = normalized.strip_prefix("every month on the ") {
            let (ordinal, time_part) = rest
                .split_once(" at ")
                .ok_or_else(|| error("expected `every month on the Nth at HH:MM`"))?;
            let day = parse_ordinal(ordinal).ok_or_else(|| error("invalid ordinal day"))?;
            let (hour, minute) =
                parse_hhmm(time_part).ok_or_else(|| error("invalid time; expected HH:MM"))?;
            format!("{minute} {hour} {day} * *")
        } else if let Some(rest) = normalized.strip_prefix("every ") {
            if let Some((day_token, time_part)) = rest.split_once(" at ") {
                let dow = parse_weekday(day_token.trim())
                    .ok_or_else(|| error("unknown weekday or natural language schedule"))?;
                let (hour, minute) = parse_hhmm(time_part.trim())
                    .ok_or_else(|| error("invalid time; expected HH:MM"))?;
                format!("{minute} {hour} * * {dow}")
            } else {
                let (count, unit) = split_leading_number(rest)
                    .ok_or_else(|| error("expected `every <N> seconds|minutes|hours`"))?;
                let unit = unit.trim();
                match unit {
                    "s" | "sec" | "secs" | "second" | "seconds" => {
                        if !(1..=59).contains(&count) {
                            return Err(error("seconds interval must be 1..=59"));
                        }
                        format!("*/{count} * * * * *")
                    }
                    "m" | "min" | "mins" | "minute" | "minutes" => {
                        if !(1..=59).contains(&count) {
                            return Err(error("minutes interval must be 1..=59"));
                        }
                        format!("*/{count} * * * *")
                    }
                    "h" | "hr" | "hrs" | "hour" | "hours" => {
                        if !(1..=23).contains(&count) {
                            return Err(error("hours interval must be 1..=23"));
                        }
                        format!("0 */{count} * * *")
                    }
                    _ => return Err(error("unknown natural language schedule")),
                }
            }
        } else {
            return Err(error("unknown natural language schedule"));
        };

        Cron::parse(&expression)
            .map_err(|err| error(&format!("could not build cron from phrase: {err}")))
    }
}

/// Parse `H:MM` or `HH:MM` (the minute accepts one or two digits) into
/// `(hour, minute)`.
fn parse_hhmm(text: &str) -> Option<(u32, u32)> {
    let text = text.trim();
    let (hour_text, minute_text) = text.split_once(':')?;
    if !is_short_number(hour_text, 1, 2) || !is_short_number(minute_text, 1, 2) {
        return None;
    }
    let hour: u32 = hour_text.parse().ok()?;
    let minute: u32 = minute_text.parse().ok()?;
    if hour > 23 || minute > 59 {
        return None;
    }
    Some((hour, minute))
}

fn is_short_number(text: &str, min_len: usize, max_len: usize) -> bool {
    text.len() >= min_len && text.len() <= max_len && text.bytes().all(|b| b.is_ascii_digit())
}

fn parse_weekday(token: &str) -> Option<u32> {
    match token {
        "sunday" | "sun" => Some(0),
        "monday" | "mon" => Some(1),
        "tuesday" | "tue" | "tues" => Some(2),
        "wednesday" | "wed" => Some(3),
        "thursday" | "thu" | "thur" | "thurs" => Some(4),
        "friday" | "fri" => Some(5),
        "saturday" | "sat" => Some(6),
        _ => None,
    }
}

/// Parse an English ordinal day like `1st`, `2nd`, `3rd`, `15th`, `31st`.
fn parse_ordinal(token: &str) -> Option<u32> {
    let token = token.trim();
    if token.len() < 3 || !token.is_ascii() {
        return None;
    }
    let split = token.len() - 2;
    let (number_text, suffix) = token.split_at(split);
    if !number_text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let day: u32 = number_text.parse().ok()?;
    if !(1..=31).contains(&day) {
        return None;
    }
    let expected = match day % 100 {
        11..=13 => "th",
        _ => match day % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    };
    if suffix == expected {
        Some(day)
    } else {
        None
    }
}

/// Split a leading unsigned integer from `rest`, returning `(number, remainder)`
/// with leading whitespace of the remainder removed.
fn split_leading_number(rest: &str) -> Option<(u32, &str)> {
    let text = rest.trim();
    let digit_len = text.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digit_len == 0 {
        return None;
    }
    let number: u32 = text[..digit_len].parse().ok()?;
    let remainder = text[digit_len..].trim_start();
    Some((number, remainder))
}
