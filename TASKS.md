# rails-ports — task board

Rails ecosystem gems rebuilt as small Rust crates for the Axum, Iron and
Laravel Rust side of the world. Every crate is framework-agnostic; web-facing
crates expose an optional `axum` feature and can be wrapped by Iron/Laravel Rust
adapters the same way the existing `toggles-axum` / `toggles-iron` ports work.

This file is the workload. It has two layers:

1. **The board** — 35 cards: 24 cards across 4 delivery waves (125h), one 4h
   integration card, 6 Wave 6 backlog cards (34h) and 4 Wave 7 backlog cards
   (12h), estimated at **~175 hours** of normal engineering work, all executed
   here with the `parallel-delivery` skill (disjoint file ownership, flat waves,
   integration pass between waves, claims verified on the combined tree).
2. **The backlog** — 56 more Rails gems with target crate names and size
   estimates (roughly 173+ more hours) for the next boards after Wave 7 moved
   four backlog gems onto the board.

## Delivery log

- **Full testing and polish pass (2026-12-16)** — every one of the 100 workspace
  ports (61 Rails crates and 39 Python crates) was tested, reviewed and
  polished in 12 parallel ownership groups, with both Axum example apps covered
  by the workspace suites. Dozens of edge-case defects were fixed with
  regression tests, including: checked money rounding and duration overflow;
  `marcel` XML/SVG BOM and whitespace sniffing; permission-policy and CSP token
  sanitising; icalendar/vCard control-character sanitising; `mail` invalid
  media-type fallback; `request-store` header validation; strict `data-uri`
  base64 padding; settings non-Unicode environment entries; checked
  `paper-trail` ids; `wizard` visit tracking; single-pass view-component
  placeholders; namespaced impressionist unique views; carrierwave/doorkeeper
  validation; atomic counter-cache updates and config replacement; VCR header
  filtering of existing interactions; and useragent version/rule parsing. On
  the Python side: `bleach` numeric-entity protocol bypass, strict RFC 2822
  years in `feedparser`, `dateutil` nanosecond truncation and comma fractional
  seconds, configparser option trimming, base58 alphabet bounds, humanize
  large finite year formatting, isodate year formatting, strict base64url trailing bits in
  `itsdangerous` and `fernet`, `markdown` recursion cap, `requests` URL
  whitespace validation, `jwt` decode order, and slugify truncation fixes.
  Every crate README was expanded into full detailed documentation covering
  install, runnable quick start, complete API reference, behaviour, errors and
  edge cases, example snippets, divergences and limits, tests and license; all
  177 runnable Rust README code blocks compile and run in a temporary workspace
  harness (two pre-existing `rust,ignore` sketches in `jwt-auth` and
  `turbo-rails` are excluded).
  Contracts, task boards, catalog, publication docs, site, map and standalone
  repositories were synchronized. Final local gates: Rails **1363 passed, 0
  failed, 1 ignored** (fmt, clippy and strict rustdoc clean); Python **1135
  passed, 0 failed** (fmt, clippy and strict rustdoc clean). Full checklist:
  [`docs/POLISH_CHECKLIST.md`](docs/POLISH_CHECKLIST.md).

- **Performance polish 2 (2026-12-16)** — second hot-path pass across 12
  crates without public API changes: `fugit` and Python `croniter` use
  bitmask fields with month jumps (`croniter` also jumps years) and bit-scan
  time selection; Python
  `bleach` keeps allow-lists in `BTreeSet`s and scans entities, attributes and
  protocols with fewer allocations; `werkzeug` precomputes rule specificity
  and endpoint maps, uses `Cow` path segments and allocates less; `cachetools`
  LRU/MRU updates use a slab-backed doubly linked list (`O(1)` operations) and
  TTL cleanup uses `retain`; `more-itertools` preallocates outputs, computes
  `roundrobin` limits in one pass and uses bulk copies; Python `titlecase` caches the default
  builder and streams slices with ASCII fast paths; `pyphen` uses `Vec<char>`
  keys and ASCII lookup with fewer split/wrap allocations; Python `inflect`
  removes suffix/probe allocations and streams casing; `tabulate` buffers
  output directly with ASCII fast paths and direct HTML escaping; Rails
  `ransack` uses allocation-free ASCII case-insensitive substring search,
  clones matched records once and parses sort tokens without a vector;
  `fastimage` drops lowercase copies, borrows SVG attributes and parses
  `viewBox` with iterators. In local release microbenchmarks against the
  previous tree, Python `titlecase` fell from about 12.1 µs to 3.3 µs per
  call, `inflect` mixed calls from 56.8 µs to 12.6 µs per batch, `tabulate`
  40-row output from 12.6 µs to 6.5 µs,   `cachetools` LRU 8-operation batches
  from 1.16 µs to 164 ns, Python `croniter` sparse next date from 910 ns to
  114 ns, `fugit` sparse next time from 995 ns to 63 ns, `fastimage` SVG
  parsing from 258 ns to 180 ns, `pyphen` curated lookup from 97 ns to 25 ns
  and pattern lookup from 1.09 µs to 801 ns, `bleach` cleaning from 3.83 µs to
  3.17 µs, `werkzeug` match plus build from 758 ns to 547 ns and `ransack` a
  filtered, sorted query on 1,000 JSON records from 70.4 µs to 45.0 µs;
  `more-itertools` `roundrobin` was unchanged within noise (about 0.27 µs per
  call). Regression tests were added in all 12 crates;
  fmt, clippy (`-D warnings`), workspace tests and strict rustdoc pass in both
  workspaces (Rails 1054 tests, Python 1084 tests).

