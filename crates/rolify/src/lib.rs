#![forbid(unsafe_code)]
//! Global and resource-scoped role assignments shaped like the
//! [`rolify`](https://github.com/RolifyCommunity/rolify) gem.
//!
//! [`RoleStore`] keeps an in-memory set of `(subject, role, optional resource)`
//! assignments. Subjects are strings such as user ids; resources are typed
//! `(class, id)` pairs such as `("Article", "42")`. Role names are trimmed,
//! lowercased and limited to ASCII letters, digits, `_` and `-`.
//!
//! ```
//! use rolify::{Resource, RoleStore};
//!
//! let mut store = RoleStore::new();
//! store.grant("alice", "Admin").unwrap();
//! let article = Resource::new("Article", "42").unwrap();
//! store.grant_on("alice", "editor", &article).unwrap();
//!
//! assert!(store.has_role("alice", "admin"));
//! assert!(store.has_role_on("alice", "editor", &article));
//! assert_eq!(store.roles("alice"), vec!["admin"]);
//! assert_eq!(store.subjects_with_role("admin"), vec!["alice"]);
//! ```
//!
//! # Limits
//!
//! - The store is in memory. There is no database adapter, ActiveRecord model,
//!   migration or Rails controller helper.
//! - Role names are a single flat namespace per subject and resource. Rolify's
//!   polymorphic `Role` records and custom STI role classes are not modelled.
//! - Global roles and resource-scoped roles are separate assignments:
//!   `has_role` checks global roles and `has_role_on` checks only the exact
//!   resource. Use `has_role_anywhere` when either kind should match.
//! - Subjects and resources are strings. Callers choose how to identify a
//!   user, record or tenant.

use std::collections::{BTreeSet, HashSet};
use std::fmt;

/// A resource a role can be scoped to, identified by class and id.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Resource {
    /// Resource class name, for example `Article` or `Project`.
    pub class: String,
    /// Resource identifier, for example `42` or a UUID string.
    pub id: String,
}

impl Resource {
    /// Build a resource from a class and an id.
    ///
    /// Both parts are trimmed and must be non-empty.
    ///
    /// ```
    /// use rolify::{Resource, RoleError};
    ///
    /// let article = Resource::new(" Article ", " 42 ").unwrap();
    /// assert_eq!(article.class, "Article");
    /// assert_eq!(article.id, "42");
    /// assert_eq!(Resource::new("", "1"), Err(RoleError::EmptyResource));
    /// ```
    pub fn new(class: impl AsRef<str>, id: impl AsRef<str>) -> Result<Self, RoleError> {
        let class = class.as_ref().trim();
        let id = id.as_ref().trim();
        if class.is_empty() || id.is_empty() {
            return Err(RoleError::EmptyResource);
        }
        if class.chars().count() > 200 || id.chars().count() > 300 {
            return Err(RoleError::InvalidResource(format!("{class}#{id}")));
        }
        Ok(Self {
            class: class.to_string(),
            id: id.to_string(),
        })
    }
}

/// Errors returned by role-name, subject and resource validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoleError {
    /// The subject was empty after trimming.
    EmptySubject,
    /// The subject was longer than 200 characters.
    InvalidSubject(String),
    /// The role name was empty after trimming.
    EmptyRole,
    /// The role name has characters outside ASCII letters, digits, `_` and `-`,
    /// or is longer than 100 characters.
    InvalidRole(String),
    /// The resource class or id was empty after trimming.
    EmptyResource,
    /// The resource class or id was too long.
    InvalidResource(String),
}

impl fmt::Display for RoleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptySubject => write!(f, "subject must not be empty"),
            Self::InvalidSubject(subject) => write!(f, "invalid subject `{subject}`"),
            Self::EmptyRole => write!(f, "role name must not be empty"),
            Self::InvalidRole(role) => write!(f, "invalid role name `{role}`"),
            Self::EmptyResource => write!(f, "resource class and id must not be empty"),
            Self::InvalidResource(resource) => write!(f, "invalid resource `{resource}`"),
        }
    }
}

