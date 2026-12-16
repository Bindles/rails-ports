# cancan

Authorization rules for Rust shaped like the
[CanCanCan](https://github.com/CanCanCommunity/cancancan) gem. Allow and deny
rules, optional conditions over JSON records, `manage` / `all` wildcards,
last-rule-wins evaluation and in-memory `accessible_by` filtering.

**Ports:** `cancancan`.

Part of `rails-ports` (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
cancan = { path = "crates/cancan" }
serde_json = "1"
```

## Quick start

```rust
use cancan::Ability;
use serde_json::json;

let ability = Ability::new()
    .allow("read", "Post")
    .allow_when("update", "Post", |post| post["user_id"] == json!(1))
    .deny_when("update", "Post", |post| post["locked"] == json!(true));

let locked = json!({ "id": 1, "user_id": 1, "locked": true });
let draft = json!({ "id": 2, "user_id": 1, "locked": false });

assert!(ability.can("read", "Post"));               // class check
assert!(!ability.can_record("update", "Post", &locked));
assert!(ability.can_record("update", "Post", &draft));
assert!(ability.authorize_record("update", "Post", &draft).is_ok());
```

## API

| Item | Behaviour |
|---|---|
| `Ability::new()` / `Default` | Empty rule set; every check returns `false`. |
| `allow(action, subject)` | Unconditional allow rule. |
| `allow_when(action, subject, f)` | Allow when `f(&record)` is `true`. |
| `deny(action, subject)` | Unconditional deny rule. |
| `deny_when(action, subject, f)` | Deny when `f(&record)` is `true`. |
| `can(action, subject)` | Class-level check; conditions are ignored. |
| `can_record(action, subject, record)` | Record-level check evaluating conditions. |
| `authorize(action, subject)` | `Ok(())` or `Err(Unauthorized { action, subject })`. |
| `authorize_record(action, subject, record)` | Record-level authorization. |
| `accessible_by(action, subject, records)` | In-memory filter preserving order. |
| `Unauthorized` | Public fields `action`, `subject`; `Display` is `not authorized to <action> <subject>`. |
| Traits | `Ability`: `Clone`, `Default`, `Debug` (Debug shows the rule count). `Unauthorized`: `Clone`, `Debug`, `Display`, `Error`, `PartialEq`. |

## Behaviour

Example with `manage` / `all`, record filtering and an authorization error:

```rust
use cancan::Ability;
use serde_json::json;

let ability = Ability::new()
    .allow("manage", "all")
    .deny("destroy", "Comment");
assert!(ability.can("update", "Post"));
assert!(!ability.can("destroy", "Comment"));

let posts = vec![json!({"id": 1, "locked": false}), json!({"id": 2, "locked": true})];
let visible = ability.accessible_by("update", "Post", &posts);
assert_eq!(visible.len(), 2);
assert_eq!(ability.authorize("destroy", "Comment").unwrap_err().subject, "Comment");
```

- **Matching:** an action matches when `rule.action == action` or
  `rule.action == "manage"`; a subject matches when `rule.subject == subject`
  or `rule.subject == "all"`. Matching is exact and case-sensitive.
- **Last rule wins:** rules are evaluated from last declared to first. The
  first matching rule decides. For `can_record`, a conditional rule whose
  condition returns `false` is skipped, so an earlier rule can still apply
  (`allow("update", "Post").deny_when("update", "Post", |p| p["locked"] == true)`
  allows unlocked posts and blocks locked ones).
- **Class vs record:** `can` and `authorize` ignore conditions and return the
  behaviour (allow or deny) of the last rule matching action and subject. No
  matching rule means `false`.
- **Errors:** `authorize` and `authorize_record` return
  `Unauthorized { action, subject }` with the arguments exactly as given.
- **Clones:** `Ability` stores its rules behind an `Arc`. Cloning is cheap;
  adding rules to a clone copies the rule list only when shared, so branches do
  not leak into each other.
- **Records and closures:** conditions receive the whole JSON record. Indexing
  a missing key or a non-object (`null`, arrays, strings) in `serde_json::Value`
  yields `Null` rather than panicking, so closures should compare against
  `json!(...)` and return `false` for absent data. For example,
  `|post| post["owner"]["id"] == json!(1)` is safe for `{}` and `null`.

## Divergences and limits

- Records are `serde_json::Value` objects; subjects are caller-provided strings
  (`"Post"`, `"Comment"`, ...). There is no model class registry.
- `accessible_by` filters an in-memory slice. It does not generate SQL scopes;
  for a large database workload, translate the same rules into your query.
- No action aliasing (`read` covering `index`/`show`) and no `cannot` block
  DSL. Use `deny` / `deny_when` in the order you want.
- `manage` and `all` are the only wildcards; they are matched literally against
  rule strings.
- Conditions are `Fn(&Value) -> bool + Send + Sync + 'static` closures; they
  cannot be serialized.

## Tests

```sh
cargo test -p cancan --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/cancan
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/cancan
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/cancan-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
