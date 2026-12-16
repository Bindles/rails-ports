#![forbid(unsafe_code)]
//! One Axum service that composes ten `python-ports` crates.
//!
//! The app is an in-memory demo with JSON routes for slugs, signed sessions,
//! PBKDF2 password hashes, JWTs, TOTP codes, sanitized Markdown, humanized
//! numbers, an embedded RSS feed and a text table. All state is fixed at
//! startup with [`AppState`]; nothing is stored on disk.
//!
//! ```
//! use axum::body::Body;
//! use axum::http::{Request, StatusCode};
//! use http_body_util::BodyExt;
//! use tower::ServiceExt;
//!
//! #[tokio::main]
//! async fn main() {
//!     let response = axum_pystack::app()
//!         .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap())
//!         .await
//!         .unwrap();
//!     assert_eq!(response.status(), StatusCode::OK);
//!
//!     let bytes = response.into_body().collect().await.unwrap().to_bytes();
//!     let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
//!     assert_eq!(value["status"], "ok");
//!     assert_eq!(value["service"], "axum-pystack");
//! }
//! ```
//!
//! # Routes
//!
//! | Method | Path | Purpose |
//! |---|---|---|
//! | `GET` | `/health` | Service status |
//! | `GET` | `/slug/{title}` | Slugify a path segment |
//! | `POST` | `/session` | Sign a session token |
//! | `GET` | `/session/{token}` | Verify a session token |
//! | `POST` | `/passwords` | Hash a password |
//! | `POST` | `/passwords/verify` | Verify a password against a hash |
//! | `POST` | `/tokens` | Issue a JWT |
//! | `GET` | `/me` | Read claims from a Bearer JWT |
//! | `POST` | `/totp` | Make a TOTP code and provisioning URI |
//! | `POST` | `/totp/verify` | Verify a TOTP code |
//! | `POST` | `/render` | Render Markdown and sanitize it |
//! | `GET` | `/stats/{n}` | Humanize an integer |
//! | `GET` | `/feed` | Parse the embedded RSS feed as JSON |
//! | `GET` | `/feed/table` | Render feed titles as a GitHub table |
//!
//! Errors are JSON objects shaped like `{"error": "..."}`. Unknown routes
//! return `404` with `{"error": "not found"}`, and unsupported methods on a
//! known route return `405` with `{"error": "method not allowed"}`. JSON
//! extractor rejections keep their HTTP status: `400` for syntax errors, `422`
//! for missing or wrongly typed fields, `415` for a missing or non-JSON
//! `Content-Type`, and `413` for a body over Axum's 2 MiB limit.

use std::time::{SystemTime, UNIX_EPOCH};

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use bleach::Cleaner;
use feedparser::{parse, FeedType};
use humanize::{intcomma, intword, naturaldelta, naturalsize, ordinal};
use itsdangerous::URLSafeTimedSerializer;
use jwt::{decode_at, encode, Algorithm, Validation};
use markdown::Markdown;
use passlib::pbkdf2_sha256;
use passlib::PasslibError;
use pyotp::Totp;
use serde::Deserialize;
use serde_json::{json, Value};
use slugify::Slugify;
use tabulate::{Table, TableFormat};

/// Default signing key for session tokens in [`AppState::default`].
pub const SESSION_KEY: &[u8] = b"pystack-demo-session-key-change-me";
/// Salt used by the session serializer.
pub const SESSION_SALT: &[u8] = b"pystack-session";
/// Maximum age of a session token in seconds.
pub const SESSION_MAX_AGE: i64 = 3_600;
/// Default HMAC key for JWTs in [`AppState::default`].
pub const JWT_SECRET: &[u8] = b"pystack-demo-jwt-secret-change-me";
/// Issuer set on issued JWTs and required by `GET /me`.
pub const JWT_ISSUER: &str = "axum-pystack";
/// Lifetime of an issued JWT in seconds.
pub const TOKEN_TTL: u64 = 3_600;
/// Maximum PBKDF2 round count accepted by `POST /passwords/verify`.
pub const MAX_VERIFY_ROUNDS: u32 = 1_000_000;
/// Embedded RSS 2.0 fixture served by the feed routes.
pub const FEED_XML: &str = include_str!("fixture.xml");

