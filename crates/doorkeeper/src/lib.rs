#![forbid(unsafe_code)]
//! OAuth 2 provider core shaped like the doorkeeper gem.
//!
//! Clients, scopes, authorization codes, bearer tokens, refresh tokens and
//! revocation live in memory with no runtime dependencies.
//!
//! ```
//! use doorkeeper::Doorkeeper;
//!
//! let mut server = Doorkeeper::new();
//! let client = server
//!     .register_client("app", "secret", &["https://app.test/cb"], &["read"])
//!     .unwrap();
//! let tokens = server
//!     .client_credentials(&client.id, "secret", &["read"], 100)
//!     .unwrap();
//! assert_eq!(tokens.token_type, "Bearer");
//! let info = server.introspect(&tokens.access_token, 101).unwrap();
//! assert_eq!(info.client_id, "app");
//! ```
use std::collections::HashMap;

const CODE_TTL_SECONDS: u64 = 600;
const TOKEN_TTL_SECONDS: u64 = 3_600;

/// A registered OAuth 2 client application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Client {
    pub id: String,
    pub secret: String,
    pub redirect_uris: Vec<String>,
    pub scopes: Vec<String>,
}

impl Client {
    pub fn is_confidential(&self) -> bool {
        !self.secret.is_empty()
    }
}

/// A successful token endpoint response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: u64,
    pub refresh_token: Option<String>,
    pub scope: String,
}

/// Active token details returned by introspection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenInfo {
    pub client_id: String,
    pub resource_owner_id: Option<String>,
    pub scopes: Vec<String>,
    pub expires_at: u64,
    pub revoked: bool,
}

/// Errors returned by the provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OAuthError {
    InvalidClient,
    UnauthorizedClient,
    InvalidRedirectUri,
    InvalidScope,
    InvalidGrant,
    InvalidRefreshToken,
    Expired,
    Revoked,
}

impl std::fmt::Display for OAuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidClient => f.write_str("invalid client"),
            Self::UnauthorizedClient => f.write_str("client is not allowed this grant"),
            Self::InvalidRedirectUri => f.write_str("redirect uri is not registered"),
            Self::InvalidScope => f.write_str("scope is not allowed"),
            Self::InvalidGrant => f.write_str("invalid grant"),
            Self::InvalidRefreshToken => f.write_str("invalid refresh token"),
            Self::Expired => f.write_str("token or code has expired"),
            Self::Revoked => f.write_str("token has been revoked"),
        }
    }
}

impl std::error::Error for OAuthError {}

#[derive(Debug, Clone)]
struct CodeRecord {
    client_id: String,
    redirect_uri: String,
    scopes: Vec<String>,
    resource_owner_id: Option<String>,
    expires_at: u64,
    used: bool,
    code_challenge: Option<String>,
}

#[derive(Debug, Clone)]
struct TokenRecord {
    client_id: String,
    resource_owner_id: Option<String>,
    scopes: Vec<String>,
    expires_at: u64,
    revoked: bool,
    refresh_token: Option<String>,
}

/// In-memory OAuth 2 provider.
#[derive(Debug, Default)]
pub struct Doorkeeper {
    clients: HashMap<String, Client>,
    codes: HashMap<String, CodeRecord>,
    tokens: HashMap<String, TokenRecord>,
    counter: u64,
}

impl Doorkeeper {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_client(
        &mut self,
        id: &str,
        secret: &str,
        redirect_uris: &[&str],
        scopes: &[&str],
    ) -> Result<Client, OAuthError> {
        if id.is_empty() || redirect_uris.is_empty() || scopes.is_empty() {
            return Err(OAuthError::InvalidClient);
        }
        if self.clients.contains_key(id) {
            return Err(OAuthError::InvalidClient);
        }
        let client = Client {
            id: id.to_string(),
            secret: secret.to_string(),
            redirect_uris: redirect_uris.iter().map(|uri| (*uri).to_string()).collect(),
            scopes: scopes.iter().map(|scope| (*scope).to_string()).collect(),
        };
        self.clients.insert(id.to_string(), client.clone());
        Ok(client)
    }

