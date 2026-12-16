# configparser

Strict INI parsing and writing with `DEFAULT` inheritance, `BasicInterpolation`
and typed getters, shaped like Python's standard-library `configparser`.

**Ports:** configparser (Python standard library)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
configparser = { path = "../python-ports/crates/configparser" }
```

Dependencies: `thiserror`.

## Quick start

```rust
use configparser::ConfigParser;

fn main() {
    let mut cfg = ConfigParser::new();
    cfg.read_str(
        "[DEFAULT]\n\
         timeout = 30\n\
         \n\
         [server]\n\
         host = localhost\n\
         base = 8080\n\
         port = %(base)s\n",
    )
    .unwrap();

    assert_eq!(cfg.sections(), vec!["server".to_string()]);
    assert_eq!(cfg.get("server", "host").unwrap().as_deref(), Some("localhost"));
    assert_eq!(cfg.get("server", "port").unwrap().as_deref(), Some("8080"));
    assert_eq!(cfg.get_int("server", "port").unwrap(), Some(8080));
    assert_eq!(cfg.get_int("server", "timeout").unwrap(), Some(30));

    cfg.set("server", "workers", "4").unwrap();
    assert_eq!(cfg.get_int("server", "workers").unwrap(), Some(4));
    println!("{}", cfg.write_string());
}
```

## API

| Item | Description |
|---|---|
| `ConfigParser::new()` | Empty parser (`Default` is the same). |
| `read_str(&str)` | Parse and merge INI text; atomic on parse errors. |
| `sections()` | Non-`DEFAULT` section names in first-seen order. |
| `has_section(&str)` | `true` for existing sections other than `DEFAULT`. |
| `options(&str)` | Sorted visible option names (own options plus inherited `DEFAULT`). |
| `has_option(&str, &str)` | Whether an option exists or is inherited. |
| `get_raw(&str, &str)` | Raw value with inheritance and no interpolation (`Ok(None)` if absent). |
| `get(&str, &str)` | Value with inheritance and `BasicInterpolation` (`Ok(None)` if absent). |
| `get_int(&str, &str)` | `Option<i64>` (whitespace ignored). |
| `get_float(&str, &str)` | `Option<f64>`; non-finite values are rejected. |
| `get_bool(&str, &str)` | `Option<bool>` from `1/yes/true/on` and `0/no/false/off`. |
| `set(&str, &str, &str)` | Set a raw value in an existing section, creating or replacing the option. Trims and lowercases the option name. |
| `add_section(&str)` | Add an empty section (rejects duplicates, `DEFAULT`, empty names). |
| `remove_section(&str)` | Remove a section; returns whether it existed (`DEFAULT` is never removed). |
| `remove_option(&str, &str)` | Remove an own option; returns whether it existed. |
| `write_string()` | Render canonical INI text. |
| `ConfigParserError` | `Parse`, `DuplicateSection`, `DuplicateOption`, `NoSection`, `NoOption`, `Interpolation`, `InvalidValue`. |

## Behaviour

- **Sections.** `[name]` on a non-indented line. Inner whitespace is trimmed;
  names are case-sensitive. `sections()` excludes `DEFAULT` and keeps
  first-seen order.
- **Options.** `key = value` or `key: value`; the first `=` or `:` splits the
  line. Keys are trimmed and lowercased; lookups lowercase the requested
  option name, and `set` trims and lowercases its option name too. Values are
  trimmed. Quotes are kept as written.
- **Comments and blanks.** Lines whose first non-space character is `#` or `;`
  are ignored, as are blank lines. There are no inline comments: `a = b # c`
  stores `b # c`.
- **Continuation lines.** A line starting with a space or tab that is not
  blank or a comment continues the previous option: its surrounding whitespace
  is stripped and it is appended with `\n`. Blank and comment lines inside a
  value do not end the continuation. Comment/blank lines do not reset the
  previous option.
- **Strict duplicates.** A repeated section header gives `DuplicateSection`; a
  repeated option (after lowercasing) in the same section gives
  `DuplicateOption`. Duplicate `DEFAULT` headers are duplicate sections.
