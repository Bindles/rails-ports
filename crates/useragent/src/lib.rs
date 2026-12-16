#![forbid(unsafe_code)]
#![warn(missing_docs)]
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
    /// Detected browser name, such as `Chrome`, or `Other` when no rule matches.
    pub browser: String,
    /// Version that follows the matched browser token, when one is present.
    pub browser_version: Option<String>,
    /// Detected operating system name, or `Other` when it is unknown.
    pub os: String,
    /// Operating system version parsed from the matching platform token.
    pub os_version: Option<String>,
    /// Device class such as `Desktop`, `iPhone`, or `Bot`; `Other` if unknown.
    pub device: String,
    /// True when the input contains one of the built-in bot markers.
    pub bot: bool,
}

/// One browser token rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// Literal substring to find in the user-agent string.
    pub token: String,
    /// Browser name assigned when `token` matches.
    pub browser: String,
    /// Optional OS name that overrides the built-in OS detection.
    pub os: Option<String>,
    /// Optional device class that overrides the built-in device detection.
    pub device: Option<String>,
}

impl Rule {
    /// Create a rule that maps `token` to `browser` without OS or device overrides.
    pub fn new(token: &str, browser: &str) -> Self {
        Self {
            token: token.to_string(),
            browser: browser.to_string(),
            os: None,
            device: None,
        }
    }

    /// Set the OS name reported when this rule matches.
    pub fn os(mut self, os: &str) -> Self {
        self.os = Some(os.to_string());
        self
    }

    /// Set the device class reported when this rule matches.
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
    /// Create a parser with the built-in browser rules and bot markers.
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

    /// Parse one user-agent string into browser, OS, device and bot fields.
    ///
    /// Bot markers take precedence over browser rules and clear the browser
    /// version. Custom rules are tested before built-in rules, and unknown
    /// values fall back to `Other`.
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
