# Task board — python-ports

A delivery board for porting Python ecosystem packages to Rust in the
`axum` / `tower` / `http` ecosystem. The workspace is `python-ports/`; the
contracts for every crate are in [`docs/CONTRACTS.md`](docs/CONTRACTS.md).

Totals: **25 cards**, **31 library crates** plus one Axum example,
**152 estimated hours**. Four parallel waves of 6 cards run one card per
subagent, then one integration pass per wave (W0, W5). No card is done until
the wave gate passes.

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

## Delivery log

| Wave | Dispatch | Files checked against owns | fmt | clippy | test | doc | Result |
|---|---|---|---|---|---|---|---|
| W0 | 2026-12-15 | scaffold + lockfile + docs written by integrator | 0 | 0 | 0 | 0 | setup ready for wave 1 |
| W1 | 2026-12-15 | 23 changed: 22 inside owns; `TASKS.md` only by integrator | 0 | 0 | 0 (178 passed, 0 failed) | 0 | DONE — fixed flaky `shortuuid` random-length test + README; contract prose for `slugify` tie-break aligned |
| W2 | 2026-12-15 | 32 changed, all inside owns | 0 | 0 | 0 (286 passed, 0 failed) | 0 | DONE — integrator changed `tenacity` exponential waits to use the previous wait (100/200/400/800/1000 ms) and clarified the contract |
| W3 | 2026-12-15 | 24 changed, all inside owns | 0 | 0 | 0 (267 passed, 0 failed) | 0 | DONE — integrator corrected the `tabulate` Plain/Simple spacing literals in the contract |
| W4 | 2026-12-15 | 29 changed: 27 inside owns; `docs/CONTRACTS.md` + `TASKS.md` only by integrator | 0 | 0 | 0 (222 passed, 0 failed) | 0 | DONE — integrator corrected the `deepdiff` tail-removal order prose in the contract (highest index first) |
| W5 | 2026-12-16 | 6 changed: 5 in `examples/axum-pystack/**`; `TASKS.md` only by integrator | 0 | 0 | 0 (965 passed, 0 failed) | 0 | DONE — wrote the `axum-pystack` router, embedded RSS fixture, entry point, 11 integration tests, 1 doctest and README; live curl checks passed on `/health`, `/slug`, `/stats`, `/feed`, `/feed/table`, `/render`, `/session`, `/tokens` + `/me`, `/totp`, 404 and bad JSON; post-audit fixes preserved JSON rejection statuses (400/413/415/422), added a JSON 405 fallback, moved PBKDF2 to `spawn_blocking`, and clarified the README auth and error notes |

## Backlog — more Python packages to port

Not started. Each needs a contract, a wave card and (if needed) frozen
dependencies before dispatch. Sizes: S ≈ 2–4 h, M ≈ 4–8 h, L ≈ 8–16 h.

