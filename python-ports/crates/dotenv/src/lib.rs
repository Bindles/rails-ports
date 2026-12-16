#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! `.env` parsing shaped like Python's `python-dotenv` package.
//!
//! The crate parses dotenv text into a [`BTreeMap`] of variables. It handles
//! comments, blank lines, an optional `export` prefix, unquoted, single-quoted
//! and double-quoted values, multiline quoted values, backslash escapes and
//! `${NAME}` / `$NAME` interpolation.
//!
//! ```
//! use dotenv::parse_str;
//!
//! let env = parse_str(
//!     "# server settings\n\
//!      export HOST=localhost\n\
//!      PORT=8080\n\
//!      URL=http://${HOST}:${PORT}\n",
//! )
//! .unwrap();
//!
//! assert_eq!(env["HOST"], "localhost");
//! assert_eq!(env["PORT"], "8080");
//! assert_eq!(env["URL"], "http://localhost:8080");
//! ```
//!
//! # Rules
//!
//! - Lines end with `\n` or `\r\n` (CRLF is normalized to `\n`).
//! - Blank lines and lines whose first non-space character is `#` are ignored.
//! - An optional leading `export` followed by spaces or tabs is skipped.
//! - Each remaining line is `KEY=VALUE`. The key is trimmed and must match
//!   `[A-Za-z_][A-Za-z0-9_.-]*`. Spaces around `=` are ignored.
//! - Unquoted values end at the end of the line and are trimmed. A `#`
//!   preceded by whitespace starts a comment; `\#` and `\$` are escapes. Other
//!   backslash sequences stay literal. Interpolation is enabled.
//! - Single-quoted values are literal (no escapes, no interpolation) and may
//!   span lines. Double-quoted values may span lines, understand the escapes
//!   `\n`, `\t`, `\r`, `\\`, `\"` and `\$`, and interpolate variables. After
//!   the closing quote only whitespace and an optional `#` comment may follow.
//! - Interpolation understands `${NAME}` and `$NAME` where `NAME` matches
//!   `[A-Za-z_][A-Za-z0-9_]*`. Names are looked up first in earlier
//!   definitions from the same input, then in the `env` map passed to
//!   [`parse_str_with_env`]. A missing variable expands to the empty string.
//!   Substituted values are already resolved, so lookup is a single pass.
//! - When a key is defined more than once, the last definition wins. Later
//!   definitions (and later lines) see the most recent earlier value.
//!
//! # Limits and divergences
//!
//! - `${NAME:-default}` is not supported and is reported as an interpolation
//!   error, as are empty names, invalid names and unterminated `${` sequences.
//! - Interpolation does not recurse into the values of variables supplied in
//!   `env`; those are inserted as given.
//! - `export` is recognized only in lowercase.
//! - A key without `=`, an invalid key, an unterminated quote and trailing
//!   text after a closing quote are reported as [`DotenvError::MalformedLine`]
//!   with a 1-based line number.
//! - [`load_dotenv`] does not modify the process environment.
//! - Invalid UTF-8 in a file passed to [`load_dotenv`] is reported as an
//!   [`DotenvError::Io`] error whose kind is [`std::io::ErrorKind::InvalidData`].

use std::collections::BTreeMap;
use std::path::Path;

use thiserror::Error;