/// Signing keys used by the session and JWT routes.
#[derive(Clone, Debug)]
pub struct AppState {
    /// Secret key for `itsdangerous` session tokens.
    pub session_key: Vec<u8>,
    /// HMAC key for JWT issue and verification.
    pub jwt_secret: Vec<u8>,
}

impl Default for AppState {
    fn default() -> Self {
        AppState {
            session_key: SESSION_KEY.to_vec(),
            jwt_secret: JWT_SECRET.to_vec(),
        }
    }
}

/// Build the demo router with [`AppState::default`].
pub fn app() -> Router {
    app_with_state(AppState::default())
}

/// Build the demo router with explicit signing keys.
pub fn app_with_state(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/slug/{title}", get(make_slug))
        .route("/session", post(create_session))
        .route("/session/{token}", get(read_session))
        .route("/passwords", post(hash_password))
        .route("/passwords/verify", post(verify_password))
        .route("/tokens", post(issue_token))
        .route("/me", get(me))
        .route("/totp", post(make_totp))
        .route("/totp/verify", post(verify_totp))
        .route("/render", post(render_markdown))
        .route("/stats/{n}", get(stats))
        .route("/feed", get(feed_summary))
        .route("/feed/table", get(feed_table))
        .fallback(not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .with_state(state)
}

#[derive(Debug)]
struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        ApiError {
            status,
            message: message.into(),
        }
    }

    fn bad_request(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, message)
    }

    fn unauthorized(message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNAUTHORIZED, message)
    }

    fn internal(message: impl Into<String>) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, message)
    }

    fn not_found() -> Self {
        Self::new(StatusCode::NOT_FOUND, "not found")
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}

fn parse_json<T>(payload: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    payload.map(|Json(value)| value).map_err(|error| {
        let status = error.status();
        ApiError::new(status, format!("invalid JSON body: {error}"))
    })
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn now_unix_i64() -> i64 {
    i64::try_from(now_unix()).unwrap_or(i64::MAX)
}

fn password_hash_rounds(hash: &str) -> Option<u32> {
    let rest = hash.strip_prefix("$pbkdf2-sha256$")?;
    rest.split('$').next()?.parse().ok()
}

#[derive(Debug, Deserialize)]
struct SessionRequest {
    user: String,
}

#[derive(Debug, Deserialize)]
struct PasswordRequest {
    password: String,
}

#[derive(Debug, Deserialize)]
struct VerifyPasswordRequest {
    password: String,
    hash: String,
}

#[derive(Debug, Deserialize)]
struct TokenRequest {
    sub: String,
    #[serde(default)]
    role: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TotpRequest {
    secret: String,
    #[serde(default)]
    at: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct TotpVerifyRequest {
    secret: String,
    code: String,
    #[serde(default)]
    at: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct RenderRequest {
    markdown: String,
}

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "service": "axum-pystack" }))
}

async fn make_slug(Path(title): Path<String>) -> Json<Value> {
    let slug = Slugify::new()
        .stopwords(&["the", "a", "an"])
        .slugify(&title);
    Json(json!({ "input": title, "slug": slug }))
}

async fn create_session(
    State(state): State<AppState>,
    payload: Result<Json<SessionRequest>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let request = parse_json(payload)?;
    let user = request.user.trim();
    if user.is_empty() {
        return Err(ApiError::bad_request("user must not be blank"));
    }

    let serializer = URLSafeTimedSerializer::new(&state.session_key, SESSION_SALT);
    let token = serializer
        .dumps_at(&json!({ "user": user }), now_unix_i64())
        .map_err(|error| ApiError::internal(format!("could not sign session: {error}")))?;
    Ok(Json(json!({ "token": token })))
}

async fn read_session(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let serializer = URLSafeTimedSerializer::new(&state.session_key, SESSION_SALT);
    let claims = serializer
        .loads(&token, now_unix_i64(), Some(SESSION_MAX_AGE))
        .map_err(|_| ApiError::unauthorized("invalid or expired session token"))?;
    Ok(Json(json!({ "claims": claims })))
}