impl std::error::Error for RoleError {}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Assignment {
    subject: String,
    role: String,
    resource: Option<Resource>,
}

/// In-memory store of global and resource-scoped role assignments.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoleStore {
    assignments: BTreeSet<Assignment>,
}

impl RoleStore {
    /// Create an empty role store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Give `subject` a global role. Returns `true` if it was added, or `false`
    /// if the same global assignment already existed.
    pub fn grant(&mut self, subject: &str, role: &str) -> Result<bool, RoleError> {
        let subject = normalize_subject(subject)?;
        let role = normalize_role(role)?;
        Ok(self.assignments.insert(Assignment {
            subject,
            role,
            resource: None,
        }))
    }

    /// Give `subject` a role on one resource. Returns `true` if it was added.
    pub fn grant_on(
        &mut self,
        subject: &str,
        role: &str,
        resource: &Resource,
    ) -> Result<bool, RoleError> {
        let subject = normalize_subject(subject)?;
        let role = normalize_role(role)?;
        Ok(self.assignments.insert(Assignment {
            subject,
            role,
            resource: Some(resource.clone()),
        }))
    }

    /// Remove a global role. Returns `true` if an assignment was removed.
    pub fn revoke(&mut self, subject: &str, role: &str) -> Result<bool, RoleError> {
        let subject = normalize_subject(subject)?;
        let role = normalize_role(role)?;
        Ok(self.assignments.remove(&Assignment {
            subject,
            role,
            resource: None,
        }))
    }

    /// Remove a role from one resource. Returns `true` if it was removed.
    pub fn revoke_on(
        &mut self,
        subject: &str,
        role: &str,
        resource: &Resource,
    ) -> Result<bool, RoleError> {
        let subject = normalize_subject(subject)?;
        let role = normalize_role(role)?;
        Ok(self.assignments.remove(&Assignment {
            subject,
            role,
            resource: Some(resource.clone()),
        }))
    }

    /// Remove every global and scoped role from `subject`.
    ///
    /// Returns the number of assignments that were removed.
    pub fn revoke_all(&mut self, subject: &str) -> Result<usize, RoleError> {
        let subject = normalize_subject(subject)?;
        let before = self.assignments.len();
        self.assignments.retain(|item| item.subject != subject);
        Ok(before - self.assignments.len())
    }

    /// Remove every assignment from the store.
    pub fn clear(&mut self) {
        self.assignments.clear();
    }

    /// Number of assignments in the store.
    pub fn len(&self) -> usize {
        self.assignments.len()
    }

    /// True when the store has no assignments.
    pub fn is_empty(&self) -> bool {
        self.assignments.is_empty()
    }

    /// Sorted global roles for `subject`.
    pub fn roles(&self, subject: &str) -> Vec<String> {
        let Some(subject) = lookup_subject(subject) else {
            return Vec::new();
        };
        unique_sorted(
            self.assignments
                .iter()
                .filter(|item| item.subject == subject && item.resource.is_none())
                .map(|item| item.role.clone()),
        )
    }

    /// Sorted roles for `subject` on exactly one resource.
    pub fn scoped_roles(&self, subject: &str, resource: &Resource) -> Vec<String> {
        let Some(subject) = lookup_subject(subject) else {
            return Vec::new();
        };
        unique_sorted(
            self.assignments
                .iter()
                .filter(|item| item.subject == subject && item.resource.as_ref() == Some(resource))
                .map(|item| item.role.clone()),
        )
    }

    /// Sorted union of global and scoped roles for `subject`.
    pub fn all_roles(&self, subject: &str) -> Vec<String> {
        let Some(subject) = lookup_subject(subject) else {
            return Vec::new();
        };
        unique_sorted(
            self.assignments
                .iter()
                .filter(|item| item.subject == subject)
                .map(|item| item.role.clone()),
        )
    }

