# omniauth

OmniAuth-shaped multi-provider authentication for Rust: a strategy registry, state and nonce checks, and callback exchange over a `Provider` trait.

**Ports:** the `omniauth` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
omniauth = { path = "crates/omniauth" }
```

## Quick start

```rust
use omniauth::{AuthError, AuthHash, Provider, Registry, Session};
use std::collections::HashMap;

struct Mock;

impl Provider for Mock {
    fn name(&self) -> &str { "mock" }
    fn authorize(&self, session: &Session) -> Result<String, AuthError> {
        Ok(format!("/auth/mock?state={}", session.state))
    }
    fn callback(
        &self,
        _params: &HashMap<String, String>,
        _session: &Session,
    ) -> Result<AuthHash, AuthError> {
        Ok(AuthHash::new("mock", "uid-1"))
    }
}

let mut registry = Registry::new();
registry.register_provider(Box::new(Mock)).unwrap();
let (session, url) = registry.begin("mock", "s-1", None).unwrap();
assert_eq!(url, "/auth/mock?state=s-1");
let mut params = HashMap::new();
params.insert("state".to_string(), "s-1".to_string());
let auth = registry.callback("mock", &params, &session).unwrap();
assert_eq!(auth.uid, "uid-1");
```

## API

| Item | Kind | Description |
|---|---|---|
| `AuthHash` | struct | Normalized callback result with public `provider`, `uid`, `info`, `credentials` and `extra` fields. Implements `Default`, `Clone`, `Debug`, `PartialEq` and `Eq`. |
| `AuthHash::new(provider, uid)` | constructor | Create a hash with empty maps and the given provider and user id. |
| `AuthHash::with_info/with_credential/with_extra` | builders | Insert one key/value pair into the matching map. Repeating a key replaces its earlier value. |
| `Strategy` | struct | Public `name`, `request_path` and `callback_path` fields. |
| `Strategy::new(name)` | constructor | Build `/auth/<name>` and `/auth/<name>/callback` paths. |
| `Session` | struct | Public `provider`, `state` and `nonce: Option<String>` fields kept between authorization and callback. |
| `Provider` | trait | Required methods `name`, `authorize(&Session)` and `callback(&params, &Session)`. |
| `Registry` | struct | Registry of strategies and boxed providers. Implements `Default`. |
| `Registry::register(&mut self, strategy)` | method | Add or replace a strategy under its name. |
| `Registry::register_provider(&mut self, provider)` | method | Add a provider and a default strategy when no strategy has that name. Rejects a duplicate provider name. |
| `Registry::strategy(&self, name)` | method | Return the registered `Strategy`, if any. |
| `Registry::request_path(&self, name)` | method | Return the stored request path for a strategy name. |
| `Registry::callback_path(&self, name)` | method | Return the stored callback path for a strategy name. |
| `Registry::begin(&self, name, state, nonce)` | method | Check that a provider exists, build a `Session`, call `authorize` and return `(Session, url)`. |
| `Registry::callback(&self, name, params, session)` | method | Validate provider, state and optional nonce, then call the provider. |
| `AuthError` | enum | `UnknownStrategy(String)`, `MissingProvider(String)`, `AlreadyRegistered(String)`, `InvalidState`, `InvalidNonce` and `Provider(String)`. |

## Behaviour notes

- `register_provider` rejects a provider whose name is already registered with `AlreadyRegistered` and leaves the existing provider and strategies untouched. When a custom strategy for that name was registered first, it is kept; otherwise a default `Strategy::new(name)` is added.
- `register` always replaces any strategy with the same name. `strategy`, `request_path` and `callback_path` return `None` for unregistered names.
- `begin` requires a provider with that name; an unknown name returns `MissingProvider`. The provider's `authorize` gets a session with the requested name, state and optional nonce. The caller supplies both `state` and `nonce`; the crate does not generate random values.
- `callback` checks run in a fixed order. First `name` must equal `session.provider`, otherwise `InvalidState` is returned. Next the `state` parameter must equal `session.state`, otherwise `InvalidState`. When `session.nonce` is `Some`, the `nonce` parameter must be present and equal, otherwise `InvalidNonce`; a missing nonce fails just like a wrong one. When `session.nonce` is `None`, any callback nonce is ignored.
- After the state and nonce checks pass, the provider is looked up and called. A missing provider at this point returns `MissingProvider`. The provider receives the callback parameters unchanged, including `state`, `nonce`, `code` and any extra fields.
- Provider errors from `authorize` or `callback` propagate as values. `Provider` is object-safe and stored as `Box<dyn Provider>`, so one registry can hold several providers.
- Security: generate unpredictable `state` (and a nonce when the provider supports one), keep the returned `Session` server-side, bind it to the user's browser session, and discard it after the callback. This crate validates values but does not store sessions, expire them or enforce single use.

## Errors and edge cases

`AuthError` implements `Display` and `std::error::Error`:

| Variant | Message | When it occurs |
|---|---|---|
| `UnknownStrategy(String)` | `unknown strategy: <name>` | Reserved for strategy lookups; current registry methods return `Option` or `MissingProvider`. |
| `MissingProvider(String)` | `no provider for: <name>` | `begin` names an unregistered provider, or a validated callback names one. |
| `AlreadyRegistered(String)` | `already registered: <name>` | `register_provider` sees a provider with that name. |
| `InvalidState` | `state does not match the session` | Callback provider name differs from `session.provider`, or `state` is missing or different. |
| `InvalidNonce` | `nonce does not match the session` | The session has a nonce and the callback nonce is missing or different. |
| `Provider(String)` | `provider error: <message>` | Returned by a provider implementation. |

No method panics on missing parameters or failed lookups. Empty state values and duplicate strategy registration are allowed because the caller controls them.

## Examples

Check callback failures:

```rust
use omniauth::{AuthError, AuthHash, Provider, Registry, Session};
use std::collections::HashMap;

