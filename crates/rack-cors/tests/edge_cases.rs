use rack_cors::{CorsError, CorsPolicy, CorsRequest, Resource};

fn any_origin_resource(path: &str) -> Resource {
    Resource::new(path).origin_any()
}

#[test]
fn exact_paths_and_prefix_patterns_match_as_documented() {
    let exact = CorsPolicy::new().resource(any_origin_resource("/api"));
    let allowed = CorsRequest::new("GET", "/api", "https://app.test");
    assert!(exact.evaluate(&allowed).is_ok());
    for path in ["/api/", "/api/posts", "/API"] {
        assert_eq!(
            exact.evaluate(&CorsRequest::new("GET", path, "https://app.test")),
            Err(CorsError::NoResource)
        );
    }

    let prefix = CorsPolicy::new().resource(any_origin_resource("/api/*"));
    assert!(prefix
        .evaluate(&CorsRequest::new("GET", "/api/posts", "https://app.test"))
        .is_ok());
    assert!(prefix
        .evaluate(&CorsRequest::new("GET", "/api/", "https://app.test"))
        .is_ok());
    assert_eq!(
        prefix.evaluate(&CorsRequest::new("GET", "/api", "https://app.test")),
        Err(CorsError::NoResource)
    );
    assert_eq!(
        prefix.evaluate(&CorsRequest::new("GET", "/apis", "https://app.test")),
        Err(CorsError::NoResource)
    );
}

#[test]
fn star_and_partial_star_prefixes_match_everything_after_the_prefix() {
    let everything = CorsPolicy::new().resource(any_origin_resource("*"));
    for path in ["/", "/api", "", "/a/b"] {
        assert!(everything
            .evaluate(&CorsRequest::new("GET", path, "https://app.test"))
            .is_ok());
    }
    let partial = CorsPolicy::new().resource(any_origin_resource("/api*"));
    for path in ["/api", "/apis", "/api/posts"] {
        assert!(partial
            .evaluate(&CorsRequest::new("GET", path, "https://app.test"))
            .is_ok());
    }
    assert_eq!(
        partial.evaluate(&CorsRequest::new("GET", "/v1/api", "https://app.test")),
        Err(CorsError::NoResource)
    );
}

#[test]
fn first_matching_resource_wins() {
    let policy = CorsPolicy::new()
        .resource(
            Resource::new("/api/*")
                .origin("https://a.test")
                .expose("X-First"),
        )
        .resource(Resource::new("/api/private").origin("https://b.test"));
    let first = policy
        .evaluate(&CorsRequest::new("GET", "/api/private", "https://a.test"))
        .unwrap();
    assert_eq!(
        first.header("Access-Control-Expose-Headers"),
        Some("X-First")
    );
    assert_eq!(
        policy.evaluate(&CorsRequest::new("GET", "/api/private", "https://b.test")),
        Err(CorsError::DisallowedOrigin)
    );
}

#[test]
fn default_methods_and_append_behavior() {
    let resource = any_origin_resource("/x")
        .method("patch")
        .methods(&["get", "DELETE"]);
    assert_eq!(
        resource.methods,
        vec!["GET", "HEAD", "POST", "PATCH", "GET", "DELETE"]
    );
    let policy = CorsPolicy::new().resource(resource);
    let response = policy
        .evaluate(&CorsRequest::preflight("https://app.test", "/x", "Patch"))
        .unwrap();
    assert_eq!(
        response.header("Access-Control-Allow-Methods"),
        Some("GET, HEAD, POST, PATCH, GET, DELETE")
    );
    assert_eq!(response.header("Access-Control-Allow-Headers"), None);
    assert_eq!(response.header("Access-Control-Max-Age"), None);
    assert_eq!(response.header("Access-Control-Allow-Credentials"), None);
}

#[test]
fn wildcard_method_echoes_requested_method_in_uppercase() {
    let policy = CorsPolicy::new().resource(any_origin_resource("/x").method("*"));
    let response = policy
        .evaluate(&CorsRequest::preflight("https://app.test", "/x", "patch"))
        .unwrap();
    assert_eq!(
        response.header("Access-Control-Allow-Methods"),
        Some("PATCH")
    );
    assert_eq!(response.header("Access-Control-Allow-Headers"), None);
}

#[test]
fn wildcard_header_allows_any_requested_header() {
    let policy = CorsPolicy::new().resource(any_origin_resource("/x").header("*"));
    let with_headers = policy
        .evaluate(
            &CorsRequest::preflight("https://app.test", "/x", "POST")
                .requested_header("x-one")
                .requested_header("X-Two"),
        )
        .unwrap();
    assert_eq!(
        with_headers.header("Access-Control-Allow-Headers"),
        Some("x-one, X-Two")
    );
    let without_headers = policy
        .evaluate(&CorsRequest::preflight("https://app.test", "/x", "POST"))
        .unwrap();
    assert_eq!(
        without_headers.header("Access-Control-Allow-Headers"),
        Some("*")
    );
}

