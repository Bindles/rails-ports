# humanize

Human-readable numbers, byte sizes and time deltas, shaped like python-humanize.

**Ports:** python-humanize (PyPI: `humanize`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
humanize = { path = "../python-ports/crates/humanize" }
```

Dependencies: none (`chrono` is frozen in the workspace manifest and unused at
present).

## Quick start

```rust
fn main() {
    assert_eq!(humanize::intcomma(1_234_567), "1,234,567");
    assert_eq!(humanize::intword(1_250_000), "1.3 million");
    assert_eq!(humanize::ordinal(21), "21st");
    assert_eq!(humanize::apnumber(7), "seven");
    assert_eq!(humanize::naturalsize(1_500.0, false), "1.5 kB");
    assert_eq!(humanize::naturalsize(1_500.0, true), "1.5 KiB");
    assert_eq!(humanize::naturaldelta(7_200.0), "2 hours");
    assert_eq!(humanize::naturaltime(-120.0), "2 minutes ago");
}
```

## API

| Function | Returns | Example |
|---|---|---|
| `intcomma(value: i64) -> String` | Integer with `,` thousands separators | `1234567` -> `"1,234,567"` |
| `intword(value: i64) -> String` | Number with a short scale word and one decimal | `1_234_567` -> `"1.2 million"` |
| `ordinal(value: i64) -> String` | Integer plus English ordinal suffix | `21` -> `"21st"`, `-1` -> `"-1st"` |
| `apnumber(value: i64) -> String` | Words for 0 to 9, digits otherwise | `7` -> `"seven"`, `10` -> `"10"` |
| `naturalsize(value: f64, binary: bool) -> String` | Byte count with decimal or binary units | `1500.0, false` -> `"1.5 kB"` |
| `naturaldelta(seconds: f64) -> String` | Human-readable duration; sign ignored | `7200.0` -> `"2 hours"` |
| `naturaltime(seconds: f64) -> String` | Relative time phrase with `in ` / ` ago` | `-120.0` -> `"2 minutes ago"` |

## Behaviour notes

- Everything is English and locale-independent: `,` is always the thousands
  separator and `.` is always the decimal point.
- `intcomma` handles `i64::MIN` without overflow.
- `intword` uses `thousand`, `million`, `billion`, `trillion`, `quadrillion`
  and `quintillion` (10^3 to 10^18). Values below 1000 use `intcomma`.
  Values are rounded to one decimal, half away from zero, with exact integer
  arithmetic (`1_250_000` -> `"1.3 million"`). If rounding reaches `1000.0` of
  a scale, the next scale is used (`999_999` -> `"1.0 million"`).
- `ordinal` chooses the suffix from the last two digits of the absolute value:
  `11`, `12` and `13` take `th`, otherwise the last digit decides (`st`, `nd`,
  `rd`, `th`). It does not insert thousands separators, so `1234` becomes
  `"1234th"`. Combine with `intcomma` if you need grouping.
- `apnumber` returns `zero` through `nine` for 0 to 9 and the plain decimal
  value for everything else (including negative numbers).
- `naturalsize(value, false)` uses base 1000 and units `B`, `kB`, `MB`, `GB`,
  `TB`, `PB`, `EB`, `ZB`, `YB`. `naturalsize(value, true)` uses base 1024 and
  units `B`, `KiB`, `MiB`, `GiB`, `TiB`, `PiB`, `EiB`, `ZiB`, `YiB`.
  - Absolute values below the base are whole bytes: `"0 Bytes"`,
    `"1 Byte"`, `"2 Bytes"` (rounded half away from zero, no decimals).
  - Values at or above the base use one decimal place with standard float
    formatting (ties-to-even, like Python's format). The unit is the largest
    one not greater than the value, so `1000.0` (decimal) is `"1.0 kB"`,
    `1024.0` (decimal) is `"1.0 kB"` and `1024.0` (binary) is `"1.0 KiB"`.
    Values above the largest unit keep `YB` or `YiB` and grow numerically:
    `1e30` decimal is `"1000000.0 YB"`, and binary is `"827180.6 YiB"`.
  - Negative values keep a leading `-`; `-1` is `"-1 Byte"`. A value that
    rounds to zero bytes is printed unsigned (`-0.4` -> `"0 Bytes"`, and
    `-0.0` -> `"0 Bytes"`).
- `naturaldelta(seconds)` ignores the sign. It rounds the absolute value to
  whole seconds first (half away from zero), then applies this table:

  | Rounded seconds | Result |
  |---|---|
  | `< 1` | `"0 seconds"` |
  | `1` | `"a second"` |
  | `2..=59` | `"N seconds"` |
  | `< 120` | `"a minute"` |
  | `< 3600` | rounded minutes (`"a minute"` if the count is 1) |
  | `< 7200` | `"an hour"` |
  | `< 86_400` | rounded hours (`"an hour"` if the count is 1) |
  | `< 172_800` | `"a day"` |
  | `< 2_592_000` (30 days) | rounded days (`"a day"` if the count is 1) |
  | `< 5_184_000` (60 days) | `"a month"` |
  | `< 31_536_000` (365 days) | rounded months of 30 days (`"a month"` if the count is 1) |
  | `< 63_072_000` (730 days) | `"a year"` |
  | otherwise | rounded years of 365 days (`"a year"` if the count is 1) |

  Divisions round half away from zero. Because thresholds are fixed, `3599`
  seconds gives `"60 minutes"` and `86_399` seconds gives `"24 hours"`.
  The day bands are literal: 1.5 days (129,600 s) is still `"a day"`, and
  45 days (3,888,000 s) is still `"a month"`; counting starts at 172,800 s
  (`"2 days"`) and 5,184,000 s (`"2 months"`). Very large finite values above
  the `u64` year count (for example `1e40` seconds) print the rounded
  floating-point year count instead of saturating at `u64::MAX`.
- `naturaltime(seconds)` returns `"now"` when `|seconds| < 1`. Positive values
  become `"in " + naturaldelta(seconds)`, negative values become
  `naturaldelta(seconds) + " ago"`.

## Divergences from python-humanize

- There are no locale files, no custom separators, no custom scales and no
  pluralization rules beyond the fixed English forms above.
- `naturaldelta` / `naturaltime` take a plain number of seconds, not
  `timedelta` objects, and have no reference date. Months are always 30 days
  and years are always 365 days.
- `ordinal` does not add thousands separators.
- `naturalsize` uses `"N Bytes"` for byte counts; python-humanize's exact
  spacing and binary-suffix options are not reproduced.

## Limits

- Integers are `i64`; floats are `f64`.
- `naturalsize` does not promote a value to the next unit after decimal
  rounding, so values just below a boundary can read `"1000.0 kB"` or
  `"1024.0 KiB"`.
- Non-finite inputs never panic: `naturalsize` returns `"NaN Bytes"`,
  `"inf Bytes"` or `"-inf Bytes"`; `naturaldelta` returns `"0 seconds"`;
  `naturaltime` returns `"now"`.
- `naturalsize` counts characters/bytes of the value only; it has no
  localization of unit names.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/humanize cargo test -p humanize --all-features --locked --offline
```

The suite (23 integration tests plus 8 doctests) covers `intcomma` grouping,
`intword` scales and rounding, ordinal suffixes, `apnumber`, decimal and
binary byte sizes (including ties-to-even and values above `YB`/`YiB`),
`naturaldelta` ranges (including very large finite values), `naturaltime`
phrases and non-finite inputs.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/humanize
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/humanize
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/humanize-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
