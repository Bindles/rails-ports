#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! OmniAuth-shaped multi-provider authentication for Rust.
//!
//! Keep one registry of strategies and providers, build the authorize URL with
//! state and nonce checks, and exchange the callback for an [`AuthHash`].
//!
//! ```
//! use omniauth::{AuthError, AuthHash, Provider, Registry, Session};
//! use std::collections::HashMap;
//!
//! struct Mock;
//!
//! impl Provider for Mock {
//!     fn name(&self) -> &str {
//!         "mock"
//!     }
//!
//!     fn authorize(&self, session: &Session) -> Result<String, AuthError> {
//!         Ok(format!("/auth/mock?state={}", session.state))
//!     }
//!
//!     fn callback(
//!         &self,
//!         _params: &HashMap<String, String>,
//!         _session: &Session,
//!     ) -> Result<AuthHash, AuthError> {
//!         Ok(AuthHash::new("mock", "uid-1"))
//!     }
//! }
//!
//! let mut registry = Registry::new();
//! registry.register_provider(Box::new(Mock)).unwrap();
//! let (session, url) = registry.begin("mock", "s-1", None).unwrap();
//! assert_eq!(url, "/auth/mock?state=s-1");
//! let mut params = HashMap::new();
//! params.insert("state".to_string(), "s-1".to_string());
//! let auth = registry.callback("mock", &params, &session).unwrap();
//! assert_eq!(auth.uid, "uid-1");
//! ```
use std::collections::HashMap;

/// Normalized result of a provider callback.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AuthHash {
    /// Name of the provider that authenticated the user.
    pub provider: String,
    /// Provider-specific unique user identifier.
    pub uid: String,
    /// Profile fields such as name, email or nickname.
    pub info: HashMap<String, String>,
    /// Tokens or other credentials returned by the provider.
    pub credentials: HashMap<String, String>,
    /// Extra provider data kept outside profile and credentials.
    pub extra: HashMap<String, String>,
}

impl AuthHash {
    /// Create an auth hash with the given provider name and user id.
    pub fn new(provider: impl Into<String>, uid: impl Into<String>) -> Self {
        Self {
            provider: provider.into(),
            uid: uid.into(),
            ..Self::default()
        }
    }

    /// Add one profile info field and return the hash for chaining.
    ///
    /// A later call with the same key replaces the earlier value.
    pub fn with_info(mut self, key: &str, value: &str) -> Self {
        self.info.insert(key.to_string(), value.to_string());
        self
    }

    /// Add one credential field and return the hash for chaining.
    ///
    /// A later call with the same key replaces the earlier value.
    pub fn with_credential(mut self, key: &str, value: &str) -> Self {
        self.credentials.insert(key.to_string(), value.to_string());
        self
    }

    /// Add one extra field and return the hash for chaining.
    ///
    /// A later call with the same key replaces the earlier value.
    pub fn with_extra(mut self, key: &str, value: &str) -> Self {
        self.extra.insert(key.to_string(), value.to_string());
        self
    }
}

/// Request and callback paths for one provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Strategy {
    /// Provider name used as the registry key.
    pub name: String,
    /// Path that starts the authorization request.
    pub request_path: String,
    /// Path that receives the provider callback.
    pub callback_path: String,
}

impl Strategy {
    /// Build the default `/auth/<name>` and `/auth/<name>/callback` paths.
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            request_path: format!("/auth/{name}"),
            callback_path: format!("/auth/{name}/callback"),
            name,
        }
    }
}

/// Data kept between the authorize redirect and the callback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// Provider name expected when the callback returns.
    pub provider: String,
    /// State value that the callback `state` parameter must match.
    pub state: String,
    /// Optional nonce that the callback `nonce` parameter must match.
    pub nonce: Option<String>,
}

/// Errors returned by provider calls and callback checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthError {
    /// No strategy is registered under the given name.
    UnknownStrategy(String),
    /// No provider is registered under the given name.
    MissingProvider(String),
    /// A provider with this name is already registered.
    AlreadyRegistered(String),
    /// The callback provider or state does not match the session.
    InvalidState,
    /// The callback nonce does not match the session nonce.
    InvalidNonce,
    /// The provider itself reported an error message.
    Provider(String),
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownStrategy(name) => write!(f, "unknown strategy: {name}"),
            Self::MissingProvider(name) => write!(f, "no provider for: {name}"),
            Self::AlreadyRegistered(name) => write!(f, "already registered: {name}"),
            Self::InvalidState => f.write_str("state does not match the session"),
            Self::InvalidNonce => f.write_str("nonce does not match the session"),
            Self::Provider(message) => write!(f, "provider error: {message}"),
        }
    }
}

