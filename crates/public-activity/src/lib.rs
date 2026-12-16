#![forbid(unsafe_code)]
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
    pub id: Option<u64>,
    pub key: String,
    pub owner: Option<String>,
    pub recipient: Option<String>,
    pub trackable: Option<String>,
    pub parameters: Vec<(String, String)>,
    pub created_at: u64,
}

impl Activity {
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

    pub fn owner(mut self, owner: impl Into<String>) -> Self {
        self.owner = Some(owner.into());
        self
    }

    pub fn recipient(mut self, recipient: impl Into<String>) -> Self {
        self.recipient = Some(recipient.into());
        self
    }

    pub fn trackable(mut self, trackable: impl Into<String>) -> Self {
        self.trackable = Some(trackable.into());
        self
    }

    pub fn parameter(mut self, key: &str, value: &str) -> Self {
        self.parameters.push((key.to_string(), value.to_string()));
        self
    }

    pub fn parameter_value(&self, key: &str) -> Option<&str> {
        self.parameters
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }
}

/// In-memory ordered activity feed.
#[derive(Debug, Default)]
pub struct Feed {
    activities: Vec<Activity>,
    next_id: u64,
}

impl Feed {
    pub fn new() -> Self {
        Self::default()
    }

    /// Append an activity and assign its id. Returns the new id.
    pub fn record(&mut self, mut activity: Activity) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        activity.id = Some(id);
        self.activities.push(activity);
        id
    }

    pub fn all(&self) -> &[Activity] {
        &self.activities
    }

    pub fn by_owner(&self, owner: &str) -> Vec<&Activity> {
        self.filter(|activity| activity.owner.as_deref() == Some(owner))
    }

    pub fn by_recipient(&self, recipient: &str) -> Vec<&Activity> {
        self.filter(|activity| activity.recipient.as_deref() == Some(recipient))
    }

    pub fn by_trackable(&self, trackable: &str) -> Vec<&Activity> {
        self.filter(|activity| activity.trackable.as_deref() == Some(trackable))
    }

    pub fn by_key(&self, key: &str) -> Vec<&Activity> {
        self.filter(|activity| activity.key == key)
    }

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
