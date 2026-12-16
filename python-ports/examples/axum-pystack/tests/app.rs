use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::Body;
use axum::http::{header, HeaderMap, Method, Request, StatusCode};
use axum::Router;
use axum_pystack::{
    app, app_with_state, AppState, JWT_ISSUER, JWT_SECRET, SESSION_KEY, SESSION_SALT, TOKEN_TTL,
};
use http_body_util::BodyExt;
use itsdangerous::URLSafeTimedSerializer;
use jwt::{decode_at, encode, Algorithm, Validation};
use serde_json::{json, Value};
use tower::ServiceExt;

async fn send_raw(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<&str>,
    content_type: Option<&str>,
    bearer: Option<&str>,
) -> (StatusCode, HeaderMap, String) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(content_type) = content_type {
        builder = builder.header(header::CONTENT_TYPE, content_type);
    }
    if let Some(token) = bearer {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let request = match body {
        Some(body) => builder.body(Body::from(body.to_owned())),
        None => builder.body(Body::empty()),
    }
    .expect("request should build");

    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("router should respond");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body should collect")
        .to_bytes();
    let text = String::from_utf8(bytes.to_vec()).expect("body should be UTF-8");
    (status, headers, text)
}

async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<&str>,
    bearer: Option<&str>,
) -> (StatusCode, HeaderMap, String) {
    let content_type = body.map(|_| "application/json");
    send_raw(app, method, uri, body, content_type, bearer).await
}

fn body_json(body: &str) -> Value {
    serde_json::from_str(body).expect("body should be JSON")
}

fn assert_json_response(headers: &HeaderMap) {
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    assert!(
        content_type.starts_with("application/json"),
        "unexpected content type: {content_type}"
    );
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after the Unix epoch")
        .as_secs()
}

fn now_unix_i64() -> i64 {
    i64::try_from(now_unix()).unwrap_or(i64::MAX)
}

fn tamper(token: &str) -> String {
    let mut chars: Vec<char> = token.chars().collect();
    let index = chars.len() / 2;
    chars[index] = if chars[index] == 'A' { 'B' } else { 'A' };
    chars.into_iter().collect()
}