impl std::error::Error for AuthError {}

/// One authentication provider.
pub trait Provider {
    /// Return the unique provider name used in the registry.
    fn name(&self) -> &str;
    /// Build the authorization URL for the given session.
    fn authorize(&self, session: &Session) -> Result<String, AuthError>;
    /// Exchange validated callback parameters for a normalized auth hash.
    fn callback(
        &self,
        params: &HashMap<String, String>,
        session: &Session,
    ) -> Result<AuthHash, AuthError>;
}

/// Registry of strategies and providers, keyed by name.
#[derive(Default)]
pub struct Registry {
    strategies: HashMap<String, Strategy>,
    providers: HashMap<String, Box<dyn Provider>>,
}

impl Registry {
    /// Create an empty registry of strategies and providers.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add or replace a strategy by name.
    pub fn register(&mut self, strategy: Strategy) {
        self.strategies.insert(strategy.name.clone(), strategy);
    }

    /// Add a provider and its default strategy; reject a duplicate provider name.
    ///
    /// When a strategy with the same name was registered first, that strategy
    /// is kept and only the provider is added. A duplicate provider name
    /// returns [`AuthError::AlreadyRegistered`] and leaves the registry as it was.
    pub fn register_provider(&mut self, provider: Box<dyn Provider>) -> Result<(), AuthError> {
        let name = provider.name().to_string();
        if self.providers.contains_key(&name) {
            return Err(AuthError::AlreadyRegistered(name));
        }
        self.strategies
            .entry(name.clone())
            .or_insert_with(|| Strategy::new(name.clone()));
        self.providers.insert(name, provider);
        Ok(())
    }

    /// Return the registered strategy for a name.
    pub fn strategy(&self, name: &str) -> Option<&Strategy> {
        self.strategies.get(name)
    }

    /// Return the request path for a registered strategy name.
    pub fn request_path(&self, name: &str) -> Option<&str> {
        self.strategies.get(name).map(|s| s.request_path.as_str())
    }

    /// Return the callback path for a registered strategy name.
    pub fn callback_path(&self, name: &str) -> Option<&str> {
        self.strategies.get(name).map(|s| s.callback_path.as_str())
    }

    /// Create a session with the given state and optional nonce and ask the provider for its authorize URL.
    ///
    /// The caller creates `state` (and optionally `nonce`) and keeps the
    /// returned [`Session`] server-side. Use unpredictable values for `state`,
    /// and a nonce when the provider supports one, to bind the callback to this
    /// authorization attempt. An unknown provider name returns
    /// [`AuthError::MissingProvider`].
    pub fn begin(
        &self,
        name: &str,
        state: impl Into<String>,
        nonce: Option<String>,
    ) -> Result<(Session, String), AuthError> {
        let provider = self
            .providers
            .get(name)
            .ok_or_else(|| AuthError::MissingProvider(name.to_string()))?;
        let session = Session {
            provider: name.to_string(),
            state: state.into(),
            nonce,
        };
        let url = provider.authorize(&session)?;
        Ok((session, url))
    }

    /// Validate the callback provider, state and optional nonce, then call the provider.
    ///
    /// Checks run in this order: `name` must equal `session.provider`, the
    /// `state` parameter must equal `session.state`, then a `nonce` parameter
    /// must equal `session.nonce` when the session has one. A missing nonce
    /// parameter fails when the session expects one; when the session has no
    /// nonce, any callback nonce is ignored. After these checks the provider's
    /// [`Provider::callback`] receives all parameters unchanged. A missing
    /// provider after session validation returns [`AuthError::MissingProvider`].
    pub fn callback(
        &self,
        name: &str,
        params: &HashMap<String, String>,
        session: &Session,
    ) -> Result<AuthHash, AuthError> {
        if session.provider != name {
            return Err(AuthError::InvalidState);
        }
        if params.get("state").map(String::as_str) != Some(session.state.as_str()) {
            return Err(AuthError::InvalidState);
        }
        let bad_nonce = session
            .nonce
            .as_deref()
            .is_some_and(|nonce| params.get("nonce").map(String::as_str) != Some(nonce));
        if bad_nonce {
            return Err(AuthError::InvalidNonce);
        }
        let provider = self
            .providers
            .get(name)
            .ok_or_else(|| AuthError::MissingProvider(name.to_string()))?;
        provider.callback(params, session)
    }
}
