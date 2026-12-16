#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! HTTP client core shaped like the httparty gem.
//!
//! Requests go through a [`Transport`] trait, so tests can run without a
//! network. Includes headers, basic authentication and redirect handling.
//!
//! ```
//! use httparty::{Client, HttpError, Request, Response, Transport};
//! use std::collections::HashMap;
//!
//! struct Mock;
//!
//! impl Transport for Mock {
//!     fn send(&self, request: &Request) -> Result<Response, HttpError> {
//!         assert_eq!(request.method, "GET");
//!         assert_eq!(request.url, "https://example.test/posts");
//!         Ok(Response {
//!             status: 200,
//!             headers: HashMap::new(),
//!             body: "[]".to_string(),
//!         })
//!     }
//! }
//!
//! let response = Client::new()
//!     .header("Accept", "application/json")
//!     .get(&Mock, "https://example.test/posts")
//!     .unwrap();
//! assert_eq!(response.body, "[]");
//! ```
use std::collections::HashMap;

/// An outgoing HTTP request.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Request {
    /// HTTP method such as `GET` or `POST`.
    pub method: String,
    /// Destination URL for this request attempt.
    pub url: String,
    /// Request headers, including any generated basic auth header.
    pub headers: HashMap<String, String>,
    /// Optional request body.
    pub body: Option<String>,
}

/// An incoming HTTP response.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Response {
    /// HTTP status code.
    pub status: u16,
    /// Response headers.
    pub headers: HashMap<String, String>,
    /// Response body as text.
    pub body: String,
}

/// Pluggable HTTP transport.
pub trait Transport {
    /// Send one request and return its response or a transport error.
    fn send(&self, request: &Request) -> Result<Response, HttpError>;
}

/// Errors returned by the client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpError {
    /// The transport reported a failure with a message.
    Network(String),
    /// The redirect limit was reached before a final response.
    TooManyRedirects,
    /// A redirect response had no `Location` header.
    MissingLocation,
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Network(message) => write!(f, "network error: {message}"),
            Self::TooManyRedirects => f.write_str("too many redirects"),
            Self::MissingLocation => f.write_str("redirect response has no Location header"),
        }
    }
}

impl std::error::Error for HttpError {}

/// HTTP client with shared headers, optional basic auth and a redirect limit.
#[derive(Debug, Clone)]
pub struct Client {
    headers: HashMap<String, String>,
    basic_auth: Option<(String, String)>,
    max_redirects: usize,
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

impl Client {
    /// Create a client with no default headers, no basic auth and a redirect limit of 5.
    pub fn new() -> Self {
        Self {
            headers: HashMap::new(),
            basic_auth: None,
            max_redirects: 5,
        }
    }

    /// Add or replace a header sent with each request, and return the client.
    ///
    /// Header names are stored exactly as given. Use the same spelling when
    /// replacing a header through this builder.
    pub fn header(mut self, key: &str, value: &str) -> Self {
        self.headers.insert(key.to_string(), value.to_string());
        self
    }

    /// Set basic authentication credentials and return the client.
    ///
    /// Each request gets `Authorization: Basic <base64(user:password)>`.
    /// This replaces any default header named `Authorization` in any letter
    /// case for that request.
    pub fn basic_auth(mut self, user: &str, password: &str) -> Self {
        self.basic_auth = Some((user.to_string(), password.to_string()));
        self
    }

    /// Set the maximum number of redirects to follow and return the client.
    pub fn max_redirects(mut self, max_redirects: usize) -> Self {
        self.max_redirects = max_redirects;
        self
    }

    /// Send a `GET` request through the transport.
    pub fn get(&self, transport: &dyn Transport, url: &str) -> Result<Response, HttpError> {
        self.request(transport, "GET", url, None)
    }

    /// Send a `POST` request with a text body through the transport.
    pub fn post(
        &self,
        transport: &dyn Transport,
        url: &str,
        body: &str,
    ) -> Result<Response, HttpError> {
        self.request(transport, "POST", url, Some(body.to_string()))
    }

    /// Send a request with a method and optional body, following redirects up to the limit.
    ///
    /// Status codes `301`, `302`, `303`, `307` and `308` are redirects. A `303`
    /// redirect switches the next request to `GET` and drops the body; the
    /// other redirect codes keep the method and body. The `Location` header is
    /// matched without regard to case, surrounding whitespace is trimmed, and
    /// a missing or empty value returns [`HttpError::MissingLocation`].
    ///
    /// The redirect check runs before the location lookup: once the limit is
    /// reached, another redirect returns [`HttpError::TooManyRedirects`] even
    /// when that response has no usable `Location` header.
    pub fn request(
        &self,
        transport: &dyn Transport,
        method: &str,
        url: &str,
        body: Option<String>,
    ) -> Result<Response, HttpError> {
        let mut current_method = method.to_string();
        let mut current_url = url.to_string();
        let mut current_body = body;
        let mut redirects = 0;
        loop {
            let mut headers = self.headers.clone();
            if let Some((user, password)) = &self.basic_auth {
                let token = base64(format!("{user}:{password}").as_bytes());
                headers.retain(|key, _| !key.eq_ignore_ascii_case("authorization"));
                headers.insert("Authorization".to_string(), format!("Basic {token}"));
            }
            let request = Request {
                method: current_method.clone(),
                url: current_url.clone(),
                headers,
                body: current_body.clone(),
            };
            let response = transport.send(&request)?;
            if !matches!(response.status, 301 | 302 | 303 | 307 | 308) {
                return Ok(response);
            }
            if redirects >= self.max_redirects {
                return Err(HttpError::TooManyRedirects);
            }
            let location = response
                .headers
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case("location"))
                .map(|(_, value)| value.trim())
                .filter(|value| !value.is_empty())
                .ok_or(HttpError::MissingLocation)?;
            current_url = location.to_string();
            if response.status == 303 {
                current_method = "GET".to_string();
                current_body = None;
            }
            redirects += 1;
        }
    }
}

fn base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let first = u32::from(chunk[0]);
        let second = u32::from(*chunk.get(1).unwrap_or(&0));
        let third = u32::from(*chunk.get(2).unwrap_or(&0));
        let block = (first << 16) | (second << 8) | third;
        out.push(char::from(TABLE[((block >> 18) & 63) as usize]));
        out.push(char::from(TABLE[((block >> 12) & 63) as usize]));
        if chunk.len() > 1 {
            out.push(char::from(TABLE[((block >> 6) & 63) as usize]));
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(char::from(TABLE[(block & 63) as usize]));
        } else {
            out.push('=');
        }
    }
    out
}
