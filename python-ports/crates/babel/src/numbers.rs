use crate::data;
use crate::{BabelError, Locale};

fn nonfinite_marker(value: f64) -> Option<&'static str> {
    if value.is_nan() {
        Some("NaN")
    } else if value.is_infinite() {
        if value.is_sign_positive() {
            Some("inf")
        } else {
            Some("-inf")
        }
    } else {
        None
    }
}

/// Convert a finite, non-negative f64 to its shortest decimal representation
/// as normalized integer and fraction digit strings.
fn shortest_decimal_parts(abs: f64) -> (String, String) {
    let raw = format!("{abs}");
    let (mantissa, exponent) = match raw.find(['e', 'E']) {
        Some(pos) => {
            let exp = raw[pos + 1..].parse::<i32>().unwrap_or(0);
            (&raw[..pos], exp)
        }
        None => (raw.as_str(), 0),
    };
    let (int_raw, frac_raw) = match mantissa.split_once('.') {
        Some((int_part, frac_part)) => (int_part, frac_part),
        None => (mantissa, ""),
    };
    let mut digits = String::with_capacity(int_raw.len() + frac_raw.len());
    digits.push_str(int_raw);
    digits.push_str(frac_raw);
    let decimal_pos = int_raw.len() as i32 + exponent;

    let (mut int_part, mut frac_part) = if decimal_pos <= 0 {
        let leading_zeros = (-decimal_pos) as usize;
        let mut frac = String::with_capacity(leading_zeros + digits.len());
        for _ in 0..leading_zeros {
            frac.push('0');
        }
        frac.push_str(&digits);
        ("0".to_string(), frac)
    } else {
        let pos = decimal_pos as usize;
        if pos >= digits.len() {
            let mut int = digits;
            for _ in 0..(pos - int.len()) {
                int.push('0');
            }
            (int, String::new())
        } else {
            (digits[..pos].to_string(), digits[pos..].to_string())
        }
    };

    // Normalize integer leading zeros and fraction trailing zeros.
    let first_nonzero = int_part.find(|c: char| c != '0');
    let normalized_int = match first_nonzero {
        Some(idx) => int_part.split_off(idx),
        None => {
            int_part.clear();
            "0".to_string()
        }
    };
    while frac_part.ends_with('0') {
        frac_part.pop();
    }
    (normalized_int, frac_part)
}

fn increment_digits(digits: &str) -> String {
    let mut chars: Vec<char> = digits.chars().collect();
    let mut carry = true;
    for ch in chars.iter_mut().rev() {
        if !carry {
            break;
        }
        let d = ch.to_digit(10).unwrap_or(0);
        if d == 9 {
            *ch = '0';
        } else {
            *ch = char::from_digit(d + 1, 10).unwrap_or('0');
            carry = false;
        }
    }
    if carry {
        chars.insert(0, '1');
    }
    chars.into_iter().collect()
}

/// Round a non-negative decimal magnitude half-even to `places` fraction
/// digits. Returns ``(integer_digits, fraction_digits)`` with the fraction
/// exactly `places` digits long.
fn round_half_even(int_part: &str, frac_part: &str, places: usize) -> (String, String) {
    let frac_chars: Vec<char> = frac_part.chars().collect();
    let mut frac_kept: Vec<char> = Vec::with_capacity(places);
    for i in 0..places {
        frac_kept.push(frac_chars.get(i).copied().unwrap_or('0'));
    }
    let next = frac_chars.get(places).copied().unwrap_or('0');
    let rest_nonzero = frac_chars
        .iter()
        .skip(places.saturating_add(1))
        .any(|c| *c != '0');
    let last_kept_digit = if places == 0 {
        int_part
            .chars()
            .last()
            .and_then(|c| c.to_digit(10))
            .unwrap_or(0)
    } else {
        frac_kept.last().and_then(|c| c.to_digit(10)).unwrap_or(0)
    };
    let round_up = if next > '5' {
        true
    } else if next == '5' {
        rest_nonzero || last_kept_digit % 2 == 1
    } else {
        false
    };

    let mut int_kept = int_part.to_string();
    if round_up {
        let mut carry = true;
        for ch in frac_kept.iter_mut().rev() {
            if !carry {
                break;
            }
            let d = ch.to_digit(10).unwrap_or(0);
            if d == 9 {
                *ch = '0';
            } else {
                *ch = char::from_digit(d + 1, 10).unwrap_or('0');
                carry = false;
            }
        }
        if carry {
            int_kept = increment_digits(&int_kept);
        }
    }

    let frac = frac_kept.into_iter().collect();
    (int_kept, frac)
}