async fn hash_password(
    payload: Result<Json<PasswordRequest>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let request = parse_json(payload)?;
    let password = request.password;
    let hash = tokio::task::spawn_blocking(move || pbkdf2_sha256::hash_password(&password))
        .await
        .map_err(|error| ApiError::internal(format!("password task failed: {error}")))?
        .map_err(|error| ApiError::internal(format!("could not hash password: {error}")))?;
    Ok(Json(json!({ "hash": hash })))
}

async fn verify_password(
    payload: Result<Json<VerifyPasswordRequest>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let VerifyPasswordRequest { password, hash } = parse_json(payload)?;
    if password_hash_rounds(&hash).is_some_and(|rounds| rounds > MAX_VERIFY_ROUNDS) {
        return Err(ApiError::bad_request("password hash rounds too high"));
    }
    let verification =
        tokio::task::spawn_blocking(move || pbkdf2_sha256::verify_password(&password, &hash))
            .await
            .map_err(|error| ApiError::internal(format!("password task failed: {error}")))?;
    match verification {
        Ok(valid) => Ok(Json(json!({ "valid": valid }))),
        Err(PasslibError::MalformedHash(_)) => {
            Err(ApiError::bad_request("malformed password hash"))
        }
        Err(PasslibError::InvalidRounds(_)) => Err(ApiError::bad_request("invalid password hash")),
        Err(error) => Err(ApiError::internal(format!(
            "could not verify password: {error}"
        ))),
    }
}

async fn issue_token(
    State(state): State<AppState>,
    payload: Result<Json<TokenRequest>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let request = parse_json(payload)?;
    let sub = request.sub.trim();
    if sub.is_empty() {
        return Err(ApiError::bad_request("sub must not be blank"));
    }
    let role = request.role.as_deref().map(str::trim).unwrap_or("member");
    if role.is_empty() {
        return Err(ApiError::bad_request("role must not be blank"));
    }

    let now = now_unix();
    let expires_at = now.saturating_add(TOKEN_TTL);
    let claims = json!({
        "sub": sub,
        "role": role,
        "iss": JWT_ISSUER,
        "iat": now,
        "exp": expires_at,
    });
    let token = encode(&claims, &state.jwt_secret, Algorithm::HS256)
        .map_err(|error| ApiError::internal(format!("could not issue token: {error}")))?;
    Ok(Json(json!({ "token": token, "expires_at": expires_at })))
}

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.trim().split_once(char::is_whitespace)?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let token = token.trim();
    if token.is_empty() {
        None
    } else {
        Some(token)
    }
}

