#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! English word inflections shaped like the Python `inflection` package
//! (itself a port of Ruby on Rails' inflector).
//!
//! The crate is a set of free functions with no global state and no mutable
//! registry. The plural, singular, irregular and uncountable tables are
//! constants, so every function is deterministic and cheap to call.
//!
//! ```
//! use inflect::{
//!     camelize, classify, dasherize, humanize, ordinalize, parameterize, pluralize,
//!     singularize, tableize, titleize, underscore,
//! };
//!
//! assert_eq!(pluralize("person"), "people");
//! assert_eq!(singularize("categories"), "category");
//! assert_eq!(camelize("active_record/errors", true), "ActiveRecord::Errors");
//! assert_eq!(underscore("HTMLTidy"), "html_tidy");
//! assert_eq!(dasherize("puni_puni"), "puni-puni");
//! assert_eq!(humanize("author_id"), "Author");
//! assert_eq!(titleize("x-men: the last stand"), "X Men: The Last Stand");
//! assert_eq!(tableize("fancyCategory"), "fancy_categories");
//! assert_eq!(classify("admin/posts"), "Admin::Post");
//! assert_eq!(ordinalize("21"), "21st");
//! assert_eq!(parameterize("Café Münster", "_"), "cafe_munster");
//! ```
//!
//! # Rules
//!
//! `pluralize` and `singularize` apply ordered suffix rules ported from
//! `inflection` 0.6.1. Irregular pairs come first (in this order: `foot`,
//! `mongoose`, `goose`, `zombie`, `cow`, `move`, `sex`, `child`, `human`,
//! `man`, `person`), then the regular rules. Matched letters keep their
//! original case while inserted letters are lowercase, which mirrors the
//! case-insensitive regular expressions in the Python package
//! (`Person` becomes `People`, `City` becomes `Cities`).
//!
//! Uncountables are `equipment`, `fish`, `information`, `jeans`, `money`,
//! `pasta`, `rice`, `series`, `sheep`, `species`, `diabetes`, plus `police`
//! and `news` as required by the crate contract.
//!
//! # Divergences and limits
//!
//! - English only; there is no locale data and no user-extensible rule list.
//! - `humanize` strips surrounding underscores before looking for a trailing
//!   `_id`, so `humanize("_id")` returns `"Id"`. It lowercases the remaining
//!   letters, including non-ASCII letters.
//! - `camelize` treats spaces like underscores and maps `/` to `::`
//!   (`camelize("active record", true) == "ActiveRecord"`). With
//!   `uppercase_first_letter == false`, only the first character of the result
//!   is lowercased.
//! - `underscore` maps `::` to `/` before lowercasing.
//! - `titleize` capitalizes the start of every word, but does not treat an
//!   apostrophe as a word break (`"don't stop"` becomes `"Don't Stop"`).
//! - `parameterize` transliterates with `deunicode` (a wider transliteration
//!   than Python's NFKD stripping; for example `ß` becomes `ss`) and replaces
//!   every run of non-ASCII-alphanumeric characters, including `-` and `_`,
//!   with the separator.
//! - Only rule-derived English plurals are handled. Words outside the
//!   irregular table and suffix rules follow the regular rules.

/// Irregular `(singular, plural)` pairs in the order the upstream rule table
/// applies them (later `_irregular` calls are inserted at the front).
const IRREGULARS: &[(&str, &str)] = &[
    ("foot", "feet"),
    ("mongoose", "mongooses"),
    ("goose", "geese"),
    ("zombie", "zombies"),
    ("cow", "kine"),
    ("move", "moves"),
    ("sex", "sexes"),
    ("child", "children"),
    ("human", "humans"),
    ("man", "men"),
    ("person", "people"),
];

/// Words with the same singular and plural form.
const UNCOUNTABLES: &[&str] = &[
    "diabetes",
    "equipment",
    "fish",
    "information",
    "jeans",
    "money",
    "news",
    "pasta",
    "police",
    "rice",
    "series",
    "sheep",
    "species",
];

fn is_uncountable(word: &str) -> bool {
    UNCOUNTABLES
        .iter()
        .any(|candidate| word.eq_ignore_ascii_case(candidate))
}

fn first_char(s: &str) -> char {
    s.chars().next().unwrap_or('\0')
}

