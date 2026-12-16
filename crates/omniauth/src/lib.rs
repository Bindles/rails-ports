#![forbid(unsafe_code)]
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
    pub provider: String,
    pub uid: String,
    pub info: HashMap<String, String>,
    pub credentials: HashMap<String, String>,
    pub extra: HashMap<String, String>,
}

impl AuthHash {
    pub fn new(provider: impl Into<String>, uid: impl Into<String>) -> Self {
        Self {
            provider: provider.into(),
            uid: uid.into(),
            ..Self::default()
        }
    }

    pub fn with_info(mut self, key: &str, value: &str) -> Self {
        self.info.insert(key.to_string(), value.to_string());
        self
    }

    pub fn with_credential(mut self, key: &str, value: &str) -> Self {
        self.credentials.insert(key.to_string(), value.to_string());
        self
    }

    pub fn with_extra(mut self, key: &str, value: &str) -> Self {
        self.extra.insert(key.to_string(), value.to_string());
        self
    }
}

/// Request and callback paths for one provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Strategy {
    pub name: String,
    pub request_path: String,
    pub callback_path: String,
}

impl Strategy {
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
    pub provider: String,
    pub state: String,
    pub nonce: Option<String>,
}

/// Errors returned by provider calls and callback checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthError {
    UnknownStrategy(String),
    MissingProvider(String),
    AlreadyRegistered(String),
    InvalidState,
    InvalidNonce,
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
    fn name(&self) -> &str;
    fn authorize(&self, session: &Session) -> Result<String, AuthError>;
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
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, strategy: Strategy) {
        self.strategies.insert(strategy.name.clone(), strategy);
    }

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

    pub fn strategy(&self, name: &str) -> Option<&Strategy> {
        self.strategies.get(name)
    }

    pub fn request_path(&self, name: &str) -> Option<&str> {
        self.strategies.get(name).map(|s| s.request_path.as_str())
    }

    pub fn callback_path(&self, name: &str) -> Option<&str> {
        self.strategies.get(name).map(|s| s.callback_path.as_str())
    }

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
