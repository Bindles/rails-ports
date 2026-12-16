#![forbid(unsafe_code)]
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
    pub path: String,
    pub origins: Vec<String>,
    pub methods: Vec<String>,
    pub headers: Vec<String>,
    pub expose: Vec<String>,
    pub credentials: bool,
    pub max_age: Option<u64>,
}

impl Resource {
    /// New rule for an exact path or a prefix ending in `/*`.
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

    pub fn origin(mut self, origin: &str) -> Self {
        self.origins.push(origin.to_string());
        self
    }

    pub fn origin_any(mut self) -> Self {
        self.origins.push("*".to_string());
        self
    }

    pub fn method(mut self, method: &str) -> Self {
        self.methods.push(method.to_ascii_uppercase());
        self
    }

    pub fn methods(mut self, methods: &[&str]) -> Self {
        for method in methods {
            self.methods.push(method.to_ascii_uppercase());
        }
        self
    }

    pub fn header(mut self, header: &str) -> Self {
        self.headers.push(header.to_string());
        self
    }

    pub fn expose(mut self, header: &str) -> Self {
        self.expose.push(header.to_string());
        self
    }

    pub fn credentials(mut self, credentials: bool) -> Self {
        self.credentials = credentials;
        self
    }

    pub fn max_age(mut self, seconds: u64) -> Self {
        self.max_age = Some(seconds);
        self
    }
}

/// A CORS request to evaluate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorsRequest {
    pub origin: Option<String>,
    pub method: String,
    pub path: String,
    pub preflight_method: Option<String>,
    pub requested_headers: Vec<String>,
}

impl CorsRequest {
    pub fn new(method: &str, path: &str, origin: &str) -> Self {
        Self {
            origin: Some(origin.to_string()),
            method: method.to_string(),
            path: path.to_string(),
            preflight_method: None,
            requested_headers: Vec::new(),
        }
    }

    pub fn preflight(origin: &str, path: &str, requested_method: &str) -> Self {
        Self {
            origin: Some(origin.to_string()),
            method: "OPTIONS".to_string(),
            path: path.to_string(),
            preflight_method: Some(requested_method.to_string()),
            requested_headers: Vec::new(),
        }
    }

    pub fn requested_header(mut self, header: &str) -> Self {
        self.requested_headers.push(header.to_string());
        self
    }

    pub fn without_origin(mut self) -> Self {
        self.origin = None;
        self
    }
}

/// Headers to add to the response.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CorsResponse {
    pub headers: Vec<(String, String)>,
    pub preflight: bool,
}

impl CorsResponse {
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
    NoResource,
    DisallowedOrigin,
    DisallowedMethod,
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
    pub fn new() -> Self {
        Self::default()
    }

    pub fn resource(mut self, resource: Resource) -> Self {
        self.resources.push(resource);
        self
    }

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