    pub fn client(&self, id: &str) -> Option<&Client> {
        self.clients.get(id)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn authorize(
        &mut self,
        client_id: &str,
        redirect_uri: &str,
        scopes: &[&str],
        resource_owner_id: &str,
        code_challenge: Option<&str>,
        now: u64,
    ) -> Result<String, OAuthError> {
        let client = self
            .clients
            .get(client_id)
            .cloned()
            .ok_or(OAuthError::InvalidClient)?;
        if !client.redirect_uris.iter().any(|uri| uri == redirect_uri) {
            return Err(OAuthError::InvalidRedirectUri);
        }
        if scopes.is_empty()
            || scopes
                .iter()
                .any(|scope| !client.scopes.iter().any(|allowed| allowed == scope))
        {
            return Err(OAuthError::InvalidScope);
        }
        if resource_owner_id.is_empty() || code_challenge == Some("") {
            return Err(OAuthError::InvalidGrant);
        }
        self.counter += 1;
        let code = format!("code-{}", self.counter);
        let record = CodeRecord {
            client_id: client.id.clone(),
            redirect_uri: redirect_uri.to_string(),
            scopes: scopes.iter().map(|scope| (*scope).to_string()).collect(),
            resource_owner_id: Some(resource_owner_id.to_string()),
            expires_at: now + CODE_TTL_SECONDS,
            used: false,
            code_challenge: code_challenge.map(str::to_string),
        };
        self.codes.insert(code.clone(), record);
        Ok(code)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn exchange_code(
        &mut self,
        code: &str,
        client_id: &str,
        client_secret: &str,
        redirect_uri: &str,
        code_verifier: Option<&str>,
        now: u64,
    ) -> Result<TokenResponse, OAuthError> {
        let client = self
            .clients
            .get(client_id)
            .cloned()
            .ok_or(OAuthError::InvalidClient)?;
        authenticate(&client, client_secret)?;
        let record = self
            .codes
            .get(code)
            .cloned()
            .ok_or(OAuthError::InvalidGrant)?;
        if record.used || record.client_id != client.id || record.redirect_uri != redirect_uri {
            return Err(OAuthError::InvalidGrant);
        }
        if now >= record.expires_at {
            return Err(OAuthError::Expired);
        }
        let pkce_ok = record
            .code_challenge
            .as_deref()
            .is_none_or(|challenge| code_verifier == Some(challenge));
        if !pkce_ok {
            return Err(OAuthError::InvalidGrant);
        }
        if let Some(stored) = self.codes.get_mut(code) {
            stored.used = true;
        }
        Ok(self.issue_token(
            &record.client_id,
            record.resource_owner_id.as_deref(),
            &record.scopes,
            now,
        ))
    }

    pub fn client_credentials(
        &mut self,
        client_id: &str,
        client_secret: &str,
        scopes: &[&str],
        now: u64,
    ) -> Result<TokenResponse, OAuthError> {
        let client = self
            .clients
            .get(client_id)
            .cloned()
            .ok_or(OAuthError::InvalidClient)?;
        authenticate(&client, client_secret)?;
        if !client.is_confidential() {
            return Err(OAuthError::UnauthorizedClient);
        }
        let granted: Vec<String> = if scopes.is_empty() {
            client.scopes.clone()
        } else {
            if scopes
                .iter()
                .any(|scope| !client.scopes.iter().any(|allowed| allowed == scope))
            {
                return Err(OAuthError::InvalidScope);
            }
            scopes.iter().map(|scope| (*scope).to_string()).collect()
        };
        Ok(self.issue_token(&client.id, None, &granted, now))
    }

    pub fn refresh(
        &mut self,
        refresh_token: &str,
        client_id: &str,
        client_secret: &str,
        now: u64,
    ) -> Result<TokenResponse, OAuthError> {
        let client = self
            .clients
            .get(client_id)
            .cloned()
            .ok_or(OAuthError::InvalidClient)?;
        authenticate(&client, client_secret)?;
        let found = self.tokens.iter().find_map(|(token, record)| {
            let matches = record.refresh_token.as_deref() == Some(refresh_token)
                && record.client_id == client.id;
            matches.then(|| (token.clone(), record.clone()))
        });
        let (old_token, record) = found.ok_or(OAuthError::InvalidRefreshToken)?;
        if record.revoked {
            return Err(OAuthError::Revoked);
        }
        if now >= record.expires_at {
            return Err(OAuthError::Expired);
        }
        if let Some(entry) = self.tokens.get_mut(&old_token) {
            entry.revoked = true;
        }
        Ok(self.issue_token(
            &record.client_id,
            record.resource_owner_id.as_deref(),
            &record.scopes,
            now,
        ))
    }

    pub fn revoke(&mut self, token: &str) -> bool {
        if let Some(record) = self.tokens.get_mut(token) {
            record.revoked = true;
            true
        } else {
            false
        }
    }

    pub fn introspect(&self, token: &str, now: u64) -> Result<TokenInfo, OAuthError> {
        let record = self.tokens.get(token).ok_or(OAuthError::InvalidGrant)?;
        if record.revoked {
            return Err(OAuthError::Revoked);
        }
        if now >= record.expires_at {
            return Err(OAuthError::Expired);
        }
        Ok(TokenInfo {
            client_id: record.client_id.clone(),
            resource_owner_id: record.resource_owner_id.clone(),
            scopes: record.scopes.clone(),
            expires_at: record.expires_at,
            revoked: record.revoked,
        })
    }

    fn issue_token(
        &mut self,
        client_id: &str,
        resource_owner_id: Option<&str>,
        scopes: &[String],
        now: u64,
    ) -> TokenResponse {
        self.counter += 1;
        let access_token = format!("tok-{}", self.counter);
        let refresh_token = format!("ref-{}", self.counter);
        let record = TokenRecord {
            client_id: client_id.to_string(),
            resource_owner_id: resource_owner_id.map(str::to_string),
            scopes: scopes.to_vec(),
            expires_at: now + TOKEN_TTL_SECONDS,
            revoked: false,
            refresh_token: Some(refresh_token.clone()),
        };
        self.tokens.insert(access_token.clone(), record);
        TokenResponse {
            access_token,
            token_type: "Bearer".to_string(),
            expires_in: TOKEN_TTL_SECONDS,
            refresh_token: Some(refresh_token),
            scope: scopes.join(" "),
        }
    }
}

fn authenticate(client: &Client, secret: &str) -> Result<(), OAuthError> {
    if client.secret == secret {
        Ok(())
    } else {
        Err(OAuthError::InvalidClient)
    }
}
