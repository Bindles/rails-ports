# Full testing and polish checklist

Completed scope: all **100 workspace ports** — 61 Rails crates (41 catalog +
20 top-20) and 39 Python crates — plus both Axum example apps. Later in the same
release the 6 extra standalone Rails ports were polished in `remote-ports/`,
`iron` was added to the map and unified catalog, and all 112 existing ports
were audited in [`PORT_READINESS.md`](PORT_READINESS.md). The 4 earlier Rust
crates and the `ironauth` Go port keep their shared site pages; their CI and
remaining gaps are recorded in that readiness audit.

## Task list

- [x] Run baseline full gates in both workspaces (fmt, clippy `-D warnings`,
  workspace tests, strict rustdoc).
- [x] Audit and polish all 20 top-20 Rails crates in depth: edge-case fixes,
  regression tests, full reference READMEs.
- [x] Audit and polish all 41 Rails catalog crates: bug fixes, missing
  edge-case tests, API/behaviour/limit documentation.
- [x] Audit and polish all 39 Python-port crates: bug fixes, missing edge-case
  tests, API/behaviour/limit documentation.
- [x] Run both Axum example apps through the workspace test suites.
- [x] Compile and run every runnable Rust code example in all 100 crate
  READMEs (177 blocks: 127 Rails + 50 Python) in a temporary workspace harness;
  two pre-existing `rust,ignore` sketches (`jwt-auth`, `turbo-rails`) are
  intentionally excluded.
- [x] Update contract clarifications, root READMEs, task boards, catalog and
  publication generators.
- [x] Regenerate `docs/PORT_CATALOG.md`, `docs/PUBLICATION.md`, the static site
  and map; run site tests and link checker; deploy preview and production.
- [x] Sync the site, map and all 100 standalone crate repositories via their
  `Sync published files` workflows; verify remote files match the built trees;
  clean temporary deploy files. (The workspace push triggers its CI workflow.)

## Final local verification