#[test]
fn preflight_without_requested_headers_returns_configured_headers() {
    let policy = CorsPolicy::new().resource(
        any_origin_resource("/x")
            .header("Authorization")
            .header("Content-Type"),
    );
    let response = policy
        .evaluate(&CorsRequest::preflight("https://app.test", "/x", "POST"))
        .unwrap();
    assert_eq!(
        response.header("Access-Control-Allow-Headers"),
        Some("Authorization, Content-Type")
    );
}

#[test]
fn method_and_header_checks_ignore_case() {
    let policy = CorsPolicy::new().resource(
        any_origin_resource("/x")
            .methods(&["post"])
            .header("X-Token"),
    );
    let preflight = policy
        .evaluate(
            &CorsRequest::preflight("https://app.test", "/x", "PoSt").requested_header("x-token"),
        )
        .unwrap();
    assert!(preflight.preflight);
    assert!(preflight.header("access-control-allow-origin").is_some());
    let simple = policy
        .evaluate(&CorsRequest::new("post", "/x", "https://app.test"))
        .unwrap();
    assert!(!simple.preflight);
    assert_eq!(simple.header("ACCESS-CONTROL-ALLOW-ORIGIN"), Some("*"));
    assert_eq!(simple.header("X-Missing"), None);
}

#[test]
fn simple_requests_check_origin_but_not_method() {
    let policy = CorsPolicy::new().resource(
        Resource::new("/x")
            .origin("https://app.test")
            .methods(&["GET"]),
    );
    let simple_delete = policy
        .evaluate(&CorsRequest::new("DELETE", "/x", "https://app.test"))
        .unwrap();
    assert!(!simple_delete.preflight);
    assert_eq!(
        simple_delete.header("Access-Control-Allow-Origin"),
        Some("https://app.test")
    );
    let preflight_delete = CorsRequest::preflight("https://app.test", "/x", "DELETE");
    assert_eq!(
        policy.evaluate(&preflight_delete),
        Err(CorsError::DisallowedMethod)
    );
}

#[test]
fn multiple_exposed_headers_join_and_credentials_are_optional() {
    let resource = Resource::new("/x")
        .origin("https://app.test")
        .expose("X-One")
        .expose("X-Two");
    let policy = CorsPolicy::new().resource(resource);
    let response = policy
        .evaluate(&CorsRequest::new("GET", "/x", "https://app.test"))
        .unwrap();
    assert_eq!(
        response.header("Access-Control-Expose-Headers"),
        Some("X-One, X-Two")
    );
    assert_eq!(response.header("Access-Control-Allow-Credentials"), None);
    assert_eq!(response.headers[0].0, "Access-Control-Allow-Origin");
    assert_eq!(response.headers[1].0, "Vary");
}

#[test]
fn options_without_preflight_method_is_disallowed() {
    let policy = CorsPolicy::new().resource(any_origin_resource("/x"));
    let request = CorsRequest::new("OPTIONS", "/x", "https://app.test");
    assert_eq!(policy.evaluate(&request), Err(CorsError::DisallowedMethod));
    let empty_method = CorsRequest::preflight("https://app.test", "/x", "");
    assert_eq!(
        policy.evaluate(&empty_method),
        Err(CorsError::DisallowedMethod)
    );
}

#[test]
fn empty_policy_and_origin_checks() {
    let empty = CorsPolicy::new();
    assert_eq!(
        empty.evaluate(&CorsRequest::new("GET", "/x", "https://app.test")),
        Err(CorsError::NoResource)
    );
    assert_eq!(
        empty.evaluate(&CorsRequest::new("GET", "/x", "https://app.test").without_origin()),
        Err(CorsError::DisallowedOrigin)
    );
    let no_origins = CorsPolicy::new().resource(Resource::new("/x"));
    assert_eq!(
        no_origins.evaluate(&CorsRequest::new("GET", "/x", "https://app.test")),
        Err(CorsError::DisallowedOrigin)
    );
    let exact = CorsPolicy::new().resource(
        Resource::new("/x")
            .origin("https://App.test")
            .origin_any()
            .credentials(true),
    );
    let upper = exact
        .evaluate(&CorsRequest::new("GET", "/x", "https://App.test"))
        .unwrap();
    assert_eq!(
        upper.header("Access-Control-Allow-Origin"),
        Some("https://App.test")
    );
    let null_origin = exact
        .evaluate(&CorsRequest::new("GET", "/x", "null"))
        .unwrap();
    assert_eq!(
        null_origin.header("Access-Control-Allow-Origin"),
        Some("null")
    );
}

#[test]
fn errors_display_and_implement_std_error() {
    fn assert_error<T: std::error::Error>() {}
    assert_error::<CorsError>();
    assert_eq!(
        CorsError::NoResource.to_string(),
        "no resource matches this path"
    );
    assert_eq!(
        CorsError::DisallowedOrigin.to_string(),
        "origin is not allowed"
    );
    assert_eq!(
        CorsError::DisallowedMethod.to_string(),
        "method is not allowed"
    );
    assert_eq!(
        CorsError::DisallowedHeader.to_string(),
        "request header is not allowed"
    );
}
