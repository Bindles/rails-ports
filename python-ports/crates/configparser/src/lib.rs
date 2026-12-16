#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! INI parsing and writing shaped like Python's standard-library
//! `configparser` (strict mode, `DEFAULT` inheritance, `BasicInterpolation`).
//!
//! ```
//! use configparser::ConfigParser;
//!
//! let mut cfg = ConfigParser::new();
//! cfg.read_str(
//!     "[DEFAULT]\n\
//!      timeout = 30\n\
//!      \n\
//!      [server]\n\
//!      host = localhost\n\
//!      base = 8080\n\
//!      port = %(base)s\n",
//! )
//! .unwrap();
//!
//! assert_eq!(cfg.sections(), vec!["server"]);
//! assert_eq!(cfg.get("server", "host").unwrap().as_deref(), Some("localhost"));
//! assert_eq!(cfg.get("server", "port").unwrap().as_deref(), Some("8080"));
//! assert_eq!(cfg.get_int("server", "port").unwrap(), Some(8080));
//! assert_eq!(cfg.get_int("server", "timeout").unwrap(), Some(30)); // from DEFAULT
//! ```
//!
//! # Behaviour
//!
//! - Sections start with `[name]` on a non-indented line; surrounding
//!   whitespace inside the brackets is trimmed. Section names are
//!   case-sensitive. `sections()` returns non-`DEFAULT` sections in the order
//!   they first appear.
//! - Options use `key = value` or `key: value` (the first `=` or `:` splits).
//!   Keys are trimmed and lowercased; lookups lowercase the requested option
//!   name as well. Values are trimmed. Surrounding quotes are not stripped.
//! - Blank lines and lines whose first non-space character is `#` or `;` are
//!   ignored. There are no inline comments.
//! - An indented line (leading space or tab) that follows an option is a
//!   continuation: its surrounding whitespace is stripped and it is appended
//!   to the previous option's value with `\n`.
//! - Strict mode: a duplicate section header gives
//!   [`ConfigParserError::DuplicateSection`] and a duplicate option (compared
//!   after lowercasing) in the same section gives
//!   [`ConfigParserError::DuplicateOption`].
//! - Options in the exact section `DEFAULT` are inherited by every other
//!   section and can be overridden per section. `sections()` excludes
//!   `DEFAULT`, `has_section("DEFAULT")` is `false`, and `remove_section`
//!   never removes `DEFAULT`.
//! - [`ConfigParser::get`] applies `BasicInterpolation`: `%%` becomes `%` and
//!   `%(option)s` inserts the value of `option` from the same section (own
//!   option, then `DEFAULT`), resolved recursively with cycle detection and a
//!   depth limit of 10. Missing options and malformed `%` sequences are
//!   [`ConfigParserError::Interpolation`] errors.
//!   [`ConfigParser::get_raw`] returns the stored value without interpolation.
//! - Typed getters: integers (`i64`), finite floats (`f64`) and booleans
//!   (`1/yes/true/on`, `0/no/false/off`, case-insensitive). A missing option
//!   gives `Ok(None)`; a bad value gives [`ConfigParserError::InvalidValue`].
//! - [`ConfigParser::write_string`] writes `[DEFAULT]` first when it has
//!   options, then the other sections sorted by name, with options sorted by
//!   lowercased key. Multi-line values keep continuation lines indented by one
//!   space. Sections are separated by one blank line and non-empty output ends
//!   with a newline.
//!
//! # Limits and divergences
//!
//! - Only `DEFAULT` inheritance and `BasicInterpolation` exist. Extended
//!   interpolation, custom delimiters, custom comment prefixes, value
//!   converters and `allow_no_value` are not provided.
//! - `optionxform` is fixed to Unicode lowercasing; keys are always stored
//!   lowercased.
//! - Reading a second document into the same parser merges it, and rejects a
//!   section that already exists with [`ConfigParserError::DuplicateSection`].
//!   A failed `read_str` leaves the parser unchanged.
//! - Strings are never unquoted: `key = "value"` keeps the quote characters.
//! - A value set through [`ConfigParser::set`] that ends with `\n` does not
//!   round-trip through `write_string`, because its trailing continuation line
//!   is blank and blank lines are ignored when reading.
//! - Indentation is recognized as leading spaces or tabs only.
//! - [`ConfigParser::add_section`] rejects the reserved name `DEFAULT` and
//!   empty or whitespace-only names with [`ConfigParserError::Parse`].

