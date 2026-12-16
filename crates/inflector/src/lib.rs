//! ActiveSupport-style English inflections for Rust.
//!
//! This crate ports the default English inflections of Rails'
//! `ActiveSupport::Inflector` as free functions with no global state:
//! [`pluralize`], [`singularize`], [`camelize`], [`underscore`], [`humanize`],
//! [`titleize`], [`tableize`], [`classify`], [`dasherize`], [`demodulize`],
//! [`deconstantize`], [`foreign_key`], [`parameterize`] and [`ordinalize`].
//!
//! ```
//! use inflector::{camelize, classify, parameterize, pluralize, underscore};
//!
//! assert_eq!(pluralize("category"), "categories");
//! assert_eq!(pluralize("salesperson"), "salespeople");
//! assert_eq!(camelize("active_record/errors"), "ActiveRecord::Errors");
//! assert_eq!(underscore("ActiveRecord::Errors"), "active_record/errors");
//! assert_eq!(classify("admin/posts"), "Admin::Post");
//! assert_eq!(parameterize("Donald E. Knuth", "-"), "donald-e-knuth");
//! ```
//!
//! # Ported behaviour
//!
//! The plural and singular rules, irregulars and uncountables mirror
//! ActiveSupport's frozen English rule set (see `inflections.rb` in Rails):
//! suffix rules are tried from the most specific to the fallback `/s$/` and
//! default `+s` rules, with word-boundary uncountable checks so `"my money"`
//! and `"funky jeans"` stay unchanged while `"newsletter"` still pluralizes.
//! Multi-word snake_case input inflects its final word (`"red_ball"` ->
//! `"red_balls"`), because the rules are anchored at the end of the string.
//!
//! [`camelize`] and [`underscore`] follow the no-acronym behaviour of
//! ActiveSupport: `"/"` becomes `"::"` and back, acronym runs stay sensible
//! (`"HTMLTidy"` -> `"html_tidy"`, `"SSLError"` -> `"ssl_error"`), and
//! [`camelize_lower`] only lowercases the first character of the upper-camel
//! result (`"active_record"` -> `"activeRecord"`,
//! `"active_record/errors"` -> `"activeRecord::Errors"`).
//!
//! [`humanize`] strips a trailing `"_id"`, replaces underscores with spaces,
//! downcases and capitalizes the first letter. [`titleize`] builds on
//! underscore + humanize and capitalizes word starts while skipping
//! contractions and possessive/bracketed suffixes (`"david's code"` ->
//! `"David's Code"`, `"new name(s)"` -> `"New Name(s)"`).
//!
//! # Divergences and limits
//!
//! - There is no mutable inflector registry: custom rules, locales, human
//!   rules and acronym registrations are not ported. The English defaults are
//!   fixed. (Callers that need custom values can post-process the output.)
//! - [`parameterize`] transliterates to ASCII with `deunicode` and then
//!   replaces every run of non-alphanumeric characters (including `-` and `_`)
//!   with the separator, trimming the ends and collapsing repeats. Rails'
//!   `parameterize` keeps `-` and `_` as word characters; this crate follows
//!   the workspace contract instead (`"Allow_Under_Scores"` with `"-"` ->
//!   `"allow-under-scores"`). Because of `deunicode`, CJK text produces ASCII
//!   transliterations rather than being dropped.
//! - Case normalization is tidy rather than literal: an all-uppercase input
//!   keeps an all-uppercase replacement (`"SEARCH"` -> `"SEARCHES"` instead
//!   of Rails' mixed-case `"SEARCHes"`), and a capitalized input gets a
//!   capitalized replacement.
//! - ActiveSupport rule quirks are kept as-is (`"safe"` -> `"saves"`,
//!   `"human"` -> `"humen"` via the `man`/`men` irregular, `"leaves"` ->
//!   `"leafe"`). Add your own pre-check if you need a different form.
//! - [`ordinalize`] covers integers; Ruby's `ordinal` suffix helper is not
//!   exposed separately.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

const UNCOUNTABLES: &[&str] = &[
    "equipment",
    "information",
    "rice",
    "money",
    "species",
    "series",
    "fish",
    "sheep",
    "jeans",
    "police",
    "news",
];

const IRREGULARS: &[(&str, &str)] = &[
    ("zombie", "zombies"),
    ("move", "moves"),
    ("sex", "sexes"),
    ("child", "children"),
    ("man", "men"),
    ("person", "people"),
];