- **Performance + redundancy polish (2026-12-16)** — hot paths and temporary
  allocations were reduced without public API changes: `html-entities`
  binary-searches its sorted named table and copies text/byte spans during
  decode and encode; `truncate-html` borrows token slices, scans closing tags
  case-insensitively without lowercasing the tail, and shares one internal
  truncation path with both wrappers; `rolify` stores assignments in sorted
  nested maps with sorted resource sets, borrows normalised read keys and no
  longer clones resources for lookup or sorts query results; `wizard` uses a
  hash map for step lookup and duplicate checks plus a flag vector for visits.
  Python `base58`, `semver-lite`, `jsonpointer`, `jsonpatch` and `shortuuid`
  gained lookup tables, borrowed pointer tokens, preallocated output and direct
  byte parsing/formatting. Regression tests now cover the sorted named-entity
  table and JSON Pointer escape validation before lookup. Redundant closures
  were removed across both workspaces. The crate READMEs, root READMEs, task
  boards and site build inputs were updated. In a local release microbenchmark, `truncate-html` fell from
  about 73 µs to 17 µs per call, `rolify::has_role` from 83 ns to 62 ns and
  `wizard::go_to` plus `visited` from 26 ns to 21 ns. Format, clippy and test
  gates pass in both workspaces.

- **Top 20 wave (2026-12-16)** — 20 more Rails gems ported in this workspace: `omniauth`, `doorkeeper`, `jbuilder`, `httparty`, `carrierwave`, `public-activity`, `enumerize`, `view-component`, `rack-cors`, `impressionist`, `useragent`, `noticed`, `lograge`, `meta-tags`, `strong-migrations`, `counter-cache`, `dry-types`, `mobility`, `dry-monads`, `vcr`. Each has `Cargo.toml`, `src/lib.rs` with a runnable doctest, `tests/basic.rs` and `README.md`. Workspace CI runs `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` and `cargo test --workspace --all-features --locked`. Guides, how-and-why posts, source archives, the site map, `Bindles/rust-ports/TOP20.md` and the `Bindles/bindles` map README are updated. Not published to crates.io yet.

- **Wave 7 (2026-12-16)** — 4 backlog crates ported in this workspace:
  `html-entities`, `truncate-html`, `rolify` and `wizard`. Each has
  `Cargo.toml`, `src/lib.rs` with a runnable doctest, an integration test
  suite, and a README with install, quick start, API, behaviour, limits and
  tests. The contracts, task board, site guides, how-and-why posts, source
  archives, map and release checklist are updated. Not published to crates.io
  yet; all 8 Wave 7 crates now have live standalone GitHub repositories.

- **W0** — workspace, frozen manifests, lockfile, contracts, stubs. Stub
  workspace check passed.
- **W1** — all 6 cards delivered (147 tests). Integration pass on the combined
  tree: delta check clean (no files outside owned crate folders), `cargo fmt
  --all -- --check` exit 0, workspace clippy exit 0, workspace tests exit 0.
- **W2** — all 6 cards / 7 crates delivered (239 tests). Integration pass:
  delta check clean, fmt exit 0, workspace clippy exit 0, workspace tests exit 0.
- **W3** — all 6 cards / 9 crates delivered (186 tests). Integration pass:
  delta check clean, fmt exit 0, workspace clippy exit 0, workspace tests exit 0.
- **W4** — all 6 cards / 8 crates delivered (197 tests passed, plus 1 ignored
  doctest: `request-store`'s axum doc snippet is marked `rust,ignore`; the same
  middleware usage compiles as an example on the feature-gated function and is
  covered by the axum integration tests). Integration pass: delta check clean,
  fmt exit 0, workspace clippy exit 0, workspace tests exit 0.
