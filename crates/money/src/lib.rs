//! Money and currency values shaped like Ruby's `money` and `monetize` gems.
//!
//! The crate is split into four small pieces:
//!
//! - [`Currency`]: the active ISO 4217 table with code, name, symbol, and
//!   minor-unit exponent.
//! - [`Money`]: an amount stored as an integer count of minor units plus a
//!   currency. Arithmetic is checked, allocation never loses a minor unit, and
//!   formatting/parsing follow the `money` gem's dollar-oriented conventions.
//! - [`FormatOptions`]: separators, symbol, position, decimal places and sign
//!   placement for [`Money::format_with`].
//! - [`ExchangeRates`]: an in-memory rate table that converts direct or
//!   inverse rates and rounds half away from zero.
//!
//! ```
//! use money::{Currency, Money};
//!
//! let price = Money::new(123_456, Currency::USD);
//! assert_eq!(price.format(), "$1,234.56");
//!
//! let parts = price.allocate(&[1, 1, 1]).unwrap();
//! assert_eq!(
//!     parts.iter().map(|part| part.minor()).sum::<i64>(),
//!     price.minor()
//! );
//! assert_eq!(parts[0], Money::new(41_152, Currency::USD));
//!
//! let parsed = Money::parse("$1,234.56", Currency::USD).unwrap();
//! assert_eq!(parsed, price);
//!
//! let yen = Money::parse("¥1,235", Currency::JPY).unwrap();
//! assert_eq!(yen.minor(), 1_235);
//! ```
//!
//! # Behaviour notes and limits
//!
//! - Amounts are `i64` minor units. `checked_add`, `checked_sub`,
//!   `checked_mul`, `checked_div` and `checked_neg` return [`MoneyError`]
//!   instead of overflowing. The inherent [`Money::neg`] follows wrapping
//!   integer semantics (it wraps on `i64::MIN`); use [`Money::checked_neg`]
//!   for untrusted amounts.
//! - Parsing accepts `.` as the decimal separator and `,` as a thousands
//!   separator. European comma-decimal input such as `"1.234,56"` is not
//!   supported.
//! - `parse_with_currency` recognises ISO codes and a fixed table of
//!   unambiguous symbols (`$`, `€`, `£`, `¥`, `₹`, `R$`, `C$`, `A$`, ...).
//!   Bare `¥` maps to JPY, bare `$` to USD.
//! - Exchange rates are `f64`; conversion multiplies in floating point and
//!   rounds half away from zero to the target currency's minor unit. Missing
//!   rates do not chain through a third currency.
//! - Serde represents a `Money` as `{"minor": 1234, "currency": "USD"}`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod currency;

pub use currency::Currency;

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors returned by money operations.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MoneyError {
    /// An operation was given two different currencies.
    #[error("currency mismatch: {left} and {right}")]
    CurrencyMismatch {
        /// Currency of the left operand.
        left: Currency,
        /// Currency of the right operand.
        right: Currency,
    },
    /// Integer arithmetic overflowed the `i64` minor-unit range.
    #[error("amount overflow")]
    Overflow,
    /// Division by zero was attempted.
    #[error("division by zero")]
    DivisionByZero,
    /// A parsed amount does not fit in `i64` minor units.
    #[error("invalid amount")]
    InvalidAmount,
    /// Allocation ratios were empty, zero, or too large.
    #[error("invalid allocation ratios")]
    InvalidRatio,
    /// No direct or inverse rate exists for a conversion.
    #[error("missing exchange rate")]
    MissingRate,
    /// A rate was zero, negative, NaN, or infinite.
    #[error("invalid exchange rate")]
    InvalidRate,
    /// A currency code or symbol could not be resolved.
    #[error("unknown currency")]
    UnknownCurrency,
    /// The input is not a valid money string.
    #[error("invalid money format")]
    InvalidFormat,
}

/// An amount in a single currency, stored as integer minor units.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Money {
    minor: i64,
    currency: Currency,
}

#[derive(Serialize, Deserialize)]
struct MoneyRepr {
    minor: i64,
    currency: String,
}

impl Serialize for Money {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        MoneyRepr {
            minor: self.minor,
            currency: self.currency.code().to_string(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Money {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let repr = MoneyRepr::deserialize(deserializer)?;
        let currency = Currency::from_code(&repr.currency).ok_or_else(|| {
            serde::de::Error::custom(format!("unknown currency: {}", repr.currency))
        })?;
        Ok(Money::new(repr.minor, currency))
    }
}

impl Money {
    /// Build an amount from integer minor units, e.g. `1234` USD is `$12.34`.
    pub fn new(minor: i64, currency: Currency) -> Money {
        Money { minor, currency }
    }

