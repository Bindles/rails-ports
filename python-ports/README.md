# python-ports

Rust ports of Python ecosystem packages, shaped for the `axum` / `tower` /
`http` stack. One Cargo workspace, 39 small library crates and one example
Axum app. Each crate keeps the Python package's concepts, defaults and
well-known behaviours, expressed as an idiomatic, panic-free Rust API.

**Polish:** two performance and redundancy polish passes optimized hot paths in
14 Python crates without changing public contracts. The first pass covered
`base58`, `semver-lite`, `jsonpointer`, `jsonpatch` and `shortuuid` with
lookup tables, borrowed tokens and direct slicing. The second pass covered
`croniter`, `cachetools`, `bleach`, `werkzeug`, `more-itertools`, `titlecase`,
`pyphen`, `inflect` and `tabulate`: bitmask cron search with month/year jumps,
`O(1)` slab-backed LRU/MRU updates, set-based allow-lists, precomputed routes,
and fewer allocations. Redundant closures were removed across the workspace;
see [`TASKS.md`](TASKS.md) for measured notes. A full testing and documentation
pass then reviewed all 39 crates, fixed edge-case defects, added regression
tests, and expanded every README with complete API, behaviour, error and limit
details; see the shared [`../docs/POLISH_CHECKLIST.md`](../docs/POLISH_CHECKLIST.md).