- **W5** — `examples/axum-gemstack` composes 13 crates (cancan, hashid,
  ransack, pagy, blueprinter, turbo-rails, secure-headers, request-store,
  accept-language, money, inflector, email-address, data-uri); 9 integration
  tests pass; server run manually on 127.0.0.1:3000 and smoke checked with curl
  (`/health`, `/posts`, `/profile`). Removed the unused `chrono-tz` dependency
  from `fugit` and refreshed the lockfile offline.
- **Audit fix pass** — fixed quoted-charset roundtrip in `data-uri::to_uri`
  with a regression test, replaced the example's dead-end edit form with a real
  `POST /posts/{id}` update handler + test, and corrected board/README counts
  and crate README attribution lines.
- **Final gate** — `cargo fmt --all -- --check` exit 0, workspace clippy exit 0
  (no warnings), workspace tests exit 0: **779 passed, 0 failed, 1 ignored**
  (780 test results) across 30 crates plus the example app.
- **Polish + README pass** — fixed the `interactor` rustdoc clash between the
  `Error` struct and the `thiserror::Error` derive macro (cargo doc with
  `-D warnings` now passes for the whole workspace). Every crate README, the
  root README and the example README now share the same shape: `**Ports:**`
  line, `Install` path snippet, `Quick start`, `API`, behaviour/limits notes,
  `Tests` command (`--all-features --locked --offline`) and MIT `License`;
  stale card/frozen wording and wrong relative paths were removed. All 36
  Rust snippets in the crate READMEs were compiled and run in a clean temporary
  crate, and every TOML install block and relative link was checked.

- **Publication pass** — 112 of 112 catalog records have live
  standalone repositories (67 Rails, 39 Python,
  5 earlier Rust and 1 Go auth); no standalone repositories are pending. Every crate has a README, MIT license,
  CI or workspace tests, source archive, guide and how-and-why post; static site
  updated to 232 pages with `/map` and `/catalog`; unified
  catalog generated at `docs/PORT_CATALOG.md`; every workspace crate documents
  every public item with rustdoc and enables `#![warn(missing_docs)]`; strict
  rustdoc checks pass in both workspaces; map README, release checklist and
  scorecard synced. See `docs/PUBLICATION.md`.

The API contract for every crate on the board is in
[`docs/CONTRACTS.md`](docs/CONTRACTS.md). Card rules are in
[`AGENTS.md`](AGENTS.md).

## How delivery runs

- **W0 (integrator)**: workspace, frozen manifests, lockfile, contracts, stubs,
  board. One actor for all hot files (`Cargo.toml`, `Cargo.lock`, root docs).
- **W1..W4, W6**: up to 6 cards per wave, each card owns disjoint directories,
  works in its own target dir, runs its own narrow checks with
  `--all-features --locked --offline`.
- **After each wave (integrator)**: file-delta check against card reports,
  resolve seams, run `cargo fmt --all -- --check`, workspace clippy and
  workspace tests once on the combined tree, fix failures, update the board.
- **W5 (integrator)**: example Axum app composing the web-facing crates and a
  final full gate.
- **Final**: independent audit, fixes, final check on the combined tree. No git
  push; nothing is published.

Commands used for card checks:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
CARGO_TARGET_DIR=/tmp/rp-target/<card> cargo test -p <crate> --all-features --locked --offline
CARGO_TARGET_DIR=/tmp/rp-target/<card> cargo clippy -p <crate> --all-targets --all-features --locked --offline -- -D warnings
cargo fmt -p <crate>
```

Combined-tree gate:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings
cargo test --workspace --all-features --locked --offline
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked --offline
```

## Status board