| Check | Rails workspace | Python workspace |
|---|---|---|
| `cargo fmt --all -- --check` | pass | pass |
| `cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings` | pass | pass |
| `cargo test --workspace --all-features --locked --offline` | 1363 passed, 0 failed, 1 ignored | 1135 passed, 0 failed |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked --offline` | pass | pass |
| Runnable README Rust blocks executed | 127 passed (2 `rust,ignore` sketches excluded) | 50 passed |

The single ignored test is the existing `request-store` `rust,ignore` Axum
doctest; the equivalent middleware path is covered by the Axum integration
tests. Test function totals in the per-port tables exclude doctests, so the
`cargo test` totals above are higher.

Second pass (16 December 2026, after the workspace polish): the six extra
standalone Rails crates in `remote-ports/` pass `cargo fmt --check`, clippy with
`-D warnings`, tests and strict rustdoc (acts-as-list 7, ancestry 5,
double-entry 8 + 1 doc test, interactor 8 + 1 doc test, taggable 7,
wisper 5 tests). Both workspace gates were rerun after the changes:
1363 + 1135 tests passed, 0 failed, 1 ignored; clippy, fmt and strict rustdoc
are clean. `cargo audit` on the `iron` lockfile reported 7 advisories; that and
its Bench workflow failure are recorded as the only existing-port gap in
[`PORT_READINESS.md`](PORT_READINESS.md).

## Release verification

| Check | Result |
|---|---|
| `python3 tools/sync_workspace.py` | 112 catalog entries updated (includes `iron` and `docs/PORT_READINESS.md`) |
| `python3 tools/build_release.py` | 100 built crates, 100 repos, 106 crate archives (100 workspace + 6 extra) + site/bindles archives |
| Remote-extra crate checks | 6/6 crates pass fmt, clippy, tests and strict rustdoc (42 tests incl. 2 doc tests) |
| Site Bun tests | 237 passed, 0 failed |
| Site link checker | 232 pages, no broken internal links |
| Live catalog metadata | `112 entries · 112 live standalone` |
| Production deploy | succeeded and published; spot-checked `/docs/iron`, `/docs/ancestry`, `/blog/wisper-listeners-how-and-why` and archive hashes |
| Standalone repository sync | 6/6 extra Rails repos synced and raw files verified; 100 workspace repos unchanged from the earlier 647/647 sync |
| `Bindles/rust-ports` and `Bindles/bindles` | pushed; remote files match built site/map trees |
| Workspace push | `rails-ports` main includes `remote-ports/`, `docs/PORT_READINESS.md` and the 112-entry catalog |

## Key defects fixed in this pass

- **Rails:** checked `money` rounding overflow; non-finite `fugit` duration
  rejection; `marcel` BOM/whitespace XML and SVG sniffing; `secure-headers`
  policy-token and CSP-name sanitising; `icalendar`/`vcard` control-character
  sanitising; `mail` invalid media-type fallback; `request-store` request-id
  header validation; strict `data-uri` base64 padding; `settings` non-Unicode
  environment handling; checked `paper-trail` ids; `wizard` visit tracking;
  single-pass `view-component` placeholder rendering; namespaced
  `impressionist` unique views; `carrierwave` version/store-dir validation;
  `doorkeeper` registration validation and expiry saturation; atomic
  `counter-cache` updates and config replacement; `vcr` header-filter retroactive
  redaction; `useragent` version trimming and ordered custom rules; `httparty`
  blank-location and auth handling; `noticed` email-shape validation;
  `lograge` control-character escaping; `meta-tags` empty-title handling;
  `jbuilder` allocation-free rendering.
- **Python:** `bleach` numeric-entity protocol bypass; strict RFC 2822 years
  in `feedparser`; `dateutil` RRule nanosecond truncation and comma fractional
  seconds; `configparser` option trimming; `base58` 58–94 alphabet bounds;
  `humanize` large finite year formatting; `isodate` year formatting; strict base64url trailing
  bits in `itsdangerous` and `fernet`; `markdown` recursion cap; `requests`
  URL whitespace validation; `jwt` decode-order fix; `slugify` truncation
  boundary fix; overflow-safe `glom`/`jsonpointer` array indices.

## Port checklist

Every port below has passing tests, edge-case regression coverage, complete
rustdoc (`#![warn(missing_docs)]`, strict rustdoc clean), and a detailed
README with the required Install, Quick start, API, Tests and License sections
plus behaviour, error, example, divergence and limit notes where applicable
(runnable examples live in Quick start or a dedicated Examples section).

### Rails ports (61)

