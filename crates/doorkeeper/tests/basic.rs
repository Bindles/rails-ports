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
    assert!(server.revoke(&all.access_token));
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

#[test]
fn registration_rejects_blank_fields_and_empty_lists() {
    let mut server = Doorkeeper::new();
    let bad_cases: [(&str, &str, &[&str], &[&str]); 7] = [
        (" ", "secret", &["https://cb"], &["read"]),
        ("app", "secret", &[], &["read"]),
        ("app", "secret", &["https://cb"], &[]),
        ("app", "secret", &[""], &["read"]),
        ("app", "secret", &["   "], &["read"]),
        ("app", "secret", &["https://cb"], &[""]),
        ("app", "secret", &["https://cb"], &["  "]),
    ];
    for (id, secret, uris, scopes) in bad_cases {
        assert_eq!(
            server.register_client(id, secret, uris, scopes),
            Err(OAuthError::InvalidClient),
            "case {id:?} {uris:?} {scopes:?}"
        );
    }
    assert!(server.client("app").is_none());
    let client = server
        .register_client("app", "secret", &["https://cb"], &["read"])
        .unwrap();
    assert!(client.is_confidential());
    assert_eq!(client.id, "app");
    assert_eq!(client.redirect_uris, vec!["https://cb".to_string()]);
    assert_eq!(client.scopes, vec!["read".to_string()]);
}

#[test]
fn authorize_rejects_blank_owner_and_challenge_without_using_the_counter() {
    let mut server = setup();
    for (owner, challenge) in [
        ("", None),
        ("   ", None),
        ("user", Some("")),
        ("user", Some("   ")),
    ] {
        assert_eq!(
            server.authorize("app", "https://app.test/cb", &["read"], owner, challenge, 1,),
            Err(OAuthError::InvalidGrant),
            "owner {owner:?} challenge {challenge:?}"
        );
    }
    let code = server
        .authorize("app", "https://app.test/cb", &["read"], "user", None, 1)
        .unwrap();
    assert_eq!(code, "code-1");
}

#[test]
fn exchange_code_rejects_bad_client_secret_redirect_and_unknown_code() {
    let mut server = setup();
    server
        .register_client("other", "other-secret", &["https://other/cb"], &["read"])
        .unwrap();
    let code = server
        .authorize("app", "https://app.test/cb", &["read"], "user", None, 10)
        .unwrap();
    assert_eq!(
        server.exchange_code(&code, "nope", "secret", "https://app.test/cb", None, 11),
        Err(OAuthError::InvalidClient)
    );
    assert_eq!(
        server.exchange_code(&code, "app", "wrong", "https://app.test/cb", None, 11),
        Err(OAuthError::InvalidClient)
    );
    assert_eq!(
        server.exchange_code(
            &code,
            "other",
            "other-secret",
            "https://app.test/cb",
            None,
            11
        ),
        Err(OAuthError::InvalidGrant)
    );
    assert_eq!(
        server.exchange_code(&code, "app", "secret", "https://app.test/wrong", None, 11),
        Err(OAuthError::InvalidGrant)
    );
    assert_eq!(
        server.exchange_code("missing", "app", "secret", "https://app.test/cb", None, 11),
        Err(OAuthError::InvalidGrant)
    );
    let tokens = server
        .exchange_code(&code, "app", "secret", "https://app.test/cb", None, 11)
        .unwrap();
    assert_eq!(tokens.scope, "read");
}

#[test]
fn exchange_code_without_pkce_accepts_or_ignores_verifier() {
    let mut server = setup();
    let code = server
        .authorize("app", "https://app.test/cb", &["read"], "user", None, 10)
        .unwrap();
    let tokens = server
        .exchange_code(
            &code,
            "app",
            "secret",
            "https://app.test/cb",
            Some("unused"),
            11,
        )
        .unwrap();
    assert_eq!(tokens.token_type, "Bearer");
}