| Wave | Card | Ports (gem) | Crate(s) | Est. | Status |
|---|---|---|---|---|---|
| W1 | W1-A · inflector | ActiveSupport::Inflector | `inflector` | 4h | DONE |
| W1 | W1-B · hashid | hashids / hashid-rails | `hashid` | 3h | DONE |
| W1 | W1-C · money | money + monetize | `money` | 6h | DONE |
| W1 | W1-D · rotp | rotp | `rotp` | 4h | DONE |
| W1 | W1-E · email-address | email_address | `email-address` | 4h | DONE |
| W1 | W1-F · public-suffix | public_suffix | `public-suffix` | 4h | DONE |
| W2 | W2-A · fugit | fugit | `fugit` | 6h | DONE |
| W2 | W2-B · ice-cube | ice_cube | `ice-cube` | 8h | DONE |
| W2 | W2-C · media | fastimage + marcel | `fastimage`, `marcel` | 6h | DONE |
| W2 | W2-D · secure-headers | secure_headers | `secure-headers` | 5h | DONE |
| W2 | W2-E · turbo-rails | turbo-rails | `turbo-rails` | 4h | DONE |
| W2 | W2-F · pagy | pagy | `pagy` | 5h | DONE |
| W3 | W3-A · flow | aasm + interactor | `state-machine`, `interactor` | 8h | DONE |
| W3 | W3-B · blueprinter | blueprinter | `blueprinter` | 5h | DONE |
| W3 | W3-C · ransack | ransack | `ransack` | 6h | DONE |
| W3 | W3-D · lockbox | lockbox | `lockbox` | 4h | DONE |
| W3 | W3-E · calendar | icalendar + vcard | `icalendar`, `vcard` | 8h | DONE |
| W3 | W3-F · timekit | working_hours + chronic_duration | `working-hours`, `chronic-duration` | 6h | DONE |
| W4 | W4-A · cancan | cancancan | `cancan` | 5h | DONE |
| W4 | W4-B · friendly-id | friendly_id | `friendly-id` | 4h | DONE |
| W4 | W4-C · mail | mail | `mail` | 8h | DONE |
| W4 | W4-D · experiments | scientist + wisper | `scientist`, `wisper` | 5h | DONE |
| W4 | W4-E · request-store | request_store | `request-store` | 3h | DONE |
| W4 | W4-F · http-text | http_accept_language + data_uri | `accept-language`, `data-uri` | 4h | DONE |
| W5 | W5-A · gemstack | integration example | `examples/axum-gemstack` | 4h | DONE |
| W6 | W6-A · pundit | pundit | `pundit` | 5h | DONE |
| W6 | W6-B · jwt-auth | jwt / knock | `jwt-auth` | 6h | DONE |
| W6 | W6-C · validation | dry-validation | `validation` | 6h | DONE |
| W6 | W6-D · settings | config | `settings` | 5h | DONE |
| W6 | W6-E · paper-trail | paper_trail | `paper-trail` | 6h | DONE |
| W6 | W6-F · security+clock | strong_password + timecop | `strong-password`, `timecop` | 6h | DONE |

Total board: **35 cards (24 wave cards + W5 integration + 6 Wave 6 cards + 4
Wave 7 cards), 41 catalog crates, ~175 estimated hours (129h + 34h + 12h)**.
Backlog below adds 56 remaining gems after Wave 7 moved four onto the board.

### Top 20 wave (2026-12-16)

| Wave | Card | Ports (gem) | Crate(s) | Est. | Status |
|---|---|---|---|---|---|
| Top 20 | omniauth | omniauth | `omniauth` | — | DONE |
| Top 20 | doorkeeper | doorkeeper | `doorkeeper` | — | DONE |
| Top 20 | jbuilder | jbuilder | `jbuilder` | — | DONE |
| Top 20 | httparty | httparty | `httparty` | — | DONE |
| Top 20 | carrierwave | carrierwave | `carrierwave` | — | DONE |
| Top 20 | public-activity | public-activity | `public-activity` | — | DONE |
| Top 20 | enumerize | enumerize | `enumerize` | — | DONE |
| Top 20 | view-component | view-component | `view-component` | — | DONE |
| Top 20 | rack-cors | rack-cors | `rack-cors` | — | DONE |
| Top 20 | impressionist | impressionist | `impressionist` | — | DONE |
| Top 20 | useragent | useragent | `useragent` | — | DONE |
| Top 20 | noticed | noticed | `noticed` | — | DONE |
| Top 20 | lograge | lograge | `lograge` | — | DONE |
| Top 20 | meta-tags | meta-tags | `meta-tags` | — | DONE |
| Top 20 | strong-migrations | strong-migrations | `strong-migrations` | — | DONE |
| Top 20 | counter-cache | counter-cache | `counter-cache` | — | DONE |
| Top 20 | dry-types | dry-types | `dry-types` | — | DONE |
| Top 20 | mobility | mobility | `mobility` | — | DONE |
| Top 20 | dry-monads | dry-monads | `dry-monads` | — | DONE |
| Top 20 | vcr | vcr | `vcr` | — | DONE |

### Wave 7 wave (2026-12-16)

| Wave | Card | Ports (gem) | Crate(s) | Est. | Status |
|---|---|---|---|---|---|
| W7 | W7-A · html-entities | htmlentities | `html-entities` | 3h | DONE |
| W7 | W7-B · truncate-html | truncate_html | `truncate-html` | 3h | DONE |
| W7 | W7-C · rolify | rolify | `rolify` | 3h | DONE |
| W7 | W7-D · wizard | wicked | `wizard` | 3h | DONE |

## Cards

Each card: owns only these paths; reads `AGENTS.md`, `TASKS.md`,
`docs/CONTRACTS.md` and the frozen root Cargo files; never edits root files,
`Cargo.toml`/`Cargo.lock`, sibling crates or other docs. Every card's
acceptance is its contract test suite (including crate README and runnable
doctest) plus clippy `-D warnings` and `cargo fmt -p <crates>`.

### Wave 1 — core data, text and security primitives