    /// Zero in `currency`.
    pub fn zero(currency: Currency) -> Money {
        Money::new(0, currency)
    }

    /// The amount in integer minor units.
    pub fn minor(self) -> i64 {
        self.minor
    }

    /// The amount's currency.
    pub fn currency(self) -> Currency {
        self.currency
    }

    /// Checked addition; the currencies must match.
    pub fn checked_add(self, other: Money) -> Result<Money, MoneyError> {
        if self.currency != other.currency {
            return Err(MoneyError::CurrencyMismatch {
                left: self.currency,
                right: other.currency,
            });
        }
        self.minor
            .checked_add(other.minor)
            .map(|minor| Money::new(minor, self.currency))
            .ok_or(MoneyError::Overflow)
    }

    /// Checked subtraction; the currencies must match.
    pub fn checked_sub(self, other: Money) -> Result<Money, MoneyError> {
        if self.currency != other.currency {
            return Err(MoneyError::CurrencyMismatch {
                left: self.currency,
                right: other.currency,
            });
        }
        self.minor
            .checked_sub(other.minor)
            .map(|minor| Money::new(minor, self.currency))
            .ok_or(MoneyError::Overflow)
    }

    /// Exact checked multiplication by an integer.
    pub fn checked_mul(self, n: i64) -> Result<Money, MoneyError> {
        self.minor
            .checked_mul(n)
            .map(|minor| Money::new(minor, self.currency))
            .ok_or(MoneyError::Overflow)
    }

    /// Checked division by an integer, rounding half away from zero.
    pub fn checked_div(self, n: i64) -> Result<Money, MoneyError> {
        if n == 0 {
            return Err(MoneyError::DivisionByZero);
        }
        let numerator = i128::from(self.minor);
        let divisor = i128::from(n);
        let quotient = numerator / divisor;
        let remainder = numerator % divisor;
        let rounded = if remainder == 0 {
            quotient
        } else if remainder.unsigned_abs() * 2 >= divisor.unsigned_abs() {
            let away_from_zero = (numerator < 0) != (divisor < 0);
            if away_from_zero {
                quotient - 1
            } else {
                quotient + 1
            }
        } else {
            quotient
        };
        let minor = i64::try_from(rounded).map_err(|_| MoneyError::Overflow)?;
        Ok(Money::new(minor, self.currency))
    }

    /// Checked negation; the single overflow case is `i64::MIN` minor units.
    pub fn checked_neg(self) -> Result<Money, MoneyError> {
        self.minor
            .checked_neg()
            .map(|minor| Money::new(minor, self.currency))
            .ok_or(MoneyError::Overflow)
    }

    /// Negate the amount.
    ///
    /// Follows primitive wrapping integer negation (`i64::MIN` wraps);
    /// prefer [`Money::checked_neg`] for amounts from untrusted input.
    #[allow(clippy::should_implement_trait)]
    pub fn neg(self) -> Money {
        Money::new(self.minor.wrapping_neg(), self.currency)
    }

    /// Split the amount by integer `ratios` without losing a minor unit.
    ///
    /// Each share gets `floor(total * ratio / sum)`. Remaining minor units are
    /// given one at a time to the earliest shares with a non-zero ratio.
    /// Negative amounts and zero ratios work; an empty or all-zero ratio list
    /// is [`MoneyError::InvalidRatio`].
    pub fn allocate(&self, ratios: &[u64]) -> Result<Vec<Money>, MoneyError> {
        if ratios.is_empty() {
            return Err(MoneyError::InvalidRatio);
        }
        let total_ratio = ratios
            .iter()
            .try_fold(0u128, |acc, &ratio| acc.checked_add(u128::from(ratio)))
            .ok_or(MoneyError::InvalidRatio)?;
        if total_ratio == 0 || total_ratio > i128::MAX as u128 {
            return Err(MoneyError::InvalidRatio);
        }
        let divisor = total_ratio as i128;
        let total = i128::from(self.minor);
        let mut shares = Vec::with_capacity(ratios.len());
        let mut allocated: i128 = 0;
        for &ratio in ratios {
            let numerator = total
                .checked_mul(i128::from(ratio))
                .ok_or(MoneyError::Overflow)?;
            let share = div_floor(numerator, divisor);
            allocated += share;
            shares.push(share);
        }
        let mut remaining = total - allocated;
        for (index, &ratio) in ratios.iter().enumerate() {
            if remaining <= 0 {
                break;
            }
            if ratio > 0 {
                shares[index] += 1;
                remaining -= 1;
            }
        }
        shares
            .into_iter()
            .map(|share| {
                let minor = i64::try_from(share).map_err(|_| MoneyError::Overflow)?;
                Ok(Money::new(minor, self.currency))
            })
            .collect()
    }