use std::collections::{BTreeMap, BTreeSet};

use thiserror::Error;

const DEFAULT_SECTION: &str = "DEFAULT";
const MAX_INTERPOLATION_DEPTH: usize = 10;

/// Errors returned by config parsing, lookup, interpolation and mutation.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ConfigParserError {
    /// The input text is not valid INI for this parser.
    #[error("parse error: {0}")]
    Parse(String),
    /// A section header (or [`ConfigParser::add_section`]) repeats an existing
    /// section name.
    #[error("duplicate section '{0}'")]
    DuplicateSection(String),
    /// An option repeats within the same section.
    #[error("duplicate option '{option}' in section '{section}'")]
    DuplicateOption {
        /// Section that contains the duplicate.
        section: String,
        /// Lowercased option name.
        option: String,
    },
    /// The requested section does not exist.
    #[error("no section '{0}'")]
    NoSection(String),
    /// Reserved for an explicit missing-option error; lookups return
    /// `Ok(None)` instead.
    #[error("no option '{option}' in section '{section}'")]
    NoOption {
        /// Section that was searched.
        section: String,
        /// Option that was requested.
        option: String,
    },
    /// A `%(option)s` reference is missing an option, forms a cycle, exceeds
    /// the depth limit, or is malformed.
    #[error("interpolation error in [{section}] option '{option}': {message}")]
    Interpolation {
        /// Section of the option that was requested.
        section: String,
        /// Lowercased option name that was requested.
        option: String,
        /// Short description of the failure.
        message: String,
    },
    /// A typed getter could not convert the value.
    #[error("invalid {expected} value '{value}' for option '{option}'")]
    InvalidValue {
        /// Lowercased option name.
        option: String,
        /// Value after interpolation.
        value: String,
        /// One of `"integer"`, `"float"` or `"boolean"`.
        expected: &'static str,
    },
}

/// A strict INI parser with `DEFAULT` inheritance and `BasicInterpolation`.
///
/// ```
/// use configparser::ConfigParser;
///
/// let mut cfg = ConfigParser::new();
/// cfg.read_str("[app]\nname = demo\n").unwrap();
/// assert_eq!(cfg.get("app", "NAME").unwrap().as_deref(), Some("demo"));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfigParser {
    order: Vec<String>,
    sections: BTreeMap<String, BTreeMap<String, String>>,
}

struct Parsed {
    order: Vec<String>,
    sections: BTreeMap<String, BTreeMap<String, String>>,
}

impl ConfigParser {
    /// Creates an empty parser.
    pub fn new() -> ConfigParser {
        ConfigParser::default()
    }

    /// Parses INI text and merges its sections into this parser.
    ///
    /// Parsing is atomic: if any line is invalid, the parser is unchanged.
    /// Merging fails with [`ConfigParserError::DuplicateSection`] when a
    /// parsed section already exists in this parser (including `DEFAULT`). If
    /// this parser has no `DEFAULT` section yet, a parsed `[DEFAULT]` section
    /// is added and inherited by existing sections.
    pub fn read_str(&mut self, input: &str) -> Result<(), ConfigParserError> {
        let parsed = parse_ini(input)?;

        for name in parsed.sections.keys() {
            if self.sections.contains_key(name) {
                return Err(ConfigParserError::DuplicateSection(name.clone()));
            }
        }

        for name in &parsed.order {
            if let Some(options) = parsed.sections.get(name) {
                self.sections.insert(name.clone(), options.clone());
                self.order.push(name.clone());
            }
        }
        if let Some(defaults) = parsed.sections.get(DEFAULT_SECTION) {
            self.sections
                .insert(DEFAULT_SECTION.to_string(), defaults.clone());
        }
        Ok(())
    }

    /// Returns the non-`DEFAULT` section names in first-seen order.
    pub fn sections(&self) -> Vec<String> {
        self.order.clone()
    }

