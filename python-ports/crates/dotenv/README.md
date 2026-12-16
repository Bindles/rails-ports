# dotenv

Parse `.env` files with comments, an optional `export` prefix, quoted and
multiline values, escapes and variable interpolation, shaped like Python's
`python-dotenv`.

**Ports:** python-dotenv (PyPI: `python-dotenv`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
dotenv = { path = "../python-ports/crates/dotenv" }
```

Dependencies: `thiserror`.

## Quick start

```rust
use dotenv::parse_str;

fn main() {
    let env = parse_str(
        "export HOST=localhost\n\
         PORT=8080 # inline comment\n\
         URL=http://${HOST}:${PORT}\n\
         BANNER=\"Hello\\nWorld\"\n",
    )
    .unwrap();

    assert_eq!(env["HOST"], "localhost");
    assert_eq!(env["PORT"], "8080");
    assert_eq!(env["URL"], "http://localhost:8080");
    assert_eq!(env["BANNER"], "Hello\nWorld");

    // Read a file the same way with dotenv::load_dotenv(".env")?.
    // The process environment is not changed.
}
```

## API

| Item | Description |
|---|---|
| `parse_str(input) -> Result<BTreeMap<String, String>, DotenvError>` | Parse text with an empty lookup environment. |
| `parse_str_with_env(input, env) -> Result<BTreeMap<String, String>, DotenvError>` | Parse text; interpolation looks up earlier definitions first, then `env`. |
| `load_dotenv(path) -> Result<BTreeMap<String, String>, DotenvError>` | Read a UTF-8 file and parse it with an empty environment. |
| `DotenvError::MalformedLine { line, message }` | Bad key, missing `=`, unterminated quote, trailing text after a closing quote. `line` is 1-based. |
| `DotenvError::Interpolation(String)` | Malformed `${...}` reference or invalid variable name. |
| `DotenvError::Io(std::io::Error)` | File read failure or invalid UTF-8 (`ErrorKind::InvalidData`). |

## Behaviour

- **Lines.** `\n` and `\r\n` line endings are accepted; CRLF is normalized to
  `\n` everywhere, including inside multiline quoted values. Blank lines and
  lines whose first non-space character is `#` are ignored. A lone `\r` is
  not a line separator: it stays in a quoted value and in an unquoted value
  unless trailing whitespace trimming removes it.
- **Export prefix.** A leading `export` followed by a space or tab is skipped;
  `export=value` defines a key named `export`, and `exportFOO=bar` defines
  `exportFOO`.
- **Keys.** Trimmed; must match `[A-Za-z_][A-Za-z0-9_.-]*`. Spotting `=` ends
  the key. Spaces and tabs around `=` are ignored.
- **Unquoted values.** End at the line end and are trimmed. A `#` that follows
  whitespace starts a comment (`KEY= # comment` gives an empty value), while
  `KEY=#x` gives `#x`. `\#` and `\$` are literal escapes; other backslashes
  stay as written. Interpolation is active.
- **Single-quoted values.** Literal: no escapes and no interpolation. They can
  span lines, and the opening quote's content is kept exactly (including
  surrounding spaces). A trailing `#` comment after the closing quote on the
  same line is allowed.
- **Double-quoted values.** Can span lines and decode `\n`, `\t`, `\r`, `\\`,
  `\"` and `\$`. Unknown escapes keep the backslash and the character.
  Interpolation is active. After the closing quote only spaces/tabs and an
  optional `#` comment may follow; anything else is a malformed line.
- **Interpolation.** `${NAME}` and `$NAME` with names matching
  `[A-Za-z_][A-Za-z0-9_]*`. Earlier resolved definitions in the same input win
  over `env`. Missing variables expand to an empty string. Substitution is a
  single pass: inserted values are not scanned again. A `$` that does not start
  a valid name (for example `$5` or a trailing `$`) stays literal. `\$` and
  `\#` (unquoted) and `\$` (double-quoted) produce literal characters without
  interpolation.
- **Duplicates.** The last definition of a key wins. A later definition can
  refer to the value of an earlier one, and lines after it see the new value.
- **Errors.** Line numbers are 1-based physical lines. Unterminated quotes
  report the opening line. Invalid interpolation references report
  `Interpolation` errors.

## Divergences and limits

- `${NAME:-default}` is not supported and gives `DotenvError::Interpolation`.
- `env` values are inserted as given; they are not themselves interpolated.
- `export` is recognized only in lowercase.
- The parser returns a map and never changes the process environment.
- There is no `.env` search-path logic, no override/verbosity options and no
  streaming API.
- A quoted value cannot be followed by another quoted value on the same line
  (`A="x""y"` is an error); there is no implicit concatenation.
- Lines are split with `\n` or `\r\n`; a lone `\r` is not a line separator.

## Examples

```rust
use dotenv::{parse_str, parse_str_with_env, DotenvError};
use std::collections::BTreeMap;

let mut env = BTreeMap::new();
env.insert("HOME".to_string(), "/home/dev".to_string());
let parsed = parse_str_with_env("PATH=$HOME/bin\nEMPTY= # comment\n", &env).unwrap();
assert_eq!(parsed["PATH"], "/home/dev/bin");
assert_eq!(parsed["EMPTY"], "");

let err = parse_str("A=${}\n").unwrap_err();
assert!(matches!(err, DotenvError::Interpolation(_)));
```

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/dotenv cargo test -p dotenv --all-features --locked --offline
```

The suite covers simple pairs, comments, CRLF, lone carriage returns, `export`
(lowercase only), quoting styles, escapes, multiline values, interpolation and
its errors, empty comment forms, malformed lines with line numbers,
duplicates, and file loading (including missing files and invalid UTF-8).

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/dotenv-rs
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/dotenv
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/dotenv-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