- **DEFAULT inheritance.** Options from the exact section `DEFAULT` are
  visible in every other section unless overridden. `get` and `get_raw`
  return inherited values; `options` merges inherited names; `has_option`
  sees them. `has_section("DEFAULT")` is `false`, `get("DEFAULT", ...)`
  accesses it directly, and `remove_option` on a section removes only that
  section's own option (an inherited option gives `Ok(false)`).
- **Interpolation.** `get` applies `BasicInterpolation`: `%%` becomes `%` and
  `%(option)s` inserts the referenced value from the same section (own option
  first, then `DEFAULT`), resolved recursively. `get_raw` never interpolates.
  References are case-insensitive. Cycles are detected and reported as
  `Interpolation` errors, and nested references deeper than 10 levels give an
  `Interpolation` error. Missing options, empty names, unterminated
  `%(...)s`, references without the trailing `s`, and a bare `%` are all
  `Interpolation` errors. The error's `option` field is the lowercased option
  passed to `get`.
- **Typed getters.** `get_int` trims and parses `i64`. `get_float` trims and
  parses `f64`, rejecting `NaN` and infinities. `get_bool` trims and accepts
  (case-insensitive) `1/yes/true/on` and `0/no/false/off`. Missing options
  give `Ok(None)`; bad values give `InvalidValue` with `expected` set to
  `"integer"`, `"float"` or `"boolean"`.
- **Writing.** `write_string` emits `[DEFAULT]` first when it has options,
  then all other sections sorted by name, with options sorted by lowercased
  key as `key = value`. Lines after the first line of a multi-line value are
  prefixed with one space. Sections are separated by one blank line; non-empty
  output ends with `\n`. An empty parser, or one with only an empty `DEFAULT`,
  gives `""`.
- **Errors and merging.** A failed `read_str` leaves the parser unchanged. A
  second successful `read_str` merges into the parser and gives
  `DuplicateSection` when a section already exists. If the parser has no
  `DEFAULT` section yet, a later `read_str` may add one; its options become
  visible to existing sections. Lookup on an unknown section gives
  `NoSection`; an unknown option gives `Ok(None)`.

## Divergences and limits

- Only `DEFAULT` inheritance and `BasicInterpolation` are implemented. There
  are no custom delimiters, custom comment prefixes, value converters,
  `allow_no_value`, extended interpolation or section proxies.
- Keys are always lowercased (`optionxform` is fixed).
- Quotes around values are never stripped.
- Indentation is recognized as leading spaces or tabs only.
- `add_section` rejects `DEFAULT` and empty/whitespace-only names with
  `Parse`.
- `NoOption` exists in the error enum for callers that want it, but normal
  lookups return `Ok(None)` for a missing option.
- A value set with `set` that ends with `\n` cannot round-trip through
  `write_string`, because its trailing continuation line is blank and blank
  lines are skipped when reading.
- `read_str` accepts CRLF (`\r\n`) and normalizes it to `\n`; a lone `\r` is
  not a line separator.

## Examples

```rust
use configparser::ConfigParser;

let mut cfg = ConfigParser::new();
cfg.read_str("[app]\nname = demo\n").unwrap();
cfg.read_str("[DEFAULT]\ntimeout = 30\n").unwrap();
cfg.set("app", "  Port ", "8080").unwrap();
assert_eq!(cfg.get("app", "timeout").unwrap().as_deref(), Some("30"));
assert_eq!(cfg.get_int("app", "port").unwrap(), Some(8080));
```

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/configparser cargo test -p configparser --all-features --locked --offline
```

The suite covers parsing, comments, CRLF, continuations, strict duplicates,
parse errors, `DEFAULT` inheritance and overrides, adding `DEFAULT` in a
later merge, trimmed `set` keys, interpolation (including cycles, malformed
sequences and the depth limit), typed getters, mutation methods, exact
`write_string` output and round trips.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/configparser
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/configparser
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/configparser-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
