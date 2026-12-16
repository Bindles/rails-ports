#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Locale-aware number, currency, date and time formatting shaped like Babel.
//!
//! This is a focused port of Babel's core number and date formatting for five
//! locales (`en_US`, `de_DE`, `fr_FR`, `es_ES`, `ja_JP`). It keeps Babel's
//! concepts, separators and CLDR-derived names without loading external CLDR
//! data.
//!
//! ```
//! use babel::{
//!     format_currency, format_date, format_decimal, parse_decimal, Format, Locale,
//! };
//! use chrono::NaiveDate;
//!
//! assert_eq!(format_decimal(12345.5, Locale::EnUs), "12,345.5");
//! assert_eq!(
//!     format_currency(1099.98, "USD", Locale::EnUs).as_deref(),
//!     Ok("$1,099.98")
//! );
//! assert_eq!(
//!     format_currency(1099.98, "EUR", Locale::DeDe).as_deref(),
//!     Ok("1.099,98\u{00a0}€")
//! );
//! assert_eq!(parse_decimal("1.099,98", Locale::DeDe, false).map(|v| (v * 100.0).round()), Ok(109998.0));
//! let date = NaiveDate::from_ymd_opt(2007, 4, 1).expect("valid test date");
//! assert_eq!(format_date(date, Format::Medium, Locale::EnUs), "Apr 1, 2007");
//! ```

mod data;
mod dates;
mod numbers;

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use thiserror::Error;

/// One of the five locales supported by this focused Babel port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    /// English (United States), tag `en_US`.
    EnUs,
    /// German (Germany), tag `de_DE`.
    DeDe,
    /// French (France), tag `fr_FR`.
    FrFr,
    /// Spanish (Spain), tag `es_ES`.
    EsEs,
    /// Japanese (Japan), tag `ja_JP`.
    JaJp,
}

impl Locale {
    /// Parse a locale tag such as `en`, `en_US` or `de-DE`.
    ///
    /// Tags are trimmed, `-` is treated as `_`, and matching is ASCII
    /// case-insensitive. Unknown tags return
    /// [`BabelError::UnsupportedLocale`].
    pub fn parse(tag: &str) -> Result<Locale, BabelError> {
        let normalized = tag.trim().replace('-', "_");
        if normalized.eq_ignore_ascii_case("en") || normalized.eq_ignore_ascii_case("en_US") {
            Ok(Locale::EnUs)
        } else if normalized.eq_ignore_ascii_case("de") || normalized.eq_ignore_ascii_case("de_DE")
        {
            Ok(Locale::DeDe)
        } else if normalized.eq_ignore_ascii_case("fr") || normalized.eq_ignore_ascii_case("fr_FR")
        {
            Ok(Locale::FrFr)
        } else if normalized.eq_ignore_ascii_case("es") || normalized.eq_ignore_ascii_case("es_ES")
        {
            Ok(Locale::EsEs)
        } else if normalized.eq_ignore_ascii_case("ja") || normalized.eq_ignore_ascii_case("ja_JP")
        {
            Ok(Locale::JaJp)
        } else {
            Err(BabelError::UnsupportedLocale(tag.to_string()))
        }
    }

    /// Canonical underscore locale tag.
    pub fn tag(&self) -> &'static str {
        match self {
            Locale::EnUs => "en_US",
            Locale::DeDe => "de_DE",
            Locale::FrFr => "fr_FR",
            Locale::EsEs => "es_ES",
            Locale::JaJp => "ja_JP",
        }
    }
}

/// Built-in date, time and datetime format width.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
    /// Short date or time form, such as `4/1/07` or `3:30 PM`.
    Short,
    /// Medium form, such as `Apr 1, 2007`.
    Medium,
    /// Long form with the full month name.
    Long,
    /// Full form with the weekday and full date.
    Full,
}

