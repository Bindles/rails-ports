#![forbid(unsafe_code)]
//! User-agent parsing shaped like the useragent gem.
//!
//! ```
//! use useragent::Parser;
//!
//! let ua = Parser::new().parse(
//!     "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
//! );
//! assert_eq!(ua.browser, "Chrome");
//! assert_eq!(ua.browser_version.as_deref(), Some("120.0.0.0"));
//! assert_eq!(ua.os, "Windows");
//! assert_eq!(ua.os_version.as_deref(), Some("10.0"));
//! assert_eq!(ua.device, "Desktop");
//! ```

/// Result of parsing one user-agent string.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UserAgent {
    pub browser: String,
    pub browser_version: Option<String>,
    pub os: String,
    pub os_version: Option<String>,
    pub device: String,
    pub bot: bool,
}

/// One browser token rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub token: String,
    pub browser: String,
    pub os: Option<String>,
    pub device: Option<String>,
}

impl Rule {
    pub fn new(token: &str, browser: &str) -> Self {
        Self {
            token: token.to_string(),
            browser: browser.to_string(),
            os: None,
            device: None,
        }
    }

    pub fn os(mut self, os: &str) -> Self {
        self.os = Some(os.to_string());
        self
    }

    pub fn device(mut self, device: &str) -> Self {
        self.device = Some(device.to_string());
        self
    }
}

/// Rule-based user-agent parser.
#[derive(Debug, Clone)]
pub struct Parser {
    rules: Vec<Rule>,
    bots: Vec<&'static str>,
}

impl Default for Parser {
    fn default() -> Self {
        Self::new()
    }
}

impl Parser {
    pub fn new() -> Self {
        Self {
            rules: vec![
                Rule::new("Edg/", "Edge"),
                Rule::new("OPR/", "Opera"),
                Rule::new("CriOS/", "Chrome"),
                Rule::new("Chrome/", "Chrome"),
                Rule::new("FxiOS/", "Firefox"),
                Rule::new("Firefox/", "Firefox"),
                Rule::new("Safari/", "Safari"),
                Rule::new("curl/", "curl"),
                Rule::new("PostmanRuntime/", "PostmanRuntime"),
            ],
            bots: vec!["bot", "crawler", "spider", "slurp", "bingpreview"],
        }
    }

    /// Add a custom rule. It is checked before the built-in rules.
    pub fn with_rule(mut self, rule: Rule) -> Self {
        self.rules.insert(0, rule);
        self
    }

    pub fn parse(&self, input: &str) -> UserAgent {
        let lower = input.to_ascii_lowercase();
        let bot = self.bots.iter().any(|token| lower.contains(token));
        let mut result = UserAgent {
            browser: "Other".to_string(),
            browser_version: None,
            os: "Other".to_string(),
            os_version: None,
            device: "Other".to_string(),
            bot,
        };
        if let Some(version) = version_after(input, "Android ") {
            result.os = "Android".to_string();
            result.os_version = Some(version);
            result.device = "Android".to_string();
        } else if input.contains("iPhone") {
            result.os = "iOS".to_string();
            result.os_version = version_after(input, "iPhone OS ");
            result.device = "iPhone".to_string();
        } else if input.contains("iPad") {
            result.os = "iOS".to_string();
            result.os_version = version_after(input, "CPU OS ");
            result.device = "iPad".to_string();
        } else if let Some(version) = version_after(input, "Windows NT ") {
            result.os = "Windows".to_string();
            result.os_version = Some(version);
            result.device = "Desktop".to_string();
        } else if let Some(version) = version_after(input, "Mac OS X ") {
            result.os = "macOS".to_string();
            result.os_version = Some(version);
            result.device = "Desktop".to_string();
        } else if input.contains("Linux") {
            result.os = "Linux".to_string();
            result.device = "Desktop".to_string();
        }
        if bot {
            result.browser = "Bot".to_string();
            result.browser_version = None;
            result.device = "Bot".to_string();
            return result;
        }
        for rule in &self.rules {
            if let Some(version) = version_after(input, &rule.token) {
                result.browser = rule.browser.clone();
                result.browser_version = Some(version);
                if rule.browser == "Safari" {
                    if let Some(safari_version) = version_after(input, "Version/") {
                        result.browser_version = Some(safari_version);
                    }
                }
                if let Some(os) = &rule.os {
                    result.os = os.clone();
                }
                if let Some(device) = &rule.device {
                    result.device = device.clone();
                }
                break;
            }
        }
        result
    }
}

fn version_after(input: &str, token: &str) -> Option<String> {
    let start = input.find(token)? + token.len();
    let rest = input.get(start..)?;
    let version: String = rest
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '.' || *ch == '_')
        .collect();
    if version.is_empty() {
        return None;
    }
    Some(version.replace('_', "."))
}