/// Errors returned by the dotenv parser and loader.
#[derive(Debug, Error)]
pub enum DotenvError {
    /// A line is not valid dotenv syntax.
    #[error("malformed line {line}: {message}")]
    MalformedLine {
        /// 1-based physical line number where the problem starts.
        line: usize,
        /// Short description of the problem.
        message: String,
    },
    /// An interpolation reference is malformed.
    #[error("interpolation error: {0}")]
    Interpolation(String),
    /// Reading a dotenv file failed.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Parses dotenv text with an empty lookup environment.
///
/// ```
/// use dotenv::parse_str;
///
/// let env = parse_str("A=1\nB=two # comment\n").unwrap();
/// assert_eq!(env.get("A").map(String::as_str), Some("1"));
/// assert_eq!(env.get("B").map(String::as_str), Some("two"));
/// ```
pub fn parse_str(input: &str) -> Result<BTreeMap<String, String>, DotenvError> {
    parse_str_with_env(input, &BTreeMap::new())
}

/// Parses dotenv text, resolving interpolation from earlier definitions first
/// and then from `env`.
///
/// ```
/// use dotenv::parse_str_with_env;
/// use std::collections::BTreeMap;
///
/// let mut process = BTreeMap::new();
/// process.insert("HOME".to_string(), "/home/dev".to_string());
/// let env = parse_str_with_env("CONFIG=$HOME/.config\nDATA=${HOME}/data\n", &process).unwrap();
/// assert_eq!(env["CONFIG"], "/home/dev/.config");
/// assert_eq!(env["DATA"], "/home/dev/data");
/// ```
pub fn parse_str_with_env(
    input: &str,
    env: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>, DotenvError> {
    Parser::new(input, env).run()
}

/// Reads a UTF-8 dotenv file from `path` and parses it with an empty lookup
/// environment.
///
/// # Errors
///
/// Returns [`DotenvError::Io`] when the file cannot be read or is not valid
/// UTF-8, and the parse errors of [`parse_str`] for invalid content.
pub fn load_dotenv(path: impl AsRef<Path>) -> Result<BTreeMap<String, String>, DotenvError> {
    let text = std::fs::read_to_string(path.as_ref()).map_err(DotenvError::Io)?;
    parse_str(&text)
}

struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    vars: BTreeMap<String, String>,
    env: &'a BTreeMap<String, String>,
}

impl<'a> Parser<'a> {
    fn new(input: &str, env: &'a BTreeMap<String, String>) -> Parser<'a> {
        let normalized = input.replace("\r\n", "\n");
        Parser {
            chars: normalized.chars().collect(),
            pos: 0,
            line: 1,
            vars: BTreeMap::new(),
            env,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.chars.get(self.pos).copied()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
        }
        Some(ch)
    }

    /// Skips spaces and tabs. Returns `true` when at least one was skipped.
    fn skip_hspace(&mut self) -> bool {
        let start = self.pos;
        while matches!(self.peek(), Some(' ') | Some('\t')) {
            self.pos += 1;
        }
        self.pos > start
    }

    fn skip_to_eol(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == '\n' {
                break;
            }
            self.pos += 1;
        }
    }

    fn run(mut self) -> Result<BTreeMap<String, String>, DotenvError> {
        loop {
            self.skip_hspace();
            match self.peek() {
                None => break,
                Some('\n') => {
                    self.bump();
                }
                Some('#') => {
                    self.skip_to_eol();
                    if self.peek() == Some('\n') {
                        self.bump();
                    }
                }
                Some(_) => {
                    let (key, value) = self.parse_entry()?;
                    self.vars.insert(key, value);
                }
            }
        }
        Ok(self.vars)
    }

    fn starts_with_export(&self) -> bool {
        const KEYWORD: [char; 6] = ['e', 'x', 'p', 'o', 'r', 't'];
        if !matches!(self.peek_at(6), Some(' ') | Some('\t')) {
            return false;
        }
        KEYWORD
            .iter()
            .enumerate()
            .all(|(index, expected)| self.peek_at(index) == Some(*expected))
    }

    fn parse_entry(&mut self) -> Result<(String, String), DotenvError> {
        let start_line = self.line;

        // Optional leading `export` keyword followed by horizontal whitespace.
        if self.starts_with_export() {
            self.pos += 6;
            self.skip_hspace();
        }

        let mut raw_key = String::new();
        loop {
            match self.peek() {
                None | Some('\n') => {
                    return Err(DotenvError::MalformedLine {
                        line: start_line,
                        message: "expected KEY=VALUE".to_string(),
                    });
                }
                Some('=') => break,
                Some(ch) => {
                    raw_key.push(ch);
                    self.bump();
                }
            }
        }
        let key = raw_key.trim().to_string();
        if !is_valid_key(&key) {
            return Err(DotenvError::MalformedLine {
                line: start_line,
                message: format!("invalid key '{}'", key),
            });
        }
        self.bump(); // '='

        let had_ws_after_eq = self.skip_hspace();

        let value = match self.peek() {
            None => String::new(),
            Some('\n') => {
                self.bump();
                String::new()
            }
            Some('\'') => self.parse_quoted('\'', start_line)?,
            Some('"') => self.parse_quoted('"', start_line)?,
            Some('#') if had_ws_after_eq => {
                self.skip_to_eol();
                if self.peek() == Some('\n') {
                    self.bump();
                }
                String::new()
            }
            Some(_) => self.parse_unquoted(had_ws_after_eq)?,
        };
        Ok((key, value))
    }