    /// Format with the currency's default symbol and US-style separators.
    ///
    /// USD `123456` minor units formats as `"$1,234.56"`; JPY `1235` as
    /// `"¥1,235"`; KWD `1235` as `"KD 1.235"`; negative amounts put the sign
    /// first (`"-$5.00"`).
    pub fn format(&self) -> String {
        self.format_with(&FormatOptions::default())
    }

    /// Format with explicit [`FormatOptions`].
    pub fn format_with(&self, options: &FormatOptions) -> String {
        let exponent = i32::from(self.currency.exponent());
        let default_places = exponent.max(0) as usize;
        // Cap extra decimal places so the i128 scale below cannot overflow.
        let places = options
            .decimal_places
            .map(|places| places.min(default_places + 18))
            .unwrap_or(default_places);
        let places_i32 = places as i32;
        let magnitude_minor = (i128::from(self.minor)).abs();
        let scaled = if places_i32 >= exponent {
            let extra = (places_i32 - exponent) as u32;
            magnitude_minor * 10i128.pow(extra)
        } else {
            let drop = (exponent - places_i32) as u32;
            round_half_away_div(magnitude_minor, 10i128.pow(drop))
        };
        let unit = 10i128.pow(places as u32);
        let integer_part = scaled / unit;
        let fraction_part = scaled % unit;
        let integer_digits = integer_part.to_string();
        let grouped = group_digits(&integer_digits, &options.thousands_separator);
        let number = if places > 0 {
            format!(
                "{}{}{:0width$}",
                grouped,
                options.decimal_separator,
                fraction_part,
                width = places
            )
        } else {
            grouped
        };

        let symbol = options
            .symbol
            .clone()
            .unwrap_or_else(|| self.currency.symbol().to_string());
        let negative = self.minor < 0;

        let with_symbol = |digits: &str, sign: &str| -> String {
            match options.symbol_position {
                SymbolPosition::Before => {
                    let mut out = String::new();
                    if negative && options.negative_sign_before {
                        out.push('-');
                    }
                    out.push_str(&symbol);
                    let code_like = symbol
                        .chars()
                        .last()
                        .map(|ch| ch.is_ascii_alphanumeric())
                        .unwrap_or(false);
                    if !symbol.is_empty() && code_like {
                        out.push(' ');
                    }
                    if !options.negative_sign_before {
                        out.push_str(sign);
                    }
                    out.push_str(digits);
                    out
                }
                SymbolPosition::After => {
                    let mut out = String::new();
                    if negative && options.negative_sign_before {
                        out.push('-');
                    }
                    if !options.negative_sign_before {
                        out.push_str(sign);
                    }
                    out.push_str(digits);
                    if !symbol.is_empty() {
                        out.push(' ');
                        out.push_str(&symbol);
                    }
                    out
                }
            }
        };

        let sign = if negative { "-" } else { "" };
        if negative
            && !options.negative_sign_before
            && options.symbol_position == SymbolPosition::Before
        {
            let mut out = String::new();
            out.push_str(&symbol);
            let code_like = symbol
                .chars()
                .last()
                .map(|ch| ch.is_ascii_alphanumeric())
                .unwrap_or(false);
            if !symbol.is_empty() && code_like {
                out.push(' ');
            }
            out.push('-');
            out.push_str(&number);
            out
        } else {
            with_symbol(&number, sign)
        }
    }

