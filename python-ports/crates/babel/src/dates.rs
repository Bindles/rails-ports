use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime, Timelike};

use crate::data;
use crate::{BabelError, Format, Locale};

fn invalid_pattern(pattern: &str) -> BabelError {
    BabelError::InvalidPattern(pattern.to_string())
}

fn token_is_date(ch: char) -> bool {
    matches!(ch, 'y' | 'M' | 'd' | 'E')
}

fn token_is_time(ch: char) -> bool {
    matches!(ch, 'H' | 'h' | 'm' | 's' | 'a')
}

fn format_token(
    ch: char,
    count: usize,
    locale: Locale,
    date: Option<NaiveDate>,
    time: Option<NaiveTime>,
    pattern: &str,
) -> Result<String, BabelError> {
    let names = data::names(locale);
    match ch {
        'y' => {
            let date = date.ok_or_else(|| invalid_pattern(pattern))?;
            let year = date.year();
            match count {
                1 => Ok(year.to_string()),
                2 => Ok(format!("{:02}", year.rem_euclid(100))),
                4 => Ok(format!("{year:04}")),
                _ => Err(invalid_pattern(pattern)),
            }
        }
        'M' => {
            let date = date.ok_or_else(|| invalid_pattern(pattern))?;
            let month = date.month();
            match count {
                1 => Ok(month.to_string()),
                2 => Ok(format!("{month:02}")),
                3 | 4 => {
                    let idx = date.month0() as usize;
                    let names_arr = if count == 3 {
                        &names.months_abbr
                    } else {
                        &names.months_wide
                    };
                    Ok(names_arr.get(idx).copied().unwrap_or("").to_string())
                }
                _ => Err(invalid_pattern(pattern)),
            }
        }
        'd' => {
            let date = date.ok_or_else(|| invalid_pattern(pattern))?;
            let day = date.day();
            match count {
                1 => Ok(day.to_string()),
                2 => Ok(format!("{day:02}")),
                _ => Err(invalid_pattern(pattern)),
            }
        }
        'E' => {
            let date = date.ok_or_else(|| invalid_pattern(pattern))?;
            let idx = date.weekday().num_days_from_monday() as usize;
            match count {
                1..=3 => Ok(names
                    .weekdays_abbr
                    .get(idx)
                    .copied()
                    .unwrap_or("")
                    .to_string()),
                4 => Ok(names
                    .weekdays_wide
                    .get(idx)
                    .copied()
                    .unwrap_or("")
                    .to_string()),
                _ => Err(invalid_pattern(pattern)),
            }
        }
        'H' | 'h' => {
            let time = time.ok_or_else(|| invalid_pattern(pattern))?;
            let hour = time.hour();
            let value = if ch == 'H' {
                hour
            } else {
                let h = hour % 12;
                if h == 0 {
                    12
                } else {
                    h
                }
            };
            match count {
                1 => Ok(value.to_string()),
                2 => Ok(format!("{value:02}")),
                _ => Err(invalid_pattern(pattern)),
            }
        }
        'm' => {
            let time = time.ok_or_else(|| invalid_pattern(pattern))?;
            let minute = time.minute();
            match count {
                1 => Ok(minute.to_string()),
                2 => Ok(format!("{minute:02}")),
                _ => Err(invalid_pattern(pattern)),
            }
        }
        's' => {
            let time = time.ok_or_else(|| invalid_pattern(pattern))?;
            let second = time.second();
            match count {
                1 => Ok(second.to_string()),
                2 => Ok(format!("{second:02}")),
                _ => Err(invalid_pattern(pattern)),
            }
        }
        'a' => {
            if count != 1 {
                return Err(invalid_pattern(pattern));
            }
            let time = time.ok_or_else(|| invalid_pattern(pattern))?;
            if time.hour() < 12 {
                Ok(names.am.to_string())
            } else {
                Ok(names.pm.to_string())
            }
        }
        _ => Err(invalid_pattern(pattern)),
    }
}

fn format_pattern(
    pattern: &str,
    locale: Locale,
    date: Option<NaiveDate>,
    time: Option<NaiveTime>,
    allow_date: bool,
    allow_time: bool,
) -> Result<String, BabelError> {
    if pattern.is_empty() {
        return Err(invalid_pattern(pattern));
    }
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::new();
    let mut idx = 0;
    while idx < chars.len() {
        let ch = chars[idx];
        if ch == '\'' {
            if chars.get(idx + 1) == Some(&'\'') {
                out.push('\'');
                idx += 2;
                continue;
            }
            idx += 1;
            let mut closed = false;
            while idx < chars.len() {
                if chars[idx] == '\'' {
                    if chars.get(idx + 1) == Some(&'\'') {
                        out.push('\'');
                        idx += 2;
                    } else {
                        idx += 1;
                        closed = true;
                        break;
                    }
                } else {
                    out.push(chars[idx]);
                    idx += 1;
                }
            }
            if !closed {
                return Err(invalid_pattern(pattern));
            }
            continue;
        }
        if ch.is_ascii_alphabetic() {
            let mut count = 1;
            while idx + count < chars.len() && chars[idx + count] == ch {
                count += 1;
            }
            if token_is_date(ch) {
                if !allow_date {
                    return Err(invalid_pattern(pattern));
                }
            } else if token_is_time(ch) {
                if !allow_time {
                    return Err(invalid_pattern(pattern));
                }
            } else {
                return Err(invalid_pattern(pattern));
            }
            let piece = format_token(ch, count, locale, date, time, pattern)?;
            out.push_str(&piece);
            idx += count;
            continue;
        }
        out.push(ch);
        idx += 1;
    }
    Ok(out)
}

pub(crate) fn format_date(date: NaiveDate, format: Format, locale: Locale) -> String {
    let pattern = data::date_pattern(locale, format);
    format_pattern(pattern, locale, Some(date), None, true, false).unwrap_or_default()
}

pub(crate) fn format_date_pattern(
    date: NaiveDate,
    pattern: &str,
    locale: Locale,
) -> Result<String, BabelError> {
    format_pattern(pattern, locale, Some(date), None, true, false)
}

pub(crate) fn format_time(time: NaiveTime, format: Format, locale: Locale) -> String {
    let pattern = data::time_pattern(locale, format);
    format_pattern(pattern, locale, None, Some(time), false, true).unwrap_or_default()
}

pub(crate) fn format_datetime(datetime: NaiveDateTime, format: Format, locale: Locale) -> String {
    let date = format_date(datetime.date(), format, locale);
    let time = format_time(datetime.time(), format, locale);
    data::combine_datetime(locale, format, &date, &time)
}

pub(crate) fn format_datetime_pattern(
    datetime: NaiveDateTime,
    pattern: &str,
    locale: Locale,
) -> Result<String, BabelError> {
    format_pattern(
        pattern,
        locale,
        Some(datetime.date()),
        Some(datetime.time()),
        true,
        true,
    )
}
