# babel

Locale-aware number, currency, percent, date and time formatting shaped like
the core of Python's `babel` package.

**Ports:** Babel (PyPI: `Babel`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
babel = { path = "../python-ports/crates/babel" }
```

Dependencies: `chrono` and `thiserror`.

## Quick start

```rust
use babel::{
    format_currency, format_date, format_datetime_pattern, format_decimal, parse_decimal,
    Format, Locale,
};
use chrono::NaiveDate;

fn main() {
    assert_eq!(format_decimal(12345.5, Locale::EnUs), "12,345.5");
    assert_eq!(
        format_currency(1099.98, "USD", Locale::EnUs).unwrap(),
        "$1,099.98"
    );
    assert_eq!(
        format_currency(1099.98, "EUR", Locale::DeDe).unwrap(),
        "1.099,98\u{00a0}€"
    );
    assert_eq!(
        parse_decimal("1.099,98", Locale::DeDe, false).unwrap().round() as i64,
        1100
    );

    let date = NaiveDate::from_ymd_opt(2007, 4, 1).unwrap();
    assert_eq!(format_date(date, Format::Medium, Locale::EnUs), "Apr 1, 2007");
    let dt = date.and_hms_opt(15, 30, 0).unwrap();
    assert_eq!(
        format_datetime_pattern(dt, "yyyy-MM-dd HH:mm", Locale::JaJp).unwrap(),
        "2007-04-01 15:30"
    );
}
```

## API

| Item | Description |
|---|---|
| `Locale::{EnUs, DeDe, FrFr, EsEs, JaJp}` | Supported locales. |
| `Locale::parse(&str)` / `.tag()` | Parse a tag (`en`, `en_US`, `de-DE`) or return the canonical tag. |
| `Format::{Short, Medium, Long, Full}` | Built-in date, time or datetime width. |
| `BabelError` | `UnsupportedLocale`, `UnknownCurrency`, `InvalidNumber`, `InvalidPattern`. |
| `get_decimal_symbol(locale)` / `get_group_symbol(locale)` | Locale separators. |
| `get_currency_symbol(currency, locale)` | Currency symbol; supports `USD`, `EUR`, `GBP`, `JPY`. |
| `format_decimal(value, locale)` | Half-even rounding to at most 3 fraction digits, grouped. |
| `format_decimal_with_grouping(value, locale, group)` | Same, with grouping optionally disabled. |
| `format_percent(value, locale)` | Ratio to grouped percent with locale spacing. |
| `format_scientific(value, locale)` | One significant digit and an `E` exponent (`1E4`). |
| `format_currency(value, currency, locale)` | Fixed fraction digits (2, or 0 for `JPY`), symbols and layout. |
| `parse_decimal(input, locale, strict)` | Parse localized decimals; strict validates grouping and leading zeros. |
| `format_date(date, format, locale)` | Built-in CLDR-derived date patterns. |
| `format_date_pattern(date, pattern, locale)` | Custom pattern with date tokens. |
| `format_time(time, format, locale)` | Built-in time patterns (12-hour for `en_US`). |
| `format_datetime(datetime, format, locale)` | Built-in date + time combination. |
| `format_datetime_pattern(datetime, pattern, locale)` | Custom pattern with date and time tokens. |

## Behaviour

- Locale tags are trimmed, `-` is treated as `_`, and matching is ASCII
  case-insensitive. Only the five listed locales are accepted.
- Number formatting rounds from the decimal shortest representation using
  round-half-even (`1.2345` -> `1.234`, `1.2346` -> `1.235`). Trailing
  fraction zeros are removed for decimals; currency always prints its fixed
  fraction digits. Negative zero formats without a minus sign. Non-finite
  values return `NaN`, `inf` or `-inf`.
- Percent multiplies by `100`, rounds half-even to zero fraction digits and
  uses a non-breaking space before `%` for `de_DE`, `fr_FR` and `es_ES`.
- Grouping is `,` for `en_US`/`ja_JP`, `.` for `de_DE`/`es_ES` and a narrow
  no-break space (`U+202F`) for `fr_FR`. The decimal separator is `.` for
  `en_US`/`ja_JP` and `,` for the other three.
- Scientific formatting uses one significant digit with the same half-even
  rounding (`9.5` -> `1E1`, `8.5` -> `8E0`, `-9.5` -> `-1E1`).
- Currency supports `USD`, `EUR`, `GBP` and `JPY` (case-insensitive).
  `en_US` and `ja_JP` use a prefix symbol; `de_DE`, `fr_FR` and `es_ES` use
  a non-breaking space before the suffix symbol (for example, `es_ES` USD
  renders `1.099,98`, then a non-breaking space, then `US$`).
- `parse_decimal` accepts surrounding whitespace, a leading `+`/`-`, and
  space/NBSP/NNBSP or locale grouping separators in the integer part. In
  strict mode separators must split 1–3 leading digits from groups of exactly
  three digits, the first digit must be non-zero unless the whole integer is
  `0`, and leading zeros are rejected. Examples: `0` and `0.50` pass; `01` and
  `0,123` fail.
- Built-in date/time patterns:
  - `en_US`: `M/d/yy`, `MMM d, y`, `MMMM d, y`, `EEEE, MMMM d, y`;
    `h:mm` and `h:mm:ss` with a narrow no-break space (`U+202F`) before the
    day period (`a`).
  - `de_DE`: `dd.MM.yy`, `dd.MM.y`, `d. MMMM y`, `EEEE, d. MMMM y`;
    `HH:mm` / `HH:mm:ss`.
  - `fr_FR`: `dd/MM/y`, `d MMM y`, `d MMMM y`, `EEEE d MMMM y`;
    `HH:mm` / `HH:mm:ss`; short datetime uses a space, longer forms a comma.
  - `es_ES`: `d/M/yy`, `d MMM y`, `d 'de' MMMM 'de' y`,
    `EEEE, d 'de' MMMM 'de' y`; `H:mm` / `H:mm:ss`.
  - `ja_JP`: `y/MM/dd`, `y/MM/dd`, `y年M月d日`, `y年M月d日EEEE`; `H:mm` /
    `H:mm:ss`; datetime uses a space.
- Custom patterns support `y`/`yy`/`yyyy`, `M`/`MM`/`MMM`/`MMMM`,
  `d`/`dd`, `E`–`EEE`/`EEEE`, `H`/`HH`, `h`/`hh`, `m`/`mm`, `s`/`ss` and
  `a` for the locale day period. Single quotes delimit literal text; `''`
  emits a literal apostrophe. Unknown ASCII letters, unsupported token
  lengths, empty patterns, unmatched quotes and wrong-context tokens return
  `InvalidPattern`.

## Divergences and limits

- This is a curated five-locale port, not a full CLDR/ICU implementation.
  There is no locale-data loading, no plural rules, no numbering systems or
  alternate calendars, no timezone names, no compact/name currency formats
  and no custom number-pattern parser.
- Babel's full Python API (translation catalogs, lists, units, timezone
  functions, territory data) is out of scope.
- Date/weekday/month names and built-in patterns are embedded from a frozen
  CLDR-derived table; they can lag newer CLDR releases.
- Currency symbols are a small fixed table for four currencies rather than
  Babel's full currency registry.
- Pattern parsing uses only the tokens listed above; other CLDR pattern
  letters (`G`, `Q`, `L`, `w`, `S`, `z`, etc.) are rejected.
- `format_scientific` always uses one significant digit and the `E`
  exponent marker for all locales.

## Examples

```rust
use babel::{format_decimal, format_scientific, parse_decimal, BabelError, Locale};

assert_eq!(format_decimal(999.9995, Locale::EnUs), "1,000");
assert_eq!(format_scientific(9.5, Locale::EnUs), "1E1");
assert_eq!(format_scientific(8.5, Locale::EnUs), "8E0");
assert_eq!(parse_decimal("0.50", Locale::EnUs, true), Ok(0.5));
assert_eq!(
    parse_decimal("0,123", Locale::EnUs, true),
    Err(BabelError::InvalidNumber("0,123".to_string()))
);
```

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/babel cargo test -p babel --all-features --locked --offline
```

The suite pins the documented Babel examples, every locale's separators,
currencies, percent/scientific formatting (including half-even boundaries),
strict and lenient parsing edges, all date/time formats, every month and
weekday name, quoted patterns and invalid pattern errors.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/babel
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/babel
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/babel-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
