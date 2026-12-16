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

- `Strategy::new(name)` builds `/auth/<name>` and `/auth/<name>/callback`.
- `Registry::register`, `register_provider`, `begin` and `callback`.
- `AuthHash` carries `provider`, `uid`, `info`, `credentials` and `extra`.
- `AuthError` values: `UnknownStrategy`, `MissingProvider`, `AlreadyRegistered`, `InvalidState`, `InvalidNonce`, `Provider`.

## Behaviour notes

- `begin` returns a `Session` (provider, state, optional nonce) and the provider URL.
- `callback` requires the parameter `state` to equal the session state; when a nonce is set, the `nonce` parameter must match too.
- A duplicate provider name is rejected with `AlreadyRegistered`.
- Errors are values; nothing panics on missing parameters.

## Divergences and limits

- No HTTP redirects, middleware or Rails routes. The caller sends the redirect and passes callback parameters in.
- No provider-specific strategies are bundled; implement `Provider` for each identity service.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p omniauth --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/omniauth
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/omniauth
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/omniauth-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