/// Returns the plural form of an English word.
///
/// ```
/// use inflector::pluralize;
/// assert_eq!(pluralize("post"), "posts");
/// assert_eq!(pluralize("category"), "categories");
/// assert_eq!(pluralize("person"), "people");
/// assert_eq!(pluralize("red_ball"), "red_balls");
/// assert_eq!(pluralize("my money"), "my money");
/// ```
pub fn pluralize(word: &str) -> String {
    if word.is_empty() || uncountable_at_end(word) {
        return word.to_string();
    }

    for &(singular, plural) in IRREGULARS {
        if let Some(out) = plural_irregular(word, singular, plural) {
            return out;
        }
    }

    // /(quiz)$/i -> \1zes
    if ends_with_ci(word, "quiz") {
        return replace_last(word, 4, "quizzes");
    }
    // /^(oxen)$/i -> \1, /^(ox)$/i -> \1en
    if word.eq_ignore_ascii_case("oxen") {
        return match_case("oxen", word);
    }
    if word.eq_ignore_ascii_case("ox") {
        return match_case("oxen", word);
    }
    // /^(m|l)ice$/i -> \1ice, /^(m|l)ouse$/i -> \1ice
    if word.eq_ignore_ascii_case("mice") || word.eq_ignore_ascii_case("lice") {
        return word.to_string();
    }
    if word.eq_ignore_ascii_case("mouse") {
        return match_case("mice", word);
    }
    if word.eq_ignore_ascii_case("louse") {
        return match_case("lice", word);
    }
    // /(matr|vert|ind)(?:ix|ex)$/i -> \1ices
    for stem in ["matr", "vert", "ind"] {
        for ending in ["ix", "ex"] {
            let suffix = format!("{stem}{ending}");
            if ends_with_ci(word, &suffix) {
                return replace_last(word, 2, "ices");
            }
        }
    }
    // /(x|ch|ss|sh)$/i -> \1es
    for suffix in ["x", "ch", "ss", "sh"] {
        if ends_with_ci(word, suffix) {
            return append_suffix(word, "es");
        }
    }
    // /([^aeiouy]|qu)y$/i -> \1ies
    if ends_with_ci(word, "y") {
        let before = &word[..word.len() - 1];
        let prev = before.chars().next_back();
        let consonant = matches!(prev, Some(c) if c.is_ascii_alphabetic() && !is_vowel(c));
        let qu = ends_with_ci(before, "qu");
        if consonant || qu {
            return replace_last(word, 1, "ies");
        }
    }
    // /(hive)$/i -> \1s
    if ends_with_ci(word, "hive") {
        return append_suffix(word, "s");
    }
    // /(?:([^f])fe|([lr])f)$/i -> \1\2ves
    if word.len() >= 3 && ends_with_ci(word, "fe") {
        let before = &word[..word.len() - 2];
        if !matches!(before.chars().next_back(), Some('f') | Some('F')) {
            return replace_last(word, 2, "ves");
        }
    }
    if word.len() >= 2 && (ends_with_ci(word, "lf") || ends_with_ci(word, "rf")) {
        return replace_last(word, 1, "ves");
    }
    // /sis$/i -> ses
    if ends_with_ci(word, "sis") {
        return replace_last(word, 3, "ses");
    }
    // /([ti])a$/i -> \1a (already plural)
    if ends_with_ci(word, "ta") || ends_with_ci(word, "ia") {
        return word.to_string();
    }
    // /([ti])um$/i -> \1a
    if ends_with_ci(word, "tum") || ends_with_ci(word, "ium") {
        return replace_last(word, 2, "a");
    }
    // /(buffal|tomat)o$/i -> \1oes
    if ends_with_ci(word, "buffalo") || ends_with_ci(word, "tomato") {
        return append_suffix(word, "es");
    }
    // /(bu)s$/i -> \1ses
    if ends_with_ci(word, "bus") {
        return append_suffix(word, "es");
    }
    // /(alias|status)$/i -> \1es
    if ends_with_ci(word, "alias") || ends_with_ci(word, "status") {
        return append_suffix(word, "es");
    }
    // /(octop|vir)i$/i -> \1i (already plural)
    if ends_with_ci(word, "octopi") || ends_with_ci(word, "viri") {
        return word.to_string();
    }
    // /(octop|vir)us$/i -> \1i
    if ends_with_ci(word, "octopus") || ends_with_ci(word, "virus") {
        return replace_last(word, 2, "i");
    }
    // /^(ax|test)is$/i -> \1es
    if word.eq_ignore_ascii_case("axis") {
        return match_case("axes", word);
    }
    if word.eq_ignore_ascii_case("testis") {
        return match_case("testes", word);
    }
    // /s$/i -> s
    if ends_with_ci(word, "s") {
        return word.to_string();
    }
    // /$/ -> s
    append_suffix(word, "s")
}