fn group_integer(int_part: &str, group_sep: &str) -> String {
    let len = int_part.len();
    if len <= 3 {
        return int_part.to_string();
    }
    let first = len % 3;
    let mut out = String::with_capacity(len + (len / 3) * group_sep.len());
    let mut idx = 0;
    if first != 0 {
        out.push_str(&int_part[..first]);
        idx = first;
    }
    while idx < len {
        if !out.is_empty() {
            out.push_str(group_sep);
        }
        out.push_str(&int_part[idx..idx + 3]);
        idx += 3;
    }
    out
}

fn is_zero_digits(int_part: &str, frac_part: &str) -> bool {
    int_part.chars().all(|c| c == '0') && frac_part.chars().all(|c| c == '0')
}

/// Format a finite f64 with `max_places` fraction digits, half-even rounding,
/// optional trailing-zero trimming and optional grouping.
fn format_finite(
    value: f64,
    locale: Locale,
    max_places: usize,
    trim_fraction: bool,
    group_separator: bool,
) -> String {
    let negative = value.is_sign_negative() && value != 0.0;
    let (int_part, frac_part) = shortest_decimal_parts(value.abs());
    let (int_kept, mut frac_kept) = round_half_even(&int_part, &frac_part, max_places);
    if trim_fraction {
        while frac_kept.ends_with('0') {
            frac_kept.pop();
        }
    }
    let zero = is_zero_digits(&int_kept, &frac_kept);
    let grouped = if group_separator {
        group_integer(&int_kept, data::group_symbol(locale))
    } else {
        int_kept
    };
    let mut out = String::new();
    if negative && !zero {
        out.push('-');
    }
    out.push_str(&grouped);
    if !frac_kept.is_empty() {
        out.push_str(data::decimal_symbol(locale));
        out.push_str(&frac_kept);
    }
    out
}

pub(crate) fn format_decimal(value: f64, locale: Locale) -> String {
    format_decimal_with_grouping(value, locale, true)
}

pub(crate) fn format_decimal_with_grouping(
    value: f64,
    locale: Locale,
    group_separator: bool,
) -> String {
    if let Some(marker) = nonfinite_marker(value) {
        return marker.to_string();
    }
    format_finite(value, locale, 3, true, group_separator)
}

pub(crate) fn format_percent(value: f64, locale: Locale) -> String {
    if let Some(marker) = nonfinite_marker(value) {
        return marker.to_string();
    }
    let scaled = value * 100.0;
    if let Some(marker) = nonfinite_marker(scaled) {
        return marker.to_string();
    }
    let number = format_finite(scaled, locale, 0, true, true);
    if data::percent_nbsp(locale) {
        format!("{number}{}%", data::NBSP)
    } else {
        format!("{number}%")
    }
}

pub(crate) fn format_scientific(value: f64, _locale: Locale) -> String {
    if let Some(marker) = nonfinite_marker(value) {
        return marker.to_string();
    }
    if value == 0.0 {
        return "0E0".to_string();
    }
    let negative = value.is_sign_negative();
    let (int_part, frac_part) = shortest_decimal_parts(value.abs());
    let mut digits = String::with_capacity(int_part.len() + frac_part.len());
    digits.push_str(&int_part);
    digits.push_str(&frac_part);
    let first = match digits.find(|c: char| c != '0') {
        Some(idx) => idx,
        None => return "0E0".to_string(),
    };
    let exponent = int_part.len() as i32 - 1 - first as i32;
    let chars: Vec<char> = digits.chars().collect();
    let mut leading = chars.get(first).copied().unwrap_or('0');
    let next = chars.get(first + 1).copied().unwrap_or('0');
    let rest_nonzero = chars
        .iter()
        .skip(first.saturating_add(2))
        .any(|c| *c != '0');
    let d = leading.to_digit(10).unwrap_or(0);
    let round_up = if next > '5' {
        true
    } else if next == '5' {
        rest_nonzero || d % 2 == 1
    } else {
        false
    };
    let mut exponent = exponent;
    if round_up {
        if d == 9 {
            leading = '1';
            exponent += 1;
        } else {
            leading = char::from_digit(d + 1, 10).unwrap_or('0');
        }
    }
    let sign = if negative { "-" } else { "" };
    format!("{sign}{leading}E{exponent}")
}

