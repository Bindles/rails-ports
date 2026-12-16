use omniauth::{AuthError, AuthHash, Provider, Registry, Session, Strategy};
use std::collections::HashMap;

struct Mock;

impl Provider for Mock {
    fn name(&self) -> &str {
        "mock"
    }

    fn authorize(&self, session: &Session) -> Result<String, AuthError> {
        Ok(format!("/auth/mock?state={}", session.state))
    }

    fn callback(
        &self,
        params: &HashMap<String, String>,
        _session: &Session,
    ) -> Result<AuthHash, AuthError> {
        if params.get("code").map(String::as_str) == Some("bad") {
            return Err(AuthError::Provider("bad code".to_string()));
        }
        Ok(AuthHash::new("mock", "uid-1")
            .with_info("name", "Ada")
            .with_credential("token", "t-1")
            .with_extra("raw", "x"))
    }
}

fn registry() -> Registry {
    let mut registry = Registry::new();
    registry.register_provider(Box::new(Mock)).unwrap();
    registry
}

#[test]
fn strategies_build_paths() {
    let mut registry = Registry::new();
    registry.register(Strategy::new("github"));
    assert_eq!(registry.request_path("github"), Some("/auth/github"));
    assert_eq!(
        registry.callback_path("github"),
        Some("/auth/github/callback")
    );
    assert_eq!(registry.strategy("github").unwrap().name, "github");
    assert!(registry.strategy("missing").is_none());
}

#[test]
fn begin_and_callback_round_trip() {
    let registry = registry();
    let (session, url) = registry
        .begin("mock", "s-1", Some("n-1".to_string()))
        .unwrap();
    assert_eq!(url, "/auth/mock?state=s-1");
    assert_eq!(session.provider, "mock");
    let mut params = HashMap::new();
    params.insert("state".to_string(), "s-1".to_string());
    params.insert("nonce".to_string(), "n-1".to_string());
    let auth = registry.callback("mock", &params, &session).unwrap();
    assert_eq!(auth.provider, "mock");
    assert_eq!(auth.uid, "uid-1");
    assert_eq!(auth.info.get("name").map(String::as_str), Some("Ada"));
    assert_eq!(
        auth.credentials.get("token").map(String::as_str),
        Some("t-1")
    );
    assert_eq!(auth.extra.get("raw").map(String::as_str), Some("x"));
}

#[test]
fn callback_checks_state_and_nonce() {
    let registry = registry();
    let (session, _) = registry
        .begin("mock", "s-1", Some("n-1".to_string()))
        .unwrap();
    let mut params = HashMap::new();
    params.insert("state".to_string(), "wrong".to_string());
    assert_eq!(
        registry.callback("mock", &params, &session),
        Err(AuthError::InvalidState)
    );
    params.insert("state".to_string(), "s-1".to_string());
    assert_eq!(
        registry.callback("mock", &params, &session),
        Err(AuthError::InvalidNonce)
    );
    params.insert("nonce".to_string(), "n-1".to_string());
    params.insert("code".to_string(), "bad".to_string());
    assert_eq!(
        registry.callback("mock", &params, &session),
        Err(AuthError::Provider("bad code".to_string()))
    );
}

#[test]
fn unknown_and_duplicate_providers_error() {
    let mut registry = registry();
    assert_eq!(
        registry.begin("missing", "s-1", None),
        Err(AuthError::MissingProvider("missing".to_string()))
    );
    assert_eq!(
        registry.register_provider(Box::new(Mock)),
        Err(AuthError::AlreadyRegistered("mock".to_string()))
    );
    let other = Session {
        provider: "other".to_string(),
        state: "s-1".to_string(),
        nonce: None,
    };
    assert_eq!(
        registry.callback("mock", &HashMap::new(), &other),
        Err(AuthError::InvalidState)
    );
}
