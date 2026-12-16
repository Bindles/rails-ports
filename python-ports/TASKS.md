# Task board — python-ports

A delivery board for porting Python ecosystem packages to Rust in the
`axum` / `tower` / `http` ecosystem. The workspace is `python-ports/`; the
contracts for every crate are in [`docs/CONTRACTS.md`](docs/CONTRACTS.md).

Totals: **33 cards**, **39 library crates** plus one Axum example,
**191 estimated hours**. Six parallel wave sections (four waves of 6 cards,
Wave 6 and Wave 7 with 4 cards each) run one card per subagent, with an
integration gate after each wave (W0, W5, Wave 6 and Wave 7 integration
passes). No card is done until the wave gate passes.

## How delivery runs (parallel-delivery)

1. **Contracts first.** Every crate on the board has a frozen public API and
   pinned behaviour in `docs/CONTRACTS.md`. Manifests and `Cargo.lock` are
   frozen before wave 1.
2. **Disjoint file ownership.** A card writes only its `Owns` paths (its
   crates' folders). Root files, manifests, lockfile, docs and sibling crates
   are read-only for cards.
3. **Flat waves, at most 6 cards.** Cards in a wave have no dependency on each
   other. Each subagent gets one card brief and a private target directory
   (`/tmp/py-target/<card>`), so builds do not block each other.
4. **Card checks.** For each crate: `cargo fmt -p <crate>`,
   `cargo clippy -p <crate> --all-targets --all-features --locked --offline -- -D warnings`,
   `cargo test -p <crate> --all-features --locked --offline`.
5. **Integrator gate after every wave.** Snapshot the tree before dispatch
   (marker file), then after the wave compare changed files against the owned
   paths, grep for stubs or `unsafe`, and run from `python-ports/`:
   - `cargo fmt --all -- --check`
   - `cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings`
   - `cargo test --workspace --all-features --locked --offline`
   - `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked --offline`
   Fix integration issues in the integrator pass and record results below.
6. **One independent audit** after the final gate; fix worthwhile findings and
   re-check. Update the board and delivery log from measured output only.

Status values: `TODO`, `DISPATCHED`, `REVIEW`, `DONE`, `BLOCKED`.

## Board

### Wave 1 — text, ids, signing, one-time passwords (27 h)

| Card | Crate(s) | Owns | Est. | Status | Gate |
|---|---|---|---:|---|---|
| W1-A | `slugify` | `crates/slugify/**` | 4 h | DONE | 20 tests + 3 doctests |
| W1-B | `inflect` | `crates/inflect/**` | 4 h | DONE | 17 tests + 12 doctests |
| W1-C | `humanize` | `crates/humanize/**` | 5 h | DONE | 21 tests + 8 doctests |
| W1-D | `nanoid`, `shortuuid` | `crates/nanoid/**`, `crates/shortuuid/**` | 4 h | DONE | nanoid 14 + 2 doctests; shortuuid 18 + 1 doctest |
| W1-E | `itsdangerous` | `crates/itsdangerous/**` | 6 h | DONE | 30 tests + 5 doctests |
| W1-F | `pyotp` | `crates/pyotp/**` | 4 h | DONE | 22 tests + 5 doctests |

### Wave 2 — dates, cron, ISO 8601, caches, retries, flows (40 h)

| Card | Crate(s) | Owns | Est. | Status | Gate |
|---|---|---|---:|---|---|
| W2-A | `dateutil` | `crates/dateutil/**` | 10 h | DONE | 47 tests + 8 doctests |
| W2-B | `croniter` | `crates/croniter/**` | 6 h | DONE | 26 tests + 1 doctest |
| W2-C | `isodate` | `crates/isodate/**` | 5 h | DONE | 38 tests + 13 doctests |
| W2-D | `cachetools`, `filelock` | `crates/cachetools/**`, `crates/filelock/**` | 4 h | DONE | cachetools 27 + 7 doctests; filelock 14 + 1 doctest |
| W2-E | `tenacity`, `schedule` | `crates/tenacity/**`, `crates/schedule/**` | 6 h | DONE | tenacity 19 + 1 doctest; schedule 24 + 1 doctest |
| W2-F | `transitions`, `more-itertools` | `crates/transitions/**`, `crates/more-itertools/**` | 9 h | DONE | transitions 19 + 2 doctests; more-itertools 24 + 14 doctests |

### Wave 3 — HTML, Markdown, tables, feeds, JSON Schema, config (43 h)

| Card | Crate(s) | Owns | Est. | Status | Gate |
|---|---|---|---:|---|---|
| W3-A | `bleach` | `crates/bleach/**` | 7 h | DONE | 22 tests + 3 doctests |
| W3-B | `markupsafe`, `markdown` | `crates/markupsafe/**`, `crates/markdown/**` | 8 h | DONE | markupsafe 20 + 4 doctests; markdown 32 + 3 doctests |
| W3-C | `tabulate` | `crates/tabulate/**` | 6 h | DONE | 34 tests + 3 doctests |
| W3-D | `feedparser` | `crates/feedparser/**` | 7 h | DONE | 29 tests + 2 doctests |
| W3-E | `jsonschema` | `crates/jsonschema/**` | 9 h | DONE | 52 tests + 1 doctest |
| W3-F | `dotenv`, `configparser` | `crates/dotenv/**`, `crates/configparser/**` | 6 h | DONE | dotenv 30 + 3 doctests; configparser 27 + 2 doctests |

### Wave 4 — passwords, tokens, JWT, routing, HTTP, JSON operations (38 h)

| Card | Crate(s) | Owns | Est. | Status | Gate |
|---|---|---|---:|---|---|
| W4-A | `passlib` | `crates/passlib/**` | 5 h | DONE | 22 tests + 5 doctests |
| W4-B | `fernet` | `crates/fernet/**` | 6 h | DONE | 19 tests + 2 doctests |
| W4-C | `jwt` | `crates/jwt/**` | 5 h | DONE | 49 tests + 2 doctests |
| W4-D | `werkzeug` | `crates/werkzeug/**` | 7 h | DONE | 32 tests + 1 doctest |
| W4-E | `requests` | `crates/requests/**` | 8 h | DONE | 34 tests + 4 doctests |
| W4-F | `deepdiff`, `glom` | `crates/deepdiff/**`, `crates/glom/**` | 7 h | DONE | deepdiff 28 + 1 doctest; glom 22 + 1 doctest |

### Wave 5 — integration (4 h, integrator)

| Card | Deliverable | Owns | Est. | Status | Gate |
|---|---|---|---:|---|---|---|
| W5 | `examples/axum-pystack` demo app | `examples/axum-pystack/**`, `README.md`, `TASKS.md` | 4 h | DONE | 11 tests + 1 doctest |

### Wave 6 — localization, number words, title casing, hyphenation (27 h)

| Card | Crate(s) | Owns | Est. | Status | Gate |
|---|---|---|---:|---|---|
| W6-A | `babel` | `crates/babel/**` | 12 h | DONE | 11 tests + 1 doctest |
| W6-B | `num2words` | `crates/num2words/**` | 6 h | DONE | 14 tests + 1 doctest |
| W6-C | `titlecase` | `crates/titlecase/**` | 3 h | DONE | 11 tests + 1 doctest |
| W6-D | `pyphen` | `crates/pyphen/**` | 6 h | DONE | 8 tests + 1 doctest |

### Wave 7 — encoding, SemVer, JSON Pointer, JSON Patch (12 h)

| Card | Crate(s) | Owns | Est. | Status | Gate |
|---|---|---|---:|---|---|
| W7-A | `base58` | `crates/base58/**` | 2 h | DONE | 7 tests + 1 doctest |
| W7-B | `semver-lite` | `crates/semver-lite/**` | 3 h | DONE | 7 tests + 1 doctest |
| W7-C | `jsonpointer` | `crates/jsonpointer/**` | 3 h | DONE | 8 tests + 1 doctest |
| W7-D | `jsonpatch` | `crates/jsonpatch/**` | 4 h | DONE | 12 tests + 1 doctest |

## Card briefs

Each brief is the prompt a card agent receives. Common rules for every card:

- Workspace root: `python-ports/`. Read `AGENTS.md`, `TASKS.md`, and your
  section of `docs/CONTRACTS.md` before writing.
- Write only inside your `Owns` paths. Do not touch root files, `Cargo.toml`,
  `Cargo.lock`, `docs/`, or other crates. Dependencies are frozen.
- `#![forbid(unsafe_code)]`, no panics on user input, no stubs or `todo!()`.
- Deliver: full implementation, focused tests (at least 20 assertions per
  crate, exact pinned values), runnable crate-level doctest, crate `README.md`
  in the workspace README shape (title, purpose, `**Ports:** <package>`,
  install/path note, quick start, API table, behaviour notes/divergences,
  limits, tests command, MIT license), `cargo fmt -p <crate>`.
- Commands (replace `<card>` with your card id; exit 0 for all):

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd <workspace root>/python-ports
CARGO_TARGET_DIR=/tmp/py-target/<card> cargo test -p <crate> --all-features --locked --offline
CARGO_TARGET_DIR=/tmp/py-target/<card> cargo clippy -p <crate> --all-targets --all-features --locked --offline -- -D warnings
```

- Report: files changed, commands with exit codes and test counts, what you
  did not verify, blockers and contract ambiguities. Work alone.

| Card | Brief (contract section is authoritative) |
|---|---|
| W1-A | Implement `slugify` per contract W1-A: `Slugify` builder and free `slugify(text)`. |
| W1-B | Implement `inflect` per contract W1-B: pluralize, singularize, camelize, underscore, dasherize, humanize, titleize, tableize, classify, ordinalize, parameterize. |
| W1-C | Implement `humanize` per contract W1-C: intcomma, intword, ordinal, apnumber, naturalsize, naturaldelta, naturaltime. |
| W1-D | Implement `nanoid` and `shortuuid` per contract W1-D in both owned crates. |
| W1-E | Implement `itsdangerous` per contract W1-E: Signer, TimestampSigner, URLSafeSerializer, URLSafeTimedSerializer. |
| W1-F | Implement `pyotp` per contract W1-F: Totp, Hotp, builders, provisioning_uri, random_base32, RFC vectors. |
| W2-A | Implement `dateutil` per contract W2-A: relativedelta, parser, rrule (three modules re-exported at crate root). |
| W2-B | Implement `croniter` per contract W2-B: 5/6/7-field cron, macros, L, nL, n#k, next/prev, matches. |
| W2-C | Implement `isodate` per contract W2-C: date/time/datetime/duration/interval parse and format. |
| W2-D | Implement `cachetools` (FIFO, LRU, LFU, MRU, RR, TTL) and `filelock` per contract W2-D. |
| W2-E | Implement `tenacity` (Stop, Wait, RetryConfig, retry, retry_with_sleep, wait_duration) and `schedule` (Scheduler, JobBuilder, JobInfo) per contract W2-E. |
| W2-F | Implement `transitions` (MachineBuilder, Machine, StateRecord, StateMachineModel, TriggerError) and `more-itertools` free functions per contract W2-F. |
| W3-A | Implement `bleach` per contract W3-A: Cleaner builder and clean(). |
| W3-B | Implement `markupsafe` and `markdown` (uses the path dependency on `markupsafe`) per contract W3-B. |
| W3-C | Implement `tabulate` per contract W3-C: six formats, alignment detection, pinned outputs. |
| W3-D | Implement `feedparser` per contract W3-D: XML tokenizer, RSS 2.0, Atom 1.0, dates. |
| W3-E | Implement `jsonschema` per contract W3-E: Schema::compile, validate, keywords, local $ref, paths. |
| W3-F | Implement `dotenv` (parse_str, parse_str_with_env, load_dotenv) and `configparser` (INI parser with DEFAULT inheritance, BasicInterpolation, typed getters, write_string) per contract W3-F. |
| W4-A | Implement `passlib` per contract W4-A: pbkdf2_sha256 and pbkdf2_sha512 modules, identify, needs_update. |
| W4-B | Implement `fernet` per contract W4-B: generate_key, new, encrypt(_at), decrypt(_at), extract_timestamp, decrypt_any_key. |
| W4-C | Implement `jwt` per contract W4-C: encode, encode_with_header, decode, decode_with_validation, decode_at, Validation. |
| W4-D | Implement `werkzeug` per contract W4-D: Rule, Map, match_request, build, converters. |
| W4-E | Implement `requests` per contract W4-E: Request/PreparedRequest/Response, Transport, MockTransport, Session, redirects. |
| W4-F | Implement `deepdiff` (diff, patch, Diff, PatchError) and `glom` (Path, get, get_with_default, set, delete) per contract W4-F. |
| W5 | Integrator: build `examples/axum-pystack` per contract Wave 5, then run the final gate and audit pass. |
| W6-A | Implement `babel` per contract W6-A: locale parsing, decimal/percent/scientific/currency formatting, strict and lenient decimal parsing, date/time/datetime patterns and CLDR-derived names for 5 locales. |
| W6-B | Implement `num2words` per contract W6-B: `Lang`, `Form`, `Num2Words` builder, free `num2words`, cardinal/ordinal/ordinal_num for en/fr/de/es with pinned quirks and range errors. |
| W6-C | Implement `titlecase` per contract W6-C: `Titlecase` builder with small words, edge/blank-line/space options, callback, and frozen Python titlecase 2.4.1 rules. |
| W6-D | Implement `pyphen` per contract W6-D: Liang pattern engine, Hunspell `.dic` parser, curated English (US) list, positions/inserted/iterate/wrap and errors. |
| W7-A | Implement `base58` per contract W7-A: Bitcoin alphabet encode/decode, custom alphabet validation (58–94 printable ASCII), leading-zero preservation, `is_valid` and typed errors. |
| W7-B | Implement `semver-lite` per contract W7-B: strict SemVer 2.0.0 parse/display, `Identifier` pre/build representation, precedence ordering, `exact_eq`, bumps and typed errors. |
| W7-C | Implement `jsonpointer` per contract W7-C: RFC 6901 parse/escape/unescape/build, resolve, exists, set (root/object/array/append) and remove on `serde_json::Value`. |
| W7-D | Implement `jsonpatch` per contract W7-D: RFC 6902 typed `Operation`, `Patch` parse/to_value/apply, builders, atomic application, pointer handling and typed errors. |

## Delivery log

| Wave | Dispatch | Files checked against owns | fmt | clippy | test | doc | Result |
|---|---|---|---|---|---|---|---|
| W0 | 2026-12-15 | scaffold + lockfile + docs written by integrator | 0 | 0 | 0 | 0 | setup ready for wave 1 |
| W1 | 2026-12-15 | 23 changed: 22 inside owns; `TASKS.md` only by integrator | 0 | 0 | 0 (178 passed, 0 failed) | 0 | DONE — fixed flaky `shortuuid` random-length test + README; contract prose for `slugify` tie-break aligned |
| W2 | 2026-12-15 | 32 changed, all inside owns | 0 | 0 | 0 (286 passed, 0 failed) | 0 | DONE — integrator changed `tenacity` exponential waits to use the previous wait (100/200/400/800/1000 ms) and clarified the contract |
| W3 | 2026-12-15 | 24 changed, all inside owns | 0 | 0 | 0 (267 passed, 0 failed) | 0 | DONE — integrator corrected the `tabulate` Plain/Simple spacing literals in the contract |
| W4 | 2026-12-15 | 29 changed: 27 inside owns; `docs/CONTRACTS.md` + `TASKS.md` only by integrator | 0 | 0 | 0 (222 passed, 0 failed) | 0 | DONE — integrator corrected the `deepdiff` tail-removal order prose in the contract (highest index first) |
| W5 | 2026-12-16 | 6 example files, all inside owns; `TASKS.md` only by integrator | 0 | 0 | 0 (965 passed, 0 failed) | 0 | DONE — wrote the `axum-pystack` router, embedded RSS fixture, entry point, 11 integration tests, 1 doctest and README; live curl checks passed on `/health`, `/slug`, `/stats`, `/feed`, `/feed/table`, `/render`, `/session`, `/tokens` + `/me`, `/totp`, 404 and bad JSON; post-audit fixes preserved JSON rejection statuses (400/413/415/422), added a JSON 405 fallback, moved PBKDF2 to `spawn_blocking`, and clarified the README auth and error notes |
| W6 | 2026-12-16 | 19 card files, all inside owns; `Cargo.toml`, `Cargo.lock`, `docs/CONTRACTS.md`, `README.md`, `TASKS.md` only by integrator | 0 | 0 | 0 (1013 passed, 0 failed) | 0 | DONE — added Wave 6 contracts and frozen manifests for `babel`, `num2words`, `titlecase` and `pyphen`; 4 parallel cards delivered 44 integration tests + 4 doctests; integrator fixed `es_ES` currency USD layout to suffix with `US$` to match the contract table; all four README quick-start snippets compiled and ran; post-audit fixes made titlecase `SUBPHRASE` case-sensitive and independent of `small_first_last`, aligned callback/README/contract text, rejected malformed pyphen English tags, and expanded the curated pyphen word list |
| Final | 2026-12-16 | 36 workspace members: 35 crates + 1 example | 0 | 0 | 0 (1013 passed, 0 failed, 0 ignored) | 0 | DONE — full gate: 887 tests + 126 doctests = 1013 passed; `axum-pystack` 11 tests + 1 doctest; counts match the board: 29 cards, 35 crates + 1 example, 179 hours, 92 backlog items |
| W7 | 2026-12-16 | 4 new crates inside owns; root manifests, docs, README and TASKS by integrator | 0 | 0 | 0 (new suites pass; full workspace gate below) | 0 | DONE — added `base58`, `semver-lite`, `jsonpointer` and `jsonpatch` with contracts, lockfile entries, READMEs, doctests, integration tests and workspace docs; backlog shows 4 delivered and 88 open items |
| Polish | 2026-12-16 | no contract changes; source, READMEs, TASKS and generated docs updated | 0 | 0 | 0 (workspace gate below) | 0 | DONE — optimized `base58` (compile-time lookup table, allocation-free `is_valid`, preallocated buffers, no decode table for encode validation), `semver-lite` (single-pass number and identifier parsing, no core-part vector, preallocated identifiers, direct display), `jsonpointer` (borrowed tokens in `resolve`, single-pass `escape`/`build`, regression test for escape-before-lookup errors), `jsonpatch` (borrowed pointer tokens without escapes, preallocated token vectors, preallocated operation maps) and `shortuuid` (index map, single-pass alphabet validation, allocation-free UUID parse/format); removed redundant closures across the workspace; READMEs and task boards updated |
| Polish 2 | 2026-12-16 | 18 changed files in 9 crates, all inside owns; READMEs, TASKS and generated docs updated by integrator | 0 | 0 | 0 (full workspace gate: 1084 passed, 0 failed) | 0 | DONE — bitmask field checks with month/year jumps in `croniter`; `BTreeSet` allow-lists and faster entity/attribute/protocol scans in `bleach`; precomputed rule specificity, endpoint maps and `Cow` segments in `werkzeug`; `O(1)` slab-backed LRU/MRU recency lists and `retain` TTL cleanup in `cachetools`; preallocation, one-pass `roundrobin` limit calculation and bulk copies in `more-itertools`; cached default builder, streaming slices and ASCII fast paths in `titlecase`; `Vec<char>` keys, ASCII lookup, string-aware Unicode lowercasing and fewer split/wrap allocations in `pyphen`; fewer suffix/probe allocations and streaming casing in `inflect`; direct output buffering, ASCII fast paths and direct HTML escaping in `tabulate`; regression tests added in all 9 crates (including Greek final-sigma lowercasing and titlecase dotted-initial fast-path equivalence); local release microbenchmarks against the previous tree: `titlecase` 12.1 µs to 3.3 µs, `inflect` mixed calls 56.8 µs to 12.6 µs per batch, `tabulate` 40-row output 12.6 µs to 6.5 µs, `cachetools` LRU 8-operation batches 1.16 µs to 164 ns, `croniter` sparse next date 910 ns to 114 ns, `pyphen` curated lookup 97 ns to 25 ns and pattern lookup 1.09 µs to 801 ns, `bleach` cleaning 3.83 µs to 3.17 µs, `werkzeug` match plus build 758 ns to 547 ns; `more-itertools` `roundrobin` unchanged within noise (about 0.27 µs per call) |
| Polish 3 | 2026-12-16 | 39 crates reviewed; READMEs, tests, contracts, task boards and generated docs updated by integrator | 0 | 0 | 0 (full workspace gate: 1135 passed, 0 failed) | 0 | DONE — full testing and documentation pass over all 39 crates: fixed numeric-entity protocol bypass in `bleach`, strict RFC 2822 years in `feedparser`, RRule nanosecond handling and named fractional seconds in `dateutil`, option trimming in `configparser`, 58–94 alphabet bounds in `base58`, large finite year formatting in `humanize`, negative/expanded year formatting in `isodate`, strict base64url trailing bits in `itsdangerous` and `fernet`, recursion cap in `markdown`, URL whitespace validation in `requests`, decode-order fixes in `jwt`, and truncation handling in `slugify`; added regression tests and edge-case coverage across all 39 crates; expanded every README with full API, behaviour, error and limit details; all 50 Python README Rust examples compile and run; contracts updated; see `../docs/POLISH_CHECKLIST.md` |

## Backlog — more Python packages to port

Not started. Each needs a contract, a wave card and (if needed) frozen
dependencies before dispatch. Sizes: S ≈ 2–4 h, M ≈ 4–8 h, L ≈ 8–16 h.

| # | Python package | Target crate | Area | Size |
|---:|---|---|---|---|
| 1 | textdistance | `textdistance` | string distance | M |
| 2 | Levenshtein / rapidfuzz | `levenshtein` | string similarity | L |
| 3 | jellyfish | `jellyfish` | phonetic matching | M |
| 4 | emoji | `emoji` | emoji data | M |
| 5 | ftfy | `ftfy` | mojibake repair | M |
| 6 | markdownify | `markdownify` | HTML to Markdown | M |
| 7 | html2text | `html2text` | HTML to text | M |
| 8 | beautifulsoup4 | `soup` | HTML tree | L |
| 9 | xmltodict | `xmltodict` | XML to JSON | M |
| 10 | defusedxml | `defusedxml` | safe XML | S |
| 11 | json5 | `json5` | JSON5 | M |
| 12 | tomllib / tomli | `toml-lite` | TOML parser | M |
| 13 | PyYAML | `yaml-lite` | YAML subset | L |
| 14 | jsonpath-ng | `jsonpath` | JSONPath | M |
| 15 | jmespath | `jmespath` | JMESPath | M |
| 16 | parsimonious | `parsimonious` | PEG parsing | M |
| 17 | pyparsing | `pyparsing` | parser combinators | L |
| 18 | lark | `lark` | grammar parser | L |
| 19 | tldextract | `tldextract` | domain parsing | M |
| 20 | validators | `validators` | input validation | M |
| 21 | email-validator | `email-validator` | email checks | M |
| 22 | phonenumbers | `phonenumbers` | phone parsing | L |
| 23 | python-stdnum | `stdnum` | identifiers | M |
| 24 | publicsuffix2 | `publicsuffix2` | PSL | S |
| 25 | user-agents | `user-agents` | UA parsing | M |
| 26 | pytz | `pytz` | time zones | M |
| 27 | tzlocal | `tzlocal` | local zone | S |
| 28 | cron-descriptor | `cron-descriptor` | cron text | M |
| 29 | APScheduler | `apscheduler` | job scheduler | L |
| 30 | pendulum | `pendulum` | datetimes | M |
| 31 | arrow | `arrow` | datetime API | M |
| 32 | holidays | `holidays` | holiday calendar | L |
| 33 | pytimeparse | `pytimeparse` | duration text | S |
| 34 | aniso8601 | `aniso8601` | ISO 8601 | S |
| 35 | ics | `ics` | iCalendar | M |
| 36 | toolz | `toolz` | functional utils | M |
| 37 | funcy | `funcy` | functional utils | M |
| 38 | pydash | `pydash` | lodash-like utils | L |
| 39 | boltons | `boltons` | general utils | L |
| 40 | attrs | `attrs-lite` | data classes | M |
| 41 | cattrs | `cattrs` | converters | M |
| 42 | marshmallow | `marshmallow` | (de)serialization | L |
| 43 | voluptuous | `voluptuous` | schema validation | M |
| 44 | cerberus | `cerberus` | schema validation | M |
| 45 | jsonpatch | (done in Wave 7) | JSON Patch | — |
| 46 | jsonpointer | (done in Wave 7) | JSON Pointer | — |
| 47 | jsonmerge | `jsonmerge` | JSON merge | S |
| 48 | dpath | `dpath` | nested dict paths | M |
| 49 | box | `box` | dot dicts | M |
| 50 | sortedcontainers | `sortedcontainers` | sorted collections | M |
| 51 | bidict | `bidict` | bidirectional map | S |
| 52 | multidict | `multidict` | multi-value map | S |
| 53 | bcrypt | `bcrypt` | bcrypt hashing | M |
| 54 | argon2-cffi | `argon2` | Argon2 hashing | M |
| 55 | xxhash | `xxhash` | non-crypto hash | M |
| 56 | Flask | `flask-lite` | web micro framework | L |
| 57 | httpx | `httpx` | HTTP client | M |
| 58 | urllib3 | `urllib3` | HTTP client | M |
| 59 | oauthlib | `oauthlib` | OAuth | L |
| 60 | requests-oauthlib | `requests-oauthlib` | OAuth flows | M |
| 61 | python-multipart | `multipart` | form data parser | M |
| 62 | whitenoise | `whitenoise` | static files | S |
| 63 | Jinja2 | `minijinja-lite` | templates | L |
| 64 | backoff | `backoff` | retry decorators | S |
| 65 | ratelimit | `ratelimit` | rate limiting | S |
| 66 | limits | `limits` | rate limit storage | M |
| 67 | platformdirs | `platformdirs` | user dirs | S |
| 68 | pathspec | `pathspec` | gitignore matching | M |
| 69 | python-magic | `magic` | file type sniffing | M |
| 70 | chardet | `chardet` | charset detection | M |
| 71 | openpyxl | `openpyxl` | XLSX read/write | L |
| 72 | pypdf | `pypdf` | PDF text/metadata | L |
| 73 | fsspec | `fsspec` | filesystem abstraction | M |
| 74 | watchfiles | `watchfiles` | file watching | M |
| 75 | humanfriendly | `humanfriendly` | sizes, times, text | M |
| 76 | diskcache | `diskcache` | disk-backed cache | M |
| 77 | portalocker | `portalocker` | file locks | S |
| 78 | rich | `rich-text` | terminal text | L |
| 79 | tqdm | `tqdm` | progress bars | M |
| 80 | click | `click-lite` | CLI options | L |
| 81 | python-ulid | `ulid` | ULID ids | S |
| 82 | cuid2 | `cuid2` | CUID2 ids | S |
| 83 | base58 | (done in Wave 7) | Base58 | — |
| 84 | pybreaker | `pybreaker` | circuit breaker | M |
| 85 | parse | `parse` | format strings | M |
| 86 | packaging | `packaging` | versions/specifiers | M |
| 87 | semver | (done in Wave 7) | semantic versions | — |
| 88 | tomlkit | `tomlkit` | style-preserving TOML | M |
| 89 | html5lib | `html5lib` | HTML5 parser | L |
| 90 | tinycss2 | `tinycss2` | CSS parser | M |
| 91 | cssselect | `cssselect` | CSS selectors | M |
| 92 | Pygments | `pygments-lite` | syntax highlighting | L |

Backlog count: 88 open items, plus 4 items delivered in Wave 7 (`jsonpatch`,
`jsonpointer`, `base58`, `semver-lite`).

- **Publication pass** — site pages, archives, guides and how-and-why posts
  are ready for all 39 crates; all 39 standalone GitHub repositories (`babel`, `base58`, `bleach`, `cachetools`, `configparser`, `croniter`, `dateutil`, `deepdiff`, `dotenv`, `feedparser`, `fernet`, `filelock`, `glom`, `humanize`, `inflect`, `isodate`, `itsdangerous`, `jsonpatch`, `jsonpointer`, `jsonschema`, `jwt`, `markdown`, `markupsafe`, `more-itertools`, `nanoid`, `num2words`, `passlib`, `pyotp`, `pyphen`, `requests`, `schedule`, `semver-lite`, `shortuuid`, `slugify`, `tabulate`, `tenacity`, `titlecase`, `transitions`, `werkzeug`) are live. Every crate documents every public item
  with rustdoc and enables `#![warn(missing_docs)]`. Every crate is on the
  unified catalog at `../docs/PORT_CATALOG.md`. The shared site now has
  232 pages including `/catalog`; map README, workspace docs and
  `docs/PUBLICATION.md` are synced. See `../docs/PUBLICATION.md`.
