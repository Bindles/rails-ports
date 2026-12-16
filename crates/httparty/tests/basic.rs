use httparty::{Client, HttpError, Request, Response, Transport};
use std::cell::RefCell;
use std::collections::HashMap;

struct MockTransport {
    requests: RefCell<Vec<Request>>,
    responses: RefCell<Vec<Response>>,
}

impl MockTransport {
    fn new(responses: Vec<Response>) -> Self {
        Self {
            requests: RefCell::new(Vec::new()),
            responses: RefCell::new(responses),
        }
    }

    fn requests(&self) -> Vec<Request> {
        self.requests.borrow().clone()
    }
}

impl Transport for MockTransport {
    fn send(&self, request: &Request) -> Result<Response, HttpError> {
        self.requests.borrow_mut().push(request.clone());
        let mut responses = self.responses.borrow_mut();
        if responses.is_empty() {
            return Err(HttpError::Network("no response".to_string()));
        }
        Ok(responses.remove(0))
    }
}

fn response(status: u16, body: &str) -> Response {
    Response {
        status,
        headers: HashMap::new(),
        body: body.to_string(),
    }
}

#[test]
fn get_sends_headers_and_basic_auth() {
    let transport = MockTransport::new(vec![response(200, "ok")]);
    let client = Client::new()
        .header("Accept", "application/json")
        .basic_auth("user", "pass");
    let response = client
        .get(&transport, "https://example.test/posts")
        .unwrap();
    assert_eq!(response.body, "ok");
    let requests = transport.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, "GET");
    assert_eq!(requests[0].url, "https://example.test/posts");
    assert_eq!(
        requests[0].headers.get("Accept").unwrap(),
        "application/json"
    );
    assert_eq!(
        requests[0].headers.get("Authorization").unwrap(),
        "Basic dXNlcjpwYXNz"
    );
    assert_eq!(requests[0].body, None);
}

#[test]
fn post_sends_the_body() {
    let transport = MockTransport::new(vec![response(201, "created")]);
    let client = Client::new();
    let response = client
        .post(
            &transport,
            "https://example.test/posts",
            "{\"title\":\"Hi\"}",
        )
        .unwrap();
    assert_eq!(response.status, 201);
    let requests = transport.requests();
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].body.as_deref(), Some("{\"title\":\"Hi\"}"));
}

#[test]
fn follows_303_with_get_and_no_body() {
    let mut redirect = response(303, "");
    redirect.headers.insert(
        "Location".to_string(),
        "https://example.test/new".to_string(),
    );
    let transport = MockTransport::new(vec![redirect, response(200, "done")]);
    let client = Client::new();
    let response = client
        .post(&transport, "https://example.test/old", "data")
        .unwrap();
    assert_eq!(response.body, "done");
    let requests = transport.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[1].method, "GET");
    assert_eq!(requests[1].url, "https://example.test/new");
    assert_eq!(requests[1].body, None);
}

#[test]
fn redirect_limit_and_missing_location() {
    let mut first = response(302, "");
    first.headers.insert(
        "location".to_string(),
        "https://example.test/two".to_string(),
    );
    let mut second = response(302, "");
    second.headers.insert(
        "Location".to_string(),
        "https://example.test/three".to_string(),
    );
    let transport = MockTransport::new(vec![first, second]);
    let client = Client::new().max_redirects(1);
    assert_eq!(
        client.get(&transport, "https://example.test/one"),
        Err(HttpError::TooManyRedirects)
    );
    let transport = MockTransport::new(vec![response(302, "")]);
    assert_eq!(
        Client::new().get(&transport, "https://example.test/one"),
        Err(HttpError::MissingLocation)
    );
}

#[test]
fn network_errors_pass_through() {
    let transport = MockTransport::new(Vec::new());
    assert_eq!(
        Client::new().get(&transport, "https://example.test/x"),
        Err(HttpError::Network("no response".to_string()))
    );
}

fn redirect(status: u16, location: &str) -> Response {
    let mut response = response(status, "");
    response
        .headers
        .insert("Location".to_string(), location.to_string());
    response
}

