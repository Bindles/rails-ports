#![forbid(unsafe_code)]
//! HTTP record and replay shaped like the vcr gem.
//!
//! ```
//! use vcr::{Cassette, Matcher, RecordMode, Recorder, Request, Response};
//!
//! let request = Request::new("GET", "https://example.test/posts");
//! let response = Response::new(200, "[]");
//! let mut recorder = Recorder::new(
//!     Cassette::new("posts"),
//!     RecordMode::Once,
//!     vec![Matcher::Method, Matcher::Uri],
//! );
//! recorder.record(&request, &response).unwrap();
//! assert_eq!(recorder.play(&request).unwrap().body, "[]");
//! assert!(recorder.play(&request).is_err());
//! ```
use std::collections::HashMap;

/// A recorded HTTP request.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Request {
    pub method: String,
    pub uri: String,
    pub body: Option<String>,
    pub headers: HashMap<String, String>,
}

impl Request {
    pub fn new(method: &str, uri: &str) -> Self {
        Self {
            method: method.to_string(),
            uri: uri.to_string(),
            body: None,
            headers: HashMap::new(),
        }
    }

    pub fn body(mut self, body: &str) -> Self {
        self.body = Some(body.to_string());
        self
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.insert(name.to_string(), value.to_string());
        self
    }
}

/// A recorded HTTP response.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Response {
    pub status: u16,
    pub body: String,
    pub headers: HashMap<String, String>,
}

impl Response {
    pub fn new(status: u16, body: &str) -> Self {
        Self {
            status,
            body: body.to_string(),
            headers: HashMap::new(),
        }
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.insert(name.to_string(), value.to_string());
        self
    }
}

/// Request fields compared during replay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Matcher {
    Method,
    Uri,
    Body,
    Headers,
}

/// How a recorder may add new interactions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordMode {
    Once,
    NewEpisodes,
    None,
    All,
}

/// One request and its response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interaction {
    pub request: Request,
    pub response: Response,
}

/// A named list of interactions.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Cassette {
    pub name: String,
    pub interactions: Vec<Interaction>,
}

impl Cassette {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            interactions: Vec::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.interactions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.interactions.is_empty()
    }
}

/// Errors returned by replay and recording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VcrError {
    NoMatch { method: String, uri: String },
    Exhausted,
    RecordingDisabled,
    AlreadyRecorded,
}

impl std::fmt::Display for VcrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoMatch { method, uri } => write!(f, "no interaction matches {method} {uri}"),
            Self::Exhausted => f.write_str("all matching interactions are used"),
            Self::RecordingDisabled => f.write_str("recording is disabled"),
            Self::AlreadyRecorded => f.write_str("cassette already has an interaction"),
        }
    }
}

impl std::error::Error for VcrError {}

/// Compare two requests with the chosen matchers. An empty matcher list matches all.
pub fn matches(left: &Request, right: &Request, matchers: &[Matcher]) -> bool {
    matchers.iter().all(|matcher| match matcher {
        Matcher::Method => left.method.eq_ignore_ascii_case(&right.method),
        Matcher::Uri => left.uri == right.uri,
        Matcher::Body => left.body == right.body,
        Matcher::Headers => left.headers == right.headers,
    })
}

/// Records new interactions and replays each stored interaction once.
#[derive(Debug, Clone)]
pub struct Recorder {
    cassette: Cassette,
    mode: RecordMode,
    matchers: Vec<Matcher>,
    filters: Vec<String>,
    used: Vec<bool>,
    recorded_any: bool,
}

impl Recorder {
    /// Create a recorder. An empty matcher list uses `Method` and `Uri`.
    pub fn new(cassette: Cassette, mode: RecordMode, matchers: Vec<Matcher>) -> Self {
        let matchers = if matchers.is_empty() {
            vec![Matcher::Method, Matcher::Uri]
        } else {
            matchers
        };
        let used = vec![false; cassette.interactions.len()];
        let recorded_any = !cassette.interactions.is_empty();
        Self {
            cassette,
            mode,
            matchers,
            filters: Vec::new(),
            used,
            recorded_any,
        }
    }

    /// Redact a header name (case-insensitive) in stored requests and responses.
    pub fn filter_header(mut self, name: &str) -> Self {
        self.filters.push(name.to_string());
        self
    }

    pub fn cassette(&self) -> &Cassette {
        &self.cassette
    }

    pub fn remaining(&self) -> usize {
        self.used.iter().filter(|used| !**used).count()
    }

    /// Replay the first unused matching interaction and mark it used.
    pub fn play(&mut self, request: &Request) -> Result<Response, VcrError> {
        let mut matching_request = request.clone();
        matching_request
            .headers
            .retain(|name, _| !self.is_filtered(name));
        let mut matched_used = false;
        for (index, interaction) in self.cassette.interactions.iter().enumerate() {
            if !matches(&interaction.request, &matching_request, &self.matchers) {
                continue;
            }
            let used = self.used.get(index).copied().unwrap_or(false);
            if !used {
                if let Some(flag) = self.used.get_mut(index) {
                    *flag = true;
                }
                return Ok(interaction.response.clone());
            }
            matched_used = true;
        }
        if matched_used {
            Err(VcrError::Exhausted)
        } else {
            Err(VcrError::NoMatch {
                method: request.method.clone(),
                uri: request.uri.clone(),
            })
        }
    }

    /// Store one interaction. Header filters are applied before storage.
    pub fn record(&mut self, request: &Request, response: &Response) -> Result<(), VcrError> {
        match self.mode {
            RecordMode::None => return Err(VcrError::RecordingDisabled),
            RecordMode::Once if self.recorded_any || !self.cassette.interactions.is_empty() => {
                return Err(VcrError::AlreadyRecorded);
            }
            RecordMode::All => {
                self.cassette.interactions.clear();
                self.used.clear();
            }
            _ => {}
        }
        let mut stored_request = request.clone();
        let mut stored_response = response.clone();
        stored_request
            .headers
            .retain(|name, _| !self.is_filtered(name));
        stored_response
            .headers
            .retain(|name, _| !self.is_filtered(name));
        self.cassette.interactions.push(Interaction {
            request: stored_request,
            response: stored_response,
        });
        self.used.push(false);
        self.recorded_any = true;
        Ok(())
    }

    fn is_filtered(&self, name: &str) -> bool {
        self.filters
            .iter()
            .any(|filter| filter.eq_ignore_ascii_case(name))
    }
}
