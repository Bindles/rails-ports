#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Single-line request logs shaped like the lograge gem.
//!
//! ```
//! use lograge::{LogLevel, Lograge, RequestLog};
//!
//! let output = Lograge::new().format(&RequestLog::new("GET", "/posts", 200, 12));
//! assert_eq!(output.level, LogLevel::Info);
//! assert_eq!(output.line, "method=GET path=/posts status=200 duration_ms=12");
//! ```

/// Log level chosen from the response status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    /// Normal response status outside the 4xx and 5xx ranges.
    Info,
    /// Client error response in the 400 through 499 range.
    Warn,
    /// Server error response in the 500 through 599 range.
    Error,
}

impl LogLevel {
    /// Return the lowercase level name: `info`, `warn`, or `error`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

impl std::fmt::Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One request to log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestLog {
    /// HTTP method name, such as `GET` or `POST`.
    pub method: String,
    /// Request path, including any query string supplied by the caller.
    pub path: String,
    /// HTTP response status code.
    pub status: u16,
    /// Request duration in milliseconds.
    pub duration_ms: u64,
    /// Optional client IP address.
    pub remote_ip: Option<String>,
    /// Optional request correlation identifier.
    pub request_id: Option<String>,
    /// Request parameters as key-value pairs in input order.
    pub params: Vec<(String, String)>,
}

impl RequestLog {
    /// Create a log entry for a request with no optional fields or params.
    pub fn new(method: &str, path: &str, status: u16, duration_ms: u64) -> Self {
        Self {
            method: method.to_string(),
            path: path.to_string(),
            status,
            duration_ms,
            remote_ip: None,
            request_id: None,
            params: Vec::new(),
        }
    }

    /// Attach the client IP address shown as `remote_ip`.
    pub fn remote_ip(mut self, ip: &str) -> Self {
        self.remote_ip = Some(ip.to_string());
        self
    }

    /// Attach the request identifier shown as `request_id`.
    pub fn request_id(mut self, id: &str) -> Self {
        self.request_id = Some(id.to_string());
        self
    }

    /// Append one request parameter; repeated keys are kept in order.
    pub fn param(mut self, key: &str, value: &str) -> Self {
        self.params.push((key.to_string(), value.to_string()));
        self
    }
}

/// One formatted log line and its level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLine {
    /// Level selected from the response status.
    pub level: LogLevel,
    /// Formatted single-line key-value log text.
    pub line: String,
}

/// Lograge formatter configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lograge {
    /// Parameter keys whose values are replaced with `[FILTERED]`.
    pub filter_params: Vec<String>,
    /// Extra key-value fields appended after the base fields.
    pub custom_fields: Vec<(String, String)>,
    /// Whether standard request fields are included in the output.
    pub include_base: bool,
}

impl Default for Lograge {
    fn default() -> Self {
        Self {
            filter_params: Vec::new(),
            custom_fields: Vec::new(),
            include_base: true,
        }
    }
}

impl Lograge {
    /// Create a formatter with no filters, no custom fields, and base fields on.
    pub fn new() -> Self {
        Self::default()
    }

    /// Filter the named request parameter by printing `[FILTERED]` as its value.
    pub fn filter_param(mut self, key: &str) -> Self {
        self.filter_params.push(key.to_string());
        self
    }

    /// Append one extra field after the base fields.
    pub fn custom_field(mut self, key: &str, value: &str) -> Self {
        self.custom_fields
            .push((key.to_string(), value.to_string()));
        self
    }

    /// Turn the standard request fields on or off.
    pub fn include_base(mut self, include: bool) -> Self {
        self.include_base = include;
        self
    }

    /// Choose a log level from an HTTP status: 5xx is error, 4xx is warn, else info.
    pub fn level_for(status: u16) -> LogLevel {
        match status {
            500..=599 => LogLevel::Error,
            400..=499 => LogLevel::Warn,
            _ => LogLevel::Info,
        }
    }

    /// Format one request into a single key-value line and choose its level.
    ///
    /// Base fields appear first in fixed order, followed by custom fields.
    /// Values that need quoting are wrapped in double quotes with escapes.
    pub fn format(&self, request: &RequestLog) -> LogLine {
        let mut fields: Vec<(String, String)> = Vec::new();
        if self.include_base {
            fields.push(("method".to_string(), request.method.clone()));
            fields.push(("path".to_string(), request.path.clone()));
            fields.push(("status".to_string(), request.status.to_string()));
            fields.push(("duration_ms".to_string(), request.duration_ms.to_string()));
            if let Some(ip) = &request.remote_ip {
                fields.push(("remote_ip".to_string(), ip.clone()));
            }
            if let Some(id) = &request.request_id {
                fields.push(("request_id".to_string(), id.clone()));
            }
            if !request.params.is_empty() {
                let params = request
                    .params
                    .iter()
                    .map(|(key, value)| {
                        let shown = if self.filter_params.iter().any(|filter| filter == key) {
                            "[FILTERED]"
                        } else {
                            value.as_str()
                        };
                        format!("{key}={shown}")
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                fields.push(("params".to_string(), params));
            }
        }
        fields.extend(self.custom_fields.iter().cloned());
        let line = fields
            .iter()
            .map(|(key, value)| format!("{key}={}", quote_value(value)))
            .collect::<Vec<_>>()
            .join(" ");
        LogLine {
            level: Self::level_for(request.status),
            line,
        }
    }
}

fn quote_value(value: &str) -> String {
    let needs_quotes = value.is_empty()
        || value
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control() || matches!(ch, '"' | '=' | '\\'));
    if !needs_quotes {
        return value.to_string();
    }
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if ch.is_control() => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", ch as u32);
            }
            other => out.push(other),
        }
    }
    out.push('"');
    out
}