- **W1-A · inflector** — owns `crates/inflector/**`; ports ActiveSupport::Inflector
  (pluralize, singularize, camelize, underscore, humanize, titleize, tableize,
  classify, dasherize, demodulize, deconstantize, foreign_key, parameterize,
  ordinalize). Contract: `docs/CONTRACTS.md` § W1-A. Est. 4h. Deps: none beyond
  `deunicode`.
- **W1-B · hashid** — owns `crates/hashid/**`; faithful Hashids codec with salt,
  min length, custom alphabet and official reference vectors. Contract § W1-B.
  Est. 3h. Deps: none.
- **W1-C · money** — owns `crates/money/**`; ISO 4217 currency table, Money
  arithmetic/allocation/format/parse, exchange rates, serde. Contract § W1-C.
  Est. 6h. Deps: serde, thiserror.
- **W1-D · rotp** — owns `crates/rotp/**`; Base32, HOTP/TOTP RFC 4226/6238
  vectors, drift window, otpauth URI. Contract § W1-D. Est. 4h. Deps: hmac,
  sha1, sha2, thiserror.
- **W1-E · email-address** — owns `crates/email-address/**`; strict parse,
  mailbox/tag/domain, provider detection, canonical, redact. Contract § W1-E.
  Est. 4h. Deps: thiserror.
- **W1-F · public-suffix** — owns `crates/public-suffix/**`; vendored real PSL
  file, Domain parsing with wildcard/exception/private rules, IDN. Contract
  § W1-F. Est. 4h. Deps: idna, thiserror. Needs network once to download the
  PSL data file into the crate.

### Wave 2 — scheduling, media sniffing, web plumbing

