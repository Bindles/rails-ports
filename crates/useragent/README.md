# useragent

User-agent parsing for Rust, shaped like the `useragent` gem: browser name and version, OS and version, device class and bot detection, with custom rules.

**Ports:** the `useragent` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
useragent = { path = "crates/useragent" }
```

## Quick start

```rust
use useragent::Parser;

let ua = Parser::new().parse(
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
);
assert_eq!(ua.browser, "Chrome");
assert_eq!(ua.browser_version.as_deref(), Some("120.0.0.0"));
assert_eq!(ua.os, "Windows");
assert_eq!(ua.os_version.as_deref(), Some("10.0"));
assert_eq!(ua.device, "Desktop");
```

## API

- `Parser::new`, `with_rule(Rule)` and `parse(&str) -> UserAgent`.
- `Rule::new(token, browser)` with `.os(name)` and `.device(name)`; custom rules run before built-ins.
- `UserAgent { browser, browser_version, os, os_version, device, bot }`.

## Behaviour notes

- Built-in browser tokens: Edge (`Edg/`), Opera (`OPR/`), Chrome, Firefox, Safari, curl and PostmanRuntime. Safari takes its version from `Version/` when present.
- OS: Android, iOS (iPhone or iPad), Windows, macOS, Linux; otherwise `Other`. Unknown browsers and devices are `Other`.
- Bot markers (`bot`, `crawler`, `spider`, `slurp`, `bingpreview`) set `bot = true`, browser and device `Bot`, and clear the browser version.
- Versions are dot or underscore separated digit runs; underscores become dots.

## Divergences and limits

- Small token rule table, not the full ua-parser database. Unknown clients fall back to `Other`; add a `Rule` for them.
- No device model, engine or CPU architecture fields. Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p useragent --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/useragent
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/useragent
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/useragent-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
