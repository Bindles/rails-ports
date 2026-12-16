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

struct NamedProvider {
    name: &'static str,
}

impl NamedProvider {
    fn boxed(name: &'static str) -> Box<dyn Provider> {
        Box::new(Self { name })
    }
}

impl Provider for NamedProvider {
    fn name(&self) -> &str {
        self.name
    }

    fn authorize(&self, session: &Session) -> Result<String, AuthError> {
        Ok(format!("/login/{}?state={}", self.name, session.state))
    }

    fn callback(
        &self,
        params: &HashMap<String, String>,
        _session: &Session,
    ) -> Result<AuthHash, AuthError> {
        let uid = params
            .get("code")
            .cloned()
            .unwrap_or_else(|| "anonymous".to_string());
        Ok(AuthHash::new(self.name, uid))
    }
}

struct FailingProvider;

impl Provider for FailingProvider {
    fn name(&self) -> &str {
        "failing"
    }

    fn authorize(&self, _session: &Session) -> Result<String, AuthError> {
        Err(AuthError::Provider("provider down".to_string()))
    }

    fn callback(
        &self,
        _params: &HashMap<String, String>,
        _session: &Session,
    ) -> Result<AuthHash, AuthError> {
        Err(AuthError::Provider("provider down".to_string()))
    }
}

#[test]
fn multiple_providers_are_independent() {
    let mut registry = Registry::new();
    registry
        .register_provider(NamedProvider::boxed("github"))
        .unwrap();
    registry
        .register_provider(NamedProvider::boxed("google"))
        .unwrap();
    let (github_session, github_url) = registry.begin("github", "s-gh", None).unwrap();
    let (google_session, google_url) = registry.begin("google", "s-go", None).unwrap();
    assert_eq!(github_url, "/login/github?state=s-gh");
    assert_eq!(google_url, "/login/google?state=s-go");
    let mut params = HashMap::new();
    params.insert("state".to_string(), "s-go".to_string());
    params.insert("code".to_string(), "abc".to_string());
    let auth = registry
        .callback("google", &params, &google_session)
        .unwrap();
    assert_eq!(auth.provider, "google");
    assert_eq!(auth.uid, "abc");
    assert_eq!(
        registry.callback("github", &params, &github_session),
        Err(AuthError::InvalidState)
    );
}

#[test]
fn auth_hash_builders_replace_existing_fields_and_default_is_empty() {
    let empty = AuthHash::default();
    assert_eq!(empty.provider, "");
    assert_eq!(empty.uid, "");
    assert!(empty.info.is_empty());
    assert!(empty.credentials.is_empty());
    assert!(empty.extra.is_empty());
    let hash = AuthHash::new("github", "42")
        .with_info("name", "Ada")
        .with_info("name", "Grace")
        .with_credential("token", "old")
        .with_credential("token", "new")
        .with_extra("raw", "1")
        .with_extra("raw", "2");
    assert_eq!(hash.info.get("name").map(String::as_str), Some("Grace"));
    assert_eq!(
        hash.credentials.get("token").map(String::as_str),
        Some("new")
    );
    assert_eq!(hash.extra.get("raw").map(String::as_str), Some("2"));
}

#[test]
fn callback_without_session_nonce_ignores_callback_nonce() {
    let registry = registry();
    let (session, _) = registry.begin("mock", "s-1", None).unwrap();
    let mut params = HashMap::new();
    params.insert("state".to_string(), "s-1".to_string());
    params.insert("nonce".to_string(), "ignored".to_string());
    let auth = registry.callback("mock", &params, &session).unwrap();
    assert_eq!(auth.uid, "uid-1");
}

#[test]
fn callback_requires_a_nonce_parameter_when_the_session_has_one() {
    let registry = registry();
    let (session, _) = registry
        .begin("mock", "s-1", Some("n-1".to_string()))
        .unwrap();
    let mut params = HashMap::new();
    params.insert("state".to_string(), "s-1".to_string());
    assert_eq!(
        registry.callback("mock", &params, &session),
        Err(AuthError::InvalidNonce)
    );
    params.insert("nonce".to_string(), "n-1".to_string());
    assert!(registry.callback("mock", &params, &session).is_ok());
}

