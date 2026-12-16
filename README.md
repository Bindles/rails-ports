# rails-ports

Rails ecosystem gems, rebuilt as small Rust crates for the Axum, Iron and
Laravel Rust side of the world. One crate per gem, framework-agnostic core,
optional `axum` feature where a web integration makes sense.

Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports) alongside
`active-job`, `toggles`, `inbound-email`, `fictory` and `iron`.

**Status:** 0.1.0 delivered — all 31 cards (24 across 4 parallel waves, the
integration card and 6 Wave 6 backlog cards) are done: 37 crates, 910 passing
tests (1 ignored), an Axum example app, and a backlog of 60+ more gems for the
next boards. See
[`TASKS.md`](TASKS.md) for the board, estimates, wave plan, delivery log and
backlog, and [`docs/CONTRACTS.md`](docs/CONTRACTS.md) for every crate's public
API contract.

**Published:** all 37 crates are uploaded as standalone GitHub
repositories with READMEs, MIT licenses, CI workflows, source archives,
guides and how-and-why posts. See the [port map](https://bindles-rust-ports-7k5h3q.freebuff.site/map),
[docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/), [blog](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/) and
[`docs/PUBLICATION.md`](docs/PUBLICATION.md) for every repository and link.

## Install

No crate is on crates.io yet. Inside this workspace use path dependencies;
each crate's standalone GitHub repository installs from git. Each crate
README has its own install line and Online links. Example:

```toml
[dependencies]
money = { path = "crates/money" }
pagy = { path = "crates/pagy", features = ["axum"] }
```

The workspace uses Rust 1.85 or newer, edition 2021. Tests and checks run
offline against the committed `Cargo.lock`.

## Crates on this board (37)

| Area | Crate | Ports | Axum feature |
|---|---|---|---|
| Text | [`inflector`](crates/inflector/README.md) | ActiveSupport::Inflector | — |
| Text | [`email-address`](crates/email-address/README.md) | email_address | — |
| Text | [`public-suffix`](crates/public-suffix/README.md) | public_suffix | — |
| Text | [`accept-language`](crates/accept-language/README.md) | http_accept_language | — |
| Security | [`rotp`](crates/rotp/README.md) | rotp | — |
| Security | [`lockbox`](crates/lockbox/README.md) | lockbox | — |
| Security | [`secure-headers`](crates/secure-headers/README.md) | secure_headers | middleware |
| Security | [`jwt-auth`](crates/jwt-auth/README.md) | jwt / knock | extractor |
| Security | [`strong-password`](crates/strong-password/README.md) | strong_password | — |
| Auth | [`pundit`](crates/pundit/README.md) | pundit | — |
| Data | [`hashid`](crates/hashid/README.md) | hashids / hashid-rails | — |
| Data | [`money`](crates/money/README.md) | money + monetize | — |
| Data | [`blueprinter`](crates/blueprinter/README.md) | blueprinter | — |
| Data | [`ransack`](crates/ransack/README.md) | ransack | — |
| Data | [`cancan`](crates/cancan/README.md) | cancancan | — |
| Data | [`friendly-id`](crates/friendly-id/README.md) | friendly_id | — |
| Data | [`mail`](crates/mail/README.md) | mail (core) | — |
| Data | [`validation`](crates/validation/README.md) | dry-validation | — |
| Data | [`settings`](crates/settings/README.md) | config | — |
| Data | [`paper-trail`](crates/paper-trail/README.md) | paper_trail | — |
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
| Web | [`pagy`](crates/pagy/README.md) | pagy | extractor |
| Web | [`turbo-rails`](crates/turbo-rails/README.md) | turbo-rails | responses |
| Web | [`request-store`](crates/request-store/README.md) | request_store | middleware |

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
TASKS.md                 the board (31 cards: 24 wave cards + W5 + 6 Wave 6 cards) and backlog
AGENTS.md                card rules for agents
```

## License

MIT. Public Suffix List data in `crates/public-suffix/data/` is MPL 2.0 from
<https://publicsuffix.org>.

[site-map]: https://bindles-rust-ports-7k5h3q.freebuff.site/map
[site-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/
[site-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/
