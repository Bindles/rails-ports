use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode};
use axum::Router;
use axum_gemstack::app;
use hashid::Hashids;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

async fn send(
    app: Router,
    method: &str,
    uri: &str,
    headers: &[(&str, &str)],
) -> (StatusCode, HeaderMap, String) {
    send_with_body(app, method, uri, headers, "").await
}

async fn send_with_body(
    app: Router,
    method: &str,
    uri: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> (StatusCode, HeaderMap, String) {
    let mut builder = Request::builder().method(method).uri(uri);
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let request = builder.body(Body::from(body.to_owned())).unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        headers,
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

fn json_body(body: &str) -> Value {
    serde_json::from_str(body).unwrap()
}

fn post_id(id: u64) -> String {
    Hashids::default().encode_one(id).unwrap()
}

#[tokio::test]
async fn health_has_security_headers_and_request_id() {
    let (status, headers, body) =
        send(app(), "GET", "/health", &[("x-request-id", "req-123")]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json_body(&body)["status"], "ok");
    assert_eq!(
        headers
            .get("x-content-type-options")
            .unwrap()
            .to_str()
            .unwrap(),
        "nosniff"
    );
    assert_eq!(
        headers.get("x-frame-options").unwrap().to_str().unwrap(),
        "SAMEORIGIN"
    );
    assert_eq!(
        headers.get("referrer-policy").unwrap().to_str().unwrap(),
        "strict-origin-when-cross-origin"
    );
    let csp = headers
        .get("content-security-policy")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(csp.contains("default-src 'self'"));
    assert!(csp.contains("img-src 'self' data:"));
    assert!(csp.contains("object-src 'none'"));
    assert!(csp.contains("frame-ancestors 'self'"));
    let permissions = headers.get("permissions-policy").unwrap().to_str().unwrap();
    assert!(permissions.contains("camera=()"));
    assert!(permissions.contains("geolocation=()"));
    assert!(headers.get("strict-transport-security").is_none());
    assert_eq!(
        headers.get("x-request-id").unwrap().to_str().unwrap(),
        "req-123"
    );

    let (status, headers, _) =
        send(app(), "GET", "/health", &[("x-forwarded-proto", "https")]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers
            .get("strict-transport-security")
            .unwrap()
            .to_str()
            .unwrap(),
        "max-age=31536000; includeSubDomains"
    );
}

#[tokio::test]
async fn list_posts_filters_sorts_and_paginates() {
    let (status, headers, body) = send(
        app(),
        "GET",
        "/posts?page=1&per=2&q%5Bs%5D=likes%20desc",
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let page_one = json_body(&body);
    assert_eq!(page_one["pagination"]["count"], 3);
    assert_eq!(page_one["pagination"]["page"], 1);
    assert_eq!(page_one["pagination"]["per"], 2);
    assert_eq!(page_one["pagination"]["last"], 2);
    assert_eq!(page_one["pagination"]["next"], 2);
    assert!(page_one["pagination"]["prev"].is_null());
    assert_eq!(page_one["lang"], "en");
    let posts = page_one["posts"].as_array().unwrap();
    assert_eq!(posts.len(), 2);
    assert_eq!(posts[0]["title"], "Turbo streams in axum");
    assert_eq!(posts[0]["likes"], 30);
    assert!(posts[0].get("body").is_none());
    assert!(posts[0]["id"].is_string());
    assert_ne!(posts[0]["id"], "2");
    let link = headers.get("link").unwrap().to_str().unwrap();
    assert!(link.contains("rel=\"first\""));
    assert!(link.contains("rel=\"next\""));
    assert!(link.contains("rel=\"last\""));
    assert!(link.contains("page=2"));

    let (status, headers, body) = send(
        app(),
        "GET",
        "/posts?page=2&per=2&q%5Bs%5D=likes%20desc",
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let page_two = json_body(&body);
    assert_eq!(page_two["pagination"]["prev"], 1);
    assert!(page_two["pagination"]["next"].is_null());
    assert_eq!(page_two["posts"].as_array().unwrap().len(), 1);
    assert_eq!(page_two["posts"][0]["title"], "Money without floats");
    let link = headers.get("link").unwrap().to_str().unwrap();
    assert!(link.contains("rel=\"prev\""));
    assert!(link.contains("page=1"));
    assert!(!link.contains("rel=\"next\""));

    let (status, _, body) = send(app(), "GET", "/posts?q%5Btitle_cont%5D=Rust&per=10", &[]).await;
    assert_eq!(status, StatusCode::OK);
    let filtered = json_body(&body);
    assert_eq!(filtered["pagination"]["count"], 1);
    assert_eq!(filtered["posts"][0]["title"], "Rust on Rails");

    let (_, _, body) = send(app(), "GET", "/posts?per=10", &[]).await;
    assert_eq!(json_body(&body)["pagination"]["count"], 3);
}

#[tokio::test]
async fn list_posts_rejects_bad_query_and_page() {
    let (status, _, body) = send(app(), "GET", "/posts?q%5Btitle_bogus%5D=x", &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(json_body(&body)["error"]
        .as_str()
        .unwrap()
        .contains("bogus"));

    let (status, _, body) = send(app(), "GET", "/posts?page=99", &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(json_body(&body)["error"].is_string());
}

#[tokio::test]
async fn get_post_decodes_hashid_and_checks_ability() {
    let id = post_id(1);
    let (status, _, body) = send(app(), "GET", &format!("/posts/{id}"), &[]).await;
    assert_eq!(status, StatusCode::OK);
    let body = json_body(&body);
    assert_eq!(body["post"]["id"], id);
    assert_eq!(body["post"]["title"], "Rust on Rails");
    assert_eq!(body["post"]["likes"], 12);
    assert!(body["post"]["body"]
        .as_str()
        .unwrap()
        .contains("Porting gems"));

    let (status, _, _) = send(app(), "GET", "/posts/not-a-hashid", &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let hidden = post_id(4);
    let (status, _, _) = send(app(), "GET", &format!("/posts/{hidden}"), &[]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let missing = post_id(999);
    let (status, _, _) = send(app(), "GET", &format!("/posts/{missing}"), &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn like_returns_turbo_stream_or_redirect() {
    let id = post_id(1);
    let app = app();

    let (status, headers, body) = send(
        app.clone(),
        "POST",
        &format!("/posts/{id}/like"),
        &[("accept", "text/vnd.turbo-stream.html")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get("content-type").unwrap().to_str().unwrap(),
        "text/vnd.turbo-stream.html; charset=utf-8"
    );
    assert!(body.contains("<turbo-stream action=\"replace\" target=\"post_1_likes\">"));
    assert!(body.contains("13 likes"));

    let (status, _, body) = send(app.clone(), "GET", &format!("/posts/{id}"), &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json_body(&body)["post"]["likes"], 13);

    let (status, headers, _) = send(app.clone(), "POST", &format!("/posts/{id}/like"), &[]).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(
        headers.get("location").unwrap().to_str().unwrap(),
        format!("/posts/{id}")
    );

    let hidden = post_id(4);
    let (status, _, _) = send(app, "POST", &format!("/posts/{hidden}/like"), &[]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn edit_returns_turbo_frame_html() {
    let id = post_id(1);
    let (status, headers, body) = send(
        app(),
        "GET",
        &format!("/posts/{id}/edit"),
        &[("turbo-frame", "post_1_editor")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get("content-type").unwrap().to_str().unwrap(),
        "text/html; charset=utf-8"
    );
    assert!(body.starts_with("<turbo-frame id=\"post_1_editor\">"));
    assert!(body.contains(&format!("action=\"/posts/{id}\"")));
    assert!(body.contains("value=\"Rust on Rails\""));
    assert!(body.ends_with("</turbo-frame>"));
}

#[tokio::test]
async fn update_post_changes_title_and_returns_turbo_stream() {
    let id = post_id(1);
    let app = app();
    let form = [
        ("content-type", "application/x-www-form-urlencoded"),
        ("accept", "text/vnd.turbo-stream.html"),
    ];
    let (status, headers, body) = send_with_body(
        app.clone(),
        "POST",
        &format!("/posts/{id}"),
        &form,
        "title=Porting+Rails+to+Rust",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get("content-type").unwrap().to_str().unwrap(),
        "text/vnd.turbo-stream.html; charset=utf-8"
    );
    assert!(body.contains("<turbo-stream action=\"replace\" target=\"post_1_title\">"));
    assert!(body.contains("Porting Rails to Rust"));
    assert!(body.contains("target=\"post_1_editor\""));

    let (status, _, body) = send(app.clone(), "GET", &format!("/posts/{id}"), &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json_body(&body)["post"]["title"], "Porting Rails to Rust");

    let (status, headers, _) = send_with_body(
        app.clone(),
        "POST",
        &format!("/posts/{id}"),
        &[("content-type", "application/x-www-form-urlencoded")],
        "title=Second+Title",
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(
        headers.get("location").unwrap().to_str().unwrap(),
        format!("/posts/{id}")
    );

    let (status, _, _) = send_with_body(
        app.clone(),
        "POST",
        &format!("/posts/{id}"),
        &[("content-type", "application/x-www-form-urlencoded")],
        "title=+++",
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let hidden = post_id(4);
    let (status, _, _) = send_with_body(
        app,
        "POST",
        &format!("/posts/{hidden}"),
        &[("content-type", "application/x-www-form-urlencoded")],
        "title=Nope",
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn profile_negotiates_language_and_reads_request_store() {
    let (status, headers, body) = send(
        app(),
        "GET",
        "/profile",
        &[
            ("accept-language", "de-DE,de;q=0.9,en;q=0.5"),
            ("x-request-id", "abc-123"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let body = json_body(&body);
    assert_eq!(body["greeting"], "Hallo, Ada");
    assert_eq!(body["language"], "de");
    assert_eq!(body["request"]["id"], "abc-123");
    assert_eq!(body["request"]["method"], "GET");
    assert_eq!(body["request"]["path"], "/profile");
    assert_eq!(body["email"]["canonical"], "adalovelace@gmail.com");
    assert_eq!(body["email"]["redacted"], "A***@gmail.com");
    assert_eq!(body["email"]["provider"], "gmail");
    assert_eq!(body["money"]["usd"], "$1,299.00");
    assert_eq!(body["money"]["eur"], "€1,195.08");
    assert_eq!(body["words"]["categories"], "3 categories");
    assert_eq!(body["words"]["table"], "blog_posts");
    assert_eq!(body["words"]["title"], "Rails Gem Ports");
    assert_eq!(body["data_uri"], "Hello Rails");
    assert_eq!(body["public_id"], post_id(42));
    assert_eq!(body["readable_posts"], 3);
    assert_eq!(
        headers.get("x-request-id").unwrap().to_str().unwrap(),
        "abc-123"
    );

    let (status, _, body) = send(
        app(),
        "GET",
        "/profile",
        &[("accept-language", "fr-FR,fr;q=0.9")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json_body(&body)["greeting"], "Bonjour, Ada");
}

#[tokio::test]
async fn admin_uses_ability() {
    let (status, _, _) = send(app(), "GET", "/admin", &[]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, body) = send(app(), "GET", "/admin", &[("x-admin", "true")]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json_body(&body)["area"], "admin");
}