    /// Returns `true` when `section` exists and is not `DEFAULT`.
    ///
    /// The `DEFAULT` section is special: it is never listed by
    /// [`ConfigParser::sections`] and this method returns `false` for it.
    pub fn has_section(&self, section: &str) -> bool {
        section != DEFAULT_SECTION && self.sections.contains_key(section)
    }

    /// Returns the sorted option names visible in `section`, including
    /// inherited `DEFAULT` options.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigParserError::NoSection`] when `section` does not exist.
    pub fn options(&self, section: &str) -> Result<Vec<String>, ConfigParserError> {
        let options = self.section_map(section)?;
        let mut names: BTreeSet<String> = options.keys().cloned().collect();
        if section != DEFAULT_SECTION {
            if let Some(defaults) = self.sections.get(DEFAULT_SECTION) {
                names.extend(defaults.keys().cloned());
            }
        }
        Ok(names.into_iter().collect())
    }

    /// Returns whether `option` is defined in `section` or inherited from
    /// `DEFAULT`.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigParserError::NoSection`] when `section` does not exist.
    pub fn has_option(&self, section: &str, option: &str) -> Result<bool, ConfigParserError> {
        let options = self.section_map(section)?;
        let key = option.to_lowercase();
        if options.contains_key(&key) {
            return Ok(true);
        }
        if section != DEFAULT_SECTION {
            if let Some(defaults) = self.sections.get(DEFAULT_SECTION) {
                return Ok(defaults.contains_key(&key));
            }
        }
        Ok(false)
    }

    /// Returns the stored (raw) value of `option` in `section`, with
    /// `DEFAULT` inheritance and no interpolation.
    ///
    /// Returns `Ok(None)` when the option is not defined.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigParserError::NoSection`] when `section` does not exist.
    pub fn get_raw(
        &self,
        section: &str,
        option: &str,
    ) -> Result<Option<String>, ConfigParserError> {
        self.lookup_raw(section, &option.to_lowercase())
    }

    /// Returns the value of `option` in `section` after `DEFAULT` inheritance
    /// and `BasicInterpolation`.
    ///
    /// Returns `Ok(None)` when the option is not defined.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigParserError::NoSection`] when `section` does not exist,
    /// and [`ConfigParserError::Interpolation`] for missing references, cycles,
    /// depth exhaustion or malformed `%` sequences.
    pub fn get(&self, section: &str, option: &str) -> Result<Option<String>, ConfigParserError> {
        let key = option.to_lowercase();
        let Some(raw) = self.lookup_raw(section, &key)? else {
            return Ok(None);
        };
        let mut stack = vec![key.clone()];
        let value = self.resolve(section, &key, &raw, &mut stack, 0)?;
        Ok(Some(value))
    }

    /// Returns the value as an `i64` (surrounding whitespace ignored).
    ///
    /// Returns `Ok(None)` when the option is not defined.
    ///
    /// # Errors
    ///
    /// Propagates lookup and interpolation errors, and returns
    /// [`ConfigParserError::InvalidValue`] with `expected: "integer"` when the
    /// interpolated value is not an integer.
    pub fn get_int(&self, section: &str, option: &str) -> Result<Option<i64>, ConfigParserError> {
        let key = option.to_lowercase();
        let Some(value) = self.get(section, option)? else {
            return Ok(None);
        };
        match value.trim().parse::<i64>() {
            Ok(parsed) => Ok(Some(parsed)),
            Err(_) => Err(ConfigParserError::InvalidValue {
                option: key,
                value,
                expected: "integer",
            }),
        }
    }

    /// Returns the value as a finite `f64` (surrounding whitespace ignored).
    ///
    /// `NaN` and infinite values are rejected.
    ///
    /// # Errors
    ///
    /// Propagates lookup and interpolation errors, and returns
    /// [`ConfigParserError::InvalidValue`] with `expected: "float"` when the
    /// interpolated value is not a finite float.
    pub fn get_float(&self, section: &str, option: &str) -> Result<Option<f64>, ConfigParserError> {
        let key = option.to_lowercase();
        let Some(value) = self.get(section, option)? else {
            return Ok(None);
        };
        match value.trim().parse::<f64>() {
            Ok(parsed) if parsed.is_finite() => Ok(Some(parsed)),
            _ => Err(ConfigParserError::InvalidValue {
                option: key,
                value,
                expected: "float",
            }),
        }
    }