/// Errors returned by fallible formatting and parsing functions.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BabelError {
    /// The locale tag is not one of the five supported locales.
    #[error("unsupported locale: {0}")]
    UnsupportedLocale(String),
    /// The currency code is not one of `USD`, `EUR`, `GBP` or `JPY`.
    #[error("unknown currency: {0}")]
    UnknownCurrency(String),
    /// The decimal input is malformed.
    #[error("invalid number: {0}")]
    InvalidNumber(String),
    /// The date/time pattern is malformed or uses a token in the wrong context.
    #[error("invalid pattern: {0}")]
    InvalidPattern(String),
}

/// Decimal separator for `locale`.
pub fn get_decimal_symbol(locale: Locale) -> &'static str {
    data::decimal_symbol(locale)
}

/// Grouping separator for `locale`.
pub fn get_group_symbol(locale: Locale) -> &'static str {
    data::group_symbol(locale)
}

/// Currency symbol for `currency` in `locale`.
///
/// Currency codes are trimmed and matched ASCII case-insensitively. Supported
/// codes are `USD`, `EUR`, `GBP` and `JPY`.
pub fn get_currency_symbol(currency: &str, locale: Locale) -> Result<&'static str, BabelError> {
    let code = data::normalize_currency(currency)
        .ok_or_else(|| BabelError::UnknownCurrency(currency.to_string()))?;
    data::currency_symbol(code, locale)
        .ok_or_else(|| BabelError::UnknownCurrency(currency.to_string()))
}

/// Format a number with grouping and at most 3 fraction digits.
pub fn format_decimal(value: f64, locale: Locale) -> String {
    numbers::format_decimal(value, locale)
}

/// Format a number with at most 3 fraction digits and optional grouping.
pub fn format_decimal_with_grouping(value: f64, locale: Locale, group_separator: bool) -> String {
    numbers::format_decimal_with_grouping(value, locale, group_separator)
}

/// Format a ratio as a percentage (`0.34` becomes `34%`).
pub fn format_percent(value: f64, locale: Locale) -> String {
    numbers::format_percent(value, locale)
}

/// Format a number in scientific notation with one significant digit.
pub fn format_scientific(value: f64, locale: Locale) -> String {
    numbers::format_scientific(value, locale)
}

/// Format a monetary amount with the currency's fixed fraction digits.
pub fn format_currency(value: f64, currency: &str, locale: Locale) -> Result<String, BabelError> {
    let code = data::normalize_currency(currency)
        .ok_or_else(|| BabelError::UnknownCurrency(currency.to_string()))?;
    let symbol = data::currency_symbol(code, locale)
        .ok_or_else(|| BabelError::UnknownCurrency(currency.to_string()))?;
    Ok(numbers::format_currency(value, locale, code, symbol))
}

/// Parse a localized decimal string.
///
/// With `strict == true`, grouping separators and leading zeros are validated.
pub fn parse_decimal(input: &str, locale: Locale, strict: bool) -> Result<f64, BabelError> {
    numbers::parse_decimal(input, locale, strict)
}

/// Format a date with a built-in locale format.
pub fn format_date(date: NaiveDate, format: Format, locale: Locale) -> String {
    dates::format_date(date, format, locale)
}

/// Format a date with a custom Babel/CLDR-style pattern.
pub fn format_date_pattern(
    date: NaiveDate,
    pattern: &str,
    locale: Locale,
) -> Result<String, BabelError> {
    dates::format_date_pattern(date, pattern, locale)
}

/// Format a time with a built-in locale format.
pub fn format_time(time: NaiveTime, format: Format, locale: Locale) -> String {
    dates::format_time(time, format, locale)
}

/// Format a date and time with built-in locale formats.
pub fn format_datetime(datetime: NaiveDateTime, format: Format, locale: Locale) -> String {
    dates::format_datetime(datetime, format, locale)
}

/// Format a date and time with a custom Babel/CLDR-style pattern.
pub fn format_datetime_pattern(
    datetime: NaiveDateTime,
    pattern: &str,
    locale: Locale,
) -> Result<String, BabelError> {
    dates::format_datetime_pattern(datetime, pattern, locale)
}
