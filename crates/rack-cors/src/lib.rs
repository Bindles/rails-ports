#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! CORS policy core shaped like the rack-cors gem.
//!
//! ```
//! use rack_cors::{CorsPolicy, CorsRequest, Resource};
//!
//! let policy = CorsPolicy::new().resource(
//!     Resource::new("/api/*")
//!         .origin("https://app.test")
//!         .methods(&["GET", "POST"])
//!         .header("Content-Type")
//!         .credentials(true),
//! );
//! let request = CorsRequest::new("GET", "/api/posts", "https://app.test");
//! let response = policy.evaluate(&request).unwrap();
//! assert!(response
//!     .header("Access-Control-Allow-Origin")
//!     .is_some_and(|value| value == "https://app.test"));
//! ```

/// One resource rule: a path pattern and its CORS settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resource {
    /// Exact path, `*` to match every path, or a prefix ending in `*`.
    pub path: String,
    /// Allowed origins; `*` matches any origin. Named origins compare exactly.
    pub origins: Vec<String>,
    /// Allowed HTTP methods, stored in uppercase.
    pub methods: Vec<String>,
    /// Allowed request headers for preflight requests.
    pub headers: Vec<String>,
    /// Response headers exposed to browser code.
    pub expose: Vec<String>,
    /// Whether to allow credentials in CORS requests.
    pub credentials: bool,
    /// Optional preflight cache duration in seconds.
    pub max_age: Option<u64>,
}

impl Resource {
    /// New rule for an exact path or a pattern ending in `*`.
    /// Defaults to GET, HEAD and POST with no allowed origins.
    pub fn new(path: &str) -> Self {
        Self {
            path: path.to_string(),
            origins: Vec::new(),
            methods: vec!["GET".to_string(), "HEAD".to_string(), "POST".to_string()],
            headers: Vec::new(),
            expose: Vec::new(),
            credentials: false,
            max_age: None,
        }
    }

    /// Allow one exact origin. Origin comparison is case-sensitive.
    pub fn origin(mut self, origin: &str) -> Self {
        self.origins.push(origin.to_string());
        self
    }

    /// Allow any origin with `*`.
    pub fn origin_any(mut self) -> Self {
        self.origins.push("*".to_string());
        self
    }

    /// Append one allowed HTTP method, normalised to uppercase.
    ///
    /// The default methods stay in the list; use `methods` to add several.
    pub fn method(mut self, method: &str) -> Self {
        self.methods.push(method.to_ascii_uppercase());
        self
    }

    /// Append several allowed HTTP methods, normalised to uppercase.
    ///
    /// Existing and default methods stay in the list in insertion order.
    pub fn methods(mut self, methods: &[&str]) -> Self {
        for method in methods {
            self.methods.push(method.to_ascii_uppercase());
        }
        self
    }

    /// Allow one request header on preflight requests.
    pub fn header(mut self, header: &str) -> Self {
        self.headers.push(header.to_string());
        self
    }

    /// Expose one response header to browser code.
    pub fn expose(mut self, header: &str) -> Self {
        self.expose.push(header.to_string());
        self
    }

    /// Set whether credentials are allowed.
    /// With a wildcard origin, credentials cause the request origin to be echoed.
    pub fn credentials(mut self, credentials: bool) -> Self {
        self.credentials = credentials;
        self
    }

    /// Cache preflight results for `seconds` seconds.
    pub fn max_age(mut self, seconds: u64) -> Self {
        self.max_age = Some(seconds);
        self
    }
}

/// A CORS request to evaluate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorsRequest {
    /// Request origin header, or `None` when absent.
    pub origin: Option<String>,
    /// HTTP method of the actual request, or `OPTIONS` for preflight.
    pub method: String,
    /// Request path used to match resource rules.
    pub path: String,
    /// Requested method on a preflight request.
    pub preflight_method: Option<String>,
    /// Request headers listed in a preflight request.
    pub requested_headers: Vec<String>,
}

impl CorsRequest {
    /// Create a normal CORS request with an origin, method and path.
    pub fn new(method: &str, path: &str, origin: &str) -> Self {
        Self {
            origin: Some(origin.to_string()),
            method: method.to_string(),
            path: path.to_string(),
            preflight_method: None,
            requested_headers: Vec::new(),
        }
    }

    /// Create an `OPTIONS` preflight request for `requested_method`.
    pub fn preflight(origin: &str, path: &str, requested_method: &str) -> Self {
        Self {
            origin: Some(origin.to_string()),
            method: "OPTIONS".to_string(),
            path: path.to_string(),
            preflight_method: Some(requested_method.to_string()),
            requested_headers: Vec::new(),
        }
    }

    /// Add a requested header to a preflight request.
    pub fn requested_header(mut self, header: &str) -> Self {
        self.requested_headers.push(header.to_string());
        self
    }

