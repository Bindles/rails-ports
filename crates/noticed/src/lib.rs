#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Notification delivery pipeline shaped like the noticed gem.
//!
//! ```
//! use noticed::{Channel, Notifier};
//! use std::collections::HashMap;
//!
//! let mut notifier = Notifier::new();
//! let mut params = HashMap::new();
//! params.insert("post".to_string(), "1".to_string());
//! let id = notifier
//!     .notify(
//!         "ada",
//!         "post.liked",
//!         params,
//!         &[Channel::InApp, Channel::Email("ada@example.test".to_string())],
//!     )
//!     .unwrap();
//! assert_eq!(notifier.unread_count("ada"), 1);
//! assert_eq!(notifier.emails().len(), 1);
//! assert!(notifier.mark_read(id, 500));
//! assert_eq!(notifier.unread_count("ada"), 0);
//! ```
use std::collections::HashMap;

/// One stored in-app notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notification {
    /// Stable notification identifier assigned by the notifier.
    pub id: u64,
    /// Recipient key the notification was sent to.
    pub recipient: String,
    /// Notification kind label such as a dotted event name.
    pub kind: String,
    /// Arbitrary delivery parameters supplied with the notification.
    pub params: HashMap<String, String>,
    /// Time the notification was read, or `None` while unread.
    pub read_at: Option<u64>,
    /// Optional grouping key copied from the `grouping` parameter.
    pub grouping: Option<String>,
}

/// A delivery channel for a notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Channel {
    /// Record the notification in the in-app store only.
    InApp,
    /// Queue an email delivery to the given address.
    Email(String),
}

/// Errors returned while creating a notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoticeError {
    /// Recipient was empty or whitespace only.
    UnknownRecipient,
    /// Notification kind was empty or whitespace only.
    EmptyKind,
    /// No delivery channels were supplied.
    NoChannels,
    /// Email address does not have the required `local@domain.tld` shape.
    InvalidEmail(String),
}

impl std::fmt::Display for NoticeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownRecipient => f.write_str("recipient is empty"),
            Self::EmptyKind => f.write_str("notification kind is empty"),
            Self::NoChannels => f.write_str("at least one channel is required"),
            Self::InvalidEmail(address) => write!(f, "invalid email address: {address}"),
        }
    }
}

impl std::error::Error for NoticeError {}

/// In-memory notification store and delivery log.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Notifier {
    next_id: u64,
    notifications: Vec<Notification>,
    deliveries: Vec<(u64, Channel)>,
    emails: Vec<(String, String)>,
}

impl Notifier {
    /// Create an empty in-memory notifier.
    pub fn new() -> Self {
        Self::default()
    }

    /// Validate channels, store the notification and record each delivery.
    pub fn notify(
        &mut self,
        recipient: &str,
        kind: &str,
        params: HashMap<String, String>,
        channels: &[Channel],
    ) -> Result<u64, NoticeError> {
        if recipient.trim().is_empty() {
            return Err(NoticeError::UnknownRecipient);
        }
        if kind.trim().is_empty() {
            return Err(NoticeError::EmptyKind);
        }
        if channels.is_empty() {
            return Err(NoticeError::NoChannels);
        }
        for channel in channels {
            if let Channel::Email(address) = channel {
                if !is_email(address) {
                    return Err(NoticeError::InvalidEmail(address.clone()));
                }
            }
        }
        self.next_id += 1;
        let id = self.next_id;
        for channel in channels {
            if let Channel::Email(address) = channel {
                let body = format!("{kind} notification for {recipient}");
                self.emails.push((address.clone(), body));
            }
            self.deliveries.push((id, channel.clone()));
        }
        let grouping = params.get("grouping").cloned();
        self.notifications.push(Notification {
            id,
            recipient: recipient.to_string(),
            kind: kind.to_string(),
            params,
            read_at: None,
            grouping,
        });
        Ok(id)
    }

    /// Return all notifications for `recipient` in creation order.
    pub fn notifications(&self, recipient: &str) -> Vec<&Notification> {
        self.notifications
            .iter()
            .filter(|item| item.recipient == recipient)
            .collect()
    }

    /// Count unread notifications for `recipient`.
    pub fn unread_count(&self, recipient: &str) -> usize {
        self.notifications
            .iter()
            .filter(|item| item.recipient == recipient && item.read_at.is_none())
            .count()
    }

    /// Mark one notification read. Returns `true` only when it was unread.
    pub fn mark_read(&mut self, id: u64, at: u64) -> bool {
        if let Some(item) = self.notifications.iter_mut().find(|item| item.id == id) {
            if item.read_at.is_none() {
                item.read_at = Some(at);
                return true;
            }
        }
        false
    }

    /// Return notifications for `recipient` whose grouping key equals `grouping`.
    pub fn grouped(&self, recipient: &str, grouping: &str) -> Vec<&Notification> {
        self.notifications
            .iter()
            .filter(|item| {
                item.recipient == recipient && item.grouping.as_deref() == Some(grouping)
            })
            .collect()
    }

    /// Return the channels recorded for notification `id` in delivery order.
    pub fn deliveries(&self, id: u64) -> Vec<&Channel> {
        self.deliveries
            .iter()
            .filter(|(delivery_id, _)| *delivery_id == id)
            .map(|(_, channel)| channel)
            .collect()
    }

    /// Email deliveries as `(address, body)`, in send order.
    pub fn emails(&self) -> &[(String, String)] {
        &self.emails
    }
}

fn is_email(address: &str) -> bool {
    if address.chars().any(char::is_whitespace) {
        return false;
    }
    let mut parts = address.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && domain.split('.').all(|label| !label.is_empty())
}