#[tokio::test]
async fn health_fallback_and_json_errors() {
    let app = app();

    let (status, headers, body) = send(&app, Method::GET, "/health", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_json_response(&headers);
    assert_eq!(
        body_json(&body),
        json!({"status": "ok", "service": "axum-pystack"})
    );

    let (status, headers, body) = send(&app, Method::GET, "/missing", None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_json_response(&headers);
    assert_eq!(body_json(&body), json!({"error": "not found"}));

    let (status, headers, body) =
        send(&app, Method::POST, "/session", Some("{not json"), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_json_response(&headers);
    let value = body_json(&body);
    let error = value["error"].as_str().expect("error should be a string");
    assert!(
        error.starts_with("invalid JSON body:"),
        "unexpected error: {error}"
    );

    let (status, _, body) = send(&app, Method::POST, "/session", Some("{}"), None).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let value = body_json(&body);
    let error = value["error"].as_str().expect("error should be a string");
    assert!(
        error.starts_with("invalid JSON body:"),
        "unexpected error: {error}"
    );

    let (status, _, body) = send(
        &app,
        Method::POST,
        "/session",
        Some(r#"{"user":"   "}"#),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body_json(&body), json!({"error": "user must not be blank"}));
}

#[tokio::test]
async fn http_error_statuses_and_method_not_allowed_are_json() {
    let app = app();

    let (status, headers, body) = send(&app, Method::GET, "/session", None, None).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_json_response(&headers);
    assert_eq!(body_json(&body), json!({"error": "method not allowed"}));

    let (status, headers, body) = send(&app, Method::POST, "/health", None, None).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_json_response(&headers);
    assert_eq!(body_json(&body), json!({"error": "method not allowed"}));

    let (status, headers, body) = send_raw(
        &app,
        Method::POST,
        "/session",
        Some(r#"{"user":"ada"}"#),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_json_response(&headers);
    let value = body_json(&body);
    let error = value["error"].as_str().expect("error should be a string");
    assert!(
        error.starts_with("invalid JSON body:"),
        "unexpected error: {error}"
    );
    assert!(error.contains("Content-Type"), "unexpected error: {error}");

    let (status, headers, body) = send_raw(
        &app,
        Method::POST,
        "/session",
        Some(r#"{"user":"ada"}"#),
        Some("text/plain"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_json_response(&headers);
    let value = body_json(&body);
    let error = value["error"].as_str().expect("error should be a string");
    assert!(
        error.starts_with("invalid JSON body:"),
        "unexpected error: {error}"
    );

    let (status, headers, body) =
        send(&app, Method::POST, "/tokens", Some(r#"{"sub":42}"#), None).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_json_response(&headers);
    let value = body_json(&body);
    let error = value["error"].as_str().expect("error should be a string");
    assert!(
        error.starts_with("invalid JSON body:"),
        "unexpected error: {error}"
    );

    let oversized = format!(r#"{{"markdown":"{}"}}"#, "a".repeat(2 * 1024 * 1024 + 1));
    let (status, headers, body) = send(&app, Method::POST, "/render", Some(&oversized), None).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_json_response(&headers);
    let value = body_json(&body);
    let error = value["error"].as_str().expect("error should be a string");
    assert!(
        error.starts_with("invalid JSON body:"),
        "unexpected error: {error}"
    );
}

#[tokio::test]
async fn slug_route_uses_stopwords_and_transliteration() {
    let app = app();

    let cases = [
        ("/slug/Hello%2C%20World%21", "Hello, World!", "hello-world"),
        (
            "/slug/Caf%C3%A9%20M%C3%BCnster",
            "Café Münster",
            "cafe-munster",
        ),
        (
            "/slug/The%20Art%20of%20Rust",
            "The Art of Rust",
            "art-of-rust",
        ),
    ];

    for (uri, input, slug) in cases {
        let (status, headers, body) = send(&app, Method::GET, uri, None, None).await;
        assert_eq!(status, StatusCode::OK, "uri {uri}");
        assert_json_response(&headers);
        assert_eq!(
            body_json(&body),
            json!({"input": input, "slug": slug}),
            "uri {uri}"
        );
    }
}

#[tokio::test]
async fn session_tokens_round_trip_and_reject_tampering_and_expiry() {
    let app = app();

    let (status, headers, body) = send(
        &app,
        Method::POST,
        "/session",
        Some(r#"{"user":" ada "}"#),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_json_response(&headers);
    let created = body_json(&body);
    let token = created["token"].as_str().expect("token should be a string");
    assert_eq!(token.split('.').count(), 3);
    assert!(!token.is_empty());

    let uri = format!("/session/{token}");
    let (status, headers, body) = send(&app, Method::GET, &uri, None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_json_response(&headers);
    assert_eq!(body_json(&body), json!({"claims": {"user": "ada"}}));

    let tampered = tamper(token);
    let uri = format!("/session/{tampered}");
    let (status, _, body) = send(&app, Method::GET, &uri, None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        body_json(&body),
        json!({"error": "invalid or expired session token"})
    );

    let now = now_unix_i64();
    let serializer = URLSafeTimedSerializer::new(SESSION_KEY, SESSION_SALT);
    let expired = serializer
        .dumps_at(&json!({"user": "old"}), now - 7_200)
        .expect("session should sign");
    let uri = format!("/session/{expired}");
    let (status, _, body) = send(&app, Method::GET, &uri, None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        body_json(&body),
        json!({"error": "invalid or expired session token"})
    );

    let state = AppState {
        session_key: b"custom-session-secret".to_vec(),
        jwt_secret: b"custom-jwt-secret".to_vec(),
    };
    let custom_app = app_with_state(state);
    let custom_serializer = URLSafeTimedSerializer::new(b"custom-session-secret", SESSION_SALT);
    let custom_token = custom_serializer
        .dumps_at(&json!({"user": "grace"}), now)
        .expect("session should sign");
    let uri = format!("/session/{custom_token}");
    let (status, _, body) = send(&custom_app, Method::GET, &uri, None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body_json(&body), json!({"claims": {"user": "grace"}}));

    let (status, _, _) = send(&app, Method::GET, &uri, None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn password_hash_and_verify_routes() {
    let app = app();
    let password = "correct horse battery staple";
    let payload = json!({"password": password}).to_string();

    let (status, headers, body) =
        send(&app, Method::POST, "/passwords", Some(&payload), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_json_response(&headers);
    let created = body_json(&body);
    let hash = created["hash"].as_str().expect("hash should be a string");
    assert!(hash.starts_with("$pbkdf2-sha256$29000$"));
    assert_eq!(hash.split('$').count(), 5);

    let good = json!({"password": password, "hash": hash}).to_string();
    let (status, headers, body) =
        send(&app, Method::POST, "/passwords/verify", Some(&good), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_json_response(&headers);
    assert_eq!(body_json(&body), json!({"valid": true}));

    let bad = json!({"password": "wrong", "hash": hash}).to_string();
    let (status, _, body) = send(&app, Method::POST, "/passwords/verify", Some(&bad), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body_json(&body), json!({"valid": false}));

    let malformed = json!({"password": password, "hash": "not-a-passlib-hash"}).to_string();
    let (status, headers, body) = send(
        &app,
        Method::POST,
        "/passwords/verify",
        Some(&malformed),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_json_response(&headers);
    assert_eq!(
        body_json(&body),
        json!({"error": "malformed password hash"})
    );

    let low_rounds = "$pbkdf2-sha256$10$c2FsdA$YywoEuRtRgQQK6dhjp1tfS.BKPYma0oDJk0qBGC33LM";
    let invalid_rounds = json!({"password": password, "hash": low_rounds}).to_string();
    let (status, _, body) = send(
        &app,
        Method::POST,
        "/passwords/verify",
        Some(&invalid_rounds),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body_json(&body), json!({"error": "invalid password hash"}));

    let high_rounds = "$pbkdf2-sha256$1000001$c2FsdA$YywoEuRtRgQQK6dhjp1tfS.BKPYma0oDJk0qBGC33LM";
    let high_payload = json!({"password": password, "hash": high_rounds}).to_string();
    let (status, headers, body) = send(
        &app,
        Method::POST,
        "/passwords/verify",
        Some(&high_payload),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_json_response(&headers);
    assert_eq!(
        body_json(&body),
        json!({"error": "password hash rounds too high"})
    );
}

#[tokio::test]
async fn jwt_issue_me_and_rejections() {
    let app = app();
    let (status, headers, body) = send(
        &app,
        Method::POST,
        "/tokens",
        Some(r#"{"sub":"ada"}"#),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_json_response(&headers);
    let created = body_json(&body);
    let token = created["token"].as_str().expect("token should be a string");
    let expires_at = created["expires_at"]
        .as_u64()
        .expect("expires_at should be a number");
    assert_eq!(token.split('.').count(), 3);
    let now = now_unix();
    assert!(expires_at >= now + TOKEN_TTL - 60);
    assert!(expires_at <= now + TOKEN_TTL + 60);

    let validation = Validation::new()
        .issuer(JWT_ISSUER)
        .require("sub")
        .require("exp");
    let decoded = decode_at(token, JWT_SECRET, &[Algorithm::HS256], &validation, now)
        .expect("issued token should decode");
    assert_eq!(decoded.claims["sub"].as_str(), Some("ada"));
    assert_eq!(decoded.claims["role"].as_str(), Some("member"));
    assert_eq!(decoded.claims["iss"].as_str(), Some(JWT_ISSUER));
    assert_eq!(decoded.claims["exp"].as_u64(), Some(expires_at));
    assert_eq!(decoded.header.alg, Algorithm::HS256);

    let (status, headers, body) = send(&app, Method::GET, "/me", None, Some(token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_json_response(&headers);
    let me = body_json(&body);
    assert_eq!(me["algorithm"].as_str(), Some("HS256"));
    assert_eq!(me["claims"]["sub"].as_str(), Some("ada"));
    assert_eq!(me["claims"]["role"].as_str(), Some("member"));
    assert_eq!(me["claims"]["iss"].as_str(), Some(JWT_ISSUER));

    let tampered = tamper(token);
    let (status, headers, body) = send(&app, Method::GET, "/me", None, Some(&tampered)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_json_response(&headers);
    assert_eq!(
        body_json(&body),
        json!({"error": "invalid or expired bearer token"})
    );

    let (status, _, body) = send(&app, Method::GET, "/me", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        body_json(&body),
        json!({"error": "missing or invalid Authorization header"})
    );

    let now_i64 = now_unix_i64();
    let expired_claims = json!({
        "sub": "old",
        "role": "member",
        "iss": JWT_ISSUER,
        "exp": now_i64 - 60,
    });
    let expired =
        encode(&expired_claims, JWT_SECRET, Algorithm::HS256).expect("expired token should encode");
    let (status, _, body) = send(&app, Method::GET, "/me", None, Some(&expired)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        body_json(&body),
        json!({"error": "invalid or expired bearer token"})
    );

    let wrong_issuer_claims = json!({
        "sub": "ada",
        "role": "admin",
        "iss": "someone-else",
        "exp": now_i64 + 600,
    });
    let wrong_issuer = encode(&wrong_issuer_claims, JWT_SECRET, Algorithm::HS256)
        .expect("wrong-issuer token should encode");
    let (status, _, body) = send(&app, Method::GET, "/me", None, Some(&wrong_issuer)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        body_json(&body),
        json!({"error": "invalid or expired bearer token"})
    );

    let (status, _, body) = send(
        &app,
        Method::POST,
        "/tokens",
        Some(r#"{"sub":"ada","role":"admin"}"#),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let admin_token = body_json(&body)["token"]
        .as_str()
        .expect("token should be a string")
        .to_owned();
    let (status, _, body) = send(&app, Method::GET, "/me", None, Some(&admin_token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body_json(&body)["claims"]["role"].as_str(), Some("admin"));

    let (status, _, body) =
        send(&app, Method::POST, "/tokens", Some(r#"{"sub":"  "}"#), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body_json(&body), json!({"error": "sub must not be blank"}));

    let (status, _, body) = send(
        &app,
        Method::POST,
        "/tokens",
        Some(r#"{"sub":"ada","role":" "}"#),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body_json(&body), json!({"error": "role must not be blank"}));
}

#[tokio::test]
async fn totp_issue_verify_and_reject_invalid_secret() {
    let app = app();
    let (status, headers, body) = send(
        &app,
        Method::POST,
        "/totp",
        Some(r#"{"secret":"JBSWY3DPEHPK3PXP","at":1700000000}"#),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_json_response(&headers);
    let value = body_json(&body);
    assert_eq!(value["code"].as_str(), Some("324550"));
    assert_eq!(
        value["uri"].as_str(),
        Some("otpauth://totp/PyStack%3Ademo%40example.com?secret=JBSWY3DPEHPK3PXP&issuer=PyStack")
    );
    assert!(value["uri"]
        .as_str()
        .expect("uri should be a string")
        .contains("issuer=PyStack"));

    let (status, _, body) = send(
        &app,
        Method::POST,
        "/totp",
        Some(r#"{"secret":"JBSWY3DPEHPK3PXP","at":1700000030}"#),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body_json(&body)["code"].as_str(), Some("367665"));

    let (status, _, body) = send(
        &app,
        Method::POST,
        "/totp/verify",
        Some(r#"{"secret":"JBSWY3DPEHPK3PXP","code":"324550","at":1700000000}"#),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body_json(&body), json!({"valid": true}));

    let (status, _, body) = send(
        &app,
        Method::POST,
        "/totp/verify",
        Some(r#"{"secret":"JBSWY3DPEHPK3PXP","code":"000000","at":1700000000}"#),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body_json(&body), json!({"valid": false}));

    let (status, _, body) = send(
        &app,
        Method::POST,
        "/totp/verify",
        Some(r#"{"secret":"JBSWY3DPEHPK3PXP","code":"367665","at":1700000000}"#),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body_json(&body), json!({"valid": false}));

    let (status, headers, body) = send(
        &app,
        Method::POST,
        "/totp",
        Some(r#"{"secret":"not-base32!","at":1700000000}"#),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_json_response(&headers);
    let value = body_json(&body);
    let error = value["error"].as_str().expect("error should be a string");
    assert!(
        error.starts_with("invalid TOTP secret: "),
        "unexpected error: {error}"
    );

    let (status, _, body) = send(
        &app,
        Method::POST,
        "/totp/verify",
        Some(r#"{"secret":"not-base32!","code":"324550","at":1700000000}"#),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let value = body_json(&body);
    let error = value["error"].as_str().expect("error should be a string");
    assert!(
        error.starts_with("invalid TOTP secret: "),
        "unexpected error: {error}"
    );
}

#[tokio::test]
async fn markdown_render_is_sanitized() {
    let app = app();
    let markdown = "# Title\n\n| Name | Age |\n| --- | ---: |\n| Alice | 30 |\n\nHello **world** and [docs](https://example.com/docs).\n\n<script>alert(1)</script>\n\n[click](javascript:alert(1))";
    let payload = json!({"markdown": markdown}).to_string();

    let (status, headers, body) = send(&app, Method::POST, "/render", Some(&payload), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_json_response(&headers);
    let value = body_json(&body);
    let html = value["html"].as_str().expect("html should be a string");

    assert!(html.contains("<h1>Title</h1>"), "html: {html}");
    assert!(html.contains("<table>"), "html: {html}");
    assert!(html.contains("<th>Name</th>"), "html: {html}");
    assert!(
        html.contains("<th align=\"right\">Age</th>"),
        "html: {html}"
    );
    assert!(html.contains("<td align=\"right\">30</td>"), "html: {html}");
    assert!(html.contains("<strong>world</strong>"), "html: {html}");
    assert!(
        html.contains("<a href=\"https://example.com/docs\">docs</a>"),
        "html: {html}"
    );
    assert!(!html.contains("<script"), "html: {html}");
    assert!(
        html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"),
        "html: {html}"
    );
    assert!(!html.contains("javascript:"), "html: {html}");
    assert!(html.contains("<a>click</a>"), "html: {html}");

    let payload = json!({"markdown": ""}).to_string();
    let (status, _, body) = send(&app, Method::POST, "/render", Some(&payload), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body_json(&body), json!({"html": ""}));
}

#[tokio::test]
async fn stats_formatting() {
    let app = app();

    let (status, headers, body) = send(&app, Method::GET, "/stats/1234567", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_json_response(&headers);
    assert_eq!(
        body_json(&body),
        json!({
            "value": 1234567,
            "comma": "1,234,567",
            "word": "1.2 million",
            "ordinal": "1234567th",
            "size_decimal": "1.2 MB",
            "duration": "14 days",
        })
    );

    let (status, _, body) = send(&app, Method::GET, "/stats/42", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body_json(&body),
        json!({
            "value": 42,
            "comma": "42",
            "word": "42",
            "ordinal": "42nd",
            "size_decimal": "42 Bytes",
            "duration": "42 seconds",
        })
    );

    let (status, headers, body) = send(&app, Method::GET, "/stats/-42", None, None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_json_response(&headers);
    assert_eq!(body_json(&body), json!({"error": "n must be non-negative"}));

    let (status, headers, body) = send(&app, Method::GET, "/stats/not-a-number", None, None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_json_response(&headers);
    assert_eq!(
        body_json(&body),
        json!({"error": "n must be a 64-bit integer"})
    );
}

#[tokio::test]
async fn feed_summary() {
    let app = app();
    let (status, headers, body) = send(&app, Method::GET, "/feed", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_json_response(&headers);
    let value = body_json(&body);

    assert_eq!(value["feed_type"].as_str(), Some("rss2"));
    assert_eq!(value["title"].as_str(), Some("PyStack Notes"));
    assert_eq!(value["link"].as_str(), Some("https://example.com/"));
    assert_eq!(
        value["description"].as_str(),
        Some("Notes on porting Python packages to Rust.")
    );
    assert_eq!(value["language"].as_str(), Some("en-us"));
    assert_eq!(value["entry_count"].as_u64(), Some(2));
    assert_eq!(value["entry_count_human"].as_str(), Some("2"));

    let entries = value["entries"]
        .as_array()
        .expect("entries should be an array");
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0]["title"].as_str(), Some("Signing values safely"));
    assert_eq!(
        entries[0]["link"].as_str(),
        Some("https://example.com/posts/signing-values")
    );
    assert_eq!(
        entries[0]["published"].as_str(),
        Some("2026-12-14T08:00:00+00:00")
    );
    assert_eq!(entries[0]["authors"], json!(["Bindles"]));
    assert_eq!(entries[0]["categories"], json!(["security"]));
    assert_eq!(entries[1]["title"].as_str(), Some("Tables from feeds"));
    assert_eq!(
        entries[1]["link"].as_str(),
        Some("https://example.com/posts/tables-from-feeds")
    );
    assert_eq!(
        entries[1]["published"].as_str(),
        Some("2026-12-15T10:15:00+00:00")
    );
    assert_eq!(entries[1]["authors"], json!(["Bindles"]));
    assert_eq!(entries[1]["categories"], json!(["rust"]));
}

#[tokio::test]
async fn feed_table_route() {
    let app = app();
    let (status, headers, body) = send(&app, Method::GET, "/feed/table", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok()),
        Some("text/plain; charset=utf-8")
    );

    let lines: Vec<&str> = body.lines().collect();
    assert_eq!(lines.len(), 4, "table: {body}");
    assert!(
        lines
            .iter()
            .all(|line| line.starts_with("| ") && line.ends_with(" |")),
        "table: {body}"
    );
    assert!(
        lines[0].contains("Title") && lines[0].contains("Link") && lines[0].contains("Published"),
        "table: {body}"
    );
    assert!(lines[1].contains("---"), "table: {body}");
    assert!(lines[2].contains("Signing values safely"), "table: {body}");
    assert!(
        lines[2].contains("https://example.com/posts/signing-values"),
        "table: {body}"
    );
    assert!(
        lines[2].contains("2026-12-14T08:00:00+00:00"),
        "table: {body}"
    );
    assert!(lines[3].contains("Tables from feeds"), "table: {body}");
    assert!(
        lines[3].contains("https://example.com/posts/tables-from-feeds"),
        "table: {body}"
    );
    assert!(
        lines[3].contains("2026-12-15T10:15:00+00:00"),
        "table: {body}"
    );
}