async fn me(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<Value>, ApiError> {
    let token = bearer_token(&headers)
        .ok_or_else(|| ApiError::unauthorized("missing or invalid Authorization header"))?;
    let validation = Validation::new()
        .issuer(JWT_ISSUER)
        .require("sub")
        .require("exp");
    let decoded = decode_at(
        token,
        &state.jwt_secret,
        &[Algorithm::HS256],
        &validation,
        now_unix(),
    )
    .map_err(|_| ApiError::unauthorized("invalid or expired bearer token"))?;
    Ok(Json(json!({
        "claims": decoded.claims,
        "algorithm": decoded.header.alg.name(),
    })))
}

async fn make_totp(
    payload: Result<Json<TotpRequest>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let request = parse_json(payload)?;
    let totp = Totp::new(&request.secret)
        .map_err(|error| ApiError::bad_request(format!("invalid TOTP secret: {error}")))?;
    let at = request.at.unwrap_or_else(now_unix);
    let code = totp.at(at);
    let uri = totp.provisioning_uri("demo@example.com", Some("PyStack"));
    Ok(Json(json!({ "code": code, "uri": uri })))
}

async fn verify_totp(
    payload: Result<Json<TotpVerifyRequest>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let request = parse_json(payload)?;
    let totp = Totp::new(&request.secret)
        .map_err(|error| ApiError::bad_request(format!("invalid TOTP secret: {error}")))?;
    let at = request.at.unwrap_or_else(now_unix);
    let valid = totp.verify(&request.code, at);
    Ok(Json(json!({ "valid": valid })))
}

async fn render_markdown(
    payload: Result<Json<RenderRequest>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let request = parse_json(payload)?;
    let html = Markdown::new().tables(true).render(&request.markdown);
    let cleaner = Cleaner::new()
        .tags(&[
            "a",
            "abbr",
            "b",
            "blockquote",
            "br",
            "code",
            "em",
            "h1",
            "h2",
            "h3",
            "h4",
            "h5",
            "h6",
            "hr",
            "i",
            "li",
            "ol",
            "p",
            "pre",
            "strong",
            "table",
            "tbody",
            "td",
            "th",
            "thead",
            "tr",
            "ul",
        ])
        .attributes("a", &["href", "title"])
        .attributes("th", &["align"])
        .attributes("td", &["align"]);
    Ok(Json(json!({ "html": cleaner.clean(&html) })))
}

async fn stats(Path(raw): Path<String>) -> Result<Json<Value>, ApiError> {
    let n: i64 = raw
        .parse()
        .map_err(|_| ApiError::bad_request("n must be a 64-bit integer"))?;
    if n < 0 {
        return Err(ApiError::bad_request("n must be non-negative"));
    }
    Ok(Json(json!({
        "value": n,
        "comma": intcomma(n),
        "word": intword(n),
        "ordinal": ordinal(n),
        "size_decimal": naturalsize(n as f64, false),
        "duration": naturaldelta(n as f64),
    })))
}

#[allow(clippy::redundant_closure_for_method_calls)] // chrono is not a direct dependency
async fn feed_summary() -> Result<Json<Value>, ApiError> {
    let feed = parse(FEED_XML)
        .map_err(|error| ApiError::internal(format!("could not parse fixture feed: {error}")))?;
    let feed_type = match feed.feed_type {
        FeedType::Rss2 => "rss2",
        FeedType::Atom10 => "atom10",
    };
    let entries: Vec<Value> = feed
        .entries
        .iter()
        .map(|entry| {
            json!({
                "title": entry.title.as_deref(),
                "link": entry.link.as_deref(),
                "published": entry.published.as_ref().map(|date| date.to_rfc3339()),
                "authors": &entry.authors,
                "categories": &entry.categories,
            })
        })
        .collect();
    let entry_count = feed.entries.len();
    let entry_count_i64 = i64::try_from(entry_count).unwrap_or(i64::MAX);

    Ok(Json(json!({
        "feed_type": feed_type,
        "title": feed.title.as_deref(),
        "link": feed.link.as_deref(),
        "description": feed.description.as_deref(),
        "language": feed.language.as_deref(),
        "entry_count": entry_count,
        "entry_count_human": intcomma(entry_count_i64),
        "entries": entries,
    })))
}

#[allow(clippy::redundant_closure_for_method_calls)] // chrono is not a direct dependency
async fn feed_table() -> Result<Response, ApiError> {
    let feed = parse(FEED_XML)
        .map_err(|error| ApiError::internal(format!("could not parse fixture feed: {error}")))?;
    let rows: Vec<Vec<String>> = feed
        .entries
        .iter()
        .map(|entry| {
            vec![
                entry.title.clone().unwrap_or_default(),
                entry.link.clone().unwrap_or_default(),
                entry
                    .published
                    .as_ref()
                    .map(|date| date.to_rfc3339())
                    .unwrap_or_default(),
            ]
        })
        .collect();
    let table = Table::new(&rows)
        .headers(&["Title", "Link", "Published"])
        .format(TableFormat::Github)
        .tabulate()
        .map_err(|error| ApiError::internal(format!("could not format feed table: {error}")))?;
    Ok(([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], table).into_response())
}

async fn method_not_allowed() -> ApiError {
    ApiError::new(StatusCode::METHOD_NOT_ALLOWED, "method not allowed")
}

async fn not_found() -> ApiError {
    ApiError::not_found()
}
