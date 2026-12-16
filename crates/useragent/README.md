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

| Item | Description |
|---|---|
| `Parser::new()` | Build a parser with the built-in browser, OS and bot rules. |
| `Parser::default()` | Same as `Parser::new()`. |
| `Parser::with_rule(rule)` | Return a parser with an extra custom `Rule`. |
| `Parser::parse(input)` | Parse one user-agent string into a `UserAgent`. |
| `Rule::new(token, browser)` | Create a rule mapping a literal `token` to a browser name. |
| `Rule::os(name)` | Override the reported OS when the rule matches. |
| `Rule::device(name)` | Override the reported device class when the rule matches. |
| `Rule { token, browser, os, device }` | Public fields of a custom rule. |
| `UserAgent { browser, browser_version, os, os_version, device, bot }` | Public result fields. |

## Behaviour notes

- Built-in browser tokens are checked in this order: Edge (`Edg/`), Opera (`OPR/`), Chrome iOS (`CriOS/`), Chrome (`Chrome/`), Firefox iOS (`FxiOS/`), Firefox (`Firefox/`), Safari (`Safari/`), curl (`curl/`) and PostmanRuntime (`PostmanRuntime/`).
- Safari takes its version from `Version/` when that token has a valid version, otherwise from `Safari/`.
- OS detection checks Android first, then iPhone and iPad (OS `iOS`), then Windows, macOS and Linux. Unknown systems report `Other`.
- Android uses the version after `Android ` and sets device `Android`. iPhone and iPad use `iPhone OS `, `CPU OS ` or `CPU iPhone OS ` and set device `iPhone` or `iPad`. Windows uses `Windows NT ` and desktop macOS uses `Mac OS X `; both report device `Desktop`. Linux also reports device `Desktop`.
- Versions start with an ASCII digit and continue over digits, dots and underscores. Underscores become dots, and trailing dots or underscores are trimmed. A token followed by no valid version does not match a built-in rule.
- Bot markers (`bot`, `crawler`, `spider`, `slurp`, `bingpreview`) are matched case-insensitively anywhere in the input. A bot result sets `bot = true`, browser and device `Bot`, and clears the browser version. Bot detection runs before custom and built-in browser rules.
- Custom rules are checked in the order they were added with `with_rule`, before built-in rules. The first matching custom rule wins.
- A custom rule matches its literal `token` even when no version follows. If digits follow the token directly, or after one `/`, they become the browser version. An empty token never matches.

## Examples

Custom rule with OS and device overrides:

```rust
use useragent::{Parser, Rule};

let parser = Parser::new()
    .with_rule(Rule::new("MyApp/", "MyApp").os("Plan9").device("Phone"))
    .with_rule(Rule::new("MyApp", "UnusedFallback"));

let ua = parser.parse("Mozilla/5.0 (Windows NT 10.0) MyApp/2.5.1");
assert_eq!(ua.browser, "MyApp");
assert_eq!(ua.browser_version.as_deref(), Some("2.5.1"));
assert_eq!(ua.os, "Plan9");
assert_eq!(ua.os_version.as_deref(), Some("10.0"));
assert_eq!(ua.device, "Phone");
```

Bot and unknown values:

```rust
use useragent::Parser;

let parser = Parser::new();
let bot = parser.parse("Mozilla/5.0 (compatible; bingbot/2.0)");
assert!(bot.bot);
assert_eq!(bot.browser, "Bot");
assert_eq!(bot.browser_version, None);
assert_eq!(bot.device, "Bot");

let unknown = parser.parse("hello");
assert_eq!(unknown.browser, "Other");
assert_eq!(unknown.os, "Other");
assert_eq!(unknown.device, "Other");
assert!(!unknown.bot);
```

## Errors and edge cases

- Parsing never fails and never panics; any input, including an empty string, returns a `UserAgent`.
- Unknown browsers, systems and devices keep the string `Other` and `None` versions.
- A token with no version digits, or only separators such as `Chrome/.`, does not match. Trailing separators such as `Chrome/120.` are trimmed to `120`; underscores such as `17_2` become `17.2`.
- Empty or unmatched custom rules are skipped. Custom rules can still set `os` or `device` while leaving the built-in OS version in place.
- Bot markers override all browser rules, including custom rules, and clear any version.

## Divergences and limits

- The built-in table is small and is not the full `ua-parser` database. Add a `Rule` for clients outside the small built-in set.
- There are no device model, rendering engine or CPU architecture fields.
- Bot detection is substring matching on the built-in marker list, not a scoring model.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p useragent --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/useragent
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/useragent
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/useragent-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