    /// Returns the value as a boolean. Accepted spellings (case-insensitive,
    /// surrounding whitespace ignored): `1`, `yes`, `true`, `on` and `0`, `no`,
    /// `false`, `off`.
    ///
    /// # Errors
    ///
    /// Propagates lookup and interpolation errors, and returns
    /// [`ConfigParserError::InvalidValue`] with `expected: "boolean"` for any
    /// other value.
    pub fn get_bool(&self, section: &str, option: &str) -> Result<Option<bool>, ConfigParserError> {
        let key = option.to_lowercase();
        let Some(value) = self.get(section, option)? else {
            return Ok(None);
        };
        match value.trim().to_lowercase().as_str() {
            "1" | "yes" | "true" | "on" => Ok(Some(true)),
            "0" | "no" | "false" | "off" => Ok(Some(false)),
            _ => Err(ConfigParserError::InvalidValue {
                option: key,
                value,
                expected: "boolean",
            }),
        }
    }

    /// Sets `option` to the raw `value` in an existing section, creating or
    /// replacing the option. The option name is trimmed and lowercased, like
    /// keys read from INI text.
    ///
    /// The value is stored as given: interpolation is applied by
    /// [`ConfigParser::get`], not here.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigParserError::NoSection`] when `section` does not exist,
    /// and [`ConfigParserError::Parse`] for an empty or whitespace-only option
    /// name.
    pub fn set(
        &mut self,
        section: &str,
        option: &str,
        value: &str,
    ) -> Result<(), ConfigParserError> {
        let key = option.trim().to_lowercase();
        if key.is_empty() {
            return Err(ConfigParserError::Parse("empty option name".to_string()));
        }
        let options = self
            .sections
            .get_mut(section)
            .ok_or_else(|| ConfigParserError::NoSection(section.to_string()))?;
        options.insert(key, value.to_string());
        Ok(())
    }

    /// Adds an empty section at the end of the section order.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigParserError::DuplicateSection`] when the section
    /// already exists, and [`ConfigParserError::Parse`] for the reserved name
    /// `DEFAULT` or an empty/whitespace-only name.
    pub fn add_section(&mut self, section: &str) -> Result<(), ConfigParserError> {
        if section == DEFAULT_SECTION || section.trim().is_empty() {
            return Err(ConfigParserError::Parse(format!(
                "invalid section name '{}': empty names and DEFAULT are reserved",
                section
            )));
        }
        if self.sections.contains_key(section) {
            return Err(ConfigParserError::DuplicateSection(section.to_string()));
        }
        self.sections.insert(section.to_string(), BTreeMap::new());
        self.order.push(section.to_string());
        Ok(())
    }

    /// Removes a section and its options. Returns `true` when it existed.
    ///
    /// The `DEFAULT` section is never removed by this method; it returns
    /// `false`.
    pub fn remove_section(&mut self, section: &str) -> bool {
        if section == DEFAULT_SECTION {
            return false;
        }
        if self.sections.remove(section).is_some() {
            self.order.retain(|name| name != section);
            true
        } else {
            false
        }
    }

    /// Removes an option from `section` itself (not from `DEFAULT`).
    ///
    /// Returns `Ok(true)` when the option was present in that section. An
    /// inherited `DEFAULT` option is not removed and gives `Ok(false)`.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigParserError::NoSection`] when `section` does not exist.
    pub fn remove_option(
        &mut self,
        section: &str,
        option: &str,
    ) -> Result<bool, ConfigParserError> {
        let key = option.to_lowercase();
        let options = self
            .sections
            .get_mut(section)
            .ok_or_else(|| ConfigParserError::NoSection(section.to_string()))?;
        Ok(options.remove(&key).is_some())
    }