| Port | Layer | Test functions | README words | README sections | Status |
|---|---|---:|---:|---:|---|
| [`accept-language`](crates/accept-language/README.md) | Rails catalog | 29 | 572 | 7 | Tested · polished · documented |
| [`blueprinter`](crates/blueprinter/README.md) | Rails catalog | 30 | 792 | 8 | Tested · polished · documented |
| [`cancan`](crates/cancan/README.md) | Rails catalog | 23 | 648 | 7 | Tested · polished · documented |
| [`carrierwave`](crates/carrierwave/README.md) | Top-20 Rails | 14 | 1029 | 9 | Tested · polished · documented |
| [`chronic-duration`](crates/chronic-duration/README.md) | Rails catalog | 14 | 607 | 8 | Tested · polished · documented |
| [`counter-cache`](crates/counter-cache/README.md) | Top-20 Rails | 15 | 873 | 9 | Tested · polished · documented |
| [`data-uri`](crates/data-uri/README.md) | Rails catalog | 29 | 595 | 8 | Tested · polished · documented |
| [`doorkeeper`](crates/doorkeeper/README.md) | Top-20 Rails | 22 | 1192 | 9 | Tested · polished · documented |
| [`dry-monads`](crates/dry-monads/README.md) | Top-20 Rails | 14 | 910 | 9 | Tested · polished · documented |
| [`dry-types`](crates/dry-types/README.md) | Top-20 Rails | 14 | 777 | 9 | Tested · polished · documented |
| [`email-address`](crates/email-address/README.md) | Rails catalog | 32 | 585 | 7 | Tested · polished · documented |
| [`enumerize`](crates/enumerize/README.md) | Top-20 Rails | 14 | 805 | 9 | Tested · polished · documented |
| [`fastimage`](crates/fastimage/README.md) | Rails catalog | 33 | 782 | 9 | Tested · polished · documented |
| [`friendly-id`](crates/friendly-id/README.md) | Rails catalog | 40 | 857 | 7 | Tested · polished · documented |
| [`fugit`](crates/fugit/README.md) | Rails catalog | 28 | 1086 | 10 | Tested · polished · documented |
| [`hashid`](crates/hashid/README.md) | Rails catalog | 15 | 689 | 7 | Tested · polished · documented |
| [`html-entities`](crates/html-entities/README.md) | Rails catalog | 10 | 621 | 7 | Tested · polished · documented |
| [`httparty`](crates/httparty/README.md) | Top-20 Rails | 19 | 951 | 9 | Tested · polished · documented |
| [`icalendar`](crates/icalendar/README.md) | Rails catalog | 21 | 588 | 7 | Tested · polished · documented |
| [`ice-cube`](crates/ice-cube/README.md) | Rails catalog | 54 | 1008 | 8 | Tested · polished · documented |
| [`impressionist`](crates/impressionist/README.md) | Top-20 Rails | 14 | 813 | 9 | Tested · polished · documented |
| [`inflector`](crates/inflector/README.md) | Rails catalog | 16 | 689 | 8 | Tested · polished · documented |
| [`interactor`](crates/interactor/README.md) | Rails catalog | 14 | 652 | 7 | Tested · polished · documented |
| [`jbuilder`](crates/jbuilder/README.md) | Top-20 Rails | 13 | 807 | 9 | Tested · polished · documented |
| [`jwt-auth`](crates/jwt-auth/README.md) | Rails catalog | 28 | 960 | 7 | Tested · polished · documented |
| [`lockbox`](crates/lockbox/README.md) | Rails catalog | 27 | 693 | 8 | Tested · polished · documented |
| [`lograge`](crates/lograge/README.md) | Top-20 Rails | 14 | 733 | 9 | Tested · polished · documented |
| [`mail`](crates/mail/README.md) | Rails catalog | 31 | 696 | 7 | Tested · polished · documented |
| [`marcel`](crates/marcel/README.md) | Rails catalog | 17 | 608 | 9 | Tested · polished · documented |
| [`meta-tags`](crates/meta-tags/README.md) | Top-20 Rails | 14 | 796 | 9 | Tested · polished · documented |
| [`mobility`](crates/mobility/README.md) | Top-20 Rails | 16 | 850 | 9 | Tested · polished · documented |
| [`money`](crates/money/README.md) | Rails catalog | 25 | 589 | 7 | Tested · polished · documented |
| [`noticed`](crates/noticed/README.md) | Top-20 Rails | 13 | 794 | 9 | Tested · polished · documented |
| [`omniauth`](crates/omniauth/README.md) | Top-20 Rails | 16 | 1071 | 9 | Tested · polished · documented |
| [`pagy`](crates/pagy/README.md) | Rails catalog | 43 | 869 | 8 | Tested · polished · documented |
| [`paper-trail`](crates/paper-trail/README.md) | Rails catalog | 17 | 824 | 8 | Tested · polished · documented |
| [`public-activity`](crates/public-activity/README.md) | Top-20 Rails | 13 | 772 | 9 | Tested · polished · documented |
| [`public-suffix`](crates/public-suffix/README.md) | Rails catalog | 21 | 853 | 9 | Tested · polished · documented |
| [`pundit`](crates/pundit/README.md) | Rails catalog | 21 | 771 | 9 | Tested · polished · documented |
| [`rack-cors`](crates/rack-cors/README.md) | Top-20 Rails | 17 | 928 | 9 | Tested · polished · documented |
| [`ransack`](crates/ransack/README.md) | Rails catalog | 29 | 945 | 11 | Tested · polished · documented |
| [`request-store`](crates/request-store/README.md) | Rails catalog | 15 | 903 | 9 | Tested · polished · documented |
| [`rolify`](crates/rolify/README.md) | Rails catalog | 12 | 948 | 8 | Tested · polished · documented |
| [`rotp`](crates/rotp/README.md) | Rails catalog | 26 | 708 | 7 | Tested · polished · documented |
| [`scientist`](crates/scientist/README.md) | Rails catalog | 17 | 643 | 8 | Tested · polished · documented |
| [`secure-headers`](crates/secure-headers/README.md) | Rails catalog | 27 | 850 | 8 | Tested · polished · documented |
| [`settings`](crates/settings/README.md) | Rails catalog | 19 | 605 | 6 | Tested · polished · documented |
| [`state-machine`](crates/state-machine/README.md) | Rails catalog | 20 | 702 | 7 | Tested · polished · documented |
| [`strong-migrations`](crates/strong-migrations/README.md) | Top-20 Rails | 14 | 818 | 9 | Tested · polished · documented |
| [`strong-password`](crates/strong-password/README.md) | Rails catalog | 17 | 558 | 7 | Tested · polished · documented |
| [`timecop`](crates/timecop/README.md) | Rails catalog | 15 | 500 | 7 | Tested · polished · documented |
| [`truncate-html`](crates/truncate-html/README.md) | Rails catalog | 19 | 837 | 7 | Tested · polished · documented |
| [`turbo-rails`](crates/turbo-rails/README.md) | Rails catalog | 37 | 673 | 7 | Tested · polished · documented |
| [`useragent`](crates/useragent/README.md) | Top-20 Rails | 15 | 741 | 9 | Tested · polished · documented |
| [`validation`](crates/validation/README.md) | Rails catalog | 19 | 755 | 6 | Tested · polished · documented |
| [`vcard`](crates/vcard/README.md) | Rails catalog | 15 | 549 | 7 | Tested · polished · documented |
| [`vcr`](crates/vcr/README.md) | Top-20 Rails | 15 | 956 | 9 | Tested · polished · documented |
| [`view-component`](crates/view-component/README.md) | Top-20 Rails | 15 | 793 | 9 | Tested · polished · documented |
| [`wisper`](crates/wisper/README.md) | Rails catalog | 14 | 688 | 10 | Tested · polished · documented |
| [`wizard`](crates/wizard/README.md) | Rails catalog | 10 | 615 | 7 | Tested · polished · documented |
| [`working-hours`](crates/working-hours/README.md) | Rails catalog | 24 | 588 | 7 | Tested · polished · documented |