    /// Parse a money string for a known `currency`.
    ///
    /// Accepts an optional matching currency symbol or ISO code before or
    /// after the number, an optional sign, accounting parentheses, `,`
    /// thousands separators and a `.` decimal part. Extra fractional digits
    /// round half away from zero.
    pub fn parse(input: &str, currency: Currency) -> Result<Money, MoneyError> {
        let mut s = input.trim();
        if s.is_empty() {
            return Err(MoneyError::InvalidFormat);
        }
        let mut negative = false;
        if let Some(inner) = s.strip_prefix('(').and_then(|rest| rest.strip_suffix(')')) {
            negative = true;
            s = inner.trim();
            if s.is_empty() {
                return Err(MoneyError::InvalidFormat);
            }
        }

        let mut signs = 0u8;
        let mut markers = 0u8;
        for _ in 0..8 {
            let before = s;
            s = s.trim();
            if let Some(rest) = s.strip_prefix('-') {
                signs += 1;
                negative = true;
                s = rest;
                if signs > 1 {
                    return Err(MoneyError::InvalidFormat);
                }
                continue;
            }
            if let Some(rest) = s.strip_prefix('+') {
                signs += 1;
                s = rest;
                if signs > 1 {
                    return Err(MoneyError::InvalidFormat);
                }
                continue;
            }
            if let Some(rest) = strip_marker_prefix(s, currency) {
                markers += 1;
                if markers > 1 {
                    return Err(MoneyError::InvalidFormat);
                }
                s = rest;
                continue;
            }
            if let Some(rest) = strip_marker_suffix(s, currency) {
                markers += 1;
                if markers > 1 {
                    return Err(MoneyError::InvalidFormat);
                }
                s = rest;
                continue;
            }
            if s == before {
                break;
            }
        }
        s = s.trim();
        if s.is_empty() {
            return Err(MoneyError::InvalidFormat);
        }

        let (integer_text, fraction_text) = match s.split_once('.') {
            Some((integer, fraction)) => {
                if fraction.contains('.') {
                    return Err(MoneyError::InvalidFormat);
                }
                (integer, fraction)
            }
            None => (s, ""),
        };
        if integer_text.is_empty() && fraction_text.is_empty() {
            return Err(MoneyError::InvalidFormat);
        }
        if !integer_text
            .chars()
            .all(|ch| ch.is_ascii_digit() || ch == ',')
        {
            return Err(MoneyError::InvalidFormat);
        }
        if !fraction_text.chars().all(|ch| ch.is_ascii_digit()) {
            return Err(MoneyError::InvalidFormat);
        }

        let integer_digits: String = integer_text.chars().filter(|ch| *ch != ',').collect();
        let integer_value: i128 = if integer_digits.is_empty() {
            0
        } else {
            integer_digits
                .parse::<i128>()
                .map_err(|_| MoneyError::InvalidAmount)?
        };
        let exponent = usize::from(currency.exponent());
        let scale = 10i128
            .checked_pow(exponent as u32)
            .ok_or(MoneyError::Overflow)?;
        let mut minor = integer_value
            .checked_mul(scale)
            .ok_or(MoneyError::InvalidAmount)?;
        let fraction_bytes = fraction_text.as_bytes();
        if exponent > 0 {
            let kept = fraction_bytes.len().min(exponent);
            let mut fraction_value: i128 = 0;
            for &byte in &fraction_bytes[..kept] {
                fraction_value = fraction_value * 10 + i128::from(byte - b'0');
            }
            for _ in kept..exponent {
                fraction_value *= 10;
            }
            minor = minor
                .checked_add(fraction_value)
                .ok_or(MoneyError::InvalidAmount)?;
            if fraction_bytes.len() > exponent && fraction_bytes[exponent] >= b'5' {
                minor = minor.checked_add(1).ok_or(MoneyError::InvalidAmount)?;
            }
        } else if !fraction_bytes.is_empty() && fraction_bytes[0] >= b'5' {
            minor = minor.checked_add(1).ok_or(MoneyError::InvalidAmount)?;
        }

        let signed = if negative { -minor } else { minor };
        let minor = i64::try_from(signed).map_err(|_| MoneyError::InvalidAmount)?;
        Ok(Money::new(minor, currency))
    }

    /// Parse a money string and detect its currency from an ISO code or an
    /// unambiguous symbol.
    ///
    /// ISO codes work before or after the number (`"USD 10.00"`,
    /// `"10.00 EUR"`, `"USD10.00"`). Symbols work at either end (`"$5.00"`,
    /// `"€10.00"`, `"C$12.50"`, `"10.00 €"`). A three-letter unknown token is
    /// [`MoneyError::UnknownCurrency`]; input without a currency marker is
    /// [`MoneyError::InvalidFormat`].
    pub fn parse_with_currency(input: &str) -> Result<Money, MoneyError> {
        let currency = detect_currency(input)?;
        Money::parse(input, currency)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format())
    }
}

/// Where the currency symbol sits relative to the number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SymbolPosition {
    /// Symbol before the number (`$1.00`).
    #[default]
    Before,
    /// Symbol after the number (`1.00 $`).
    After,
}