struct ProviderOne;
impl Provider for ProviderOne {
    fn name(&self) -> &str { "one" }
    fn authorize(&self, session: &Session) -> Result<String, AuthError> {
        Ok(format!("/auth/one?state={}", session.state))
    }
    fn callback(
        &self,
        _params: &HashMap<String, String>,
        _session: &Session,
    ) -> Result<AuthHash, AuthError> {
        Ok(AuthHash::new("one", "uid-1"))
    }
}

let mut registry = Registry::new();
registry.register_provider(Box::new(ProviderOne)).unwrap();
let (session, _) = registry
    .begin("one", "state-1", Some("nonce-1".to_string()))
    .unwrap();
let mut params = HashMap::new();
params.insert("state".to_string(), "state-1".to_string());
assert_eq!(
    registry.callback("one", &params, &session),
    Err(AuthError::InvalidNonce)
);
params.insert("nonce".to_string(), "nonce-1".to_string());
assert_eq!(
    registry.callback("one", &params, &session).unwrap().uid,
    "uid-1"
);
```

Use an existing strategy and collect profile fields:

```rust
use omniauth::{AuthHash, Strategy};

let strategy = Strategy::new("github");
assert_eq!(strategy.request_path, "/auth/github");
assert_eq!(strategy.callback_path, "/auth/github/callback");
let hash = AuthHash::new("github", "42")
    .with_info("name", "Ada")
    .with_credential("token", "t-1")
    .with_extra("raw", "payload");
assert_eq!(hash.info.get("name").map(String::as_str), Some("Ada"));
```

## Divergences and limits

- No HTTP redirects, middleware, Rails routes, session store, state/nonce generation, PKCE helpers or token exchange logic.
- No provider-specific strategies are bundled; implement `Provider` for each identity service.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p omniauth --all-features
```

Tests cover strategy registration and paths, multiple providers, duplicate registration, custom strategies, state and nonce validation order, optional-nonce behavior, unknown providers, parameter passing, provider errors, hash builders and error display.

## License

MIT.

[port-repo]: https://github.com/Bindles/omniauth
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/omniauth
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/omniauth-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