    fn parse_quoted(&mut self, quote: char, opening_line: usize) -> Result<String, DotenvError> {
        self.bump(); // opening quote
        let mut value = String::new();
        loop {
            match self.peek() {
                None => {
                    return Err(DotenvError::MalformedLine {
                        line: opening_line,
                        message: "unterminated quoted value".to_string(),
                    });
                }
                Some(ch) if ch == quote => {
                    self.bump();
                    break;
                }
                Some('\\') if quote == '"' => match self.peek_at(1) {
                    Some('n') => {
                        value.push('\n');
                        self.pos += 2;
                    }
                    Some('t') => {
                        value.push('\t');
                        self.pos += 2;
                    }
                    Some('r') => {
                        value.push('\r');
                        self.pos += 2;
                    }
                    Some('\\') => {
                        value.push('\\');
                        self.pos += 2;
                    }
                    Some('"') => {
                        value.push('"');
                        self.pos += 2;
                    }
                    Some('$') => {
                        value.push('$');
                        self.pos += 2;
                    }
                    _ => {
                        // Unknown escape: keep the backslash, process the next
                        // character normally.
                        value.push('\\');
                        self.bump();
                    }
                },
                Some('$') if quote == '"' => {
                    let resolved = self.parse_dollar()?;
                    value.push_str(&resolved);
                }
                Some(ch) => {
                    value.push(ch);
                    self.bump();
                }
            }
        }

        // After the closing quote: optional spaces/tabs and a `#` comment only.
        self.skip_hspace();
        if self.peek() == Some('#') {
            self.skip_to_eol();
        }
        match self.peek() {
            None => Ok(value),
            Some('\n') => {
                self.bump();
                Ok(value)
            }
            Some(_) => Err(DotenvError::MalformedLine {
                line: self.line,
                message: "unexpected characters after closing quote".to_string(),
            }),
        }
    }

    fn parse_unquoted(&mut self, leading_ws: bool) -> Result<String, DotenvError> {
        let mut value = String::new();
        let mut previous_was_ws = leading_ws;
        loop {
            match self.peek() {
                None => break,
                Some('\n') => {
                    self.bump();
                    break;
                }
                Some('#') if previous_was_ws => {
                    self.skip_to_eol();
                    if self.peek() == Some('\n') {
                        self.bump();
                    }
                    break;
                }
                Some('\\') => match self.peek_at(1) {
                    Some('#') => {
                        value.push('#');
                        self.pos += 2;
                        previous_was_ws = false;
                    }
                    Some('$') => {
                        value.push('$');
                        self.pos += 2;
                        previous_was_ws = false;
                    }
                    _ => {
                        value.push('\\');
                        self.bump();
                        previous_was_ws = false;
                    }
                },
                Some('$') => {
                    let resolved = self.parse_dollar()?;
                    value.push_str(&resolved);
                    previous_was_ws = false;
                }
                Some(ch) => {
                    previous_was_ws = ch == ' ' || ch == '\t';
                    value.push(ch);
                    self.bump();
                }
            }
        }
        Ok(value.trim_end().to_string())
    }

    /// Parses an interpolation sequence starting at the current `$`.
    fn parse_dollar(&mut self) -> Result<String, DotenvError> {
        self.bump(); // '$'
        match self.peek() {
            Some('{') => {
                self.bump();
                let mut name = String::new();
                loop {
                    match self.peek() {
                        None | Some('\n') => {
                            return Err(DotenvError::Interpolation(
                                "unterminated ${...} variable reference".to_string(),
                            ));
                        }
                        Some('}') => {
                            self.bump();
                            break;
                        }
                        Some(ch) => {
                            name.push(ch);
                            self.bump();
                        }
                    }
                }
                if !is_valid_name(&name) {
                    return Err(DotenvError::Interpolation(format!(
                        "invalid variable name '{}' in ${{...}} reference",
                        name
                    )));
                }
                Ok(self.lookup(&name))
            }
            Some(ch) if ch.is_ascii_alphabetic() || ch == '_' => {
                let mut name = String::new();
                while let Some(next) = self.peek() {
                    if next.is_ascii_alphanumeric() || next == '_' {
                        name.push(next);
                        self.bump();
                    } else {
                        break;
                    }
                }
                Ok(self.lookup(&name))
            }
            _ => Ok("$".to_string()),
        }
    }

    fn lookup(&self, name: &str) -> String {
        self.vars
            .get(name)
            .or_else(|| self.env.get(name))
            .cloned()
            .unwrap_or_default()
    }
}

fn is_valid_key(key: &str) -> bool {
    let mut chars = key.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return false,
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-'))
}

fn is_valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return false,
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}