### Python ports (39)

| Port | Layer | Test functions | README words | README sections | Status |
|---|---|---:|---:|---:|---|
| [`babel`](python-ports/crates/babel/README.md) | Python catalog | 12 | 982 | 8 | Tested · polished · documented |
| [`base58`](python-ports/crates/base58/README.md) | Python catalog | 10 | 673 | 8 | Tested · polished · documented |
| [`bleach`](python-ports/crates/bleach/README.md) | Python catalog | 24 | 1385 | 8 | Tested · polished · documented |
| [`cachetools`](python-ports/crates/cachetools/README.md) | Python catalog | 32 | 1530 | 9 | Tested · polished · documented |
| [`configparser`](python-ports/crates/configparser/README.md) | Python catalog | 29 | 1065 | 8 | Tested · polished · documented |
| [`croniter`](python-ports/crates/croniter/README.md) | Python catalog | 29 | 1708 | 9 | Tested · polished · documented |
| [`dateutil`](python-ports/crates/dateutil/README.md) | Python catalog | 50 | 1797 | 8 | Tested · polished · documented |
| [`deepdiff`](python-ports/crates/deepdiff/README.md) | Python catalog | 29 | 1004 | 9 | Tested · polished · documented |
| [`dotenv`](python-ports/crates/dotenv/README.md) | Python catalog | 32 | 785 | 8 | Tested · polished · documented |
| [`feedparser`](python-ports/crates/feedparser/README.md) | Python catalog | 30 | 1103 | 8 | Tested · polished · documented |
| [`fernet`](python-ports/crates/fernet/README.md) | Python catalog | 20 | 1054 | 8 | Tested · polished · documented |
| [`filelock`](python-ports/crates/filelock/README.md) | Python catalog | 15 | 983 | 8 | Tested · polished · documented |
| [`glom`](python-ports/crates/glom/README.md) | Python catalog | 23 | 1050 | 10 | Tested · polished · documented |
| [`humanize`](python-ports/crates/humanize/README.md) | Python catalog | 23 | 1055 | 8 | Tested · polished · documented |
| [`inflect`](python-ports/crates/inflect/README.md) | Python catalog | 19 | 1033 | 8 | Tested · polished · documented |
| [`isodate`](python-ports/crates/isodate/README.md) | Python catalog | 39 | 1239 | 7 | Tested · polished · documented |
| [`itsdangerous`](python-ports/crates/itsdangerous/README.md) | Python catalog | 31 | 738 | 8 | Tested · polished · documented |
| [`jsonpatch`](python-ports/crates/jsonpatch/README.md) | Python catalog | 14 | 940 | 7 | Tested · polished · documented |
| [`jsonpointer`](python-ports/crates/jsonpointer/README.md) | Python catalog | 10 | 807 | 7 | Tested · polished · documented |
| [`jsonschema`](python-ports/crates/jsonschema/README.md) | Python catalog | 53 | 1802 | 7 | Tested · polished · documented |
| [`jwt`](python-ports/crates/jwt/README.md) | Python catalog | 50 | 1247 | 8 | Tested · polished · documented |
| [`markdown`](python-ports/crates/markdown/README.md) | Python catalog | 34 | 1085 | 7 | Tested · polished · documented |
| [`markupsafe`](python-ports/crates/markupsafe/README.md) | Python catalog | 21 | 547 | 7 | Tested · polished · documented |
| [`more-itertools`](python-ports/crates/more-itertools/README.md) | Python catalog | 28 | 811 | 7 | Tested · polished · documented |
| [`nanoid`](python-ports/crates/nanoid/README.md) | Python catalog | 15 | 658 | 8 | Tested · polished · documented |
| [`num2words`](python-ports/crates/num2words/README.md) | Python catalog | 15 | 864 | 8 | Tested · polished · documented |
| [`passlib`](python-ports/crates/passlib/README.md) | Python catalog | 23 | 865 | 7 | Tested · polished · documented |
| [`pyotp`](python-ports/crates/pyotp/README.md) | Python catalog | 23 | 800 | 6 | Tested · polished · documented |
| [`pyphen`](python-ports/crates/pyphen/README.md) | Python catalog | 11 | 854 | 7 | Tested · polished · documented |
| [`requests`](python-ports/crates/requests/README.md) | Python catalog | 35 | 1314 | 7 | Tested · polished · documented |
| [`schedule`](python-ports/crates/schedule/README.md) | Python catalog | 25 | 1209 | 7 | Tested · polished · documented |
| [`semver-lite`](python-ports/crates/semver-lite/README.md) | Python catalog | 10 | 708 | 7 | Tested · polished · documented |
| [`shortuuid`](python-ports/crates/shortuuid/README.md) | Python catalog | 19 | 740 | 9 | Tested · polished · documented |
| [`slugify`](python-ports/crates/slugify/README.md) | Python catalog | 21 | 856 | 7 | Tested · polished · documented |
| [`tabulate`](python-ports/crates/tabulate/README.md) | Python catalog | 36 | 1318 | 7 | Tested · polished · documented |
| [`tenacity`](python-ports/crates/tenacity/README.md) | Python catalog | 21 | 838 | 7 | Tested · polished · documented |
| [`titlecase`](python-ports/crates/titlecase/README.md) | Python catalog | 14 | 1329 | 7 | Tested · polished · documented |
| [`transitions`](python-ports/crates/transitions/README.md) | Python catalog | 20 | 1118 | 8 | Tested · polished · documented |
| [`werkzeug`](python-ports/crates/werkzeug/README.md) | Python catalog | 35 | 1253 | 8 | Tested · polished · documented |

### Example apps

| App | Workspace | Verification |
|---|---|---|
| `axum-gemstack` | Rails workspace | README documents 8 routes and 9 integration tests; workspace tests pass |
| `axum-pystack` | Python workspace | README documents all routes, JSON errors and state; workspace tests pass |

## Commands used

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings
cargo test --workspace --all-features --locked --offline
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked --offline
cd python-ports
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings
cargo test --workspace --all-features --locked --offline
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked --offline
```

Test-function total across the 100 ports: **2234**.
