//! Example Axum application that composes the `rails-ports` crates.
//!
//! It shows the crates working together in one request pipeline:
//!
//! - `request-store` + `secure-headers` as middleware layers
//! - `cancan` for readable/updatable records
//! - `ransack` for `q[...]` filtering and sorting
//! - `pagy` for pagination metadata and `Link` headers
//! - `blueprinter` views for JSON output, with `hashid` public ids
//! - `turbo-rails` responses for stream and frame requests
//! - `accept-language`, `money`, `inflector`, `email-address` and `data-uri`
//!   on a small profile endpoint
//!
//! Run it with `cargo run -p axum-gemstack` and open
//! <http://127.0.0.1:3000/health>.

use std::sync::{Arc, Mutex};

use accept_language::AcceptLanguage;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{middleware, Form, Json, Router};
use blueprinter::Blueprint;
use cancan::Ability;
use data_uri::DataUri;
use email_address::EmailAddress;
use hashid::Hashids;
use money::{Currency, ExchangeRates, Money};
use pagy::PageQuery;
use ransack::Ransack;
use secure_headers::{Csp, Hsts, PermissionsPolicy, SecureHeaders};
use serde::Deserialize;
use serde_json::{json, Value};
use turbo_rails::{detect, frame_response, redirect_to, stream_response, turbo_frame, TurboStream};

/// Shared state for the example app.
#[derive(Clone)]
pub struct AppState {
    posts: Arc<Mutex<Vec<Value>>>,
    hashids: Hashids,
    blueprint: Blueprint<Value>,
    ability: Ability,
    headers: SecureHeaders,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    /// Build the initial state: four posts (one unpublished), an ability, a
    /// hashids codec, a post blueprint and the security header policy.
    pub fn new() -> Self {
        let hashids = Hashids::default();
        let blueprint = post_blueprint(hashids.clone());
        let ability = Ability::new()
            .allow("read", "Post")
            .deny_when("read", "Post", |post| post["published"] == json!(false))
            .allow_when("like", "Post", |post| post["published"] == json!(true))
            .allow_when("update", "Post", |post| post["published"] == json!(true))
            .allow_when("view", "Admin", |record| record["admin"] == json!(true));
        let headers = SecureHeaders::new()
            .csp(
                Csp::new()
                    .default_src(&["'self'"])
                    .object_src(&["'none'"])
                    .base_uri(&["'self'"])
                    .frame_ancestors(&["'self'"])
                    .img_src(&["'self'", "data:"]),
            )
            .hsts(Hsts::one_year().include_subdomains())
            .permissions_policy(
                PermissionsPolicy::new()
                    .feature("camera", &[])
                    .feature("geolocation", &[]),
            );

        Self {
            posts: Arc::new(Mutex::new(seed_posts())),
            hashids,
            blueprint,
            ability,
            headers,
        }
    }

    fn posts(&self) -> Vec<Value> {
        self.posts
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    fn public_id(&self, id: u64) -> String {
        self.hashids
            .encode_one(id)
            .unwrap_or_else(|_| String::new())
    }
}

fn post_blueprint(hashids: Hashids) -> Blueprint<Value> {
    Blueprint::<Value>::new()
        .identifier("id", move |post| {
            let raw = post["id"].as_u64().unwrap_or(0);
            Value::String(hashids.encode_one(raw).unwrap_or_default())
        })
        .field("title", |post| post["title"].clone())
        .field("author", |post| post["author"].clone())
        .field("likes", |post| post["likes"].clone())
        .field("body", |post| post["body"].clone())
        .view("summary", |view| {
            view.include(&["title", "author", "likes"])
        })
        .view("full", |view| {
            view.include(&["title", "author", "likes", "body"])
        })
}

fn seed_posts() -> Vec<Value> {
    vec![
        json!({
            "id": 1,
            "title": "Rust on Rails",
            "body": "Porting gems to Rust, one crate at a time.",
            "author": "ada",
            "likes": 12,
            "published": true
        }),
        json!({
            "id": 2,
            "title": "Turbo streams in axum",
            "body": "Server-rendered HTML fragments without a SPA.",
            "author": "grace",
            "likes": 30,
            "published": true
        }),
        json!({
            "id": 3,
            "title": "Money without floats",
            "body": "ISO 4217 minor units, allocation and exchange rates.",
            "author": "ada",
            "likes": 5,
            "published": true
        }),
        json!({
            "id": 4,
            "title": "Unpublished draft",
            "body": "Not ready yet.",
            "author": "linus",
            "likes": 0,
            "published": false
        }),
    ]
}

/// Build the Axum router with routes, state and middleware.
pub fn app() -> Router {
    let state = AppState::new();
    let secure = state.headers.clone();

    Router::new()
        .route("/health", get(health))
        .route("/posts", get(list_posts))
        .route("/posts/{id}", get(get_post).post(update_post))
        .route("/posts/{id}/edit", get(edit_post))
        .route("/posts/{id}/like", post(like_post))
        .route("/profile", get(profile))
        .route("/admin", get(admin))
        .with_state(state)
        .layer(middleware::from_fn(request_store::middleware))
        .layer(middleware::from_fn_with_state(
            secure,
            secure_headers::middleware,
        ))
}

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

async fn list_posts(
    State(state): State<AppState>,
    page: PageQuery,
    uri: Uri,
    req_headers: HeaderMap,
) -> Response {
    let query = uri.query().unwrap_or("");
    let ransack = match Ransack::parse(query) {
        Ok(ransack) => ransack,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, &error.to_string()),
    };

