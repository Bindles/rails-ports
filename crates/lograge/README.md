# lograge

Single-line request logging for Rust, shaped like the `lograge` gem: base fields in fixed order, param filtering, custom fields, quoting and status-based levels.

**Ports:** the `lograge` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
lograge = { path = "crates/lograge" }
```

## Quick start

```rust
use lograge::{LogLevel, Lograge, RequestLog};

let request = RequestLog::new("GET", "/posts", 200, 12)
    .remote_ip("1.2.3.4")
    .request_id("req-1");
let output = Lograge::new().filter_param("password").format(&request);
assert_eq!(output.level, LogLevel::Info);
assert!(output.line.contains("method=GET path=/posts status=200"));
```

## API

- `RequestLog::new(method, path, status, duration_ms)` with builders `remote_ip`, `request_id` and `param`.
- `Lograge::new` with builders `filter_param`, `custom_field` and `include_base`.
- `format(&RequestLog) -> LogLine { level, line }`.
- `Lograge::level_for(status)`: 5xx is `Error`, 4xx is `Warn`, everything else is `Info`.

## Behaviour notes

- Base fields appear in this order: `method`, `path`, `status`, `duration_ms`, optional `remote_ip`, optional `request_id`, then `params` when any exist.
- Filtered params print as `[FILTERED]`; params are joined as `key=value` pairs and kept in input order.
- Values with spaces, quotes, `=`, backslashes or no characters are wrapped in double quotes; quotes, backslashes and newlines are escaped.
- Custom fields come after base fields. `include_base(false)` prints only custom fields.

## Divergences and limits

- No logger backend, Rails middleware, controller params or JSON formatter trait. The caller writes the line.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p lograge --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/lograge
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/lograge
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/lograge-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
