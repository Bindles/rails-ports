use doorkeeper::{Doorkeeper, OAuthError};

fn setup() -> Doorkeeper {
    let mut server = Doorkeeper::new();
    server
        .register_client(
            "app",
            "secret",
            &["https://app.test/cb"],
            &["read", "write"],
        )
        .unwrap();
    server
}

#[test]
fn client_registration_validates_input() {
    let mut server = Doorkeeper::new();
    assert_eq!(
        server.register_client("", "secret", &["https://cb"], &["read"]),
        Err(OAuthError::InvalidClient)
    );
    assert!(server
        .register_client("app", "secret", &["https://cb"], &["read"])
        .is_ok());
    assert_eq!(
        server.register_client("app", "secret", &["https://cb"], &["read"]),
        Err(OAuthError::InvalidClient)
    );
    assert_eq!(server.client("app").unwrap().secret, "secret");
    assert!(server.client("nope").is_none());
}

#[test]
fn authorization_code_flow_checks_state_and_pkce() {
    let mut server = setup();
    let code = server
        .authorize(
            "app",
            "https://app.test/cb",
            &["read"],
            "user-1",
            Some("challenge"),
            10,
        )
        .unwrap();
    assert_eq!(code, "code-1");
    assert_eq!(
        server.exchange_code(
            &code,
            "app",
            "secret",
            "https://app.test/cb",
            Some("wrong"),
            11
        ),
        Err(OAuthError::InvalidGrant)
    );
    let tokens = server
        .exchange_code(
            &code,
            "app",
            "secret",
            "https://app.test/cb",
            Some("challenge"),
            11,
        )
        .unwrap();
    assert_eq!(tokens.token_type, "Bearer");
    assert_eq!(tokens.scope, "read");
    assert_eq!(tokens.expires_in, 3_600);
    assert_eq!(
        server.exchange_code(
            &code,
            "app",
            "secret",
            "https://app.test/cb",
            Some("challenge"),
            12,
        ),
        Err(OAuthError::InvalidGrant)
    );
    let info = server.introspect(&tokens.access_token, 12).unwrap();
    assert_eq!(info.client_id, "app");
    assert_eq!(info.resource_owner_id.as_deref(), Some("user-1"));
    assert_eq!(info.scopes, vec!["read".to_string()]);
}

#[test]
fn authorization_errors_are_explicit() {
    let mut server = setup();
    assert_eq!(
        server.authorize("nope", "https://app.test/cb", &["read"], "u", None, 1),
        Err(OAuthError::InvalidClient)
    );
    assert_eq!(
        server.authorize("app", "https://other/cb", &["read"], "u", None, 1),
        Err(OAuthError::InvalidRedirectUri)
    );
    assert_eq!(
        server.authorize("app", "https://app.test/cb", &["admin"], "u", None, 1),
        Err(OAuthError::InvalidScope)
    );
    assert_eq!(
        server.authorize("app", "https://app.test/cb", &[], "u", None, 1),
        Err(OAuthError::InvalidScope)
    );
    let code = server
        .authorize("app", "https://app.test/cb", &["read"], "u", None, 10)
        .unwrap();
    assert_eq!(
        server.exchange_code(
            &code,
            "app",
            "secret",
            "https://app.test/cb",
            None,
            10 + 600
        ),
        Err(OAuthError::Expired)
    );
}

#[test]
fn client_credentials_and_revocation() {
    let mut server = setup();
    assert_eq!(
        server.client_credentials("app", "wrong", &["read"], 1),
        Err(OAuthError::InvalidClient)
    );
    assert_eq!(
        server.client_credentials("app", "secret", &["admin"], 1),
        Err(OAuthError::InvalidScope)
    );
    let all = server
        .client_credentials("app", "secret", &[], 100)
        .unwrap();
    assert_eq!(all.scope, "read write");
    assert!(server.revoke(&all.access_token));
    assert!(!server.revoke(&all.access_token));
    assert_eq!(
        server.introspect(&all.access_token, 101),
        Err(OAuthError::Revoked)
    );
    let public = server
        .register_client("spa", "", &["https://spa.test/cb"], &["read"])
        .unwrap();
    assert!(!public.is_confidential());
    assert_eq!(
        server.client_credentials(&public.id, "", &["read"], 1),
        Err(OAuthError::UnauthorizedClient)
    );
}

#[test]
fn refresh_rotates_the_token() {
    let mut server = setup();
    let tokens = server
        .client_credentials("app", "secret", &["read"], 100)
        .unwrap();
    let refresh = tokens.refresh_token.clone().unwrap();
    let next = server.refresh(&refresh, "app", "secret", 200).unwrap();
    assert_ne!(next.access_token, tokens.access_token);
    assert_eq!(
        server.introspect(&tokens.access_token, 201),
        Err(OAuthError::Revoked)
    );
    assert_eq!(
        server
            .introspect(&next.access_token, 201)
            .unwrap()
            .client_id,
        "app"
    );
    assert_eq!(
        server.refresh("missing", "app", "secret", 201),
        Err(OAuthError::InvalidRefreshToken)
    );
}
