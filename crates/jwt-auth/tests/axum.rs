#![cfg(feature = "axum")]

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::routing::get;
use axum::{Extension, Json, Router};
use jwt_auth::{AuthenticatedToken, JwtAuth, JwtConfig, JwtError};
use serde_json::{json, Value};
use tower::ServiceExt;

async fn me(token: AuthenticatedToken) -> Json<Value> {
    Json(token.into_claims())
}

async fn summary(token: AuthenticatedToken) -> String {
    let alg = token.header().alg.name();
    let sub = token.claim("sub").and_then(Value::as_str).unwrap_or("none");
    let role = token
        .claims()
        .get("role")
        .and_then(Value::as_str)
        .unwrap_or("none");
    format!("{alg}|{sub}|{role}")
}

fn app(auth: JwtAuth) -> Router {
    Router::new()
        .route("/me", get(me))
        .route("/summary", get(summary))
        .layer(Extension(auth))
}

fn bare_app() -> Router {
    Router::new().route("/me", get(me))
}

fn request(path: &str, authorization: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder().method("GET").uri(path);
    if let Some(value) = authorization {
        builder = builder.header(header::AUTHORIZATION, value);
    }
    builder.body(Body::empty()).unwrap()
}

async fn body_text(response: axum::response::Response) -> String {
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

async fn assert_unauthorized(response: axum::response::Response) {
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response
            .headers()
            .get(header::WWW_AUTHENTICATE)
            .and_then(|value| value.to_str().ok()),
        Some("Bearer")
    );
    assert_eq!(body_text(response).await, "unauthorized");
}

#[tokio::test]
async fn accepts_valid_bearer_token() {
    let config = JwtConfig::new(b"secret");
    let claims = json!({"sub": "user-1", "role": "admin"});
    let token = config.encode(&claims).unwrap();
    let auth = JwtAuth::new(config);

    let response = app(auth)
        .oneshot(request("/me", Some(&format!("Bearer {token}"))))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = serde_json::from_str(&body_text(response).await).unwrap();
    assert_eq!(body, claims);
}

#[tokio::test]
async fn accepts_case_insensitive_scheme_and_extra_whitespace() {
    let config = JwtConfig::new(b"secret");
    let token = config.encode(&json!({"sub": "user-2"})).unwrap();
    let auth = JwtAuth::new(config);

    for header_value in [
        format!("bearer {token}"),
        format!("bEaReR    {token}"),
        format!("Bearer   {token}"),
    ] {
        let response = app(auth.clone())
            .oneshot(request("/me", Some(&header_value)))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK, "header: {header_value}");
        let body: Value = serde_json::from_str(&body_text(response).await).unwrap();
        assert_eq!(body, json!({"sub": "user-2"}));
    }
}

#[tokio::test]
async fn missing_or_malformed_authorization_returns_401() {
    let config = JwtConfig::new(b"secret");
    let token = config.encode(&json!({"sub": "user-1"})).unwrap();
    let auth = JwtAuth::new(config);

    let cases: Vec<Option<String>> = vec![
        None,
        Some("Basic abc".to_owned()),
        Some("Bearer".to_owned()),
        Some("Bearer ".to_owned()),
        Some(format!("Bearer {token} extra")),
        Some(format!("Token {token}")),
        Some(String::new()),
    ];
    for authorization in cases {
        let response = app(auth.clone())
            .oneshot(request("/me", authorization.as_deref()))
            .await
            .unwrap();
        assert_unauthorized(response).await;
    }
}

#[tokio::test]
async fn invalid_tokens_return_401() {
    let config = JwtConfig::new(b"secret");
    let auth = JwtAuth::new(config.clone());
    let wrong_key = JwtConfig::new(b"other-secret")
        .encode(&json!({"sub": "user-1"}))
        .unwrap();
    let expired = config.encode(&json!({"sub": "user-1", "exp": 1})).unwrap();

    for token in [wrong_key, expired, "not-a-token".to_owned()] {
        let response = app(auth.clone())
            .oneshot(request("/me", Some(&format!("Bearer {token}"))))
            .await
            .unwrap();
        assert_unauthorized(response).await;
    }
}

#[tokio::test]
async fn revoked_token_returns_401() {
    let config = JwtConfig::new(b"secret");
    let token = config
        .encode(&json!({"sub": "user-1", "jti": "jti-1"}))
        .unwrap();
    let auth = JwtAuth::new(config);
    auth.revoke("jti-1", None);
    assert!(auth.is_revoked("jti-1", 0));
    assert_eq!(auth.prune_revocations(10_000), 0);

    let response = app(auth.clone())
        .oneshot(request("/me", Some(&format!("Bearer {token}"))))
        .await
        .unwrap();
    assert_unauthorized(response).await;

    auth.revoke("jti-1", Some(500));
    assert_eq!(auth.verify(&token, 499).unwrap_err(), JwtError::Revoked);
    assert!(auth.verify(&token, 500).is_ok());
    assert_eq!(auth.prune_revocations(500), 1);
    assert!(!auth.is_revoked("jti-1", 500));
}

#[tokio::test]
async fn missing_extension_returns_401() {
    let config = JwtConfig::new(b"secret");
    let token = config.encode(&json!({"sub": "user-1"})).unwrap();
    let response = bare_app()
        .oneshot(request("/me", Some(&format!("Bearer {token}"))))
        .await
        .unwrap();
    assert_unauthorized(response).await;
}

#[tokio::test]
async fn summary_uses_header_and_claims() {
    let config = JwtConfig::new(b"secret");
    let token = config
        .encode(&json!({"sub": "user-3", "role": "editor"}))
        .unwrap();
    let auth = JwtAuth::new(config);
    let response = app(auth)
        .oneshot(request("/summary", Some(&format!("Bearer {token}"))))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_text(response).await, "HS256|user-3|editor");
}

#[tokio::test]
async fn jwt_auth_methods() {
    let config = JwtConfig::new(b"secret").with_algorithm(jwt_auth::Algorithm::HS512);
    let token = config.encode(&json!({"sub": "user-4"})).unwrap();
    let auth = JwtAuth::new(config);
    assert_eq!(auth.config().secret(), b"secret");
    assert_eq!(auth.config().algorithm(), jwt_auth::Algorithm::HS512);
    assert!(auth.decode_token(&token).is_ok());
    assert!(auth.verify(&token, 100).is_ok());
    let decoded = auth.decode_token(&token).unwrap();
    assert_eq!(decoded.claim("sub"), Some(&json!("user-4")));
}