#[test]
fn exchange_code_with_pkce_requires_the_exact_verifier() {
    let mut server = setup();
    let code = server
        .authorize(
            "app",
            "https://app.test/cb",
            &["read"],
            "user",
            Some("challenge"),
            10,
        )
        .unwrap();
    assert_eq!(
        server.exchange_code(&code, "app", "secret", "https://app.test/cb", None, 11),
        Err(OAuthError::InvalidGrant)
    );
    assert_eq!(
        server.exchange_code(&code, "app", "secret", "https://app.test/cb", Some(""), 11),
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
    assert_eq!(tokens.scope, "read");
}

#[test]
fn code_expiry_boundary_and_single_use() {
    let mut server = setup();
    let code = server
        .authorize("app", "https://app.test/cb", &["read"], "user", None, 100)
        .unwrap();
    let tokens = server
        .exchange_code(&code, "app", "secret", "https://app.test/cb", None, 699)
        .unwrap();
    assert_eq!(
        server.exchange_code(&code, "app", "secret", "https://app.test/cb", None, 699),
        Err(OAuthError::InvalidGrant)
    );
    let expired = server
        .authorize("app", "https://app.test/cb", &["read"], "user", None, 100)
        .unwrap();
    assert_eq!(
        server.exchange_code(&expired, "app", "secret", "https://app.test/cb", None, 700),
        Err(OAuthError::Expired)
    );
    assert_eq!(
        server.introspect(&tokens.access_token, 699 + 3_600),
        Err(OAuthError::Expired)
    );
}

#[test]
fn access_token_introspect_boundary() {
    let mut server = setup();
    let tokens = server
        .client_credentials("app", "secret", &["read"], 100)
        .unwrap();
    assert_eq!(
        server
            .introspect(&tokens.access_token, 3_699)
            .unwrap()
            .expires_at,
        3_700
    );
    assert_eq!(
        server.introspect(&tokens.access_token, 3_700),
        Err(OAuthError::Expired)
    );
}

#[test]
fn refresh_checks_credentials_and_token_ownership() {
    let mut server = setup();
    server
        .register_client("other", "other-secret", &["https://other/cb"], &["read"])
        .unwrap();
    let tokens = server
        .client_credentials("app", "secret", &["read"], 100)
        .unwrap();
    let refresh = tokens.refresh_token.clone().unwrap();
    assert_eq!(
        server.refresh(&refresh, "nope", "secret", 200),
        Err(OAuthError::InvalidClient)
    );
    assert_eq!(
        server.refresh(&refresh, "app", "wrong", 200),
        Err(OAuthError::InvalidClient)
    );
    assert_eq!(
        server.refresh(&refresh, "other", "other-secret", 200),
        Err(OAuthError::InvalidRefreshToken)
    );
    let next = server.refresh(&refresh, "app", "secret", 200).unwrap();
    assert_eq!(
        server
            .introspect(&next.access_token, 201)
            .unwrap()
            .client_id,
        "app"
    );
}

#[test]
fn refresh_reuse_after_rotation_is_revoked() {
    let mut server = setup();
    let tokens = server
        .client_credentials("app", "secret", &["read"], 100)
        .unwrap();
    let refresh = tokens.refresh_token.clone().unwrap();
    let next = server.refresh(&refresh, "app", "secret", 200).unwrap();
    assert_eq!(
        server.refresh(&refresh, "app", "secret", 300),
        Err(OAuthError::Revoked)
    );
    let next_refresh = next.refresh_token.clone().unwrap();
    assert_ne!(next_refresh, refresh);
    let third = server.refresh(&next_refresh, "app", "secret", 300).unwrap();
    assert_eq!(
        server.introspect(&next.access_token, 301),
        Err(OAuthError::Revoked)
    );
    assert!(server.introspect(&third.access_token, 301).is_ok());
}

#[test]
fn refresh_expires_at_the_access_token_lifetime() {
    let mut server = setup();
    let tokens = server
        .client_credentials("app", "secret", &["read"], 100)
        .unwrap();
    let refresh = tokens.refresh_token.clone().unwrap();
    assert_eq!(
        server.refresh(&refresh, "app", "secret", 3_700),
        Err(OAuthError::Expired)
    );
    let mut server = setup();
    let tokens = server
        .client_credentials("app", "secret", &["read"], 100)
        .unwrap();
    let refresh = tokens.refresh_token.clone().unwrap();
    let next = server.refresh(&refresh, "app", "secret", 3_699).unwrap();
    assert_eq!(next.expires_in, 3_600);
}

#[test]
fn refresh_preserves_owner_and_scopes() {
    let mut server = setup();
    let code = server
        .authorize(
            "app",
            "https://app.test/cb",
            &["read", "write"],
            "user-7",
            None,
            100,
        )
        .unwrap();
    let tokens = server
        .exchange_code(&code, "app", "secret", "https://app.test/cb", None, 101)
        .unwrap();
    assert_eq!(tokens.scope, "read write");
    let refresh = tokens.refresh_token.clone().unwrap();
    let next = server.refresh(&refresh, "app", "secret", 102).unwrap();
    assert_eq!(next.scope, "read write");
    let info = server.introspect(&next.access_token, 103).unwrap();
    assert_eq!(info.resource_owner_id.as_deref(), Some("user-7"));
    assert_eq!(info.scopes, vec!["read".to_string(), "write".to_string()]);
    assert!(!info.revoked);
}

#[test]
fn multi_redirect_uri_and_scope_subset_rules() {
    let mut server = Doorkeeper::new();
    server
        .register_client(
            "app",
            "secret",
            &["https://a.test/cb", "https://b.test/cb"],
            &["read", "write"],
        )
        .unwrap();
    let code = server
        .authorize("app", "https://a.test/cb", &["write"], "user", None, 1)
        .unwrap();
    assert_eq!(
        server.exchange_code(&code, "app", "secret", "https://b.test/cb", None, 2),
        Err(OAuthError::InvalidGrant)
    );
    assert_eq!(
        server.client_credentials("app", "secret", &["write", "admin"], 1),
        Err(OAuthError::InvalidScope)
    );
    let tokens = server
        .exchange_code(&code, "app", "secret", "https://a.test/cb", None, 2)
        .unwrap();
    assert_eq!(tokens.scope, "write");
}

#[test]
fn public_client_refresh_flow_uses_empty_secret() {
    let mut server = Doorkeeper::new();
    server
        .register_client("spa", "", &["https://spa.test/cb"], &["read"])
        .unwrap();
    let code = server
        .authorize(
            "spa",
            "https://spa.test/cb",
            &["read"],
            "user",
            Some("verifier"),
            10,
        )
        .unwrap();
    let tokens = server
        .exchange_code(
            &code,
            "spa",
            "",
            "https://spa.test/cb",
            Some("verifier"),
            11,
        )
        .unwrap();
    let refresh = tokens.refresh_token.clone().unwrap();
    let next = server.refresh(&refresh, "spa", "", 12).unwrap();
    assert_eq!(next.scope, "read");
}

#[test]
fn revoke_and_introspect_unknown_revoked_and_expired_tokens() {
    let mut server = setup();
    assert!(!server.revoke("missing"));
    assert_eq!(
        server.introspect("missing", 1),
        Err(OAuthError::InvalidGrant)
    );
    let tokens = server
        .client_credentials("app", "secret", &["read"], 100)
        .unwrap();
    assert!(server.revoke(&tokens.access_token));
    assert!(server.revoke(&tokens.access_token));
    assert_eq!(
        server.introspect(&tokens.access_token, 3_700),
        Err(OAuthError::Revoked)
    );
    let active = server
        .client_credentials("app", "secret", &["read"], 100)
        .unwrap();
    assert!(server.revoke(&active.access_token));
    assert_eq!(
        server.introspect(&active.access_token, 101),
        Err(OAuthError::Revoked)
    );
}

#[test]
fn large_timestamps_saturate_without_overflow() {
    let mut server = setup();
    let code = server
        .authorize(
            "app",
            "https://app.test/cb",
            &["read"],
            "user",
            None,
            u64::MAX - 10,
        )
        .unwrap();
    let tokens = server
        .exchange_code(
            &code,
            "app",
            "secret",
            "https://app.test/cb",
            None,
            u64::MAX - 5,
        )
        .unwrap();
    assert_eq!(
        server
            .introspect(&tokens.access_token, u64::MAX - 1)
            .unwrap()
            .expires_at,
        u64::MAX
    );
    assert_eq!(
        server.introspect(&tokens.access_token, u64::MAX),
        Err(OAuthError::Expired)
    );
    let direct = server
        .client_credentials("app", "secret", &["read"], u64::MAX)
        .unwrap();
    assert_eq!(
        server.introspect(&direct.access_token, u64::MAX),
        Err(OAuthError::Expired)
    );
}

#[test]
fn client_defaults_and_missing_client_credentials_errors() {
    let server = Doorkeeper::default();
    assert!(server.client("missing").is_none());
    let mut server = setup();
    assert_eq!(
        server.client_credentials("missing", "secret", &["read"], 1),
        Err(OAuthError::InvalidClient)
    );
    assert_eq!(
        server.refresh("missing", "missing", "secret", 1),
        Err(OAuthError::InvalidClient)
    );
}

#[test]
fn oauth_errors_display_and_implement_error() {
    let cases = [
        (OAuthError::InvalidClient, "invalid client"),
        (
            OAuthError::UnauthorizedClient,
            "client is not allowed this grant",
        ),
        (
            OAuthError::InvalidRedirectUri,
            "redirect uri is not registered",
        ),
        (OAuthError::InvalidScope, "scope is not allowed"),
        (OAuthError::InvalidGrant, "invalid grant"),
        (OAuthError::InvalidRefreshToken, "invalid refresh token"),
        (OAuthError::Expired, "token or code has expired"),
        (OAuthError::Revoked, "token has been revoked"),
    ];
    for (error, expected) in cases {
        assert_eq!(error.to_string(), expected);
        let boxed: Box<dyn std::error::Error> = Box::new(error);
        assert_eq!(boxed.to_string(), expected);
    }
}
