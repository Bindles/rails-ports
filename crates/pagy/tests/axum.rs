#![cfg(feature = "axum")]

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use axum::Router;
use http_body_util::BodyExt;
use pagy::{PageQuery, Pagy};
use tower::ServiceExt;

async fn page_handler(query: PageQuery) -> String {
    let pagy = query.into_pagy(95, 20).unwrap();
    format!(
        "page={} per={} last={} from={} to={}",
        pagy.page(),
        pagy.per(),
        pagy.last(),
        pagy.from(),
        pagy.to()
    )
}

async fn metadata_handler(query: PageQuery) -> String {
    let pagy = query.into_pagy(95, 20).unwrap();
    serde_json::to_string(&pagy.metadata()).unwrap()
}

fn app() -> Router {
    Router::new()
        .route("/items", get(page_handler))
        .route("/meta", get(metadata_handler))
}

async fn get_body(app: Router, uri: &str) -> (StatusCode, String) {
    let response = app
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[tokio::test]
async fn extracts_page_and_per() {
    let (status, body) = get_body(app(), "/items?page=2&per=5").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "page=2 per=5 last=19 from=6 to=10");
}

#[tokio::test]
async fn missing_params_use_defaults() {
    let (status, body) = get_body(app(), "/items").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "page=1 per=20 last=5 from=1 to=20");
}

#[tokio::test]
async fn invalid_values_fall_back_without_rejection() {
    let (status, body) = get_body(app(), "/items?page=abc&per=xyz").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "page=1 per=20 last=5 from=1 to=20");

    let (_, body) = get_body(app(), "/items?page=0&per=0").await;
    assert_eq!(body, "page=1 per=20 last=5 from=1 to=20");

    let (_, body) = get_body(app(), "/items?page=-3&per=-8").await;
    assert_eq!(body, "page=1 per=20 last=5 from=1 to=20");
}

#[tokio::test]
async fn zero_page_with_valid_per_still_uses_per() {
    let (_, body) = get_body(app(), "/items?page=0&per=10").await;
    assert_eq!(body, "page=1 per=10 last=10 from=1 to=10");
}

#[tokio::test]
async fn url_encoded_and_duplicate_params() {
    let (_, body) = get_body(app(), "/items?page=%32&per=%37").await;
    assert_eq!(body, "page=2 per=7 last=14 from=8 to=14");

    let (_, body) = get_body(app(), "/items?page=3&page=9&per=10&per=50").await;
    assert_eq!(body, "page=3 per=10 last=10 from=21 to=30");
}

#[tokio::test]
async fn unrelated_params_are_ignored() {
    let (_, body) = get_body(app(), "/items?q=rust&sort=name&page=4&per=25").await;
    assert_eq!(body, "page=4 per=25 last=4 from=76 to=95");
}

#[tokio::test]
async fn into_pagy_can_reject_out_of_range_page() {
    async fn strict(query: PageQuery) -> StatusCode {
        match query.into_pagy(10, 20) {
            Ok(_) => StatusCode::OK,
            Err(_) => StatusCode::BAD_REQUEST,
        }
    }
    let app = Router::new().route("/strict", get(strict));
    let (status, _) = get_body(app.clone(), "/strict?page=5").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = get_body(app, "/strict?page=1").await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn metadata_serializes_in_handler() {
    let (status, body) = get_body(app(), "/meta?page=3&per=20").await;
    assert_eq!(status, StatusCode::OK);
    let value: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        value,
        serde_json::json!({
            "count": 95,
            "page": 3,
            "per": 20,
            "last": 5,
            "offset": 40,
            "from": 41,
            "to": 60,
            "prev": 2,
            "next": 4
        })
    );
}

#[test]
fn page_query_default_methods() {
    let q = PageQuery::default();
    assert_eq!(q.page(), 1);
    assert_eq!(q.per(), None);
    let pagy: Pagy = q.into_pagy(0, 20).unwrap();
    assert!(pagy.empty());
}

#[tokio::test]
async fn numeric_overflow_and_whitespace_values_fall_back_or_trim() {
    let (_, body) = get_body(app(), "/items?page=4294967296&per=4294967296").await;
    assert_eq!(body, "page=1 per=20 last=5 from=1 to=20");

    let (_, body) = get_body(app(), "/items?page=+3+&per=+7+").await;
    assert_eq!(body, "page=3 per=7 last=14 from=15 to=21");
}