    /// True when `subject` has the global role `role`.
    pub fn has_role(&self, subject: &str, role: &str) -> bool {
        let (Some(subject), Some(role)) = (lookup_subject(subject), lookup_role(role)) else {
            return false;
        };
        self.assignments.contains(&Assignment {
            subject,
            role,
            resource: None,
        })
    }

    /// True when `subject` has `role` on exactly `resource`.
    pub fn has_role_on(&self, subject: &str, role: &str, resource: &Resource) -> bool {
        let (Some(subject), Some(role)) = (lookup_subject(subject), lookup_role(role)) else {
            return false;
        };
        self.assignments.contains(&Assignment {
            subject,
            role,
            resource: Some(resource.clone()),
        })
    }

    /// True when `subject` has `role` globally or on any resource.
    pub fn has_role_anywhere(&self, subject: &str, role: &str) -> bool {
        let (Some(subject), Some(role)) = (lookup_subject(subject), lookup_role(role)) else {
            return false;
        };
        self.assignments
            .iter()
            .any(|item| item.subject == subject && item.role == role)
    }

    /// Sorted subjects that hold `role` globally.
    pub fn subjects_with_role(&self, role: &str) -> Vec<String> {
        let Some(role) = lookup_role(role) else {
            return Vec::new();
        };
        unique_sorted(
            self.assignments
                .iter()
                .filter(|item| item.role == role && item.resource.is_none())
                .map(|item| item.subject.clone()),
        )
    }

    /// Sorted subjects that hold `role` on exactly `resource`.
    pub fn subjects_with_role_on(&self, role: &str, resource: &Resource) -> Vec<String> {
        let Some(role) = lookup_role(role) else {
            return Vec::new();
        };
        unique_sorted(
            self.assignments
                .iter()
                .filter(|item| item.role == role && item.resource.as_ref() == Some(resource))
                .map(|item| item.subject.clone()),
        )
    }

    /// Sorted resources where `subject` holds `role`.
    pub fn resources_for(&self, subject: &str, role: &str) -> Vec<Resource> {
        let (Some(subject), Some(role)) = (lookup_subject(subject), lookup_role(role)) else {
            return Vec::new();
        };
        self.assignments
            .iter()
            .filter(|item| item.subject == subject && item.role == role)
            .filter_map(|item| item.resource.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    /// Sorted resources where at least one subject holds `role`.
    pub fn resources_with_role(&self, role: &str) -> Vec<Resource> {
        let Some(role) = lookup_role(role) else {
            return Vec::new();
        };
        self.assignments
            .iter()
            .filter(|item| item.role == role)
            .filter_map(|item| item.resource.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
}

fn normalize_subject(raw: &str) -> Result<String, RoleError> {
    let subject = raw.trim();
    if subject.is_empty() {
        return Err(RoleError::EmptySubject);
    }
    if subject.chars().count() > 200 {
        return Err(RoleError::InvalidSubject(subject.to_string()));
    }
    Ok(subject.to_string())
}

fn normalize_role(raw: &str) -> Result<String, RoleError> {
    let role = raw.trim();
    if role.is_empty() {
        return Err(RoleError::EmptyRole);
    }
    let normalized = role.to_ascii_lowercase();
    if normalized.len() > 100
        || !normalized
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
    {
        return Err(RoleError::InvalidRole(role.to_string()));
    }
    Ok(normalized)
}

fn lookup_subject(raw: &str) -> Option<String> {
    normalize_subject(raw).ok()
}

fn lookup_role(raw: &str) -> Option<String> {
    normalize_role(raw).ok()
}

fn unique_sorted<I: IntoIterator<Item = String>>(items: I) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out: Vec<String> = items
        .into_iter()
        .filter(|item| seen.insert(item.clone()))
        .collect();
    out.sort();
    out
}