    /// Writes the parser back to INI text.
    ///
    /// `[DEFAULT]` comes first when it has options, then the other sections
    /// in sorted order. Options are sorted by their lowercased key. Multi-line
    /// values keep their continuation lines indented by one space. Sections
    /// are separated by one blank line. Non-empty output ends with `\n`; an
    /// empty parser (or one with only an empty `DEFAULT`) gives `""`.
    pub fn write_string(&self) -> String {
        let mut blocks: Vec<String> = Vec::new();
        if let Some(defaults) = self.sections.get(DEFAULT_SECTION) {
            if !defaults.is_empty() {
                blocks.push(format_section(DEFAULT_SECTION, defaults));
            }
        }
        let names: BTreeSet<&String> = self
            .sections
            .keys()
            .filter(|name| name.as_str() != DEFAULT_SECTION)
            .collect();
        for name in names {
            if let Some(options) = self.sections.get(name) {
                blocks.push(format_section(name, options));
            }
        }
        if blocks.is_empty() {
            String::new()
        } else {
            let mut output = blocks.join("\n\n");
            output.push('\n');
            output
        }
    }

    fn section_map(&self, section: &str) -> Result<&BTreeMap<String, String>, ConfigParserError> {
        self.sections
            .get(section)
            .ok_or_else(|| ConfigParserError::NoSection(section.to_string()))
    }

    fn lookup_raw(
        &self,
        section: &str,
        lowercase_option: &str,
    ) -> Result<Option<String>, ConfigParserError> {
        let options = self.section_map(section)?;
        if let Some(value) = options.get(lowercase_option) {
            return Ok(Some(value.clone()));
        }
        if section != DEFAULT_SECTION {
            if let Some(defaults) = self.sections.get(DEFAULT_SECTION) {
                if let Some(value) = defaults.get(lowercase_option) {
                    return Ok(Some(value.clone()));
                }
            }
        }
        Ok(None)
    }

    fn resolve(
        &self,
        section: &str,
        origin: &str,
        value: &str,
        stack: &mut Vec<String>,
        depth: usize,
    ) -> Result<String, ConfigParserError> {
        if depth > MAX_INTERPOLATION_DEPTH {
            return Err(interpolation_error(
                section,
                origin,
                format!("depth limit of {MAX_INTERPOLATION_DEPTH} exceeded"),
            ));
        }

        let chars: Vec<char> = value.chars().collect();
        let mut out = String::new();
        let mut index = 0usize;
        while index < chars.len() {
            if chars[index] != '%' {
                out.push(chars[index]);
                index += 1;
                continue;
            }
            match chars.get(index + 1) {
                Some('%') => {
                    out.push('%');
                    index += 2;
                }
                Some('(') => {
                    let mut cursor = index + 2;
                    let mut name = String::new();
                    while cursor < chars.len() && chars[cursor] != ')' {
                        name.push(chars[cursor]);
                        cursor += 1;
                    }
                    if cursor >= chars.len() {
                        return Err(interpolation_error(
                            section,
                            origin,
                            "unterminated %(...)s reference",
                        ));
                    }
                    if chars.get(cursor + 1) != Some(&'s') {
                        return Err(interpolation_error(
                            section,
                            origin,
                            "malformed %(...)s reference",
                        ));
                    }
                    let key = name.to_lowercase();
                    if key.is_empty() {
                        return Err(interpolation_error(
                            section,
                            origin,
                            "empty option name in %()s reference",
                        ));
                    }
                    if stack.contains(&key) {
                        return Err(interpolation_error(
                            section,
                            origin,
                            format!("interpolation cycle involving '{key}'"),
                        ));
                    }
                    let Some(referenced) = self.lookup_raw(section, &key)? else {
                        return Err(interpolation_error(
                            section,
                            origin,
                            format!("missing option '{key}' referenced by '%({name})s'"),
                        ));
                    };
                    stack.push(key);
                    let resolved = self.resolve(section, origin, &referenced, stack, depth + 1)?;
                    stack.pop();
                    out.push_str(&resolved);
                    index = cursor + 2;
                }
                _ => {
                    return Err(interpolation_error(
                        section,
                        origin,
                        "malformed interpolation sequence (use %% for a literal %)",
                    ));
                }
            }
        }
        Ok(out)
    }
}

fn interpolation_error(
    section: &str,
    option: &str,
    message: impl Into<String>,
) -> ConfigParserError {
    ConfigParserError::Interpolation {
        section: section.to_string(),
        option: option.to_string(),
        message: message.into(),
    }
}

