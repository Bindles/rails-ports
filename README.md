# rails-ports

Rails ecosystem gems, rebuilt as small Rust crates for the Axum, Iron and
Laravel Rust side of the world. One crate per gem, framework-agnostic core,
optional `axum` feature where a web integration makes sense.

Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports) alongside
`active-job`, `toggles`, `inbound-email`, `fictory` and `iron`.

**Status:** 0.1.0 delivered — the original 25 cards (30 crates), the 6 Wave 6
backlog cards (7 crates), Wave 7 (4 cards: 4 crates) and the top 20 Rails gems
wave (20 crates) are done: 61 crates in this workspace, an Axum example app,
and a backlog of more gems for the next boards. Two performance and redundancy
polish passes optimized hot paths and reduced temporary allocations across both
workspaces without changing public contracts. A full testing, polish and
documentation pass then reviewed all 100 workspace ports, fixed edge-case
defects, added regression tests, and expanded every README with complete API,
behaviour, error and limit details; see
[`docs/POLISH_CHECKLIST.md`](docs/POLISH_CHECKLIST.md) and the delivery log in
[`TASKS.md`](TASKS.md). Workspace CI runs fmt, clippy
(`-D warnings`) and `cargo test --workspace --all-features --locked`. See
[`TASKS.md`](TASKS.md) for the board, estimates, wave plan, delivery log and
backlog, and [`docs/CONTRACTS.md`](docs/CONTRACTS.md) for the public API
contracts of the ordered waves.