    let all = state.posts();
    let visible: Vec<Value> = state
        .ability
        .accessible_by("read", "Post", &all)
        .into_iter()
        .cloned()
        .collect();
    let rows = ransack.apply_owned(&visible);
    let total = rows.len() as u64;

    let pagy = match page.into_pagy(total, 2) {
        Ok(pagy) => pagy,
        Err(error) => return api_error(StatusCode::BAD_REQUEST, &error.to_string()),
    };
    let start = (pagy.offset() as usize).min(rows.len());
    let end = (start + pagy.per() as usize).min(rows.len());
    let page_rows = &rows[start..end];

    let rendered = match state.blueprint.render_many_view(page_rows, "summary") {
        Ok(rendered) => rendered,
        Err(error) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string()),
    };

    let link = pagy.link_header(&format!("/posts?{query}"));
    let mut response = Json(json!({
        "posts": rendered,
        "pagination": pagy.metadata(),
        "lang": negotiate(&req_headers),
        "links": link,
    }))
    .into_response();

    if let Some(value) = link
        .as_deref()
        .and_then(|value| HeaderValue::from_str(value).ok())
    {
        response.headers_mut().insert(header::LINK, value);
    }
    response
}

async fn get_post(State(state): State<AppState>, Path(public_id): Path<String>) -> Response {
    let id = match state.hashids.decode_one(&public_id) {
        Ok(id) => id,
        Err(_) => return api_error(StatusCode::BAD_REQUEST, "invalid post id"),
    };
    let posts = state.posts();
    let post = match posts.iter().find(|post| post["id"].as_u64() == Some(id)) {
        Some(post) => post,
        None => return api_error(StatusCode::NOT_FOUND, "post not found"),
    };
    if let Err(error) = state.ability.authorize_record("read", "Post", post) {
        return api_error(StatusCode::FORBIDDEN, &error.to_string());
    }

    match state.blueprint.render_view_with_root(post, "full", "post") {
        Ok(rendered) => Json(rendered).into_response(),
        Err(error) => api_error(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string()),
    }
}

async fn edit_post(
    State(state): State<AppState>,
    Path(public_id): Path<String>,
    req_headers: HeaderMap,
) -> Response {
    let id = match state.hashids.decode_one(&public_id) {
        Ok(id) => id,
        Err(_) => return api_error(StatusCode::BAD_REQUEST, "invalid post id"),
    };
    let posts = state.posts();
    let post = match posts.iter().find(|post| post["id"].as_u64() == Some(id)) {
        Some(post) => post,
        None => return api_error(StatusCode::NOT_FOUND, "post not found"),
    };
    if let Err(error) = state.ability.authorize_record("read", "Post", post) {
        return api_error(StatusCode::FORBIDDEN, &error.to_string());
    }

    let frame_id = detect(&req_headers)
        .frame
        .unwrap_or_else(|| format!("post_{id}_editor"));
    let title = escape_html(post["title"].as_str().unwrap_or(""));
    frame_response(turbo_frame::frame(
        &frame_id,
        &edit_form_html(&public_id, &title),
    ))
}

#[derive(Deserialize)]
struct UpdatePost {
    title: String,
}

async fn update_post(
    State(state): State<AppState>,
    Path(public_id): Path<String>,
    req_headers: HeaderMap,
    Form(input): Form<UpdatePost>,
) -> Response {
    let id = match state.hashids.decode_one(&public_id) {
        Ok(id) => id,
        Err(_) => return api_error(StatusCode::BAD_REQUEST, "invalid post id"),
    };
    let title: String = input.title.trim().chars().take(200).collect();
    if title.is_empty() {
        return api_error(StatusCode::BAD_REQUEST, "title is required");
    }

    let escaped_title = {
        let mut posts = state
            .posts
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(post) = posts
            .iter_mut()
            .find(|post| post["id"].as_u64() == Some(id))
        else {
            return api_error(StatusCode::NOT_FOUND, "post not found");
        };
        if let Err(error) = state.ability.authorize_record("update", "Post", post) {
            return api_error(StatusCode::FORBIDDEN, &error.to_string());
        }
        let escaped = escape_html(&title);
        post["title"] = json!(title);
        escaped
    };

    if detect(&req_headers).stream {
        let editor = turbo_frame::frame(
            &format!("post_{id}_editor"),
            &edit_form_html(&public_id, &escaped_title),
        );
        let html = TurboStream::new()
            .replace(&format!("post_{id}_title"), &escaped_title)
            .replace(&format!("post_{id}_editor"), &editor)
            .render();
        stream_response(html)
    } else {
        redirect_to(&format!("/posts/{public_id}"))
    }
}