    /// Remove the origin from the request so the origin check rejects it.
    pub fn without_origin(mut self) -> Self {
        self.origin = None;
        self
    }
}

/// Headers to add to the response.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CorsResponse {
    /// Response headers to add, in order.
    pub headers: Vec<(String, String)>,
    /// Whether this response is for a preflight request.
    pub preflight: bool,
}

impl CorsResponse {
    /// Find a response header by case-insensitive name.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

/// Reasons a request is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CorsError {
    /// No resource rule matched the request path.
    NoResource,
    /// The origin was missing or not allowed.
    DisallowedOrigin,
    /// The requested method was not allowed.
    DisallowedMethod,
    /// A requested header was not allowed.
    DisallowedHeader,
}

impl std::fmt::Display for CorsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoResource => f.write_str("no resource matches this path"),
            Self::DisallowedOrigin => f.write_str("origin is not allowed"),
            Self::DisallowedMethod => f.write_str("method is not allowed"),
            Self::DisallowedHeader => f.write_str("request header is not allowed"),
        }
    }
}

impl std::error::Error for CorsError {}

/// Ordered list of CORS resource rules.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CorsPolicy {
    resources: Vec<Resource>,
}

impl CorsPolicy {
    /// Create an empty policy with no resource rules.
    pub fn new() -> Self {
        Self::default()
    }

    /// Append a resource rule; earlier matching rules take priority.
    pub fn resource(mut self, resource: Resource) -> Self {
        self.resources.push(resource);
        self
    }

    /// Evaluate a request and return the CORS headers to add.
    ///
    /// Rejects missing origins, unmatched paths, disallowed methods and headers.
    /// The first matching resource wins. Every `OPTIONS` request is evaluated
    /// as a preflight and requires `preflight_method`; other methods are simple
    /// requests and only check the origin against the matching resource.
    pub fn evaluate(&self, request: &CorsRequest) -> Result<CorsResponse, CorsError> {
        let origin = request
            .origin
            .as_deref()
            .ok_or(CorsError::DisallowedOrigin)?;
        let resource = self
            .resources
            .iter()
            .find(|resource| path_matches(&resource.path, &request.path))
            .ok_or(CorsError::NoResource)?;
        let wildcard = resource.origins.iter().any(|allowed| allowed == "*");
        let explicit = resource.origins.iter().any(|allowed| allowed == origin);
        let allowed_origin = if wildcard && !resource.credentials {
            "*".to_string()
        } else if wildcard || explicit {
            origin.to_string()
        } else {
            return Err(CorsError::DisallowedOrigin);
        };
        let mut headers = vec![
            ("Access-Control-Allow-Origin".to_string(), allowed_origin),
            ("Vary".to_string(), "Origin".to_string()),
        ];
        if resource.credentials {
            headers.push((
                "Access-Control-Allow-Credentials".to_string(),
                "true".to_string(),
            ));
        }
        if !resource.expose.is_empty() {
            headers.push((
                "Access-Control-Expose-Headers".to_string(),
                resource.expose.join(", "),
            ));
        }
        let preflight = request.method.eq_ignore_ascii_case("OPTIONS");
        if preflight {
            let requested_method = request
                .preflight_method
                .as_deref()
                .ok_or(CorsError::DisallowedMethod)?;
            let method_ok = resource
                .methods
                .iter()
                .any(|method| method == "*" || method.eq_ignore_ascii_case(requested_method));
            if !method_ok {
                return Err(CorsError::DisallowedMethod);
            }
            let any_header = resource.headers.iter().any(|header| header == "*");
            let headers_ok = any_header
                || request.requested_headers.iter().all(|requested| {
                    resource
                        .headers
                        .iter()
                        .any(|allowed| allowed.eq_ignore_ascii_case(requested))
                });
            if !headers_ok {
                return Err(CorsError::DisallowedHeader);
            }
            let allow_methods = if resource.methods.iter().any(|method| method == "*") {
                requested_method.to_ascii_uppercase()
            } else {
                resource.methods.join(", ")
            };
            headers.push(("Access-Control-Allow-Methods".to_string(), allow_methods));
            let allow_headers = if request.requested_headers.is_empty() {
                resource.headers.join(", ")
            } else {
                request.requested_headers.join(", ")
            };
            if !allow_headers.is_empty() {
                headers.push(("Access-Control-Allow-Headers".to_string(), allow_headers));
            }
            if let Some(max_age) = resource.max_age {
                headers.push(("Access-Control-Max-Age".to_string(), max_age.to_string()));
            }
        }
        Ok(CorsResponse { headers, preflight })
    }
}

fn path_matches(pattern: &str, path: &str) -> bool {
    if let Some(prefix) = pattern.strip_suffix('*') {
        path.starts_with(prefix)
    } else {
        pattern == path
    }
}