- **W2-A · fugit** — owns `crates/fugit/**`; cron parse/eval (5/6 fields,
  names, L, nL, #, macros), Fugit::Duration, EtOrbi subset. Contract § W2-A.
  Est. 6h. Deps: chrono, thiserror (the unused `chrono-tz` dependency was
  removed in W5).
- **W2-B · ice-cube** — owns `crates/ice-cube/**`; recurrence rules, schedules,
  exceptions, RRULE parse/serialize. Contract § W2-B. Est. 8h. Deps: chrono,
  thiserror.
- **W2-C · media** — owns `crates/fastimage/**` and `crates/marcel/**`; image
  dimension/format/animation sniffing and MIME detection by magic/extension.
  Contract § W2-C. Est. 6h.
- **W2-D · secure-headers** — owns `crates/secure-headers/**`; security header
  policy builders, CSP, HSTS, permissions policy, optional axum middleware.
  Contract § W2-D. Est. 5h. Deps: http, optional axum.
- **W2-E · turbo-rails** — owns `crates/turbo-rails/**`; turbo-stream builder and
  helpers, turbo-frame tags, request detection, optional axum responses.
  Contract § W2-E. Est. 4h. Deps: http, optional axum.
- **W2-F · pagy** — owns `crates/pagy/**`; pagination math, overflow modes,
  series with gaps, metadata, Link header, optional axum extractor. Contract
  § W2-F. Est. 5h. Deps: serde, serde_json, form_urlencoded, thiserror, optional
  axum.

### Wave 3 — flows, serializers, queries, crypto, formats

- **W3-A · flow** — owns `crates/state-machine/**` and `crates/interactor/**`;
  aasm-shaped state machine (states/events/guards/callbacks/history) and
  interactor-shaped service objects with organizer + reverse rollback.
  Contract § W3-A. Est. 8h. Deps: serde_json, thiserror.
- **W3-B · blueprinter** — owns `crates/blueprinter/**`; JSON presenters with
  fields, identifier, views, associations, roots, render-many. Contract § W3-B.
  Est. 5h. Deps: serde_json, thiserror.
- **W3-C · ransack** — owns `crates/ransack/**`; `q[...]` query parsing,
  predicate evaluation over JSON records, OR groups, multi-key sorting.
  Contract § W3-C. Est. 6h. Deps: serde_json, form_urlencoded, thiserror.
- **W3-D · lockbox** — owns `crates/lockbox/**`; AES-256-GCM encryption with
  context AAD, base64 keys, HMAC blind indexes, redacted Debug. Contract § W3-D.
  Est. 4h. Deps: aes-gcm, hmac, sha2, base64, getrandom, thiserror.
- **W3-E · calendar** — owns `crates/icalendar/**` and `crates/vcard/**`;
  RFC 5545 calendar/event/todo/alarm parse + generate with folding; vCard 3.0 /
  4.0 parse + generate. Contract § W3-E. Est. 8h. Deps: chrono, chrono-tz,
  thiserror.
- **W3-F · timekit** — owns `crates/working-hours/**` and
  `crates/chronic-duration/**`; working-hours arithmetic with ranges/holidays,
  human duration parse/format (short/long/clock). Contract § W3-F. Est. 6h.
  Deps: chrono, thiserror.

### Wave 4 — authorization, slugs, email, experiments, request plumbing

- **W4-A · cancan** — owns `crates/cancan/**`; allow/deny rules with conditions,
  wildcards, last-rule-wins, `can` / `can_record` / `authorize` /
  `accessible_by`. Contract § W4-A. Est. 5h. Deps: serde_json, thiserror.
- **W4-B · friendly-id** — owns `crates/friendly-id/**`; Slugger (parameterize,
  truncation, reserved words, uniqueness) and SlugHistory (history + finder).
  Depends on W1-A `inflector` contract. Contract § W4-B. Est. 4h. Deps:
  inflector (path), thiserror.
- **W4-C · mail** — owns `crates/mail/**`; RFC 5322 + MIME parsing: headers,
  RFC 2047, addresses, dates, multipart (nested), base64/QP, charsets,
  attachments, text/html bodies. Contract § W4-C. Est. 8h. Deps: chrono,
  base64, thiserror.
- **W4-D · experiments** — owns `crates/scientist/**` and `crates/wisper/**`;
  scientist experiment runner with comparator/ignore/raise modes and typed
  pub/sub EventBus. Contract § W4-D. Est. 5h. Deps: thiserror.
- **W4-E · request-store** — owns `crates/request-store/**`; tokio task-local
  key-value store with scope and optional axum middleware. Contract § W4-E.
  Est. 3h. Deps: tokio, serde_json, optional axum.
- **W4-F · http-text** — owns `crates/accept-language/**` and
  `crates/data-uri/**`; Accept-Language parsing + negotiation and data URI
  parse/build. Contract § W4-F. Est. 4h. Deps: base64, thiserror.

### Wave 5 — integration (integrator)

- **W5-A · gemstack** — owns `examples/axum-gemstack/**` and the root
  `README.md`/`TASKS.md` status updates. Builds a small Axum JSON/HTML app that
  composes `pagy`, `secure-headers`, `turbo-rails`, `request-store`,
  `blueprinter`, `ransack`, `accept-language`, `money`, `inflector`,
  `email-address`, `data-uri`, `hashid`, `cancan`. Acceptance: `cargo test -p
  axum-gemstack` and `cargo run -p axum-gemstack` starts and answers a request.
  Est. 4h.

### Wave 6 — backlog start: auth, validation, config, auditing, security, clock

- **W6-A · pundit** — owns `crates/pundit/**`; policy trait, `can`, `authorize`,
  default and custom scope filtering, and Pundit-style verification flags.
  Contract § W6-A. Est. 5h. Deps: serde_json, thiserror.
- **W6-B · jwt-auth** — owns `crates/jwt-auth/**`; HS256/HS384/HS512 JWT
  encode/decode, claim validation, revocation list, and optional axum bearer
  extractor. Contract § W6-B. Est. 6h. Deps: hmac, sha2, base64, serde,
  serde_json, thiserror, optional axum.
- **W6-C · validation** — owns `crates/validation/**`; declarative object/array
  schema builder with typed fields, constraints, nested paths and error messages.
  Contract § W6-C. Est. 6h. Deps: serde_json, thiserror.
- **W6-D · settings** — owns `crates/settings/**`; layered JSON config, deep
  merge, dot-path typed access, and prefixed environment overrides. Contract
  § W6-D. Est. 5h. Deps: serde, serde_json, thiserror.
- **W6-E · paper-trail** — owns `crates/paper-trail/**`; version snapshots,
  diffs, restore, in-memory store and store trait for create/update/destroy
  history. Contract § W6-E. Est. 6h. Deps: serde, serde_json, chrono, thiserror.
- **W6-F · security+clock** — owns `crates/strong-password/**` and
  `crates/timecop/**`; password policy with common-password, repeat and
  sequence checks; injectable clock plus thread-local freeze/travel for tests.
  Contract § W6-F. Est. 6h. Deps: thiserror; chrono.

### Wave 7 — backlog next: entities, HTML truncation, roles, wizards

- **W7-A · html-entities** — owns `crates/html-entities/**`; named entity table,
  decimal and hexadecimal numeric entities, HTML5 Windows-1252 mapping,
  invalid-code-point replacement, `encode`, `encode_non_ascii` and `lookup`.
  Contract § Wave 7 (rail). Est. 3h. Deps: none.
- **W7-B · truncate-html** — owns `crates/truncate-html/**`; HTML-aware
  visible-character truncation with entity units, quoted attributes, void and
  self-closing tags, balanced closing tags, word-boundary backup and escaped
  ellipsis. Contract § Wave 7 (rail). Est. 3h. Deps: none.
- **W7-C · rolify** — owns `crates/rolify/**`; `Resource`, `RoleStore`,
  global and scoped grants, revokes, normalisation, subject/role/resource
  queries and typed validation errors. Contract § Wave 7 (rail). Est. 3h.
  Deps: none.
- **W7-D · wizard** — owns `crates/wizard/**`; ordered step validation, next,
  previous, peek, `go_to`, first-visit tracking, finish state, restart and
  typed `WizardError`. Contract § Wave 7 (rail). Est. 3h. Deps: none.

## Backlog — next boards (not on this board yet)

Sizes: S ≈ 1–3h, M ≈ 4–8h, L ≈ 9–20h. Target names are crate-name proposals.
Gems already ported elsewhere in the Bindles set (`active-job`, `toggles`,
`fictory`, `rack-attack`, `inbound-email`, `ironauth`, the `iron-*` crates and
the extra standalone crates `acts-as-list`, `ancestry`, `double-entry`,
`taggable`, `interactor` hooks and `wisper` listeners) are marked done or not
repeated here. Rows marked `—` or `(done: ...)` are already delivered; the
remaining rows are open targets.

### ActiveRecord, persistence and data shapes

| Gem | Target crate | Size | Notes |
|---|---|---|---|
| paranoia / discard | `soft-delete` | S | Soft-delete scope + restore helpers over records |
| acts-as-taggable-on | (done: `taggable`) | — | Standalone `Bindles/taggable`: tag lists, counts and queries. |
| acts_as_list | (done: `acts-as-list`) | — | Standalone `Bindles/acts-as-list`: dense positions and moves. |
| ancestry | (done: `ancestry`) | — | Standalone `Bindles/ancestry`: materialized paths and tree operations. |
| closure_tree | `closure-tree` | M | Closure-table tree structure and rebuild helpers |
| awesome_nested_set | `nested-set` | M | Nested-set left/right/level operations |
| ranked-model | `ranked-model` | S | Ranked lists with sparse positions |
| pg_search | `pg-search` | M | tsvector/trigram query builder |
| strong_migrations | (done: `strong-migrations`) | — | Migration linter on the top-20 board. |
| marginalia | `marginalia` | S | SQL comment annotations for request/job context |
| scenic | `scenic` | S | Database view migrations with reversible up/down |
| fx | `fx` | S | Database function/trigger migrations |
| data-migrate | `data-migrate` | S | Ordered data migration runner |
| seed_dump | `seed-dump` | S | Export records to seed scripts/fixtures |
| annotate | `annotate` | S | Schema comments for model files |
| activerecord-import | `bulk-import` | M | Batched insert/upsert planning helpers |
| logidze | `logidze` | M | JSON change history + time-travel queries |
| goldiloader / bullet | `n-plus-one` | M | Query logging + N+1 detection heuristics |
| store_model / jsonb_accessor | `jsonb-accessor` | M | Typed accessors over JSON/JSONB columns |
| validates_timeliness | `timeliness` | S | Date/time/duration validation predicates |

### Auth, security, crypto

| Gem | Target crate | Size | Notes |
|---|---|---|---|
| rolify | `rolify` | — | Done in Wave 7. |
| doorkeeper | (done: `doorkeeper`) | — | OAuth2 provider core on the top-20 board. |
| omniauth | (done: `omniauth`) | — | Provider registry and callback parsing on the top-20 board. |
| attr_encrypted | `attr-encrypted` | S | Attribute-level encryption on top of `lockbox` primitives |
| blind_index | `blind-index` | S | Standalone blind index (already partly in `lockbox`) |
| rack-cors | (done: `rack-cors`) | — | CORS policy and middleware on the top-20 board. |
| rack-mini-profiler | `mini-profiler` | M | Request timing breakdowns, server+HTML snippets |
| recaptcha | `recaptcha` | S | Verify reCAPTCHA/hCaptcha tokens via HTTP transport trait |
| rack-attack | (already `Bindles/rack-attack`) | — | Throttling: existing repo, keep aligned |
| webauthn-ruby | `webauthn` | L | Ceremony verification (iron-auth-passkey overlaps) |
| rotp | (done on board) | — | `rotp` crate |

### Content, text, formats

| Gem | Target crate | Size | Notes |
|---|---|---|---|
| rails-html-sanitizer / loofah | `html-sanitizer` | L | Allowlist sanitizer on html5ever/lol_html; security-critical |
| sanitize | `sanitize` | M | Configurable sanitizer rules built on the same engine |
| redcarpet | `redcarpet` | M | Markdown renderer with options, tables, footnotes |
| commonmarker | `commonmarker` | M | CommonMark + GFM extensions |
| premailer-rails | `premailer` | L | Inline CSS into HTML emails, CSS selector matching |
| roadie | `roadie` | L | Email CSS inlining + URL rewriting |
| inline_svg | `inline-svg` | S | Inline SVG files with sanitize/class/aria helpers |
| truncate_html | `truncate-html` | — | Done in Wave 7. |
| htmlentities | `html-entities` | — | Done in Wave 7. |
| twitter-text | `twitter-text` | M | Extract mentions/hashtags/URLs, weighted length, validate |
| jbuilder | (done: `jbuilder`) | — | JSON template builder DSL on the top-20 board. |
| jsonapi-serializer | `jsonapi-serializer` | M | JSON:API compound documents, links, meta |
| view_component | (done: `view-component`) | — | Component structs with templates and slots on the top-20 board. |
| cells | `cells` | M | View models with partial rendering |
| draper | `draper` | S | Decorators/presenters |
| liquid | `liquid` | L | Liquid template engine (Shopify) |
| phonelib | `phonelib` | L | Phone parsing/formatting with metadata |
| postal | `postal` | M | Address parsing/normalization |
| countries | `countries` | S | ISO country data + helpers |
| addressable | `addressable` | M | URI templates, normalization, query parsing |
| referer-parser | `referer-parser` | M | Referrer/campaign attribution data |
| browser | `browser` | M | User-agent browser/platform/device detection |
| user_agent_parser | `user-agent-parser` | M | UA family/OS/device parser |
| mini_mime | `mini-mime` | S | Extension lookups (complements `marcel`) |
| rqrcode | `rqrcode` | M | QR code generation (SVG/ASCII) |
| prawn | `prawn` | L | PDF generation (text, tables, images) |
| caxlsx / axlsx | `caxlsx` | L | XLSX generation |
| roo | `roo` | M | Spreadsheet reading (calamine exists) |

### Time, scheduling, locales, money

| Gem | Target crate | Size | Notes |
|---|---|---|---|
| chronic | `chronic` | L | Natural-language date/time parsing |
| business_time | `business-time` | M | Business day arithmetic |
| holidays | `holidays` | M | Holiday definitions by country/region |
| timezone | `timezone` | M | Lat/lng/address -> timezone lookup |
| eu_central_bank | `exchange-rates` | S | ECB rate feed parser on top of `money` |
| i18n-tasks | `i18n-tasks` | M | Missing/unused translation key audit |
| rails-i18n | `rails-i18n` | M | Locale data (dates, plurals, errors) |
| globalize / mobility | (done: `mobility`) | — | Translated attributes and fallbacks on the top-20 board. |
| geocoder | `geocoder` | M | Pluggable geocoding client + result normalization |
| monetize | (on board: `money`) | — | Parsing/currency detection in `money` |

### Jobs, events, architecture, testing

| Gem | Target crate | Size | Notes |
|---|---|---|---|
| sidekiq-cron | `sidekiq-cron` | M | Cron jobs on active-job Redis format (uses `fugit`) |
| sidekiq-unique-jobs | `unique-jobs` | M | Job uniqueness locks for active-job |
| sidekiq batches | `active-job-batches` | M | Batch callbacks on Sidekiq keys |
| light-service | `light-service` | S | Action pipelines with expects/promises/next_context |
| dry-monads | (done: `dry-monads`) | — | Result/Maybe/Try types on the top-20 board. |
| wisper-sidekiq | `wisper-async` | S | Async event delivery adapter for `wisper` |
| noticed | (done: `noticed`) | — | Notifications on the top-20 board. |
| public_activity | (done: `public-activity`) | — | Activity feed records on the top-20 board. |
| ahoy | `ahoy` | M | Visit/event analytics tracking |
| impressionist | (done: `impressionist`) | — | Impression counters on the top-20 board. |
| lograge | (done: `lograge`) | — | Structured request logs on the top-20 board. |
| request_store | (done on board) | — | `request-store` crate |
| reform | `reform` | M | Form objects: validation + population + sync |
| wicked | `wizard` | — | Done in Wave 7. |
| scientist | (done on board) | — | `scientist` crate |
| interactor | (done on board) | — | `interactor` crate |
| factory_bot | (existing `Bindles/fictory`) | — | Fixtures/factories: existing repo |
| webmock / vcr | `http-replay` | L | HTTP stub/record-replay for tests |
| climate_control | `env-guard` | S | Scoped env var overrides for tests |

### Board totals

- Board: 35 cards (24 wave cards + W5 integration + 6 Wave 6 cards + 4 Wave 7
  cards), 41 catalog crates, ~175h estimated (129h + 34h + 12h); waves W1–W7.
- Backlog: 62 open gems remain after marking the rows delivered by the
  workspace crates and the six extra standalone Rails ports; 26 rows are done
  or already covered by existing repositories.
- Combined workload: 150 planned targets remain across both workspaces (62
  Rails gems and 88 Python packages); they are listed as not started in
  `docs/PORT_READINESS.md`.