| # | Python package | Target crate | Area | Size |
|---:|---|---|---|---|
| 1 | babel | `babel` | i18n, numbers, dates | L |
| 2 | num2words | `num2words` | number to words | M |
| 3 | titlecase | `titlecase` | text casing | S |
| 4 | pyphen | `pyphen` | hyphenation | M |
| 5 | textdistance | `textdistance` | string distance | M |
| 6 | Levenshtein / rapidfuzz | `levenshtein` | string similarity | L |
| 7 | jellyfish | `jellyfish` | phonetic matching | M |
| 8 | emoji | `emoji` | emoji data | M |
| 9 | ftfy | `ftfy` | mojibake repair | M |
| 10 | markdownify | `markdownify` | HTML to Markdown | M |
| 11 | html2text | `html2text` | HTML to text | M |
| 12 | beautifulsoup4 | `soup` | HTML tree | L |
| 13 | xmltodict | `xmltodict` | XML to JSON | M |
| 14 | defusedxml | `defusedxml` | safe XML | S |
| 15 | json5 | `json5` | JSON5 | M |
| 16 | tomllib / tomli | `toml-lite` | TOML parser | M |
| 17 | PyYAML | `yaml-lite` | YAML subset | L |
| 18 | jsonpath-ng | `jsonpath` | JSONPath | M |
| 19 | jmespath | `jmespath` | JMESPath | M |
| 20 | parsimonious | `parsimonious` | PEG parsing | M |
| 21 | pyparsing | `pyparsing` | parser combinators | L |
| 22 | lark | `lark` | grammar parser | L |
| 23 | tldextract | `tldextract` | domain parsing | M |
| 24 | validators | `validators` | input validation | M |
| 25 | email-validator | `email-validator` | email checks | M |
| 26 | phonenumbers | `phonenumbers` | phone parsing | L |
| 27 | python-stdnum | `stdnum` | identifiers | M |
| 28 | publicsuffix2 | `publicsuffix2` | PSL | S |
| 29 | user-agents | `user-agents` | UA parsing | M |
| 30 | pytz | `pytz` | time zones | M |
| 31 | tzlocal | `tzlocal` | local zone | S |
| 32 | cron-descriptor | `cron-descriptor` | cron text | M |
| 33 | APScheduler | `apscheduler` | job scheduler | L |
| 34 | pendulum | `pendulum` | datetimes | M |
| 35 | arrow | `arrow` | datetime API | M |
| 36 | holidays | `holidays` | holiday calendar | L |
| 37 | pytimeparse | `pytimeparse` | duration text | S |
| 38 | aniso8601 | `aniso8601` | ISO 8601 | S |
| 39 | ics | `ics` | iCalendar | M |
| 40 | toolz | `toolz` | functional utils | M |
| 41 | funcy | `funcy` | functional utils | M |
| 42 | pydash | `pydash` | lodash-like utils | L |
| 43 | boltons | `boltons` | general utils | L |
| 44 | attrs | `attrs-lite` | data classes | M |
| 45 | cattrs | `cattrs` | converters | M |
| 46 | marshmallow | `marshmallow` | (de)serialization | L |
| 47 | voluptuous | `voluptuous` | schema validation | M |
| 48 | cerberus | `cerberus` | schema validation | M |
| 49 | jsonpatch | `jsonpatch` | JSON Patch | M |
| 50 | jsonpointer | `jsonpointer` | JSON Pointer | S |
| 51 | jsonmerge | `jsonmerge` | JSON merge | S |
| 52 | dpath | `dpath` | nested dict paths | M |
| 53 | box | `box` | dot dicts | M |
| 54 | sortedcontainers | `sortedcontainers` | sorted collections | M |
| 55 | bidict | `bidict` | bidirectional map | S |
| 56 | multidict | `multidict` | multi-value map | S |
| 57 | bcrypt | `bcrypt` | bcrypt hashing | M |
| 58 | argon2-cffi | `argon2` | Argon2 hashing | M |
| 59 | xxhash | `xxhash` | non-crypto hash | M |
| 60 | Flask | `flask-lite` | web micro framework | L |
| 61 | httpx | `httpx` | HTTP client | M |
| 62 | urllib3 | `urllib3` | HTTP client | M |
| 63 | oauthlib | `oauthlib` | OAuth | L |
| 64 | requests-oauthlib | `requests-oauthlib` | OAuth flows | M |
| 65 | python-multipart | `multipart` | form data parser | M |
| 66 | whitenoise | `whitenoise` | static files | S |
| 67 | Jinja2 | `minijinja-lite` | templates | L |
| 68 | backoff | `backoff` | retry decorators | S |
| 69 | ratelimit | `ratelimit` | rate limiting | S |
| 70 | limits | `limits` | rate limit storage | M |
| 71 | platformdirs | `platformdirs` | user dirs | S |
| 72 | pathspec | `pathspec` | gitignore matching | M |
| 73 | python-magic | `magic` | file type sniffing | M |
| 74 | chardet | `chardet` | charset detection | M |
| 75 | openpyxl | `openpyxl` | XLSX read/write | L |
| 76 | pypdf | `pypdf` | PDF text/metadata | L |
| 77 | fsspec | `fsspec` | filesystem abstraction | M |
| 78 | watchfiles | `watchfiles` | file watching | M |
| 79 | humanfriendly | `humanfriendly` | sizes, times, text | M |
| 80 | diskcache | `diskcache` | disk-backed cache | M |
| 81 | portalocker | `portalocker` | file locks | S |
| 82 | rich | `rich-text` | terminal text | L |
| 83 | tqdm | `tqdm` | progress bars | M |
| 84 | click | `click-lite` | CLI options | L |
| 85 | python-ulid | `ulid` | ULID ids | S |
| 86 | cuid2 | `cuid2` | CUID2 ids | S |
| 87 | base58 | `base58` | Base58 | S |
| 88 | pybreaker | `pybreaker` | circuit breaker | M |
| 89 | parse | `parse` | format strings | M |
| 90 | packaging | `packaging` | versions/specifiers | M |
| 91 | semver | `semver-lite` | semantic versions | S |
| 92 | tomlkit | `tomlkit` | style-preserving TOML | M |
| 93 | html5lib | `html5lib` | HTML5 parser | L |
| 94 | tinycss2 | `tinycss2` | CSS parser | M |
| 95 | cssselect | `cssselect` | CSS selectors | M |
| 96 | Pygments | `pygments-lite` | syntax highlighting | L |

Backlog count: 96 items.
