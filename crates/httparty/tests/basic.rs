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