pub(crate) fn format_currency(value: f64, locale: Locale, code: &str, symbol: &str) -> String {
    if let Some(marker) = nonfinite_marker(value) {
        return marker.to_string();
    }
    let precision = data::currency_precision(code);
    let number = format_finite(value, locale, precision, false, true);
    if data::currency_is_prefix(locale) {
        if let Some(rest) = number.strip_prefix('-') {
            format!("-{symbol}{rest}")
        } else {
            format!("{symbol}{number}")
        }
    } else {
        format!("{number}{}{symbol}", data::NBSP)
    }
}

fn is_space_separator(ch: char) -> bool {
    matches!(ch, ' ' | '\u{00a0}' | '\u{202f}')
}

fn invalid_number(input: &str) -> BabelError {
    BabelError::InvalidNumber(input.to_string())
}

pub(crate) fn parse_decimal(input: &str, locale: Locale, strict: bool) -> Result<f64, BabelError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(invalid_number(input));
    }
    let mut body = trimmed;
    let mut negative = false;
    if let Some(rest) = body.strip_prefix('+') {
        body = rest;
    } else if let Some(rest) = body.strip_prefix('-') {
        body = rest;
        negative = true;
    }
    if body.is_empty() {
        return Err(invalid_number(input));
    }

    let decimal_sep = data::decimal_symbol(locale).chars().next().unwrap_or('.');
    let group_sep = data::group_symbol(locale).chars().next().unwrap_or(',');

    let (int_raw, frac_raw) = match body.split_once(decimal_sep) {
        Some((int_part, frac_part)) => {
            if frac_part.is_empty()
                || frac_part.contains(decimal_sep)
                || !frac_part.chars().all(|c| c.is_ascii_digit())
            {
                return Err(invalid_number(input));
            }
            (int_part, Some(frac_part))
        }
        None => (body, None),
    };

    if int_raw.is_empty() {
        return Err(invalid_number(input));
    }

    let is_integer_separator = |c: char| is_space_separator(c) || c == group_sep;
    if !int_raw
        .chars()
        .all(|c| c.is_ascii_digit() || is_integer_separator(c))
    {
        return Err(invalid_number(input));
    }

    let int_digits = if strict {
        let has_separator = int_raw.chars().any(is_integer_separator);
        if has_separator {
            let groups: Vec<&str> = int_raw.split(is_integer_separator).collect();
            if groups.len() < 2 {
                return Err(invalid_number(input));
            }
            let first = groups[0];
            if first.is_empty()
                || first.len() > 3
                || !first.chars().all(|c| c.is_ascii_digit())
                || first.starts_with('0')
            {
                return Err(invalid_number(input));
            }
            for group in &groups[1..] {
                if group.len() != 3 || !group.chars().all(|c| c.is_ascii_digit()) {
                    return Err(invalid_number(input));
                }
            }
            groups.concat()
        } else {
            if !int_raw.chars().all(|c| c.is_ascii_digit()) {
                return Err(invalid_number(input));
            }
            if int_raw.len() > 1 && int_raw.starts_with('0') {
                return Err(invalid_number(input));
            }
            int_raw.to_string()
        }
    } else {
        let digits: String = int_raw.chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            return Err(invalid_number(input));
        }
        digits
    };

    let normalized = match frac_raw {
        Some(frac) => format!("{int_digits}.{frac}"),
        None => int_digits,
    };
    let signed = if negative {
        format!("-{normalized}")
    } else {
        normalized
    };
    signed.parse::<f64>().map_err(|_| invalid_number(input))
}