/// Returns the singular form of an English word.
///
/// ```
/// use inflector::singularize;
/// assert_eq!(singularize("posts"), "post");
/// assert_eq!(singularize("categories"), "category");
/// assert_eq!(singularize("people"), "person");
/// assert_eq!(singularize("matrices"), "matrix");
/// assert_eq!(singularize("news"), "news");
/// ```
pub fn singularize(word: &str) -> String {
    if word.is_empty() || uncountable_at_end(word) {
        return word.to_string();
    }

    for &(singular, plural) in IRREGULARS {
        if let Some(out) = singular_irregular(word, singular, plural) {
            return out;
        }
    }

    // /(database)s$/i -> \1
    if ends_with_ci(word, "databases") {
        return replace_last(word, 1, "");
    }
    // /(quiz)zes$/i -> \1
    if ends_with_ci(word, "quizzes") {
        return replace_last(word, 3, "");
    }
    // /(matr)ices$/i -> \1ix, /(vert|ind)ices$/i -> \1ex
    for (stem, ending) in [("matr", "ix"), ("vert", "ex"), ("ind", "ex")] {
        let suffix = format!("{stem}ices");
        if ends_with_ci(word, &suffix) {
            return replace_last(word, 4, ending);
        }
    }
    // /^(ox)en/i -> \1
    if word.eq_ignore_ascii_case("oxen") {
        return match_case("ox", word);
    }
    // /(alias|status)(es)?$/i -> \1
    if ends_with_ci(word, "aliases") || ends_with_ci(word, "statuses") {
        return replace_last(word, 2, "");
    }
    if ends_with_ci(word, "alias") || ends_with_ci(word, "status") {
        return word.to_string();
    }
    // /(octop|vir)(us|i)$/i -> \1us
    if ends_with_ci(word, "octopi") || ends_with_ci(word, "viri") {
        return replace_last(word, 1, "us");
    }
    if ends_with_ci(word, "octopus") || ends_with_ci(word, "virus") {
        return word.to_string();
    }
    // /^(a)x[ie]s$/i -> \1xis
    if word.eq_ignore_ascii_case("axes") || word.eq_ignore_ascii_case("axis") {
        return match_case("axis", word);
    }
    // /(cris|test)(is|es)$/i -> \1is
    for stem in ["cris", "test"] {
        if ends_with_ci(word, &format!("{stem}es")) {
            return replace_last(word, 2, "is");
        }
        if ends_with_ci(word, &format!("{stem}is")) {
            return word.to_string();
        }
    }
    // /(shoe)s$/i -> \1
    if ends_with_ci(word, "shoes") {
        return replace_last(word, 1, "");
    }
    // /(o)es$/i -> \1
    if ends_with_ci(word, "oes") {
        return replace_last(word, 2, "");
    }
    // /(bus)(es)?$/i -> \1
    if ends_with_ci(word, "buses") {
        return replace_last(word, 2, "");
    }
    if ends_with_ci(word, "bus") {
        return word.to_string();
    }
    // /^(m|l)ice$/i -> \1ouse
    if word.eq_ignore_ascii_case("mice") {
        return match_case("mouse", word);
    }
    if word.eq_ignore_ascii_case("lice") {
        return match_case("louse", word);
    }
    // /(x|ch|ss|sh)es$/i -> \1
    for suffix in ["xes", "ches", "sses", "shes"] {
        if ends_with_ci(word, suffix) {
            return replace_last(word, 2, "");
        }
    }
    // /(m)ovies$/i -> \1ovie
    if ends_with_ci(word, "movies") {
        return replace_last(word, 3, "ie");
    }
    // /(s)eries$/i -> \1eries
    if ends_with_ci(word, "series") {
        return word.to_string();
    }
    // /([^aeiouy]|qu)ies$/i -> \1y
    if ends_with_ci(word, "ies") {
        let before = &word[..word.len() - 3];
        let prev = before.chars().next_back();
        let consonant = matches!(prev, Some(c) if c.is_ascii_alphabetic() && !is_vowel(c));
        let qu = ends_with_ci(before, "qu");
        if consonant || qu {
            return replace_last(word, 3, "y");
        }
    }
    // /([lr])ves$/i -> \1f
    if ends_with_ci(word, "lves") || ends_with_ci(word, "rves") {
        return replace_last(word, 3, "f");
    }
    // /(tive)s$/i -> \1
    if ends_with_ci(word, "tives") {
        return replace_last(word, 1, "");
    }
    // /(hive)s$/i -> \1
    if ends_with_ci(word, "hives") {
        return replace_last(word, 1, "");
    }
    // /([^f])ves$/i -> \1fe
    if word.len() >= 4 && ends_with_ci(word, "ves") {
        let before = &word[..word.len() - 3];
        if !matches!(before.chars().next_back(), Some('f') | Some('F')) {
            return replace_last(word, 3, "fe");
        }
    }
    // /((a)naly|(b)a|(d)iagno|(p)arenthe|(p)rogno|(s)ynop|(t)he)(sis|ses)$/i -> \1sis
    for stem in [
        "analy", "ba", "diagno", "parenthe", "progno", "synop", "the",
    ] {
        if ends_with_ci(word, &format!("{stem}ses")) {
            return replace_last(word, 3, "sis");
        }
        if ends_with_ci(word, &format!("{stem}sis")) {
            return word.to_string();
        }
    }
    // /([ti])a$/i -> \1um
    if ends_with_ci(word, "ta") || ends_with_ci(word, "ia") {
        return replace_last(word, 1, "um");
    }
    // /(n)ews$/i -> \1ews
    if ends_with_ci(word, "news") {
        return word.to_string();
    }
    // /(ss)$/i -> \1
    if ends_with_ci(word, "ss") {
        return word.to_string();
    }
    // /s$/i -> ""
    if let Some(stripped) = word.strip_suffix('s').or_else(|| word.strip_suffix('S')) {
        return stripped.to_string();
    }
    word.to_string()
}

