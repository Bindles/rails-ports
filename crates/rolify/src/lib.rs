#![forbid(unsafe_code)]
#![warn(missing_docs)]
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
//! - Assignments are stored in sorted maps and sets. Queries return sorted,
//!   deduplicated results and read-only lookups borrow normalized keys where
//!   possible instead of cloning resources.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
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

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct RoleScope {
    global: bool,
    resources: BTreeSet<Resource>,
}

impl RoleScope {
    fn is_empty(&self) -> bool {
        !self.global && self.resources.is_empty()
    }

    fn len(&self) -> usize {
        usize::from(self.global) + self.resources.len()
    }
}

/// In-memory store of global and resource-scoped role assignments.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoleStore {
    // subject -> role -> global flag and sorted resource set
    assignments: BTreeMap<String, BTreeMap<String, RoleScope>>,
    count: usize,
}

impl RoleStore {
    /// Create an empty role store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Give `subject` a global role. Returns `true` if it was added, or `false`
    /// if the same global assignment already existed.
    pub fn grant(&mut self, subject: &str, role: &str) -> Result<bool, RoleError> {
        let subject = validate_subject(subject)?;
        let role = normalize_role(role)?;
        let roles = self.assignments.entry(subject.to_string()).or_default();
        let scope = roles.entry(role.into_owned()).or_default();
        let added = !scope.global;
        scope.global = true;
        if added {
            self.count += 1;
        }
        Ok(added)
    }

    /// Give `subject` a role on one resource. Returns `true` if it was added.
    pub fn grant_on(
        &mut self,
        subject: &str,
        role: &str,
        resource: &Resource,
    ) -> Result<bool, RoleError> {
        let subject = validate_subject(subject)?;
        let role = normalize_role(role)?;
        let roles = self.assignments.entry(subject.to_string()).or_default();
        let scope = roles.entry(role.into_owned()).or_default();
        let added = if scope.resources.contains(resource) {
            false
        } else {
            scope.resources.insert(resource.clone());
            true
        };
        if added {
            self.count += 1;
        }
        Ok(added)
    }

    /// Remove a global role. Returns `true` if an assignment was removed.
    pub fn revoke(&mut self, subject: &str, role: &str) -> Result<bool, RoleError> {
        let subject = validate_subject(subject)?;
        let role = normalize_role(role)?;
        Ok(self.remove_assignment(subject, role.as_ref(), None))
    }

    /// Remove a role from one resource. Returns `true` if it was removed.
    pub fn revoke_on(
        &mut self,
        subject: &str,
        role: &str,
        resource: &Resource,
    ) -> Result<bool, RoleError> {
        let subject = validate_subject(subject)?;
        let role = normalize_role(role)?;
        Ok(self.remove_assignment(subject, role.as_ref(), Some(resource)))
    }

    fn remove_assignment(
        &mut self,
        subject: &str,
        role: &str,
        resource: Option<&Resource>,
    ) -> bool {
        let Some(roles) = self.assignments.get_mut(subject) else {
            return false;
        };
        let Some(scope) = roles.get_mut(role) else {
            return false;
        };
        let removed = if let Some(resource) = resource {
            scope.resources.remove(resource)
        } else {
            let removed = scope.global;
            scope.global = false;
            removed
        };
        if !removed {
            return false;
        }
        self.count -= 1;
        if scope.is_empty() {
            roles.remove(role);
            if roles.is_empty() {
                self.assignments.remove(subject);
            }
        }
        true
    }

    /// Remove every global and scoped role from `subject`.
    ///
    /// Returns the number of assignments that were removed.
    pub fn revoke_all(&mut self, subject: &str) -> Result<usize, RoleError> {
        let subject = validate_subject(subject)?;
        let Some(roles) = self.assignments.remove(subject) else {
            return Ok(0);
        };
        let removed: usize = roles.values().map(RoleScope::len).sum();
        self.count -= removed;
        Ok(removed)
    }

    /// Remove every assignment from the store.
    pub fn clear(&mut self) {
        self.assignments.clear();
        self.count = 0;
    }

    /// Number of assignments in the store.
    pub fn len(&self) -> usize {
        self.count
    }

    /// True when the store has no assignments.
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Sorted global roles for `subject`.
    pub fn roles(&self, subject: &str) -> Vec<String> {
        let Ok(subject) = validate_subject(subject) else {
            return Vec::new();
        };
        let Some(roles) = self.assignments.get(subject) else {
            return Vec::new();
        };
        roles
            .iter()
            .filter(|(_, scope)| scope.global)
            .map(|(role, _)| role.clone())
            .collect()
    }

