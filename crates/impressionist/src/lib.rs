#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Impression tracking shaped like the impressionist gem.
//!
//! ```
//! use impressionist::Tracker;
//!
//! let mut tracker = Tracker::new();
//! tracker.record("post:1", Some("ada"), Some("127.0.0.1"), None, 100);
//! tracker.record("post:1", Some("ada"), Some("127.0.0.1"), None, 200);
//! tracker.record("post:1", Some("grace"), Some("10.0.0.1"), None, 300);
//! assert_eq!(tracker.count("post:1"), 3);
//! assert_eq!(tracker.unique_count("post:1"), 2);
//! ```
use std::collections::HashSet;

/// One viewed impression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Impression {
    /// Identifier of the viewed record, compared exactly.
    pub impressionable: String,
    /// Optional user identifier for the viewer.
    pub user: Option<String>,
    /// Optional IP address of the viewer.
    pub ip: Option<String>,
    /// Optional request hash used when no user or IP is available.
    pub request_hash: Option<String>,
    /// Opaque timestamp chosen by the caller.
    pub created_at: u64,
}

/// In-memory impression tracker.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tracker {
    impressions: Vec<Impression>,
}

impl Tracker {
    /// Create an empty tracker.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record one view. Identity fields are optional.
    pub fn record(
        &mut self,
        impressionable: &str,
        user: Option<&str>,
        ip: Option<&str>,
        request_hash: Option<&str>,
        at: u64,
    ) {
        self.impressions.push(Impression {
            impressionable: impressionable.to_string(),
            user: user.map(str::to_string),
            ip: ip.map(str::to_string),
            request_hash: request_hash.map(str::to_string),
            created_at: at,
        });
    }

    /// Total views for one record.
    pub fn count(&self, impressionable: &str) -> usize {
        self.impressions
            .iter()
            .filter(|item| item.impressionable == impressionable)
            .count()
    }

    /// Unique views: user when present, else IP, else request hash, else each view.
    ///
    /// Identity kinds are separate namespaces: a user named `1.1.1.1` and an
    /// anonymous view from IP `1.1.1.1` count as two unique views.
    pub fn unique_count(&self, impressionable: &str) -> usize {
        let mut seen: HashSet<(u8, &str)> = HashSet::new();
        let mut anonymous = 0usize;
        for item in self
            .impressions
            .iter()
            .filter(|item| item.impressionable == impressionable)
        {
            if let Some(user) = item.user.as_deref() {
                seen.insert((0, user));
            } else if let Some(ip) = item.ip.as_deref() {
                seen.insert((1, ip));
            } else if let Some(hash) = item.request_hash.as_deref() {
                seen.insert((2, hash));
            } else {
                anonymous += 1;
            }
        }
        seen.len() + anonymous
    }

    /// Count views of one record by a specific user.
    pub fn count_by_user(&self, impressionable: &str, user: &str) -> usize {
        self.impressions
            .iter()
            .filter(|item| {
                item.impressionable == impressionable && item.user.as_deref() == Some(user)
            })
            .count()
    }

    /// Check whether a known user or IP has seen the record.
    ///
    /// When `user` is `Some`, only user IDs are checked and `ip` is ignored.
    /// When `user` is `None` and `ip` is `Some`, only IP addresses are checked.
    /// With both arguments `None`, this always returns `false`.
    pub fn has_seen(&self, impressionable: &str, user: Option<&str>, ip: Option<&str>) -> bool {
        if let Some(user) = user {
            self.impressions.iter().any(|item| {
                item.impressionable == impressionable && item.user.as_deref() == Some(user)
            })
        } else if let Some(ip) = ip {
            self.impressions
                .iter()
                .any(|item| item.impressionable == impressionable && item.ip.as_deref() == Some(ip))
        } else {
            false
        }
    }

    /// Return all impressions for one record in insertion order.
    pub fn impressions(&self, impressionable: &str) -> Vec<&Impression> {
        self.impressions
            .iter()
            .filter(|item| item.impressionable == impressionable)
            .collect()
    }

    /// Remove all impressions for one record. Returns the number removed.
    pub fn reset(&mut self, impressionable: &str) -> usize {
        let before = self.impressions.len();
        self.impressions
            .retain(|item| item.impressionable != impressionable);
        before.saturating_sub(self.impressions.len())
    }
}