/// Options for [`Money::format_with`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatOptions {
    /// Override the currency symbol; an empty string hides the symbol.
    pub symbol: Option<String>,
    /// Thousands separator, default `","`.
    pub thousands_separator: String,
    /// Decimal separator, default `"."`.
    pub decimal_separator: String,
    /// Decimal places; `None` uses the currency's exponent.
    pub decimal_places: Option<usize>,
    /// Symbol before or after the number.
    pub symbol_position: SymbolPosition,
    /// Put the minus sign before the symbol (`-$5.00`) when `true`, or
    /// directly before the digits (`$-5.00`) when `false`.
    pub negative_sign_before: bool,
}

impl Default for FormatOptions {
    fn default() -> Self {
        FormatOptions {
            symbol: None,
            thousands_separator: ",".to_string(),
            decimal_separator: ".".to_string(),
            decimal_places: None,
            symbol_position: SymbolPosition::Before,
            negative_sign_before: true,
        }
    }
}

/// An in-memory exchange-rate table.
#[derive(Debug, Clone, Default)]
pub struct ExchangeRates {
    rates: BTreeMap<(Currency, Currency), f64>,
}

impl ExchangeRates {
    /// An empty rate table.
    pub fn new() -> ExchangeRates {
        ExchangeRates {
            rates: BTreeMap::new(),
        }
    }

    /// Register a rate: one unit of `from` equals `rate` units of `to`.
    ///
    /// Rates must be finite and greater than zero.
    pub fn set_rate(&mut self, from: Currency, to: Currency, rate: f64) -> Result<(), MoneyError> {
        if !rate.is_finite() || rate <= 0.0 {
            return Err(MoneyError::InvalidRate);
        }
        self.rates.insert((from, to), rate);
        Ok(())
    }

    /// Look up a rate, using the inverse rate when only that direction exists.
    pub fn rate(&self, from: Currency, to: Currency) -> Option<f64> {
        if from == to {
            return Some(1.0);
        }
        if let Some(rate) = self.rates.get(&(from, to)) {
            return Some(*rate);
        }
        self.rates.get(&(to, from)).map(|rate| 1.0 / *rate)
    }

    /// Convert `money` into `to`, rounding half away from zero to the target's
    /// minor unit. A missing direct or inverse rate is
    /// [`MoneyError::MissingRate`].
    pub fn convert(&self, money: &Money, to: Currency) -> Result<Money, MoneyError> {
        if money.currency() == to {
            return Ok(*money);
        }
        let rate = self
            .rate(money.currency(), to)
            .ok_or(MoneyError::MissingRate)?;
        let exponent_delta = i32::from(to.exponent()) - i32::from(money.currency().exponent());
        let scaled = money.minor() as f64 * rate * 10f64.powi(exponent_delta);
        let rounded = scaled.round();
        if !rounded.is_finite()
            || rounded < -9_223_372_036_854_775_808.0
            || rounded >= 9_223_372_036_854_775_808.0
        {
            return Err(MoneyError::Overflow);
        }
        Ok(Money::new(rounded as i64, to))
    }
}

/// Floor division for a positive divisor.
fn div_floor(numerator: i128, denominator: i128) -> i128 {
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    if remainder < 0 {
        quotient - 1
    } else {
        quotient
    }
}

/// Round a non-negative quotient half away from zero.
fn round_half_away_div(numerator: i128, denominator: i128) -> i128 {
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    if remainder * 2 >= denominator {
        quotient + 1
    } else {
        quotient
    }
}

fn group_digits(digits: &str, separator: &str) -> String {
    if separator.is_empty() {
        return digits.to_string();
    }
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 * separator.len());
    let length = digits.len();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (length - index) % 3 == 0 {
            out.push_str(separator);
        }
        out.push(ch);
    }
    out
}