    /// Sorted roles for `subject` on exactly one resource.
    pub fn scoped_roles(&self, subject: &str, resource: &Resource) -> Vec<String> {
        let Ok(subject) = validate_subject(subject) else {
            return Vec::new();
        };
        let Some(roles) = self.assignments.get(subject) else {
            return Vec::new();
        };
        roles
            .iter()
            .filter(|(_, scope)| scope.resources.contains(resource))
            .map(|(role, _)| role.clone())
            .collect()
    }

    /// Sorted union of global and scoped roles for `subject`.
    pub fn all_roles(&self, subject: &str) -> Vec<String> {
        let Ok(subject) = validate_subject(subject) else {
            return Vec::new();
        };
        let Some(roles) = self.assignments.get(subject) else {
            return Vec::new();
        };
        roles.keys().cloned().collect()
    }

    /// True when `subject` has the global role `role`.
    pub fn has_role(&self, subject: &str, role: &str) -> bool {
        let Ok(subject) = validate_subject(subject) else {
            return false;
        };
        let Ok(role) = normalize_role(role) else {
            return false;
        };
        self.assignments
            .get(subject)
            .and_then(|roles| roles.get(role.as_ref()))
            .is_some_and(|scope| scope.global)
    }

    /// True when `subject` has `role` on exactly `resource`.
    pub fn has_role_on(&self, subject: &str, role: &str, resource: &Resource) -> bool {
        let Ok(subject) = validate_subject(subject) else {
            return false;
        };
        let Ok(role) = normalize_role(role) else {
            return false;
        };
        self.assignments
            .get(subject)
            .and_then(|roles| roles.get(role.as_ref()))
            .is_some_and(|scope| scope.resources.contains(resource))
    }

    /// True when `subject` has `role` globally or on any resource.
    pub fn has_role_anywhere(&self, subject: &str, role: &str) -> bool {
        let Ok(subject) = validate_subject(subject) else {
            return false;
        };
        let Ok(role) = normalize_role(role) else {
            return false;
        };
        self.assignments
            .get(subject)
            .is_some_and(|roles| roles.contains_key(role.as_ref()))
    }

    /// Sorted subjects that hold `role` globally.
    pub fn subjects_with_role(&self, role: &str) -> Vec<String> {
        let Ok(role) = normalize_role(role) else {
            return Vec::new();
        };
        self.assignments
            .iter()
            .filter(|(_, roles)| roles.get(role.as_ref()).is_some_and(|scope| scope.global))
            .map(|(subject, _)| subject.clone())
            .collect()
    }

    /// Sorted subjects that hold `role` on exactly `resource`.
    pub fn subjects_with_role_on(&self, role: &str, resource: &Resource) -> Vec<String> {
        let Ok(role) = normalize_role(role) else {
            return Vec::new();
        };
        self.assignments
            .iter()
            .filter(|(_, roles)| {
                roles
                    .get(role.as_ref())
                    .is_some_and(|scope| scope.resources.contains(resource))
            })
            .map(|(subject, _)| subject.clone())
            .collect()
    }

    /// Sorted resources where `subject` holds `role`.
    pub fn resources_for(&self, subject: &str, role: &str) -> Vec<Resource> {
        let Ok(subject) = validate_subject(subject) else {
            return Vec::new();
        };
        let Ok(role) = normalize_role(role) else {
            return Vec::new();
        };
        self.assignments
            .get(subject)
            .and_then(|roles| roles.get(role.as_ref()))
            .map(|scope| scope.resources.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// Sorted resources where at least one subject holds `role`.
    pub fn resources_with_role(&self, role: &str) -> Vec<Resource> {
        let Ok(role) = normalize_role(role) else {
            return Vec::new();
        };
        let mut resources = BTreeSet::new();
        for roles in self.assignments.values() {
            if let Some(scope) = roles.get(role.as_ref()) {
                resources.extend(scope.resources.iter().cloned());
            }
        }
        resources.into_iter().collect()
    }
}

fn validate_subject(raw: &str) -> Result<&str, RoleError> {
    let subject = raw.trim();
    if subject.is_empty() {
        return Err(RoleError::EmptySubject);
    }
    if subject.chars().count() > 200 {
        return Err(RoleError::InvalidSubject(subject.to_string()));
    }
    Ok(subject)
}

fn normalize_role(raw: &str) -> Result<Cow<'_, str>, RoleError> {
    let role = raw.trim();
    if role.is_empty() {
        return Err(RoleError::EmptyRole);
    }
    if role.len() > 100
        || !role
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
    {
        return Err(RoleError::InvalidRole(role.to_string()));
    }
    if role.bytes().any(|byte| byte.is_ascii_uppercase()) {
        Ok(Cow::Owned(role.to_ascii_lowercase()))
    } else {
        Ok(Cow::Borrowed(role))
    }
}
