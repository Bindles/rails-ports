#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Activity feed records shaped like the public_activity gem.
//!
//! ```
//! use public_activity::{Activity, Feed};
//!
//! let mut feed = Feed::new();
//! feed.record(
//!     Activity::new("post.created", 1_000)
//!         .owner("ada")
//!         .trackable("post:1")
//!         .parameter("title", "Hello"),
//! );
//! assert_eq!(feed.by_owner("ada").len(), 1);
//! assert_eq!(feed.by_trackable("post:1")[0].parameter_value("title"), Some("Hello"));
//! ```

/// One activity record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    /// Feed-assigned identifier, set by [`Feed::record`].
    pub id: Option<u64>,
    /// Activity key such as `post.created`.
    pub key: String,
    /// Optional owner identifier.
    pub owner: Option<String>,
    /// Optional recipient identifier.
    pub recipient: Option<String>,
    /// Optional trackable identifier.
    pub trackable: Option<String>,
    /// Parameters stored as ordered key/value pairs.
    pub parameters: Vec<(String, String)>,
    /// Opaque timestamp chosen by the caller.
    pub created_at: u64,
}

impl Activity {
    /// Create an activity with no owner, recipient, trackable or parameters.
    pub fn new(key: impl Into<String>, created_at: u64) -> Self {
        Self {
            id: None,
            key: key.into(),
            owner: None,
            recipient: None,
            trackable: None,
            parameters: Vec::new(),
            created_at,
        }
    }

    /// Set the owner identifier.
    pub fn owner(mut self, owner: impl Into<String>) -> Self {
        self.owner = Some(owner.into());
        self
    }

    /// Set the recipient identifier.
    pub fn recipient(mut self, recipient: impl Into<String>) -> Self {
        self.recipient = Some(recipient.into());
        self
    }

    /// Set the trackable identifier.
    pub fn trackable(mut self, trackable: impl Into<String>) -> Self {
        self.trackable = Some(trackable.into());
        self
    }

    /// Add a parameter pair. Repeated keys are kept in insertion order.
    pub fn parameter(mut self, key: &str, value: &str) -> Self {
        self.parameters.push((key.to_string(), value.to_string()));
        self
    }

    /// Return the first value stored for a parameter key.
    pub fn parameter_value(&self, key: &str) -> Option<&str> {
        self.parameters
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }
}

/// In-memory ordered activity feed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Feed {
    activities: Vec<Activity>,
    next_id: u64,
}

impl Feed {
    /// Create an empty feed.
    pub fn new() -> Self {
        Self::default()
    }

    /// Return the number of recorded activities.
    pub fn len(&self) -> usize {
        self.activities.len()
    }

    /// Return true when no activity has been recorded.
    pub fn is_empty(&self) -> bool {
        self.activities.is_empty()
    }

    /// Append an activity and assign its id. Returns the new id.
    ///
    /// Any id already set on `activity` is replaced by the feed-assigned id.
    pub fn record(&mut self, mut activity: Activity) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        activity.id = Some(id);
        self.activities.push(activity);
        id
    }

    /// Return all activities in insertion order.
    pub fn all(&self) -> &[Activity] {
        &self.activities
    }

    /// Return activities for one owner in insertion order.
    pub fn by_owner(&self, owner: &str) -> Vec<&Activity> {
        self.filter(|activity| activity.owner.as_deref() == Some(owner))
    }

    /// Return activities for one recipient in insertion order.
    pub fn by_recipient(&self, recipient: &str) -> Vec<&Activity> {
        self.filter(|activity| activity.recipient.as_deref() == Some(recipient))
    }

    /// Return activities for one trackable in insertion order.
    pub fn by_trackable(&self, trackable: &str) -> Vec<&Activity> {
        self.filter(|activity| activity.trackable.as_deref() == Some(trackable))
    }

    /// Return activities for one key in insertion order.
    pub fn by_key(&self, key: &str) -> Vec<&Activity> {
        self.filter(|activity| activity.key == key)
    }

    /// Return activities matching both an owner and a trackable.
    pub fn for_owner_and_trackable(&self, owner: &str, trackable: &str) -> Vec<&Activity> {
        self.filter(|activity| {
            activity.owner.as_deref() == Some(owner)
                && activity.trackable.as_deref() == Some(trackable)
        })
    }

    fn filter<F: Fn(&Activity) -> bool>(&self, predicate: F) -> Vec<&Activity> {
        self.activities
            .iter()
            .filter(|activity| predicate(activity))
            .collect()
    }
}