**Published:** 61 of 61 workspace Rails crates and
39 of 39 Python crates have live standalone GitHub
repositories. All 100 workspace
crates document every public item with Rust doc comments and enable
`#![warn(missing_docs)]`; strict rustdoc checks pass in both workspaces. The
20 top-20 Rails gem crates also live in this workspace
under `crates/<name>` with READMEs, tests, guides, posts and source archives.
All of them have live standalone repositories. See the [unified port catalog](docs/PORT_CATALOG.md) for one detailed
list of every port and the [readiness audit](docs/PORT_READINESS.md)
for completeness and gaps, plus the
[port map](https://bindles-rust-ports-7k5h3q.freebuff.site/map), [web catalog](https://bindles-rust-ports-7k5h3q.freebuff.site/catalog),
[docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/), [blog](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/),
[`docs/PUBLICATION.md`](docs/PUBLICATION.md) and
[`Bindles/rust-ports/TOP20.md`](https://github.com/Bindles/rust-ports/blob/main/TOP20.md)
for every crate and link.

## Install

No crate is on crates.io yet. Inside this workspace use path dependencies; each
crate with a live standalone GitHub repository also installs from git. Each
crate README has its own
install line and Online links. Example:

```toml
[dependencies]
money = { path = "crates/money" }
pagy = { path = "crates/pagy", features = ["axum"] }
```

The workspace uses Rust 1.85 or newer, edition 2021. Tests and checks run
offline against the committed `Cargo.lock`.

## Crates on this board (61)
| Area | Crate | Ports | Axum feature |
|---|---|---|---|
| Text | [`inflector`](crates/inflector/README.md) | ActiveSupport::Inflector | — |
| Text | [`email-address`](crates/email-address/README.md) | email_address | — |
| Text | [`public-suffix`](crates/public-suffix/README.md) | public_suffix | — |
| Text | [`accept-language`](crates/accept-language/README.md) | http_accept_language | — |
| Text | [`html-entities`](crates/html-entities/README.md) | htmlentities | — |
| Text | [`truncate-html`](crates/truncate-html/README.md) | truncate_html | — |
| Security | [`rotp`](crates/rotp/README.md) | rotp | — |
| Security | [`lockbox`](crates/lockbox/README.md) | lockbox | — |
| Security | [`secure-headers`](crates/secure-headers/README.md) | secure_headers | middleware |
| Security | [`omniauth`](crates/omniauth/README.md) | omniauth | — |
| Security | [`doorkeeper`](crates/doorkeeper/README.md) | doorkeeper | — |
| Security | [`jwt-auth`](crates/jwt-auth/README.md) | jwt / knock | extractor |
| Security | [`strong-password`](crates/strong-password/README.md) | strong_password | — |
| Auth | [`pundit`](crates/pundit/README.md) | pundit | — |
| Auth | [`rolify`](crates/rolify/README.md) | rolify | — |
| Data | [`hashid`](crates/hashid/README.md) | hashids / hashid-rails | — |
| Data | [`money`](crates/money/README.md) | money + monetize | — |
| Data | [`blueprinter`](crates/blueprinter/README.md) | blueprinter | — |
| Data | [`ransack`](crates/ransack/README.md) | ransack | — |
| Data | [`cancan`](crates/cancan/README.md) | cancancan | — |
| Data | [`friendly-id`](crates/friendly-id/README.md) | friendly_id | — |
| Data | [`mail`](crates/mail/README.md) | mail (core) | — |
| Data | [`public-activity`](crates/public-activity/README.md) | public_activity | — |
| Data | [`enumerize`](crates/enumerize/README.md) | enumerize | — |
| Data | [`strong-migrations`](crates/strong-migrations/README.md) | strong_migrations | — |
| Data | [`counter-cache`](crates/counter-cache/README.md) | counter_culture | — |
| Data | [`dry-types`](crates/dry-types/README.md) | dry-types | — |
| Data | [`mobility`](crates/mobility/README.md) | mobility | — |
| Data | [`dry-monads`](crates/dry-monads/README.md) | dry-monads | — |
| Data | [`vcr`](crates/vcr/README.md) | vcr | — |
| Data | [`validation`](crates/validation/README.md) | dry-validation | — |
| Data | [`settings`](crates/settings/README.md) | config | — |
| Data | [`paper-trail`](crates/paper-trail/README.md) | paper_trail | — |
| Formats | [`jbuilder`](crates/jbuilder/README.md) | jbuilder | — |
| Formats | [`fastimage`](crates/fastimage/README.md) | fastimage | — |
| Formats | [`marcel`](crates/marcel/README.md) | marcel | — |
| Formats | [`icalendar`](crates/icalendar/README.md) | icalendar | — |
| Formats | [`vcard`](crates/vcard/README.md) | vcard | — |
| Formats | [`data-uri`](crates/data-uri/README.md) | data_uri | — |
| Time | [`fugit`](crates/fugit/README.md) | fugit | — |
| Time | [`ice-cube`](crates/ice-cube/README.md) | ice_cube | — |
| Time | [`working-hours`](crates/working-hours/README.md) | working_hours | — |
| Time | [`chronic-duration`](crates/chronic-duration/README.md) | chronic_duration | — |
| Time | [`timecop`](crates/timecop/README.md) | timecop | — |
| Flow | [`state-machine`](crates/state-machine/README.md) | aasm | — |
| Flow | [`interactor`](crates/interactor/README.md) | interactor | — |
| Flow | [`scientist`](crates/scientist/README.md) | scientist | — |
| Flow | [`wisper`](crates/wisper/README.md) | wisper | — |
| Flow | [`wizard`](crates/wizard/README.md) | wicked | — |
| Web | [`pagy`](crates/pagy/README.md) | pagy | extractor |
| Web | [`turbo-rails`](crates/turbo-rails/README.md) | turbo-rails | responses |
| Web | [`request-store`](crates/request-store/README.md) | request_store | middleware |
| Web | [`httparty`](crates/httparty/README.md) | httparty | — |
| Web | [`carrierwave`](crates/carrierwave/README.md) | carrierwave | — |
| Web | [`view-component`](crates/view-component/README.md) | view_component | — |
| Web | [`rack-cors`](crates/rack-cors/README.md) | rack-cors | — |
| Web | [`impressionist`](crates/impressionist/README.md) | impressionist | — |
| Web | [`useragent`](crates/useragent/README.md) | useragent | — |
| Web | [`noticed`](crates/noticed/README.md) | noticed | — |
| Web | [`lograge`](crates/lograge/README.md) | lograge | — |
| Web | [`meta-tags`](crates/meta-tags/README.md) | meta-tags | — |

## Example app
[`examples/axum-gemstack`](examples/axum-gemstack/README.md) composes 13 of the
crates in one Axum router: security headers and request-store middleware,
CanCan-style authorization, Ransack `q[...]` filtering and sorting, Pagy
pagination with `Link` headers, Blueprinter JSON views with Hashids ids, Turbo
Streams and Turbo Frames, and a profile route using Accept-Language, Money,
Inflector, EmailAddress and DataUri.

```sh
cargo run -p axum-gemstack    # http://127.0.0.1:3000
curl -i http://127.0.0.1:3000/health
curl -i 'http://127.0.0.1:3000/posts?page=1&per=2&q%5Bs%5D=likes%20desc'
```

## Run the checks

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings
cargo test --workspace --all-features --locked --offline
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked --offline
```

## Layout

```text
crates/<crate>/          one port per crate: src/, tests/, README.md, Cargo.toml
examples/axum-gemstack/  Axum integration example (README.md, src/, tests/)
docs/CONTRACTS.md        public API contract of every crate on the board
docs/POLISH_CHECKLIST.md full testing, polish and documentation checklist for all 100 ports
docs/PUBLICATION.md      publication map and site links
TASKS.md                 the board (35 cards: 24 wave cards + W5 + 6 Wave 6 cards + 4 Wave 7 cards, plus the top 20 wave) and backlog
AGENTS.md                card rules for agents
```

## License

MIT. Public Suffix List data in `crates/public-suffix/data/` is MPL 2.0 from
<https://publicsuffix.org>.

[site-map]: https://bindles-rust-ports-7k5h3q.freebuff.site/map
[site-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/
[site-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/