/// Converts an underscored or slash-separated name to UpperCamelCase.
///
/// Slashes become module separators (`"::"`).
///
/// ```
/// use inflector::camelize;
/// assert_eq!(camelize("active_record"), "ActiveRecord");
/// assert_eq!(camelize("active_record/errors"), "ActiveRecord::Errors");
/// assert_eq!(camelize("capital"), "Capital");
/// ```
pub fn camelize(word: &str) -> String {
    camelize_impl(word, true)
}

/// Converts an underscored or slash-separated name to lowerCamelCase.
///
/// Module separators after slashes stay capitalized, matching Rails'
/// `camelize(term, false)`.
///
/// ```
/// use inflector::camelize_lower;
/// assert_eq!(camelize_lower("active_record"), "activeRecord");
/// assert_eq!(camelize_lower("active_record/errors"), "activeRecord::Errors");
/// assert_eq!(camelize_lower("Capital"), "capital");
/// ```
pub fn camelize_lower(word: &str) -> String {
    camelize_impl(word, false)
}

/// Makes an underscored, lowercase form from a CamelCase or module name.
///
/// `"::"` becomes `"/"`; `"-"` becomes `"_"`.
///
/// ```
/// use inflector::underscore;
/// assert_eq!(underscore("ActiveRecord::Errors"), "active_record/errors");
/// assert_eq!(underscore("HTMLTidy"), "html_tidy");
/// assert_eq!(underscore("SSLError"), "ssl_error");
/// ```
pub fn underscore(word: &str) -> String {
    let needs_work = word.contains("::") || word.chars().any(|c| c == '-' || c.is_uppercase());
    if !needs_work {
        return word.to_string();
    }
    let replaced = word.replace("::", "/");
    let chars: Vec<char> = replaced.chars().collect();
    let mut out = String::with_capacity(replaced.len() + 8);
    for (i, &c) in chars.iter().enumerate() {
        if c == '-' {
            out.push('_');
            continue;
        }
        if c.is_uppercase() {
            let prev = if i > 0 { Some(chars[i - 1]) } else { None };
            let next = chars.get(i + 1).copied();
            let insert = match prev {
                Some(p) if p.is_lowercase() || p.is_ascii_digit() => true,
                Some(p) if p.is_uppercase() => matches!(next, Some(n) if n.is_lowercase()),
                _ => false,
            };
            if insert && !out.is_empty() && !out.ends_with('/') {
                out.push('_');
            }
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// Tweaks an attribute name for display to end users.
///
/// Deletes leading underscores, drops a trailing `"_id"`, replaces underscores
/// with spaces, downcases the rest and capitalizes the first letter.
///
/// ```
/// use inflector::humanize;
/// assert_eq!(humanize("employee_salary"), "Employee salary");
/// assert_eq!(humanize("author_id"), "Author");
/// assert_eq!(humanize("_id"), "Id");
/// ```
pub fn humanize(word: &str) -> String {
    let had_id_suffix = word.ends_with("_id");
    let mut result = word.replace('_', " ");
    result = result.trim_start().to_string();
    if had_id_suffix {
        if let Some(stripped) = result.strip_suffix(" id") {
            result = stripped.to_string();
        }
    }
    let lowered = result.to_lowercase();
    capitalize_first_alphabetic(&lowered)
}

/// Converts a phrase or identifier to Title Case (each word capitalized).
///
/// Built on [`underscore`] and [`humanize`], with Rails' guard against
/// capitalizing letters that follow an apostrophe or closing bracket attached
/// to a word.
///
/// ```
/// use inflector::titleize;
/// assert_eq!(titleize("man from the boondocks"), "Man From The Boondocks");
/// assert_eq!(titleize("x-men: the last stand"), "X Men: The Last Stand");
/// assert_eq!(titleize("david's code"), "David's Code");
/// assert_eq!(titleize("raiders_of_the_lost_ark"), "Raiders Of The Lost Ark");
/// ```
pub fn titleize(word: &str) -> String {
    let base = humanize(&underscore(word));
    let chars: Vec<char> = base.chars().collect();
    let mut out = String::with_capacity(base.len() + 4);
    for (i, &c) in chars.iter().enumerate() {
        let prev = if i > 0 { Some(chars[i - 1]) } else { None };
        let prev2 = if i > 1 { Some(chars[i - 2]) } else { None };
        let at_word_start = match prev {
            None => true,
            Some(p) => !(p.is_alphanumeric() || p == '_'),
        };
        let blocked = matches!(prev, Some('\'' | '’' | '`' | '(' | ')'))
            && matches!(prev2, Some(p2) if p2.is_alphanumeric() || p2 == '_');
        if c.is_lowercase() && at_word_start && !blocked {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// Creates a table name from a class name: `pluralize(underscore(name))`.
///
/// ```
/// use inflector::tableize;
/// assert_eq!(tableize("RawScaledScorer"), "raw_scaled_scorers");
/// assert_eq!(tableize("egg_and_ham"), "egg_and_hams");
/// assert_eq!(tableize("fancyCategory"), "fancy_categories");
/// ```
pub fn tableize(class_name: &str) -> String {
    pluralize(&underscore(class_name))
}

/// Creates a class name from a table name: strips a schema prefix, singularizes
/// and camelizes.
///
/// ```
/// use inflector::classify;
/// assert_eq!(classify("egg_and_hams"), "EggAndHam");
/// assert_eq!(classify("posts"), "Post");
/// assert_eq!(classify("admin/posts"), "Admin::Post");
/// ```
pub fn classify(table_name: &str) -> String {
    let stripped = match table_name.rfind('.') {
        Some(index) => &table_name[index + 1..],
        None => table_name,
    };
    camelize(&singularize(stripped))
}

/// Replaces underscores with dashes.
///
/// ```
/// use inflector::dasherize;
/// assert_eq!(dasherize("puni_puni"), "puni-puni");
/// ```
pub fn dasherize(word: &str) -> String {
    word.replace('_', "-")
}

/// Removes the module part from a qualified constant name.
///
/// ```
/// use inflector::demodulize;
/// assert_eq!(demodulize("ActiveRecord::CoreExt"), "CoreExt");
/// assert_eq!(demodulize("Account"), "Account");
/// assert_eq!(demodulize("::Account"), "Account");
/// ```
pub fn demodulize(path: &str) -> String {
    match path.rfind("::") {
        Some(index) => path[index + 2..].to_string(),
        None => path.to_string(),
    }
}

/// Removes the rightmost constant segment from a qualified name.
///
/// ```
/// use inflector::deconstantize;
/// assert_eq!(deconstantize("Net::HTTP"), "Net");
/// assert_eq!(deconstantize("::Net::HTTP"), "::Net");
/// assert_eq!(deconstantize("Foo"), "");
/// ```
pub fn deconstantize(path: &str) -> String {
    match path.rfind("::") {
        Some(index) => path[..index].to_string(),
        None => String::new(),
    }
}

/// Builds a foreign key name from a class name (`"Admin::Post"` -> `"post_id"`).
///
/// ```
/// use inflector::foreign_key;
/// assert_eq!(foreign_key("Message"), "message_id");
/// assert_eq!(foreign_key("Admin::Post"), "post_id");
/// assert_eq!(foreign_key("Admin::PostComment"), "post_comment_id");
/// ```
pub fn foreign_key(class_name: &str) -> String {
    format!("{}_id", underscore(&demodulize(class_name)))
}

/// Makes a URL-friendly string: transliterate to ASCII, lowercase, replace
/// runs of non-alphanumeric characters with `separator`, trim the ends and
/// collapse repeats.
///
/// An empty separator joins the runs (`"foo bar"` -> `"foobar"`).
///
/// ```
/// use inflector::parameterize;
/// assert_eq!(parameterize("Donald E. Knuth", "-"), "donald-e-knuth");
/// assert_eq!(parameterize("Café Münster", "_"), "cafe_munster");
/// assert_eq!(parameterize("Squeeze   separators", "-"), "squeeze-separators");
/// assert_eq!(parameterize("foo bar", ""), "foobar");
/// ```
pub fn parameterize(input: &str, separator: &str) -> String {
    let ascii = deunicode::deunicode(input).to_ascii_lowercase();
    let mut words: Vec<&str> = Vec::new();
    let mut start: Option<usize> = None;
    for (index, ch) in ascii.char_indices() {
        if ch.is_ascii_alphanumeric() {
            if start.is_none() {
                start = Some(index);
            }
        } else if let Some(begin) = start.take() {
            words.push(&ascii[begin..index]);
        }
    }
    if let Some(begin) = start {
        words.push(&ascii[begin..]);
    }
    words.join(separator)
}

/// Turns an integer into an ordinal string (`1` -> `"1st"`, `12` -> `"12th"`).
///
/// ```
/// use inflector::ordinalize;
/// assert_eq!(ordinalize(1), "1st");
/// assert_eq!(ordinalize(2), "2nd");
/// assert_eq!(ordinalize(3), "3rd");
/// assert_eq!(ordinalize(11), "11th");
/// assert_eq!(ordinalize(21), "21st");
/// assert_eq!(ordinalize(-1), "-1st");
/// ```
pub fn ordinalize(number: i64) -> String {
    let abs = number.unsigned_abs();
    let last_two = abs % 100;
    let suffix = if (11..=13).contains(&last_two) {
        "th"
    } else {
        match abs % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    };
    format!("{number}{suffix}")
}

fn append_suffix(word: &str, suffix: &str) -> String {
    let letters: Vec<char> = word.chars().filter(|c| c.is_alphabetic()).collect();
    let all_upper = letters.len() > 1 && letters.iter().all(|c| c.is_uppercase());
    let mut out = String::with_capacity(word.len() + suffix.len());
    out.push_str(word);
    if all_upper {
        out.push_str(&suffix.to_uppercase());
    } else {
        out.push_str(suffix);
    }
    out
}

fn is_vowel(c: char) -> bool {
    matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

fn ends_with_ci(word: &str, suffix: &str) -> bool {
    let word_bytes = word.as_bytes();
    let suffix_bytes = suffix.as_bytes();
    word_bytes.len() >= suffix_bytes.len()
        && word_bytes[word_bytes.len() - suffix_bytes.len()..].eq_ignore_ascii_case(suffix_bytes)
}

fn uncountable_at_end(word: &str) -> bool {
    for uncountable in UNCOUNTABLES {
        if ends_with_ci(word, uncountable) {
            let split = word.len() - uncountable.len();
            let at_boundary = split == 0
                || !matches!(
                    word[..split].chars().next_back(),
                    Some(c) if c.is_ascii_alphanumeric() || c == '_'
                );
            if at_boundary {
                return true;
            }
        }
    }
    false
}

fn match_case(replacement: &str, matched: &str) -> String {
    if replacement.is_empty() {
        return String::new();
    }
    let letters: Vec<char> = matched.chars().filter(|c| c.is_alphabetic()).collect();
    let all_upper = letters.len() > 1 && letters.iter().all(|c| c.is_uppercase());
    if all_upper {
        return replacement.to_uppercase();
    }
    if matched.chars().next().is_some_and(char::is_uppercase) {
        let mut chars = replacement.chars();
        match chars.next() {
            Some(first) => {
                let mut out: String = first.to_uppercase().collect();
                out.push_str(&chars.as_str().to_lowercase());
                out
            }
            None => String::new(),
        }
    } else {
        replacement.to_lowercase()
    }
}

fn replace_last(word: &str, suffix_len: usize, replacement: &str) -> String {
    let split = word.len().saturating_sub(suffix_len);
    let prefix = &word[..split];
    let matched = &word[split..];
    let mut out = String::with_capacity(prefix.len() + replacement.len());
    out.push_str(prefix);
    out.push_str(&match_case(replacement, matched));
    out
}

fn plural_irregular(word: &str, singular: &str, plural: &str) -> Option<String> {
    for (source, target) in [(plural, plural), (singular, plural)] {
        if ends_with_ci(word, source) {
            let split = word.len() - source.len();
            let mut out = String::with_capacity(split + target.len());
            out.push_str(&word[..split]);
            out.push_str(&match_case(target, &word[split..]));
            return Some(out);
        }
    }
    None
}

fn singular_irregular(word: &str, singular: &str, plural: &str) -> Option<String> {
    for (source, target) in [(plural, singular), (singular, singular)] {
        if ends_with_ci(word, source) {
            let split = word.len() - source.len();
            let mut out = String::with_capacity(split + target.len());
            out.push_str(&word[..split]);
            out.push_str(&match_case(target, &word[split..]));
            return Some(out);
        }
    }
    None
}

fn capitalize_segment(segment: &str) -> String {
    let mut chars = segment.chars();
    match chars.next() {
        Some(first) => {
            let mut out: String = first.to_uppercase().collect();
            out.push_str(&chars.as_str().to_lowercase());
            out
        }
        None => String::new(),
    }
}

fn capitalize_first_alnum(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => {
            let mut out: String = first.to_ascii_uppercase().to_string();
            out.push_str(chars.as_str());
            out
        }
        None => String::new(),
    }
}

fn capitalize_first_alphabetic(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut done = false;
    for c in word.chars() {
        if !done && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            done = true;
        } else {
            out.push(c);
        }
    }
    out
}

fn lowercase_first(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => {
            let mut out: String = first.to_lowercase().collect();
            out.push_str(chars.as_str());
            out
        }
        None => String::new(),
    }
}

fn camelize_impl(word: &str, upper_first: bool) -> String {
    if word.is_empty() {
        return String::new();
    }
    let mut out = String::with_capacity(word.len() + 4);
    let mut rest = word;
    let all_lower_alnum = word
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    if all_lower_alnum {
        out.push_str(&capitalize_first_alnum(word));
        rest = "";
    } else {
        let lead_len = word
            .char_indices()
            .take_while(|(_, c)| c.is_ascii_lowercase() || c.is_ascii_digit())
            .map(|(index, c)| index + c.len_utf8())
            .last()
            .unwrap_or(0);
        if lead_len > 0 {
            out.push_str(&capitalize_first_alnum(&word[..lead_len]));
            rest = &word[lead_len..];
        }
    }
    let bytes = rest.as_bytes();
    let mut i = 0;
    while i < rest.len() {
        let Some(ch) = rest[i..].chars().next() else {
            break;
        };
        if ch == '_' || ch == '/' {
            let sep = ch;
            i += ch.len_utf8();
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_alphanumeric() {
                i += 1;
            }
            let segment = &rest[start..i];
            if sep == '/' {
                out.push_str("::");
            }
            out.push_str(&capitalize_segment(segment));
        } else {
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    if upper_first {
        out
    } else {
        lowercase_first(&out)
    }
}