fn ends_ci(chars: &[char], suffix: &str) -> bool {
    let mut suffix_chars = suffix.chars().rev();
    let mut chars_iter = chars.iter().rev();
    loop {
        match suffix_chars.next() {
            Some(expected) => match chars_iter.next() {
                Some(actual) if actual.eq_ignore_ascii_case(&expected) => {}
                _ => return false,
            },
            None => return true,
        }
    }
}

fn is_vowel_or_y(ch: char) -> bool {
    matches!(ch.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// Joins `prefix`, `captured` and `literal` into one string.
fn assemble(prefix: &[char], captured: &[char], literal: &str) -> String {
    let mut out = String::with_capacity(prefix.len() + captured.len() + literal.len());
    out.extend(prefix.iter());
    out.extend(captured.iter());
    out.push_str(literal);
    out
}

/// Joins `prefix` and `literal` into one string.
fn assemble_str(prefix: &[char], literal: &str) -> String {
    let mut out = String::with_capacity(prefix.len() + literal.len());
    out.extend(prefix.iter());
    out.push_str(literal);
    out
}

fn prefix_str(chars: &[char], len: usize) -> String {
    chars[..len].iter().collect()
}

/// Matches a suffix made of one captured first letter plus `rest`
/// (case-insensitively) and returns `prefix + original first letter + new_rest`.
fn swap_first(chars: &[char], pattern_first: char, rest: &str, new_rest: &str) -> Option<String> {
    let total = 1 + rest.chars().count();
    if chars.len() < total {
        return None;
    }
    let start = chars.len() - total;
    if !chars[start].eq_ignore_ascii_case(&pattern_first) {
        return None;
    }
    if !ends_ci(&chars[start + 1..], rest) {
        return None;
    }
    Some(assemble(
        &chars[..start],
        &chars[start..start + 1],
        new_rest,
    ))
}

/// Matches a suffix whose first letter must be exactly `first_lower` or
/// `first_upper` (upstream's `cow`/`kine` rules are case-sensitive in the
/// first letter) and whose `rest` is matched case-insensitively.
fn match_first_exact(
    chars: &[char],
    first_lower: char,
    first_upper: char,
    rest: &str,
) -> Option<usize> {
    let total = 1 + rest.chars().count();
    if chars.len() < total {
        return None;
    }
    let start = chars.len() - total;
    let first = chars[start];
    if first != first_lower && first != first_upper {
        return None;
    }
    if !ends_ci(&chars[start + 1..], rest) {
        return None;
    }
    Some(start)
}

fn kine_stays(chars: &[char]) -> Option<String> {
    let start = match_first_exact(chars, 'k', 'K', "ine")?;
    let replacement = if chars[start] == 'K' { "Kine" } else { "kine" };
    Some(assemble_str(&chars[..start], replacement))
}

fn cow_to_kine(chars: &[char]) -> Option<String> {
    let start = match_first_exact(chars, 'c', 'C', "ow")?;
    let replacement = if chars[start] == 'C' { "Kine" } else { "kine" };
    Some(assemble_str(&chars[..start], replacement))
}

fn kine_to_cow(chars: &[char]) -> Option<String> {
    let start = match_first_exact(chars, 'k', 'K', "ine")?;
    let replacement = if chars[start] == 'K' { "Cow" } else { "cow" };
    Some(assemble_str(&chars[..start], replacement))
}

fn irregular_plural(chars: &[char]) -> Option<String> {
    for &(singular, plural) in IRREGULARS {
        if singular == "cow" {
            if let Some(out) = kine_stays(chars) {
                return Some(out);
            }
            if let Some(out) = cow_to_kine(chars) {
                return Some(out);
            }
            continue;
        }
        // The plural form stays plural, but its tail is normalized to the
        // lowercase spelling of the rule while the first letter is kept.
        if let Some(out) = swap_first(chars, first_char(plural), &plural[1..], &plural[1..]) {
            return Some(out);
        }
        if let Some(out) = swap_first(chars, first_char(singular), &singular[1..], &plural[1..]) {
            return Some(out);
        }
    }
    None
}

fn irregular_singular(chars: &[char]) -> Option<String> {
    for &(singular, plural) in IRREGULARS {
        if singular == "cow" {
            if let Some(out) = kine_to_cow(chars) {
                return Some(out);
            }
            continue;
        }
        if let Some(out) = swap_first(chars, first_char(plural), &plural[1..], &singular[1..]) {
            return Some(out);
        }
    }
    None
}

/// Returns the plural form of an English word.
///
/// Uncountables and empty input are returned unchanged. Irregular pairs take
/// precedence over the regular suffix rules; the case of matched letters is
/// preserved.
///
/// ```
/// assert_eq!(inflect::pluralize("person"), "people");
/// assert_eq!(inflect::pluralize("quiz"), "quizzes");
/// assert_eq!(inflect::pluralize("sheep"), "sheep");
/// assert_eq!(inflect::pluralize("red_ball"), "red_balls");
/// ```
pub fn pluralize(word: &str) -> String {
    if word.is_empty() || is_uncountable(word) {
        return word.to_string();
    }
    let c: Vec<char> = word.chars().collect();
    let n = c.len();

    if let Some(out) = irregular_plural(&c) {
        return out;
    }

    // 1. (quiz)$ -> \1zes
    if ends_ci(&c, "quiz") {
        return assemble(&c[..n - 4], &c[n - 4..], "zes");
    }
    // 2. ^(oxen)$ -> \1
    if word.eq_ignore_ascii_case("oxen") {
        return word.to_string();
    }
    // 3. ^(ox)$ -> \1en
    if word.eq_ignore_ascii_case("ox") {
        return assemble_str(&c, "en");
    }
    // 4. (m|l)ice$ -> \1ice
    if ends_ci(&c, "mice") || ends_ci(&c, "lice") {
        return assemble(&c[..n - 4], &c[n - 4..n - 3], "ice");
    }
    // 5. (m|l)ouse$ -> \1ice
    if ends_ci(&c, "mouse") || ends_ci(&c, "louse") {
        return assemble(&c[..n - 5], &c[n - 5..n - 4], "ice");
    }
    // 6. (passer)s?by$ -> \1sby
    if ends_ci(&c, "passersby") {
        return assemble(&c[..n - 9], &c[n - 9..n - 3], "sby");
    }
    if ends_ci(&c, "passerby") {
        return assemble(&c[..n - 8], &c[n - 8..n - 2], "sby");
    }
    // 7. (matr|vert|ind)(?:ix|ex)$ -> \1ices
    for suffix in ["matrix", "matrex", "vertix", "vertex", "indix", "index"] {
        if ends_ci(&c, suffix) {
            let l = suffix.len();
            return assemble(&c[..n - l], &c[n - l..n - 2], "ices");
        }
    }
    // 8. (x|ch|ss|sh)$ -> \1es
    for suffix in ["x", "ch", "ss", "sh"] {
        if ends_ci(&c, suffix) {
            let l = suffix.len();
            return assemble(&c[..n - l], &c[n - l..], "es");
        }
    }
    // 9. ([^aeiouy]|qu)y$ -> \1ies
    if n >= 2 && c[n - 1].eq_ignore_ascii_case(&'y') {
        if n >= 3 && c[n - 3].eq_ignore_ascii_case(&'q') && c[n - 2].eq_ignore_ascii_case(&'u') {
            return assemble(&c[..n - 3], &c[n - 3..n - 1], "ies");
        }
        if !is_vowel_or_y(c[n - 2]) {
            return assemble(&c[..n - 2], &c[n - 2..n - 1], "ies");
        }
    }
    // 10. (hive)$ -> \1s
    if ends_ci(&c, "hive") {
        return assemble(&c[..n - 4], &c[n - 4..], "s");
    }
    // 11. ([lr])f$ -> \1ves
    if n >= 2
        && c[n - 1].eq_ignore_ascii_case(&'f')
        && (c[n - 2].eq_ignore_ascii_case(&'l') || c[n - 2].eq_ignore_ascii_case(&'r'))
    {
        return assemble(&c[..n - 2], &c[n - 2..n - 1], "ves");
    }
    // 12. ([^f])fe$ -> \1ves
    if n >= 3 && ends_ci(&c, "fe") && !c[n - 3].eq_ignore_ascii_case(&'f') {
        return assemble(&c[..n - 3], &c[n - 3..n - 2], "ves");
    }
    // 13. sis$ -> ses
    if ends_ci(&c, "sis") {
        return assemble(&c[..n - 3], &[], "ses");
    }
    // 14. ([ti])a$ -> \1a
    if n >= 2
        && c[n - 1].eq_ignore_ascii_case(&'a')
        && (c[n - 2].eq_ignore_ascii_case(&'t') || c[n - 2].eq_ignore_ascii_case(&'i'))
    {
        return assemble(&c[..n - 2], &c[n - 2..n - 1], "a");
    }
    // 15. ([ti])um$ -> \1a
    if n >= 3
        && ends_ci(&c, "um")
        && (c[n - 3].eq_ignore_ascii_case(&'t') || c[n - 3].eq_ignore_ascii_case(&'i'))
    {
        return assemble(&c[..n - 3], &c[n - 3..n - 2], "a");
    }
    // 16. (buffal|potat|tomat)o$ -> \1oes
    for suffix in ["buffalo", "potato", "tomato"] {
        if ends_ci(&c, suffix) {
            let l = suffix.len();
            return assemble(&c[..n - l], &c[n - l..n - 1], "oes");
        }
    }
    // 17. (bu)s$ -> \1ses
    if ends_ci(&c, "bus") {
        return assemble(&c[..n - 3], &c[n - 3..n - 1], "ses");
    }
    // 18. (alias|status|bias|atlas|(?:^|_)gas)$ -> \1es
    for suffix in ["alias", "status", "bias", "atlas"] {
        if ends_ci(&c, suffix) {
            let l = suffix.len();
            return assemble(&c[..n - l], &c[n - l..], "es");
        }
    }
    if word.eq_ignore_ascii_case("gas") {
        return assemble_str(&c, "es");
    }
    if ends_ci(&c, "_gas") {
        return assemble(&c[..n - 4], &c[n - 4..], "es");
    }
    // 19. (octop|vir)i$ -> \1i
    for suffix in ["octopi", "viri"] {
        if ends_ci(&c, suffix) {
            let l = suffix.len();
            return assemble(&c[..n - l], &c[n - l..n - 1], "i");
        }
    }
    // 20. (octop|vir)us$ -> \1i
    for suffix in ["octopus", "virus"] {
        if ends_ci(&c, suffix) {
            let l = suffix.len();
            return assemble(&c[..n - l], &c[n - l..n - 2], "i");
        }
    }
    // 21. ^(ax|test)is$ -> \1es
    if word.eq_ignore_ascii_case("axis") {
        return assemble(&[], &c[..2], "es");
    }
    if word.eq_ignore_ascii_case("testis") {
        return assemble(&[], &c[..4], "es");
    }
    // 22. s$ -> s
    if c[n - 1].eq_ignore_ascii_case(&'s') {
        return assemble(&c[..n - 1], &[], "s");
    }
    // 23. $ -> s
    assemble(&c, &[], "s")
}

/// Returns the singular form of an English word.
///
/// Uncountables and empty input are returned unchanged. Irregular pairs take
/// precedence over the regular suffix rules; the case of matched letters is
/// preserved.
///
/// ```
/// assert_eq!(inflect::singularize("people"), "person");
/// assert_eq!(inflect::singularize("matrices"), "matrix");
/// assert_eq!(inflect::singularize("sheep"), "sheep");
/// assert_eq!(inflect::singularize("admin/posts"), "admin/post");
/// ```
pub fn singularize(word: &str) -> String {
    if word.is_empty() || is_uncountable(word) {
        return word.to_string();
    }
    let c: Vec<char> = word.chars().collect();
    let n = c.len();

    if let Some(out) = irregular_singular(&c) {
        return out;
    }

    // 1. (database)s$ -> \1
    if ends_ci(&c, "databases") {
        return prefix_str(&c, n - 1);
    }
    // 2. (quiz)zes$ -> \1
    if ends_ci(&c, "quizzes") {
        return prefix_str(&c, n - 3);
    }
    // 3. (matr)ices$ -> \1ix
    if ends_ci(&c, "matrices") {
        return assemble(&c[..n - 8], &c[n - 8..n - 4], "ix");
    }
    // 4. (vert|ind)ices$ -> \1ex
    if ends_ci(&c, "vertices") {
        return assemble(&c[..n - 8], &c[n - 8..n - 4], "ex");
    }
    if ends_ci(&c, "indices") {
        return assemble(&c[..n - 7], &c[n - 7..n - 4], "ex");
    }
    // 5. (passer)sby$ -> \1by
    if ends_ci(&c, "passersby") {
        return assemble(&c[..n - 9], &c[n - 9..n - 3], "by");
    }
    // 6. ^(ox)en -> \1 (prefix match, as in upstream)
    if n >= 4
        && c[0].eq_ignore_ascii_case(&'o')
        && c[1].eq_ignore_ascii_case(&'x')
        && c[2].eq_ignore_ascii_case(&'e')
        && c[3].eq_ignore_ascii_case(&'n')
    {
        let rest: String = c[4..].iter().collect();
        return assemble(&[], &c[..2], &rest);
    }
    // 7. (alias|status|bias|atlas|(?:^|_)gas)(es)?$ -> \1
    for suffix in ["aliases", "statuses", "biases", "atlases"] {
        if ends_ci(&c, suffix) {
            return prefix_str(&c, n - 2);
        }
    }
    for suffix in ["alias", "status", "bias", "atlas"] {
        if ends_ci(&c, suffix) {
            return word.to_string();
        }
    }
    if word.eq_ignore_ascii_case("gases") || ends_ci(&c, "_gases") {
        return prefix_str(&c, n - 2);
    }
    if word.eq_ignore_ascii_case("gas") || ends_ci(&c, "_gas") {
        return word.to_string();
    }
    // 8. (octop|vir)(us|i)$ -> \1us
    for (suffix, tail) in [
        ("octopus", 2usize),
        ("octopi", 1),
        ("virus", 2),
        ("viri", 1),
    ] {
        if ends_ci(&c, suffix) {
            let l = suffix.len();
            return assemble(&c[..n - l], &c[n - l..n - tail], "us");
        }
    }
    // 9. ^(a)x[ie]s$ -> \1xis
    if word.eq_ignore_ascii_case("axis") || word.eq_ignore_ascii_case("axes") {
        return assemble(&[], &c[..1], "xis");
    }
    // 10. (cris|test)(is|es)$ -> \1is
    for suffix in ["crisis", "crises", "testis", "testes"] {
        if ends_ci(&c, suffix) {
            return assemble(&c[..n - 6], &c[n - 6..n - 2], "is");
        }
    }
    // 11. (shoe)s$ -> \1
    if ends_ci(&c, "shoes") {
        return prefix_str(&c, n - 1);
    }
    // 12. (o)es$ -> \1
    if ends_ci(&c, "oes") {
        return prefix_str(&c, n - 2);
    }
    // 13. (bus)(es)?$ -> \1
    if ends_ci(&c, "buses") {
        return prefix_str(&c, n - 2);
    }
    if ends_ci(&c, "bus") {
        return word.to_string();
    }
    // 14. (m|l)ice$ -> \1ouse
    if ends_ci(&c, "mice") || ends_ci(&c, "lice") {
        return assemble(&c[..n - 4], &c[n - 4..n - 3], "ouse");
    }
    // 15. (x|ch|ss|sh)es$ -> \1
    for suffix in ["xes", "ches", "sses", "shes"] {
        if ends_ci(&c, suffix) {
            return prefix_str(&c, n - 2);
        }
    }
    // 16. (m)ovies$ -> \1ovie
    if ends_ci(&c, "movies") {
        return assemble(&c[..n - 6], &c[n - 6..n - 5], "ovie");
    }
    // 17. (s)eries$ -> \1eries
    if ends_ci(&c, "series") {
        return assemble(&c[..n - 6], &c[n - 6..n - 5], "eries");
    }
    // 18. ([^aeiouy]|qu)ies$ -> \1y
    if n >= 5 && ends_ci(&c, "quies") {
        return assemble(&c[..n - 5], &c[n - 5..n - 3], "y");
    }
    if n >= 4 && ends_ci(&c, "ies") && !is_vowel_or_y(c[n - 4]) {
        return assemble(&c[..n - 4], &c[n - 4..n - 3], "y");
    }
    // 19. (reserve)s$ -> \1
    if ends_ci(&c, "reserves") {
        return prefix_str(&c, n - 1);
    }
    // 20. ([lr])ves$ -> \1f
    if n >= 4
        && ends_ci(&c, "ves")
        && (c[n - 4].eq_ignore_ascii_case(&'l') || c[n - 4].eq_ignore_ascii_case(&'r'))
    {
        return assemble(&c[..n - 4], &c[n - 4..n - 3], "f");
    }
    // 21. (tive)s$ -> \1
    if ends_ci(&c, "tives") {
        return prefix_str(&c, n - 1);
    }
    // 22. (hive)s$ -> \1
    if ends_ci(&c, "hives") {
        return prefix_str(&c, n - 1);
    }
    // 23. ([^f])ves$ -> \1fe
    if n >= 4 && ends_ci(&c, "ves") && !c[n - 4].eq_ignore_ascii_case(&'f') {
        return assemble(&c[..n - 4], &c[n - 4..n - 3], "fe");
    }
    // 24. (t)he(sis|ses)$ -> \1hesis
    if ends_ci(&c, "thesis") || ends_ci(&c, "theses") {
        return assemble(&c[..n - 6], &c[n - 6..n - 5], "hesis");
    }
    // 25. (s)ynop(sis|ses)$ -> \1ynopsis
    if ends_ci(&c, "synopsis") || ends_ci(&c, "synopses") {
        return assemble(&c[..n - 8], &c[n - 8..n - 7], "ynopsis");
    }
    // 26. (p)rogno(sis|ses)$ -> \1rognosis
    if ends_ci(&c, "prognosis") || ends_ci(&c, "prognoses") {
        return assemble(&c[..n - 9], &c[n - 9..n - 8], "rognosis");
    }
    // 27. (p)arenthe(sis|ses)$ -> \1arenthesis
    if ends_ci(&c, "parenthesis") || ends_ci(&c, "parentheses") {
        return assemble(&c[..n - 11], &c[n - 11..n - 10], "arenthesis");
    }
    // 28. (d)iagno(sis|ses)$ -> \1iagnosis
    if ends_ci(&c, "diagnosis") || ends_ci(&c, "diagnoses") {
        return assemble(&c[..n - 9], &c[n - 9..n - 8], "iagnosis");
    }
    // 29. (b)a(sis|ses)$ -> \1asis
    if ends_ci(&c, "basis") || ends_ci(&c, "bases") {
        return assemble(&c[..n - 5], &c[n - 5..n - 4], "asis");
    }
    // 30. (a)naly(sis|ses)$ -> \1nalysis
    if ends_ci(&c, "analysis") || ends_ci(&c, "analyses") {
        return assemble(&c[..n - 8], &c[n - 8..n - 7], "nalysis");
    }
    // 31. ([ti])a$ -> \1um
    if n >= 2
        && c[n - 1].eq_ignore_ascii_case(&'a')
        && (c[n - 2].eq_ignore_ascii_case(&'t') || c[n - 2].eq_ignore_ascii_case(&'i'))
    {
        return assemble(&c[..n - 2], &c[n - 2..n - 1], "um");
    }
    // 32. (n)ews$ -> \1ews
    if ends_ci(&c, "news") {
        return assemble(&c[..n - 4], &c[n - 4..n - 3], "ews");
    }
    // 33. (ss)$ -> \1
    if ends_ci(&c, "ss") {
        return word.to_string();
    }
    // 34. s$ -> (empty)
    if c[n - 1].eq_ignore_ascii_case(&'s') {
        return prefix_str(&c, n - 1);
    }
    word.to_string()
}

/// Converts a string to CamelCase.
///
/// With `uppercase_first_letter` set to `true` the result is UpperCamelCase;
/// with `false` the first character of the result is lowercased. Spaces are
/// treated like underscores and `/` separates namespaces (`::`). Underscores
/// are removed and the following character is upper-cased.
///
/// ```
/// assert_eq!(inflect::camelize("active_record", true), "ActiveRecord");
/// assert_eq!(inflect::camelize("active_record", false), "activeRecord");
/// assert_eq!(inflect::camelize("active_record/errors", true), "ActiveRecord::Errors");
/// assert_eq!(inflect::camelize("active record", true), "ActiveRecord");
/// ```
pub fn camelize(word: &str, uppercase_first_letter: bool) -> String {
    let mut result = String::with_capacity(word.len() + 4);
    for (index, segment) in word.split('/').enumerate() {
        if index > 0 {
            result.push_str("::");
        }
        push_camelize_segment(segment, &mut result);
    }
    if !uppercase_first_letter {
        if let Some(first) = result.chars().next() {
            let lowered: String = first.to_lowercase().collect();
            result.replace_range(..first.len_utf8(), &lowered);
        }
    }
    result
}

fn push_camelize_segment(segment: &str, out: &mut String) {
    let mut chars = segment.chars();
    let mut upper_next = true;
    while let Some(raw) = chars.next() {
        let ch = if raw == ' ' { '_' } else { raw };
        if ch == '_' {
            match chars.next() {
                Some(next_raw) => {
                    let next = if next_raw == ' ' { '_' } else { next_raw };
                    out.extend(next.to_uppercase());
                    upper_next = false;
                }
                None => out.push('_'),
            }
        } else if upper_next {
            out.extend(ch.to_uppercase());
            upper_next = false;
        } else {
            out.push(ch);
        }
    }
}

/// Makes an underscored, lowercase form of a CamelCase name.
///
/// Upper-case runs are split before the last capital of the run (`HTMLTidy`
/// becomes `html_tidy`), lower-case/digit to upper-case transitions get an
/// underscore, hyphens become underscores, `::` becomes `/`, and the result is
/// lowercased.
///
/// ```
/// assert_eq!(inflect::underscore("ActiveRecord::Errors"), "active_record/errors");
/// assert_eq!(inflect::underscore("HTMLTidy"), "html_tidy");
/// assert_eq!(inflect::underscore("SSLError"), "ssl_error");
/// ```
pub fn underscore(word: &str) -> String {
    let chars: Vec<char> = word.chars().collect();
    let mut out = String::with_capacity(word.len() + 4);
    let mut previous: Option<char> = None;
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if let Some(prev) = previous {
            if (prev.is_ascii_lowercase() || prev.is_ascii_digit()) && ch.is_ascii_uppercase() {
                out.push('_');
            }
        }
        if ch == '-' {
            out.push('_');
            previous = Some('_');
            i += 1;
            continue;
        }
        if ch == ':' && i + 1 < chars.len() && chars[i + 1] == ':' {
            out.push('/');
            previous = Some('/');
            i += 2;
            continue;
        }
        out.push(ch);
        previous = Some(ch);
        if ch.is_ascii_uppercase()
            && i + 2 < chars.len()
            && chars[i + 1].is_ascii_uppercase()
            && chars[i + 2].is_ascii_lowercase()
        {
            out.push('_');
            previous = Some('_');
        }
        i += 1;
    }
    out.to_lowercase()
}

/// Replaces underscores with dashes.
///
/// ```
/// assert_eq!(inflect::dasherize("puni_puni"), "puni-puni");
/// ```
pub fn dasherize(word: &str) -> String {
    word.replace('_', "-")
}

/// Turns a name into a human-readable phrase.
///
/// Surrounding underscores are stripped, a trailing `_id` is removed, remaining
/// underscores become spaces, the text is lowercased, and the first character
/// is upper-cased.
///
/// ```
/// assert_eq!(inflect::humanize("employee_salary"), "Employee salary");
/// assert_eq!(inflect::humanize("author_id"), "Author");
/// assert_eq!(inflect::humanize("_id"), "Id");
/// ```
pub fn humanize(word: &str) -> String {
    let trimmed = word.trim_matches('_');
    let without_id = trimmed.strip_suffix("_id").unwrap_or(trimmed);
    let mut spaced = String::with_capacity(without_id.len());
    for ch in without_id.chars() {
        spaced.push(if ch == '_' { ' ' } else { ch });
    }
    let mut lowered = spaced.to_lowercase();
    if let Some(first) = lowered.chars().next() {
        let upper: String = first.to_uppercase().collect();
        lowered.replace_range(..first.len_utf8(), &upper);
    }
    lowered
}

/// Capitalizes every word of a phrase like a title.
///
/// The input is first underscored and humanized; underscores, hyphens and
/// "::" are handled by that pipeline, `:` and other punctuation are kept, and
/// every alphanumeric word start is upper-cased.
///
/// ```
/// assert_eq!(inflect::titleize("man from the boondocks"), "Man From The Boondocks");
/// assert_eq!(inflect::titleize("x-men: the last stand"), "X Men: The Last Stand");
/// assert_eq!(inflect::titleize("raiders_of_the_lost_ark"), "Raiders Of The Lost Ark");
/// ```
pub fn titleize(word: &str) -> String {
    let normalized = lowercase_ordinal_suffixes(word);
    let base = humanize(&underscore(&normalized));
    let mut out = String::with_capacity(base.len());
    let mut capitalize_next = true;
    for ch in base.chars() {
        if ch.is_alphanumeric() {
            if capitalize_next {
                out.extend(ch.to_uppercase());
            } else {
                out.push(ch);
            }
            capitalize_next = false;
        } else {
            out.push(ch);
            // An apostrophe does not start a new word: "don't" -> "Don't".
            capitalize_next = ch != '\'';
        }
    }
    out
}

/// Lowercases ordinal suffixes attached to a number (`2ND` -> `2nd`), matching
/// the pre-pass of upstream `titleize`. A suffix counts at a word boundary or
/// right before a CamelCase word (`2NDPlace` -> `2ndPlace`).
fn lowercase_ordinal_suffixes(word: &str) -> String {
    let chars: Vec<char> = word.chars().collect();
    let mut out = String::with_capacity(word.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            for &digit in &chars[start..i] {
                out.push(digit);
            }
            let preceded_by_digit = start > 0 && chars[start - 1].is_ascii_digit();
            if !preceded_by_digit && i + 1 < chars.len() {
                let first = chars[i].to_ascii_lowercase();
                let second = chars[i + 1].to_ascii_lowercase();
                let is_ordinal = matches!(
                    (first, second),
                    ('s', 't') | ('n', 'd') | ('r', 'd') | ('t', 'h')
                );
                if is_ordinal {
                    let after = i + 2;
                    let at_boundary = after >= chars.len()
                        || !(chars[after].is_alphanumeric() || chars[after] == '_')
                        || (chars[after].is_uppercase()
                            && after + 1 < chars.len()
                            && chars[after + 1].is_lowercase());
                    if at_boundary {
                        out.push(first);
                        out.push(second);
                        i += 2;
                    }
                }
            }
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// Creates the plural name of a table from a class or entity name.
///
/// ```
/// assert_eq!(inflect::tableize("RawScaledScorer"), "raw_scaled_scorers");
/// assert_eq!(inflect::tableize("egg_and_ham"), "egg_and_hams");
/// assert_eq!(inflect::tableize("fancyCategory"), "fancy_categories");
/// ```
pub fn tableize(class_name: &str) -> String {
    pluralize(&underscore(class_name))
}

/// Creates a CamelCase class name from a table or entity name.
///
/// ```
/// assert_eq!(inflect::classify("egg_and_hams"), "EggAndHam");
/// assert_eq!(inflect::classify("posts"), "Post");
/// assert_eq!(inflect::classify("admin/posts"), "Admin::Post");
/// ```
pub fn classify(table_name: &str) -> String {
    camelize(&singularize(table_name), true)
}

/// Appends an English ordinal suffix to the trailing digits of `input`.
///
/// Finds the trailing run of ASCII digits and appends `st`, `nd`, `rd` or
/// `th`; inputs without trailing digits are returned unchanged.
///
/// ```
/// assert_eq!(inflect::ordinalize("1"), "1st");
/// assert_eq!(inflect::ordinalize("11"), "11th");
/// assert_eq!(inflect::ordinalize("abc1"), "abc1st");
/// assert_eq!(inflect::ordinalize("abc"), "abc");
/// ```
pub fn ordinalize(input: &str) -> String {
    let digit_start = input
        .char_indices()
        .rev()
        .take_while(|(_, ch)| ch.is_ascii_digit())
        .last()
        .map(|(idx, _)| idx);
    let Some(start) = digit_start else {
        return input.to_string();
    };
    let digits = &input[start..];
    let bytes = digits.as_bytes();
    let last_digit = bytes[bytes.len() - 1] - b'0';
    let last_two = if bytes.len() >= 2 {
        (bytes[bytes.len() - 2] - b'0') * 10 + last_digit
    } else {
        last_digit
    };
    let suffix = if (11..=13).contains(&last_two) {
        "th"
    } else {
        match last_digit {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    };
    let mut out = String::with_capacity(input.len() + suffix.len());
    out.push_str(input);
    out.push_str(suffix);
    out
}

/// Transforms a phrase into a URL-friendly parameter.
///
/// The input is transliterated to ASCII with `deunicode`, lowercased, and
/// every run of non-alphanumeric characters is replaced with `separator`.
/// Leading and trailing copies of `separator` are trimmed and repeats
/// collapse. The separator is matched as literal text, so an alphanumeric
/// separator can trim matching letters at the edges of the slug (`"xray"`
/// with separator `"x"` gives `"ray"`). An empty separator joins the words.
///
/// ```
/// assert_eq!(inflect::parameterize("Donald E. Knuth", "-"), "donald-e-knuth");
/// assert_eq!(inflect::parameterize("Café Münster", "_"), "cafe_munster");
/// assert_eq!(inflect::parameterize("foo bar", ""), "foobar");
/// ```
pub fn parameterize(input: &str, separator: &str) -> String {
    let transliterated = deunicode::deunicode(input);
    let mut out = String::with_capacity(transliterated.len());
    let mut in_run = false;
    for ch in transliterated.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            in_run = false;
        } else if !in_run {
            out.push_str(separator);
            in_run = true;
        }
    }
    if !separator.is_empty() {
        let mut start = 0;
        while out[start..].starts_with(separator) {
            start += separator.len();
        }
        let mut end = out.len();
        while end >= start + separator.len() && out[..end].ends_with(separator) {
            end -= separator.len();
        }
        if start > 0 || end < out.len() {
            return out[start..end].to_string();
        }
    }
    out
}