fn strip_marker_prefix(s: &str, currency: Currency) -> Option<&str> {
    for candidate in [currency.symbol(), currency.code()] {
        if candidate.is_empty() {
            continue;
        }
        let alphanumeric = candidate.bytes().all(|b| b.is_ascii_alphanumeric());
        if alphanumeric {
            if s.len() < candidate.len() {
                continue;
            }
            if let Some(head) = s.get(..candidate.len()) {
                if head.eq_ignore_ascii_case(candidate) {
                    let rest = &s[candidate.len()..];
                    let blocked = rest
                        .chars()
                        .next()
                        .map(|ch| ch.is_ascii_alphabetic())
                        .unwrap_or(false);
                    if !blocked {
                        return Some(rest.trim_start());
                    }
                }
            }
        } else if let Some(rest) = s.strip_prefix(candidate) {
            return Some(rest.trim_start());
        }
    }
    None
}

fn strip_marker_suffix(s: &str, currency: Currency) -> Option<&str> {
    for candidate in [currency.symbol(), currency.code()] {
        if candidate.is_empty() {
            continue;
        }
        let alphanumeric = candidate.bytes().all(|b| b.is_ascii_alphanumeric());
        if alphanumeric {
            if s.len() < candidate.len() {
                continue;
            }
            let split = s.len() - candidate.len();
            if let Some(tail) = s.get(split..) {
                if tail.eq_ignore_ascii_case(candidate) {
                    let rest = &s[..split];
                    let blocked = rest
                        .chars()
                        .next_back()
                        .map(|ch| ch.is_ascii_alphabetic())
                        .unwrap_or(false);
                    if !blocked {
                        return Some(rest.trim_end());
                    }
                }
            }
        } else if let Some(rest) = s.strip_suffix(candidate) {
            return Some(rest.trim_end());
        }
    }
    None
}

/// Symbols recognised by [`Money::parse_with_currency`], longest first so
/// multi-character symbols win over `$`.
const SYMBOLS: &[(&str, Currency)] = &[
    ("HK$", Currency::HKD),
    ("NT$", Currency::TWD),
    ("NZ$", Currency::NZD),
    ("MX$", Currency::MXN),
    ("EC$", Currency::XCD),
    ("C$", Currency::CAD),
    ("A$", Currency::AUD),
    ("R$", Currency::BRL),
    ("€", Currency::EUR),
    ("£", Currency::GBP),
    ("₹", Currency::INR),
    ("¥", Currency::JPY),
    ("₩", Currency::KRW),
    ("₪", Currency::ILS),
    ("₦", Currency::NGN),
    ("₱", Currency::PHP),
    ("฿", Currency::THB),
    ("₫", Currency::VND),
    ("$", Currency::USD),
];

fn leading_alpha_end(s: &str) -> usize {
    let mut end = 0;
    for (index, ch) in s.char_indices() {
        if ch.is_ascii_alphabetic() {
            end = index + ch.len_utf8();
        } else {
            break;
        }
    }
    end
}

fn trailing_alpha_start(s: &str) -> usize {
    let mut start = s.len();
    for (index, ch) in s.char_indices().rev() {
        if ch.is_ascii_alphabetic() {
            start = index;
        } else {
            break;
        }
    }
    start
}

fn detect_currency(input: &str) -> Result<Currency, MoneyError> {
    let mut body = input.trim();
    if let Some(inner) = body
        .strip_prefix('(')
        .and_then(|rest| rest.strip_suffix(')'))
    {
        body = inner.trim();
    }
    if body.is_empty() {
        return Err(MoneyError::InvalidFormat);
    }
    if let Some(rest) = body.strip_prefix('-').or_else(|| body.strip_prefix('+')) {
        body = rest.trim();
    }
    if body.is_empty() {
        return Err(MoneyError::InvalidFormat);
    }

    let lead_end = leading_alpha_end(body);
    let trail_start = trailing_alpha_start(body);
    let leading = &body[..lead_end];
    let trailing = &body[trail_start..];

    if trailing.len() == 3 {
        if let Some(currency) = Currency::from_code(trailing) {
            return Ok(currency);
        }
    }
    if leading.len() == 3 {
        if let Some(currency) = Currency::from_code(leading) {
            return Ok(currency);
        }
    }
    for &(symbol, currency) in SYMBOLS {
        if let Some(rest) = body.strip_prefix(symbol) {
            if !rest.trim().is_empty() {
                return Ok(currency);
            }
        }
    }
    for &(symbol, currency) in SYMBOLS {
        if let Some(rest) = body.strip_suffix(symbol) {
            if !rest.trim().is_empty() {
                return Ok(currency);
            }
        }
    }
    if leading.len() == 3 || trailing.len() == 3 {
        return Err(MoneyError::UnknownCurrency);
    }
    Err(MoneyError::InvalidFormat)
}