#[test]
fn callback_requires_state_and_checks_provider_name_order() {
    let registry = registry();
    let (session, _) = registry.begin("mock", "s-1", None).unwrap();
    let params = HashMap::new();
    assert_eq!(
        registry.callback("mock", &params, &session),
        Err(AuthError::InvalidState)
    );
    let mut wrong_state = HashMap::new();
    wrong_state.insert("state".to_string(), "other".to_string());
    assert_eq!(
        registry.callback("mock", &wrong_state, &session),
        Err(AuthError::InvalidState)
    );
    let mut valid = HashMap::new();
    valid.insert("state".to_string(), "s-1".to_string());
    assert_eq!(
        registry.callback("unknown", &valid, &session),
        Err(AuthError::InvalidState)
    );
}

#[test]
fn callback_with_matching_unknown_session_provider_is_missing_provider() {
    let registry = registry();
    let session = Session {
        provider: "missing".to_string(),
        state: "s-1".to_string(),
        nonce: None,
    };
    let mut params = HashMap::new();
    params.insert("state".to_string(), "s-1".to_string());
    assert_eq!(
        registry.callback("missing", &params, &session),
        Err(AuthError::MissingProvider("missing".to_string()))
    );
}

#[test]
fn duplicate_provider_error_leaves_the_original_provider_usable() {
    let mut registry = registry();
    assert_eq!(
        registry.register_provider(Box::new(Mock)),
        Err(AuthError::AlreadyRegistered("mock".to_string()))
    );
    let (session, url) = registry.begin("mock", "s-2", None).unwrap();
    assert_eq!(url, "/auth/mock?state=s-2");
    let mut params = HashMap::new();
    params.insert("state".to_string(), "s-2".to_string());
    assert_eq!(
        registry.callback("mock", &params, &session).unwrap().uid,
        "uid-1"
    );
}

#[test]
fn custom_strategy_is_preserved_and_registry_register_replaces_it() {
    let mut registry = Registry::new();
    let mut custom = Strategy::new("custom");
    custom.request_path = "/login/custom".to_string();
    custom.callback_path = "/login/custom/cb".to_string();
    registry.register(custom);
    registry
        .register_provider(NamedProvider::boxed("custom"))
        .unwrap();
    assert_eq!(registry.request_path("custom"), Some("/login/custom"));
    assert_eq!(registry.callback_path("custom"), Some("/login/custom/cb"));
    registry.register(Strategy::new("custom"));
    assert_eq!(registry.request_path("custom"), Some("/auth/custom"));
    assert_eq!(
        registry.callback_path("custom"),
        Some("/auth/custom/callback")
    );
}

#[test]
fn callback_parameters_reach_the_provider_unchanged() {
    let mut registry = Registry::new();
    registry
        .register_provider(NamedProvider::boxed("named"))
        .unwrap();
    let (session, _) = registry.begin("named", "s-9", None).unwrap();
    let mut params = HashMap::new();
    params.insert("state".to_string(), "s-9".to_string());
    params.insert("code".to_string(), "code-123".to_string());
    params.insert("extra".to_string(), "kept".to_string());
    let auth = registry.callback("named", &params, &session).unwrap();
    assert_eq!(auth.uid, "code-123");
}

#[test]
fn provider_authorize_errors_propagate() {
    let mut registry = Registry::new();
    registry
        .register_provider(Box::new(FailingProvider))
        .unwrap();
    assert_eq!(
        registry.begin("failing", "s-1", None),
        Err(AuthError::Provider("provider down".to_string()))
    );
}

#[test]
fn strategy_lookup_and_registry_default_behaviour() {
    let registry = Registry::default();
    assert!(registry.strategy("x").is_none());
    assert!(registry.request_path("x").is_none());
    assert!(registry.callback_path("x").is_none());
    let strategy = Strategy::new("github");
    assert_eq!(strategy.name, "github");
    assert_eq!(strategy.request_path, "/auth/github");
    assert_eq!(strategy.callback_path, "/auth/github/callback");
}

#[test]
fn auth_errors_display_and_implement_error() {
    let cases = [
        (
            AuthError::UnknownStrategy("x".to_string()),
            "unknown strategy: x",
        ),
        (
            AuthError::MissingProvider("x".to_string()),
            "no provider for: x",
        ),
        (
            AuthError::AlreadyRegistered("x".to_string()),
            "already registered: x",
        ),
        (AuthError::InvalidState, "state does not match the session"),
        (AuthError::InvalidNonce, "nonce does not match the session"),
        (
            AuthError::Provider("down".to_string()),
            "provider error: down",
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(error.to_string(), expected);
        let boxed: Box<dyn std::error::Error> = Box::new(error);
        assert_eq!(boxed.to_string(), expected);
    }
}
