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

| Item | Description |
|---|---|
| `LogLevel` | `Info`, `Warn` or `Error`; `as_str()` returns lowercase `info`, `warn` or `error`, and `Display` prints the same text. |
| `RequestLog::new(method, path, status, duration_ms)` | Create a request entry with no optional fields or params. |
| `RequestLog::remote_ip(ip)` | Set the optional `remote_ip` field. |
| `RequestLog::request_id(id)` | Set the optional `request_id` field. |
| `RequestLog::param(key, value)` | Append one request parameter; repeated keys are kept. |
| `RequestLog { method, path, status, duration_ms, remote_ip, request_id, params }` | Public request fields. |
| `Lograge::new()` / `Lograge::default()` | Create a formatter with base fields on and no filters or custom fields. |
| `Lograge::filter_param(key)` | Filter one request parameter by exact key. |
| `Lograge::custom_field(key, value)` | Append one extra field after the base fields. |
| `Lograge::include_base(include)` | Turn the standard request fields on or off. |
| `Lograge::level_for(status)` | Return `Error` for 500–599, `Warn` for 400–499 and `Info` otherwise. |
| `Lograge::format(&RequestLog)` | Return `LogLine { level, line }`. |

## Behaviour notes

- Base fields appear in this fixed order: `method`, `path`, `status`, `duration_ms`, optional `remote_ip`, optional `request_id`, then `params` when at least one param exists.
- Custom fields are appended in call order after the base fields and may repeat a key. With `include_base(false)`, only custom fields appear. The level is still chosen from the request status.
- Params are joined in input order as `key=value` pairs separated by spaces, then the whole params value is quoted and escaped if needed. Duplicate param keys are preserved.
- `filter_param` compares param keys exactly and is case-sensitive. Filtered values become `[FILTERED]`. Filters apply only to request parameters, not to the path, method, custom fields or other fields.
- A value is wrapped in double quotes when it is empty, contains whitespace or a control character, or contains `"`, `=` or `\`. Inside quotes, `"` becomes `\"`, `\` becomes `\\`, newline becomes `\n`, carriage return becomes `\r`, tab becomes `\t`, and any other control character becomes `\uXXXX` with four lowercase hex digits.
- Other characters, including single quotes and non-ASCII text, are passed through unchanged.
- Formatting does not mutate the request, and formatting the same request with the same formatter is deterministic.

## Examples

Base fields, optional fields and params:

```rust
use lograge::{LogLevel, Lograge, RequestLog};

let request = RequestLog::new("GET", "/posts", 200, 12)
    .remote_ip("1.2.3.4")
    .request_id("req-1")
    .param("page", "2")
    .param("tag", "rust");
let output = Lograge::new().format(&request);
assert_eq!(output.level, LogLevel::Info);
assert_eq!(
    output.line,
    "method=GET path=/posts status=200 duration_ms=12 remote_ip=1.2.3.4 request_id=req-1 params=\"page=2 tag=rust\""
);
```

Filtering and custom fields:

```rust
use lograge::{LogLevel, Lograge, RequestLog};

let request = RequestLog::new("POST", "/login", 422, 5)
    .param("email", "ada@example.test")
    .param("password", "secret");
let output = Lograge::new()
    .filter_param("password")
    .custom_field("app", "web")
    .format(&request);
assert_eq!(output.level, LogLevel::Warn);
assert!(output.line.ends_with("params=\"email=ada@example.test password=[FILTERED]\" app=web"));
assert!(!output.line.contains("secret"));

let minimal = Lograge::new()
    .include_base(false)
    .custom_field("event", "job.finished")
    .format(&request);
assert_eq!(minimal.line, "event=job.finished");
```

## Errors and edge cases

- Formatting never returns an error and never panics; every request produces a `LogLine`.
- Status codes outside 400–599, including 1xx, 2xx and 3xx, map to `Info`. Values 400–499 map to `Warn` and 500–599 map to `Error`.
- An empty formatter with `include_base(false)` and no custom fields produces an empty line.
- Optional `remote_ip` and `request_id` fields are omitted when `None`; setting them with an empty string keeps the field and quotes the empty value.
- Empty param values produce pairs such as `empty=` inside the quoted params value.
- Control characters in paths, params or custom fields are escaped so the output stays on one physical line.

## Divergences and limits

- There is no logger backend, Rails middleware, controller parameter collection or JSON log formatter trait. The caller writes `LogLine.line` to the chosen logger.
- Field names and values are plain strings, with no schema enforcement.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p lograge --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/lograge
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/lograge
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/lograge-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