#[test]
fn non_303_redirects_keep_method_and_body() {
    for status in [301, 302, 307, 308] {
        let transport = MockTransport::new(vec![
            redirect(status, "https://example.test/next"),
            response(200, "ok"),
        ]);
        let client = Client::new();
        let result = client
            .request(
                &transport,
                "PATCH",
                "https://example.test/start",
                Some("payload".to_string()),
            )
            .unwrap();
        assert_eq!(result.body, "ok");
        let requests = transport.requests();
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[0].method, "PATCH");
        assert_eq!(requests[1].method, "PATCH");
        assert_eq!(requests[1].body.as_deref(), Some("payload"));
        assert_eq!(requests[1].url, "https://example.test/next");
    }
}

#[test]
fn redirect_headers_and_basic_auth_are_resent_on_every_hop() {
    let transport = MockTransport::new(vec![
        redirect(302, "https://example.test/two"),
        response(200, "done"),
    ]);
    let client = Client::new()
        .header("Accept", "application/json")
        .basic_auth("user", "pass");
    let result = client.get(&transport, "https://example.test/one").unwrap();
    assert_eq!(result.status, 200);
    let requests = transport.requests();
    assert_eq!(requests.len(), 2);
    for request in requests {
        assert_eq!(
            request.headers.get("Accept").map(String::as_str),
            Some("application/json")
        );
        assert_eq!(
            request.headers.get("Authorization").map(String::as_str),
            Some("Basic dXNlcjpwYXNz")
        );
    }
}

#[test]
fn basic_auth_replaces_existing_authorization_in_any_case() {
    let transport = MockTransport::new(vec![response(200, "ok")]);
    let client = Client::new()
        .header("authorization", "Bearer old")
        .header("AUTHORIZATION", "Bearer older")
        .basic_auth("user", "pass");
    client
        .get(&transport, "https://example.test/posts")
        .unwrap();
    let requests = transport.requests();
    let auth_headers: Vec<_> = requests[0]
        .headers
        .iter()
        .filter(|(key, _)| key.eq_ignore_ascii_case("authorization"))
        .collect();
    assert_eq!(auth_headers.len(), 1);
    assert_eq!(auth_headers[0].0, "Authorization");
    assert_eq!(auth_headers[0].1, "Basic dXNlcjpwYXNz");
}

#[test]
fn basic_auth_base64_handles_empty_padding_and_unicode() {
    // (user, password, expected base64 of "user:password")
    let cases = [
        ("", "", "Og=="),
        ("a", "b", "YTpi"),
        ("ab", "c", "YWI6Yw=="),
        ("abc", "d", "YWJjOmQ="),
        ("\u{fc}", "p", "w7w6cA=="),
    ];
    for (user, password, expected) in cases {
        let transport = MockTransport::new(vec![response(200, "ok")]);
        let client = Client::new().basic_auth(user, password);
        client
            .get(&transport, "https://example.test/posts")
            .unwrap();
        let requests = transport.requests();
        let expected_header = format!("Basic {expected}");
        assert_eq!(
            requests[0].headers.get("Authorization").map(String::as_str),
            Some(expected_header.as_str())
        );
    }
}

#[test]
fn location_lookup_is_case_insensitive_and_trimmed() {
    let mut first = response(302, "");
    first.headers.insert(
        "lOcAtIoN".to_string(),
        "  https://example.test/next  ".to_string(),
    );
    let transport = MockTransport::new(vec![first, response(200, "ok")]);
    let client = Client::new();
    assert_eq!(
        client
            .get(&transport, "https://example.test/start")
            .unwrap()
            .body,
        "ok"
    );
    assert_eq!(transport.requests()[1].url, "https://example.test/next");
}

#[test]
fn empty_or_whitespace_location_is_missing_location() {
    for value in ["", "   ", "\t"] {
        let transport = MockTransport::new(vec![redirect(302, value)]);
        assert_eq!(
            Client::new().get(&transport, "https://example.test/start"),
            Err(HttpError::MissingLocation)
        );
        assert_eq!(transport.requests().len(), 1);
    }
}