fn edit_form_html(public_id: &str, escaped_title: &str) -> String {
    format!(
        "<form method=\"post\" action=\"/posts/{public_id}\">\
         <input name=\"title\" value=\"{escaped_title}\">\
         <button type=\"submit\">Save</button></form>"
    )
}

async fn like_post(
    State(state): State<AppState>,
    Path(public_id): Path<String>,
    req_headers: HeaderMap,
) -> Response {
    let id = match state.hashids.decode_one(&public_id) {
        Ok(id) => id,
        Err(_) => return api_error(StatusCode::BAD_REQUEST, "invalid post id"),
    };

    let likes = {
        let mut posts = state
            .posts
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(post) = posts
            .iter_mut()
            .find(|post| post["id"].as_u64() == Some(id))
        else {
            return api_error(StatusCode::NOT_FOUND, "post not found");
        };
        if let Err(error) = state.ability.authorize_record("like", "Post", post) {
            return api_error(StatusCode::FORBIDDEN, &error.to_string());
        }
        let likes = post["likes"].as_u64().unwrap_or(0) + 1;
        post["likes"] = json!(likes);
        likes
    };

    if detect(&req_headers).stream {
        let html = TurboStream::new()
            .replace(&format!("post_{id}_likes"), &format!("{likes} likes"))
            .render();
        stream_response(html)
    } else {
        redirect_to(&format!("/posts/{public_id}"))
    }
}

async fn profile(State(state): State<AppState>, req_headers: HeaderMap) -> Response {
    let language = negotiate(&req_headers);
    let greeting = match language.as_str() {
        "de" => "Hallo",
        "fr" => "Bonjour",
        _ => "Hello",
    };

    let email = match EmailAddress::parse("Ada.Lovelace+promo@gmail.com") {
        Ok(email) => email,
        Err(error) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string()),
    };
    let price = match Money::parse("$1,299.00", Currency::USD) {
        Ok(price) => price,
        Err(error) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string()),
    };
    let mut rates = ExchangeRates::new();
    if let Err(error) = rates.set_rate(Currency::USD, Currency::EUR, 0.92) {
        return api_error(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string());
    }
    let euros = match rates.convert(&price, Currency::EUR) {
        Ok(euros) => euros,
        Err(error) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string()),
    };
    let data_uri = match DataUri::parse("data:text/plain;charset=utf-8,Hello%20Rails") {
        Ok(data_uri) => data_uri,
        Err(error) => return api_error(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string()),
    };

    let posts = state.posts();
    let readable_posts = state.ability.accessible_by("read", "Post", &posts).len();

    Json(json!({
        "greeting": format!("{greeting}, Ada"),
        "language": language,
        "request": {
            "id": request_store::get_str("request_id"),
            "method": request_store::get_str("method"),
            "path": request_store::get_str("path"),
        },
        "email": {
            "canonical": email.canonical(),
            "redacted": email.redact(),
            "provider": email.provider().name(),
        },
        "money": {
            "usd": price.format(),
            "eur": euros.format(),
        },
        "words": {
            "categories": format!("3 {}", inflector::pluralize("category")),
            "table": inflector::tableize("BlogPost"),
            "title": inflector::titleize("rails_gem_ports"),
        },
        "data_uri": data_uri.text(),
        "public_id": state.public_id(42),
        "readable_posts": readable_posts,
    }))
    .into_response()
}

async fn admin(State(state): State<AppState>, req_headers: HeaderMap) -> Response {
    let is_admin = req_headers
        .get("x-admin")
        .and_then(|value| value.to_str().ok())
        == Some("true");
    let record = json!({ "admin": is_admin });
    match state.ability.authorize_record("view", "Admin", &record) {
        Ok(()) => Json(json!({ "area": "admin", "ok": true })).into_response(),
        Err(error) => api_error(StatusCode::FORBIDDEN, &error.to_string()),
    }
}

fn negotiate(req_headers: &HeaderMap) -> String {
    let available = ["en", "de", "fr"];
    req_headers
        .get(header::ACCEPT_LANGUAGE)
        .and_then(|value| value.to_str().ok())
        .and_then(|header| AcceptLanguage::parse(header).compatible_language_from(&available))
        .unwrap_or_else(|| "en".to_owned())
}

fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn api_error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}