**Publication:** site guides, how-and-why posts and source archives exist
for all 39 crates. On GitHub, all 39 standalone Python repositories (`babel`, `base58`, `bleach`, `cachetools`, `configparser`, `croniter`, `dateutil`, `deepdiff`, `dotenv`, `feedparser`, `fernet`, `filelock`, `glom`, `humanize`, `inflect`, `isodate`, `itsdangerous`, `jsonpatch`, `jsonpointer`, `jsonschema`, `jwt`, `markdown`, `markupsafe`, `more-itertools`, `nanoid`, `num2words`, `passlib`, `pyotp`, `pyphen`, `requests`, `schedule`, `semver-lite`, `shortuuid`, `slugify`, `tabulate`, `tenacity`, `titlecase`, `transitions`, `werkzeug`) are live. Every Python crate documents every public
item with Rust doc comments and enables `#![warn(missing_docs)]`. Every crate is on the
[unified port catalog](../docs/PORT_CATALOG.md) with its status and details.
See the [port map](https://bindles-rust-ports-7k5h3q.freebuff.site/map), [web catalog](https://bindles-rust-ports-7k5h3q.freebuff.site/catalog),
[docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/), [blog](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/) and
[`docs/PUBLICATION.md`](../docs/PUBLICATION.md).

## Crates

| Wave | Crate | Ports (Python) | What it does |
|---|---|---|---|
| 1 | [`slugify`](crates/slugify) | python-slugify | URL slugs: transliteration, replacements, stopwords, word-boundary truncation |
| 1 | [`inflect`](crates/inflect) | inflection | Pluralize, singularize, camelize, underscore, titleize, tableize, ordinalize |
| 1 | [`humanize`](crates/humanize) | python-humanize | `intcomma`, `intword`, ordinals, `apnumber`, `naturalsize`, `naturaldelta`, `naturaltime` |
| 1 | [`nanoid`](crates/nanoid) | nanoid | Compact random IDs with a custom alphabet |
| 1 | [`shortuuid`](crates/shortuuid) | shortuuid | Base57 UUID encoding for compact, readable UUIDs |
| 1 | [`itsdangerous`](crates/itsdangerous) | itsdangerous | Signed and timestamped values, URL-safe serializers |
| 1 | [`pyotp`](crates/pyotp) | PyOTP | HOTP / TOTP one-time passwords, provisioning URIs |
| 2 | [`dateutil`](crates/dateutil) | python-dateutil | `relativedelta`, flexible date parsing, RFC 5545 recurrence rules |
| 2 | [`croniter`](crates/croniter) | croniter | Cron expressions (5/6/7 fields, macros, `L`, `#`) with next/prev search |
| 2 | [`isodate`](crates/isodate) | isodate | ISO 8601 dates, times, datetimes, durations and intervals |
| 2 | [`cachetools`](crates/cachetools) | cachetools | FIFO, LRU, LFU, MRU, RR and TTL caches |
| 2 | [`filelock`](crates/filelock) | filelock | Cross-process file locks with timeout and polling |
| 2 | [`tenacity`](crates/tenacity) | tenacity | Retry loops with stop and wait strategies |
| 2 | [`schedule`](crates/schedule) | schedule | Human-style periodic jobs with a testable clock |
| 2 | [`transitions`](crates/transitions) | transitions | State machines with callbacks, conditions and guards |
| 2 | [`more-itertools`](crates/more-itertools) | more-itertools | Slice-based iteration helpers |
| 3 | [`bleach`](crates/bleach) | bleach | Allow-list HTML sanitizer |
| 3 | [`markupsafe`](crates/markupsafe) | MarkupSafe | Escape text, trusted `Markup` strings |
| 3 | [`markdown`](crates/markdown) | Python-Markdown | Markdown to HTML, core syntax plus pipe tables |
| 3 | [`tabulate`](crates/tabulate) | tabulate | Plain, simple, GitHub, grid, pipe and HTML tables |
| 3 | [`feedparser`](crates/feedparser) | feedparser | RSS 2.0 and Atom 1.0 feeds |
| 3 | [`jsonschema`](crates/jsonschema) | jsonschema | JSON Schema compile and validate with local `$ref` |
| 3 | [`dotenv`](crates/dotenv) | python-dotenv | `.env` parser with quoting and interpolation |
| 3 | [`configparser`](crates/configparser) | configparser (stdlib) | INI parser with DEFAULT inheritance and interpolation |
| 4 | [`passlib`](crates/passlib) | passlib | PBKDF2-SHA256 / PBKDF2-SHA512 password hashes (passlib format) |
| 4 | [`fernet`](crates/fernet) | cryptography.fernet | Fernet authenticated encryption tokens |
| 4 | [`jwt`](crates/jwt) | PyJWT | HS256 / HS384 / HS512 JWTs with claim validation |
| 4 | [`werkzeug`](crates/werkzeug) | werkzeug | URL routing rules, matching and building |
| 4 | [`requests`](crates/requests) | requests | Request building, sessions, redirects, mock transport |
| 4 | [`deepdiff`](crates/deepdiff) | deepdiff | Structured JSON diffs and patches |
| 4 | [`glom`](crates/glom) | glom | Nested data access with dot paths |
| 6 | [`babel`](crates/babel) | Babel | Locale-aware decimal, percent, currency, date and time formatting (5 locales) |
| 6 | [`num2words`](crates/num2words) | num2words | Cardinal, ordinal and ordinal-numeral words in en/fr/de/es |
| 6 | [`titlecase`](crates/titlecase) | titlecase | Smart title casing with small words, acronyms and callbacks |
| 6 | [`pyphen`](crates/pyphen) | pyphen | Liang hyphenation patterns, `.dic` parsing and a curated en_US list |
| 7 | [`base58`](crates/base58) | base58 | Base58 encoding and decoding with custom alphabets |
| 7 | [`semver-lite`](crates/semver-lite) | semver | Strict SemVer 2.0.0 parsing, display and precedence comparison |
| 7 | [`jsonpointer`](crates/jsonpointer) | jsonpointer | RFC 6901 JSON Pointer resolution, set and remove |
| 7 | [`jsonpatch`](crates/jsonpatch) | jsonpatch | RFC 6902 JSON Patch parse and apply with typed operations |

Totals: 39 crates, 32 wave cards plus one integration card, 88 backlog
packages. The board, estimates and backlog live in [`TASKS.md`](TASKS.md); the
binding API for each crate is in [`docs/CONTRACTS.md`](docs/CONTRACTS.md).

## What is not here

- No `unsafe` anywhere (`#![forbid(unsafe_code)]` in every crate).
- These are focused ports, not drop-in clones. Each crate README lists its
  limits and differences from the Python package (for example: Fernet uses
  HS256/HMAC verification semantics of the spec with AES-128-CBC; `jwt` covers
  HMAC algorithms only; `requests` has no cookie jar, connection pool or
  timeouts; `jsonschema` resolves local references only; `markdown` has no
  reference links, footnotes or nested lists; `feedparser` has no DTD or
  entity expansion; `babel` covers five locales and the core number/date
  surface; `num2words` covers four languages and integer forms; `pyphen`
  bundles a curated word list rather than full LibreOffice dictionaries;
  `semver-lite` parses strict SemVer 2.0.0 only; `jsonpointer` covers RFC 6901
  and `jsonpatch` covers RFC 6902 without JSON diff generation).
- No network access at build or test time. All tests are offline and
  deterministic.

## Install and use

The crates are not published to crates.io yet. Inside this workspace use a
path dependency; each standalone GitHub repository also installs from git
(see the Online links in each crate README):

```toml
[dependencies]
slugify = { path = "../python-ports/crates/slugify" }
humanize = { path = "../python-ports/crates/humanize" }
more-itertools = { path = "../python-ports/crates/more-itertools" }
```

Quick look:

```rust
fn main() {
    assert_eq!(slugify::slugify("Hello, World!"), "hello-world");
    assert_eq!(humanize::intcomma(1_234_567), "1,234,567");
    assert_eq!(more_itertools::pairwise(&[1, 2, 3]), vec![(1, 2), (2, 3)]);
}
```

Each crate has its own quick start, API table and tests in its README.

## Example app

[`examples/axum-pystack`](examples/axum-pystack) composes ten crates into one
tested Axum service (slugs, signed sessions, password hashes, JWTs, TOTP,
HTML cleaning, Markdown rendering, humanized numbers, feed parsing and
tables). See its README for routes and tests.

## Checks

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
export CARGO_TARGET_DIR=/tmp/py-target/workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings
cargo test --workspace --all-features --locked --offline
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked --offline
```

Toolchain: Rust 1.89 or newer (edition 2021, resolver 2). The workspace is
built and tested with `--locked --offline`.

## Layout

```
python-ports/
  Cargo.toml             workspace manifest and frozen dependencies
  Cargo.lock             lockfile
  AGENTS.md              rules for card agents
  TASKS.md               board, card briefs, delivery log, backlog
  docs/CONTRACTS.md      required public API and pinned behaviour per crate
  ../docs/POLISH_CHECKLIST.md  shared full testing, polish and documentation checklist
  crates/<name>/         one crate per Python package (+ src, tests, README)
  examples/axum-pystack/ example Axum service
```

## License

MIT. See [LICENSE](LICENSE).

[site-map]: https://bindles-rust-ports-7k5h3q.freebuff.site/map
[site-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/
[site-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/