#[test]
fn redirect_limit_is_checked_before_the_location_header() {
    let transport = MockTransport::new(vec![response(302, "")]);
    assert_eq!(
        Client::new()
            .max_redirects(0)
            .get(&transport, "https://example.test/start"),
        Err(HttpError::TooManyRedirects)
    );
    assert_eq!(transport.requests().len(), 1);
}

#[test]
fn redirect_limit_allows_the_exact_limit() {
    let transport = MockTransport::new(vec![
        redirect(302, "https://example.test/2"),
        redirect(302, "https://example.test/3"),
        response(200, "final"),
    ]);
    let client = Client::new().max_redirects(2);
    let result = client.get(&transport, "https://example.test/1").unwrap();
    assert_eq!(result.body, "final");
    assert_eq!(transport.requests().len(), 3);
}

#[test]
fn default_redirect_limit_is_five() {
    let mut responses: Vec<Response> = (1..=5)
        .map(|i| redirect(302, &format!("https://example.test/{}", i + 1)))
        .collect();
    responses.push(response(200, "final"));
    let transport = MockTransport::new(responses);
    let client = Client::new();
    let result = client.get(&transport, "https://example.test/1").unwrap();
    assert_eq!(result.body, "final");
    assert_eq!(transport.requests().len(), 6);

    let mut responses: Vec<Response> = (1..=6)
        .map(|i| redirect(302, &format!("https://example.test/{}", i + 1)))
        .collect();
    responses.push(response(200, "too far"));
    let transport = MockTransport::new(responses);
    assert_eq!(
        client.get(&transport, "https://example.test/1"),
        Err(HttpError::TooManyRedirects)
    );
    assert_eq!(transport.requests().len(), 6);
}

#[test]
fn other_3xx_responses_are_returned_without_following() {
    for status in [300, 304, 305, 306] {
        let transport = MockTransport::new(vec![response(status, "body")]);
        let result = Client::new()
            .get(&transport, "https://example.test/start")
            .unwrap();
        assert_eq!(result.status, status);
        assert_eq!(result.body, "body");
        assert_eq!(transport.requests().len(), 1);
    }
}

#[test]
fn transport_error_on_later_hop_is_returned() {
    let transport = MockTransport::new(vec![redirect(302, "https://example.test/next")]);
    assert_eq!(
        Client::new().get(&transport, "https://example.test/start"),
        Err(HttpError::Network("no response".to_string()))
    );
    assert_eq!(transport.requests().len(), 2);
}

#[test]
fn custom_request_method_and_body_are_preserved_without_redirect() {
    let transport = MockTransport::new(vec![response(204, "")]);
    let response = Client::new()
        .request(
            &transport,
            "PUT",
            "https://example.test/item",
            Some("new".to_string()),
        )
        .unwrap();
    assert_eq!(response.status, 204);
    let requests = transport.requests();
    assert_eq!(requests[0].method, "PUT");
    assert_eq!(requests[0].body.as_deref(), Some("new"));
}

#[test]
fn redirect_303_switches_any_method_to_get_and_drops_the_body() {
    let transport = MockTransport::new(vec![
        redirect(303, "https://example.test/result"),
        response(200, "ok"),
    ]);
    let result = Client::new()
        .request(
            &transport,
            "PUT",
            "https://example.test/submit",
            Some("data".to_string()),
        )
        .unwrap();
    assert_eq!(result.body, "ok");
    let requests = transport.requests();
    assert_eq!(requests[1].method, "GET");
    assert_eq!(requests[1].body, None);
}

#[test]
fn error_display_messages_and_error_trait_are_usable() {
    let cases = [
        (
            HttpError::Network("timeout".to_string()),
            "network error: timeout",
        ),
        (HttpError::TooManyRedirects, "too many redirects"),
        (
            HttpError::MissingLocation,
            "redirect response has no Location header",
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(error.to_string(), expected);
        let boxed: Box<dyn std::error::Error> = Box::new(error);
        assert_eq!(boxed.to_string(), expected);
    }
}
