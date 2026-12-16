# pundit

Authorization policies and scopes for Rust, shaped like the Pundit gem.

**Ports:** the [`pundit`](https://github.com/varvet/pundit) gem: policy objects
that answer allow/deny questions and scope records, plus verification flags for
authorization and policy scoping.

Part of `rails-ports` (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
pundit = { path = "crates/pundit" }
serde_json = "1" # needed when using JsonPolicy or JSON records
```

## Why

Pundit keeps authorization in small policy objects instead of controllers. This
crate keeps that shape: implement `Policy` for one record type, wrap it in
`Pundit`, and use `authorize`, `can`, `scope`, `verify_authorized` and
`verify_policy_scoped`. Errors are returned as values instead of raised as
exceptions.

## Quick start

```rust
use pundit::{Policy, Pundit};

struct Article {
    published: bool,
    author: &'static str,
}

struct ArticlePolicy;

impl Policy for ArticlePolicy {
    type Record = Article;

    fn can(&self, action: &str, article: &Article) -> bool {
        match action {
            "show" => article.published,
            "edit" => article.author == "ada",
            _ => false,
        }
    }

    fn scope<'a>(&self, records: &'a [Article]) -> Vec<&'a Article> {
        records.iter().filter(|article| article.published).collect()
    }
}

let mut pundit = Pundit::new(ArticlePolicy);
let draft = Article { published: false, author: "ada" };
let live = Article { published: true, author: "grace" };

assert!(!pundit.can("show", &draft));
assert!(pundit.can("edit", &draft));
assert!(pundit.authorize("edit", &draft).is_ok());
pundit.verify_authorized().unwrap();

let records = [draft, live];
let visible = pundit.scope(&records);
assert_eq!(visible.len(), 1);
pundit.verify_policy_scoped().unwrap();
```

## API

| Item | Purpose |
|---|---|
| `Policy` | Trait with `type Record`, `can(&self, action, record) -> bool` and default `scope(&self, records) -> Vec<&Record>` |
| `JsonPolicy::new(f)` / `JsonPolicy::into_inner()` | Convenience policy over `serde_json::Value` records using a closure `(action, record) -> bool` and the default scope; unwrap the closure when needed |
| `Pundit::new(policy)` | Wrap a policy; both verification flags start `false` |
| `.policy()` / `.policy_mut()` / `.into_policy()` | Borrow, mutate or unwrap the policy |
| `.can(action, record)` | Ask the policy without changing verification flags |
| `.authorize(action, record)` | `Ok(())` and set authorized flag on allow; `Err(PolicyError::NotAuthorized { action, record })` on deny |
| `.scope(records)` | Return the policy's filtered records and set the scope flag |
| `.is_authorized()` / `.is_policy_scoped()` | Current verification flags |
| `.verify_authorized()` | `Ok(())` after a successful `authorize`, else `Err(PolicyError::NotVerified)` |
| `.verify_policy_scoped()` | `Ok(())` after a `scope` call, else `Err(PolicyError::NotScoped)` |
| `PolicyError` | `NotAuthorized { action, record }`, `NotVerified`, `NotScoped` (implements `Error` and `Display`) |

## Behaviour notes

- `authorize` sets `authorized = true` only on success. A denied action leaves
  both verification flags unchanged; a later denial does not clear an earlier
  success.
- `scope` sets `policy_scoped = true` on every call, including an empty slice.
  The default `Policy::scope` returns all records in input order; override it to
  filter. A custom scope controls the returned order.
- `can` changes neither flag. Actions are matched by the policy exactly; there
  is no built-in wildcard or action normalization.
- Verification state belongs to each `Pundit` value, not to the process or the
  thread. `into_policy` discards the flags.
- `PolicyError::NotAuthorized.record` is
  `std::any::type_name::<P::Record>()` and `action` is the exact string passed in.
  Empty action strings are legal and are passed to the policy.
- `Pundit` implements `Debug` when the policy does.
- `JsonPolicy` uses the default `Policy::scope`, so `scope(records)` returns
  every record in input order and still marks the value as policy-scoped.
  Denials from a JSON policy report `record` as
  `std::any::type_name::<serde_json::Value>()`.

## JSON policies

```rust
use pundit::{JsonPolicy, Pundit};

let mut pundit = Pundit::new(JsonPolicy::new(|action, record| {
    action == "read" && record["public"] == serde_json::json!(true)
}));
let public = serde_json::json!({"public": true});
let private = serde_json::json!({"public": false});
assert!(pundit.authorize("read", &public).is_ok());
assert!(pundit.can("read", &public));
assert!(!pundit.can("read", &private));
let records = [private, public];
let scoped = pundit.scope(&records);
assert_eq!(scoped.len(), 2);
pundit.verify_authorized().unwrap();
pundit.verify_policy_scoped().unwrap();
```

## Divergences and limits

- No policy-name lookup, Rails controller hooks, view helpers, or global
  `policy_scope` class lookup. One `Policy` type serves one `Record` type.
- No built-in user/actor type; pass actor data into the policy struct.
- No macros, derive, or async policy methods.
- Dependencies are `serde_json` (for `JsonPolicy`) and `thiserror`; the crate is panic-free on input.

## Tests

Add `serde_json` to the table above if your project uses `JsonPolicy` or passes
JSON records to a policy. Run the crate checks from the workspace root:

```sh
cargo test -p pundit --all-features --locked --offline
cargo clippy -p pundit --all-targets --all-features --locked --offline -- -D warnings
```

The suite covers allow/deny decisions and exact action matching, flag
isolation and transitions, verification failures, default and custom scopes
(including empty slices), policy access and mutation, `into_policy`,
`JsonPolicy` decisions and error record type names, empty actions, error
display strings and `Debug` output.

## License

MIT.

[port-repo]: https://github.com/Bindles/pundit
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/pundit
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/pundit-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
