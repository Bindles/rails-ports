#![forbid(unsafe_code)]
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
    Info,
    Warn,
    Error,
}

impl LogLevel {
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
    pub method: String,
    pub path: String,
    pub status: u16,
    pub duration_ms: u64,
    pub remote_ip: Option<String>,
    pub request_id: Option<String>,
    pub params: Vec<(String, String)>,
}

impl RequestLog {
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

    pub fn remote_ip(mut self, ip: &str) -> Self {
        self.remote_ip = Some(ip.to_string());
        self
    }

    pub fn request_id(mut self, id: &str) -> Self {
        self.request_id = Some(id.to_string());
        self
    }

    pub fn param(mut self, key: &str, value: &str) -> Self {
        self.params.push((key.to_string(), value.to_string()));
        self
    }
}

/// One formatted log line and its level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLine {
    pub level: LogLevel,
    pub line: String,
}

/// Lograge formatter configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lograge {
    pub filter_params: Vec<String>,
    pub custom_fields: Vec<(String, String)>,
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
    pub fn new() -> Self {
        Self::default()
    }

    pub fn filter_param(mut self, key: &str) -> Self {
        self.filter_params.push(key.to_string());
        self
    }

    pub fn custom_field(mut self, key: &str, value: &str) -> Self {
        self.custom_fields
            .push((key.to_string(), value.to_string()));
        self
    }

    pub fn include_base(mut self, include: bool) -> Self {
        self.include_base = include;
        self
    }

    pub fn level_for(status: u16) -> LogLevel {
        match status {
            500..=599 => LogLevel::Error,
            400..=499 => LogLevel::Warn,
            _ => LogLevel::Info,
        }
    }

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
            .any(|ch| ch.is_whitespace() || matches!(ch, '"' | '=' | '\\'));
    if !needs_quotes {
        return value.to_string();
    }
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}
