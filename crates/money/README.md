# money

Money and currency values for Rust: integer minor units, ISO 4217 currencies,
checked arithmetic, lossless allocation, parsing, formatting, exchange rates
and serde.

**Ports:** Ruby's [money](https://github.com/RubyMoney/money) and
[monetize](https://github.com/RubyMoney/monetize) gems.

Part of `rails-ports` (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
money = { path = "crates/money" }
```

## Quick start

```rust
use money::{Currency, Money};

let price = Money::new(123_456, Currency::USD); // $1,234.56
assert_eq!(price.format(), "$1,234.56");
assert_eq!(price.checked_add(Money::new(100, Currency::USD)).unwrap(), Money::new(123_556, Currency::USD));

let parts = price.allocate(&[1, 1, 1]).unwrap();
assert_eq!(parts.iter().map(|p| p.minor()).sum::<i64>(), price.minor());

let parsed = Money::parse_with_currency("10.00 EUR").unwrap();
assert_eq!(parsed, Money::new(1000, Currency::EUR));

let yen = Money::parse("¥1,235", Currency::JPY).unwrap();
assert_eq!(yen.minor(), 1235);
```

## API

| Item | What it does |
|---|---|
| `Currency::{USD, EUR, ...}` | 156 active ISO 4217 currencies; `code()`, `name()`, `symbol()`, `exponent()`, `from_code()`, `all()`, `ALL_CURRENCIES` |
| `Money::new(minor, currency)` / `zero` | Construct from integer minor units |
| `minor()` / `currency()` | Accessors |
| `checked_add` / `checked_sub` | Exact arithmetic; currency mismatch and overflow are errors |
| `checked_mul(i64)` / `checked_div(i64)` | Exact multiply; divide rounds half away from zero |
| `checked_neg()` / `neg()` | Negation (`checked_neg` reports `i64::MIN` overflow) |
| `allocate(&[u64])` | Split by ratios without losing a minor unit |
| `format()` / `format_with(&FormatOptions)` | Symbol, separators, decimals, position, sign placement |
| `FormatOptions` | Fields `symbol: Option<String>`, `thousands_separator`, `decimal_separator`, `decimal_places: Option<usize>`, `symbol_position: SymbolPosition`, `negative_sign_before: bool`; `Default` uses `,`, `.`, currency exponent, `Before` and `true` |
| `SymbolPosition::{Before, After}` | Currency symbol before (`$1.00`) or after (`1.00 $`) the number |
| `parse(input, currency)` | Parse with a known currency; accepts its symbol/code, sign, parentheses, `,` thousands |
| `parse_with_currency(input)` | Detect ISO code or unambiguous symbol, then parse |
| `MoneyError` | `CurrencyMismatch`, `Overflow`, `DivisionByZero`, `InvalidAmount`, `InvalidRatio`, `MissingRate`, `InvalidRate`, `UnknownCurrency`, `InvalidFormat` |
| `ExchangeRates` | `set_rate`, `rate` (direct or inverse), `convert` with half-away-from-zero rounding |
| `Serialize` / `Deserialize` | `{"minor": 1234, "currency": "USD"}` |

## Behaviour notes and divergences

- Amounts are `i64` minor units. Overflow is reported through `MoneyError`
  rather than wrapping.
- `allocate` gives each share `floor(total * ratio / sum)` and hands leftover
  minor units one at a time to the earliest non-zero-ratio shares. For example
  `5` divided by `[1, 1, 1]` gives `[2, 2, 1]`, and `-5` gives `[-1, -2, -2]`.
- Default formatting puts the symbol before the number (`$1,234.56`). Symbols
  that end in an ASCII letter or digit get a space (`KD 1.235`, `CHF 12.34`);
  currency signs attach directly (`€12.34`, `C$12.50`). Negative amounts put
  the sign first (`-$5.00`).
- Extra fractional digits round half away from zero (`12.345` USD is `1235`
  minor units). Fractional digits beyond the first discarded digit do not
  change the result (`12.3449` is `1234`). Fraction rounding uses checked
  arithmetic, so an input that overflows `i128` or `i64` while rounding
  returns `InvalidAmount` instead of panicking.
- `Currency::ALL_CURRENCIES` is not called `ALL` because `ALL` is the ISO code
  of the Albanian Lek (`Currency::ALL`).
- `Money::neg()` uses wrapping primitive negation on the single `i64::MIN`
  value; use `checked_neg()` for untrusted input.
- `parse_with_currency` maps bare `¥` to JPY and bare `$` to USD; a three-letter
  unknown token returns `UnknownCurrency`, while missing currency markers
  return `InvalidFormat`.

## Limits

- No locale database: formatting uses fixed US-style defaults that
  `FormatOptions` can override.
- Parsing accepts `.` decimals and `,` thousands only; comma-decimal input
  such as `"1.234,56"` (EUR style) is rejected. Spaces inside numbers are not
  thousands separators when parsing.
- Exchange-rate lookup is one hop: direct rate, else inverse; no triangulation
  through a base currency and no historical rates.
- Rates are `f64`, not arbitrary-precision decimals.
- No crypto/FX data fetching, rounding modes beyond half away from zero, or
  ActiveRecord integration.

## Tests

```sh
cargo test -p money --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/money
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/money
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/money-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