fn parse_ini(input: &str) -> Result<Parsed, ConfigParserError> {
    let normalized = input.replace("\r\n", "\n");
    let mut parsed = Parsed {
        order: Vec::new(),
        sections: BTreeMap::new(),
    };
    let mut current_section: Option<String> = None;
    let mut last_option: Option<String> = None;

    for (index, raw_line) in normalized.split('\n').enumerate() {
        let line_no = index + 1;

        if raw_line.trim().is_empty() {
            continue;
        }
        let trimmed_start = raw_line.trim_start();
        if trimmed_start.starts_with('#') || trimmed_start.starts_with(';') {
            continue;
        }

        let indented = raw_line.starts_with(' ') || raw_line.starts_with('\t');
        if indented {
            let section = current_section.as_ref().ok_or_else(|| {
                ConfigParserError::Parse(format!(
                    "line {line_no}: indented line before any section header"
                ))
            })?;
            let option = last_option.as_ref().ok_or_else(|| {
                ConfigParserError::Parse(format!(
                    "line {line_no}: continuation line without a preceding option"
                ))
            })?;
            let stripped = trimmed_start.trim_end();
            let options = parsed.sections.get_mut(section).ok_or_else(|| {
                ConfigParserError::Parse(format!("line {line_no}: section disappeared"))
            })?;
            let value = options.get_mut(option).ok_or_else(|| {
                ConfigParserError::Parse(format!("line {line_no}: option disappeared"))
            })?;
            value.push('\n');
            value.push_str(stripped);
            continue;
        }

        let line = raw_line.trim_end();
        if line.starts_with('[') {
            if !line.ends_with(']') || line.len() < 2 {
                return Err(ConfigParserError::Parse(format!(
                    "line {line_no}: malformed section header '{}'",
                    line.trim()
                )));
            }
            let name = line[1..line.len() - 1].trim().to_string();
            if name.is_empty() {
                return Err(ConfigParserError::Parse(format!(
                    "line {line_no}: empty section name"
                )));
            }
            if parsed.sections.contains_key(&name) {
                return Err(ConfigParserError::DuplicateSection(name));
            }
            parsed.sections.insert(name.clone(), BTreeMap::new());
            if name != DEFAULT_SECTION {
                parsed.order.push(name.clone());
            }
            current_section = Some(name);
            last_option = None;
            continue;
        }

        let section = current_section.clone().ok_or_else(|| {
            ConfigParserError::Parse(format!("line {line_no}: option before any section header"))
        })?;
        let Some(delimiter) = find_delimiter(raw_line) else {
            return Err(ConfigParserError::Parse(format!(
                "line {line_no}: expected 'key = value' or 'key: value'"
            )));
        };
        let key = raw_line[..delimiter].trim().to_lowercase();
        if key.is_empty() {
            return Err(ConfigParserError::Parse(format!(
                "line {line_no}: empty option name"
            )));
        }
        let value = raw_line[delimiter + 1..].trim().to_string();
        let options = parsed.sections.get_mut(&section).ok_or_else(|| {
            ConfigParserError::Parse(format!("line {line_no}: section disappeared"))
        })?;
        if options.contains_key(&key) {
            return Err(ConfigParserError::DuplicateOption {
                section,
                option: key,
            });
        }
        options.insert(key.clone(), value);
        last_option = Some(key);
    }

    Ok(parsed)
}

fn find_delimiter(line: &str) -> Option<usize> {
    match (line.find('='), line.find(':')) {
        (Some(equals), Some(colon)) => Some(equals.min(colon)),
        (Some(equals), None) => Some(equals),
        (None, Some(colon)) => Some(colon),
        (None, None) => None,
    }
}

fn format_section(name: &str, options: &BTreeMap<String, String>) -> String {
    let mut lines = vec![format!("[{name}]")];
    for (key, value) in options {
        let mut first = true;
        for part in value.split('\n') {
            if first {
                lines.push(format!("{key} = {part}"));
                first = false;
            } else {
                lines.push(format!(" {part}"));
            }
        }
    }
    lines.join("\n")
}
