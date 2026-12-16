use rack_cors::{CorsError, CorsPolicy, CorsRequest, Resource};

fn policy() -> CorsPolicy {
    CorsPolicy::new().resource(
        Resource::new("/api/*")
            .origin("https://app.test")
            .methods(&["GET", "POST", "DELETE"])
            .header("Content-Type")
            .header("Authorization")
            .expose("X-Request-Id")
            .credentials(true)
            .max_age(600),
    )
}

#[test]
fn simple_request_gets_origin_credentials_and_expose() {
    let response = policy()
        .evaluate(&CorsRequest::new("GET", "/api/posts", "https://app.test"))
        .unwrap();
    assert!(!response.preflight);
    assert_eq!(
        response.header("Access-Control-Allow-Origin"),
        Some("https://app.test")
    );
    assert_eq!(response.header("Vary"), Some("Origin"));
    assert_eq!(
        response.header("Access-Control-Allow-Credentials"),
        Some("true")
    );
    assert_eq!(
        response.header("Access-Control-Expose-Headers"),
        Some("X-Request-Id")
    );
    assert_eq!(response.header("Access-Control-Allow-Methods"), None);
}

#[test]
fn preflight_checks_method_and_headers() {
    let request = CorsRequest::preflight("https://app.test", "/api/posts", "POST")
        .requested_header("content-type")
        .requested_header("Authorization");
    let response = policy().evaluate(&request).unwrap();
    assert!(response.preflight);
    assert_eq!(
        response.header("Access-Control-Allow-Methods"),
        Some("GET, HEAD, POST, GET, POST, DELETE")
    );
    assert_eq!(
        response.header("Access-Control-Allow-Headers"),
        Some("content-type, Authorization")
    );
    assert_eq!(response.header("Access-Control-Max-Age"), Some("600"));
}

#[test]
fn refuses_bad_origin_path_method_and_header() {
    let policy = policy();
    assert_eq!(
        policy.evaluate(&CorsRequest::new("GET", "/api/posts", "https://evil.test")),
        Err(CorsError::DisallowedOrigin)
    );
    assert_eq!(
        policy.evaluate(&CorsRequest::new("GET", "/other", "https://app.test")),
        Err(CorsError::NoResource)
    );
    assert_eq!(
        policy
            .evaluate(&CorsRequest::new("GET", "/api/posts", "https://app.test").without_origin()),
        Err(CorsError::DisallowedOrigin)
    );
    assert_eq!(
        policy.evaluate(&CorsRequest::preflight(
            "https://app.test",
            "/api/posts",
            "PATCH"
        )),
        Err(CorsError::DisallowedMethod)
    );
    let bad_header = CorsRequest::preflight("https://app.test", "/api/posts", "POST")
        .requested_header("X-Secret");
    assert_eq!(
        policy.evaluate(&bad_header),
        Err(CorsError::DisallowedHeader)
    );
}

#[test]
fn wildcard_origin_depends_on_credentials() {
    let open = CorsPolicy::new().resource(Resource::new("/public").origin_any());
    let response = open
        .evaluate(&CorsRequest::new("GET", "/public", "https://any.test"))
        .unwrap();
    assert_eq!(response.header("Access-Control-Allow-Origin"), Some("*"));
    let private =
        CorsPolicy::new().resource(Resource::new("/public").origin_any().credentials(true));
    let response = private
        .evaluate(&CorsRequest::new("GET", "/public", "https://any.test"))
        .unwrap();
    assert_eq!(
        response.header("Access-Control-Allow-Origin"),
        Some("https://any.test")
    );
}
