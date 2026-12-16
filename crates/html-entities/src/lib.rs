#![forbid(unsafe_code)]
//! HTML named and numeric entity encoding and decoding shaped like the
//! [`htmlentities`](https://github.com/threedaymonk/htmlentities) gem.
//!
//! Decoding handles the common HTML5 named entities, decimal numeric entities
//! and hexadecimal numeric entities. Encoding escapes the five markup
//! characters, and [`encode_non_ascii`] also turns non-ASCII characters into
//! hexadecimal numeric entities.
//!
//! ```
//! use html_entities::{decode, encode, encode_non_ascii};
//!
//! assert_eq!(decode("Caf&eacute; &amp; &#x1F600;"), "Café & 😀");
//! assert_eq!(encode("<a href=\"x\">A & B</a>"), "&lt;a href=&quot;x&quot;&gt;A &amp; B&lt;/a&gt;");
//! assert_eq!(encode_non_ascii("café"), "caf&#xE9;");
//! ```
//!
//! # Limits
//!
//! - Named entities must end with `;`. The legacy semicolon-less names are not
//!   decoded; they stay as written.
//! - The named table is a curated set of common Latin, punctuation, currency,
//!   math, arrow and Greek entities, not the full HTML5 named character
//!   reference table.
//! - Numeric entities accept an optional semicolon. Out-of-range code points
//!   and surrogates decode to U+FFFD, and the Windows-1252 range maps to its
//!   HTML5 characters.
//! - Malformed numeric entities and unknown names are left unchanged.

const NAMED: &[(&str, char)] = &[
    ("AMP", '&'),
    ("Aacute", 'Á'),
    ("Agrave", 'À'),
    ("Alpha", 'Α'),
    ("Auml", 'Ä'),
    ("COPY", '©'),
    ("Ccedil", 'Ç'),
    ("Eacute", 'É'),
    ("Egrave", 'È'),
    ("Euml", 'Ë'),
    ("GT", '>'),
    ("Iacute", 'Í'),
    ("Iuml", 'Ï'),
    ("LT", '<'),
    ("Ntilde", 'Ñ'),
    ("Oacute", 'Ó'),
    ("Omega", 'Ω'),
    ("Ouml", 'Ö'),
    ("QUOT", '"'),
    ("REG", '®'),
    ("Uacute", 'Ú'),
    ("Uuml", 'Ü'),
    ("aacute", 'á'),
    ("acute", '´'),
    ("aelig", 'æ'),
    ("agrave", 'à'),
    ("amp", '&'),
    ("apos", '\''),
    ("aring", 'å'),
    ("atilde", 'ã'),
    ("auml", 'ä'),
    ("beta", 'β'),
    ("brvbar", '¦'),
    ("bull", '•'),
    ("ccedil", 'ç'),
    ("cedil", '¸'),
    ("cent", '¢'),
    ("copy", '©'),
    ("curren", '¤'),
    ("darr", '↓'),
    ("deg", '°'),
    ("divide", '÷'),
    ("eacute", 'é'),
    ("egrave", 'è'),
    ("euro", '€'),
    ("euml", 'ë'),
    ("frac12", '½'),
    ("frac14", '¼'),
    ("frac34", '¾'),
    ("gamma", 'γ'),
    ("ge", '≥'),
    ("gt", '>'),
    ("harr", '↔'),
    ("hellip", '…'),
    ("iacute", 'í'),
    ("iexcl", '¡'),
    ("infin", '∞'),
    ("iquest", '¿'),
    ("iuml", 'ï'),
    ("laquo", '«'),
    ("larr", '←'),
    ("ldquo", '“'),
    ("le", '≤'),
    ("lsquo", '‘'),
    ("lt", '<'),
    ("macr", '¯'),
    ("mdash", '—'),
    ("micro", 'µ'),
    ("middot", '·'),
    ("nbsp", '\u{00A0}'),
    ("ndash", '–'),
    ("ne", '≠'),
    ("not", '¬'),
    ("ntilde", 'ñ'),
    ("oacute", 'ó'),
    ("ordf", 'ª'),
    ("ordm", 'º'),
    ("oslash", 'ø'),
    ("otilde", 'õ'),
    ("ouml", 'ö'),
    ("para", '¶'),
    ("permil", '‰'),
    ("pi", 'π'),
    ("plusmn", '±'),
    ("pound", '£'),
    ("quot", '"'),
    ("raquo", '»'),
    ("rarr", '→'),
    ("rdquo", '”'),
    ("reg", '®'),
    ("rsquo", '’'),
    ("sect", '§'),
    ("shy", '\u{00AD}'),
    ("sigma", 'σ'),
    ("sup1", '¹'),
    ("sup2", '²'),
    ("sup3", '³'),
    ("szlig", 'ß'),
    ("thorn", 'þ'),
    ("times", '×'),
    ("trade", '™'),
    ("uacute", 'ú'),
    ("uarr", '↑'),
    ("ugrave", 'ù'),
    ("uuml", 'ü'),
    ("yacute", 'ý'),
    ("yen", '¥'),
    ("yuml", 'ÿ'),
];

/// Look up a named entity without the leading `&` and trailing `;`.
///
/// Named lookups are case-sensitive, as in HTML. Returns `None` for an
/// unknown name.
///
/// ```
/// assert_eq!(html_entities::lookup("amp"), Some('&'));
/// assert_eq!(html_entities::lookup("eacute"), Some('é'));
/// assert_eq!(html_entities::lookup("nope"), None);
/// ```
pub fn lookup(name: &str) -> Option<char> {
    NAMED
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, ch)| *ch)
}

/// Decode HTML named and numeric entities in `input`.
///
/// Named entities need a trailing `;`. Decimal (`&#233;`) and hexadecimal
/// (`&#xE9;`) numeric entities may omit the semicolon. Unknown entities and
/// malformed numeric entities are left unchanged.
///
/// ```
/// assert_eq!(html_entities::decode("5 &lt; 6 &amp;&amp; 7 &gt; 6"), "5 < 6 && 7 > 6");
/// assert_eq!(html_entities::decode("&#233; &#xE9; &nope;"), "é é &nope;");
/// ```
pub fn decode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut index = 0;
    while index < input.len() {
        let rest = &input[index..];
        if let Some(after_amp) = rest.strip_prefix('&') {
            if let Some((decoded, consumed)) = parse_entity(after_amp) {
                out.push(decoded);
                index += 1 + consumed;
                continue;
            }
        }
        if let Some(ch) = rest.chars().next() {
            out.push(ch);
            index += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Decode entities in an HTML attribute value.
///
/// This crate treats attribute text the same as normal text: all entities
/// listed for [`decode`] are replaced. Differences between text and attribute
/// parsing in legacy HTML are not modelled.
pub fn decode_attribute(input: &str) -> String {
    decode(input)
}

/// Encode the five markup characters `&`, `<`, `>`, `"` and `'`.
///
/// The apostrophe is written as `&#39;`. All other characters are copied
/// unchanged.
///
/// ```
/// assert_eq!(
///     html_entities::encode("<p class=\"a\">Tom & Jerry's</p>"),
///     "&lt;p class=&quot;a&quot;&gt;Tom &amp; Jerry&#39;s&lt;/p&gt;"
/// );
/// ```
pub fn encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

/// Encode the five markup characters and every non-ASCII character.
///
/// Non-ASCII characters become uppercase hexadecimal numeric entities, for
/// example `é` becomes `&#xE9;`. ASCII characters other than the five markup
/// characters are copied unchanged.
///
/// ```
/// assert_eq!(html_entities::encode_non_ascii("café 😀"), "caf&#xE9; &#x1F600;");
/// ```
pub fn encode_non_ascii(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c if c.is_ascii() => out.push(c),
            c => {
                out.push_str("&#x");
                out.push_str(&format!("{:X}", c as u32));
                out.push(';');
            }
        }
    }
    out
}

fn parse_entity(rest: &str) -> Option<(char, usize)> {
    let bytes = rest.as_bytes();
    if bytes.first() == Some(&b'#') {
        let mut cursor = 1;
        let hex = matches!(bytes.get(cursor), Some(b'x' | b'X'));
        if hex {
            cursor += 1;
        }
        let start = cursor;
        while let Some(byte) = bytes.get(cursor) {
            let valid = if hex {
                byte.is_ascii_hexdigit()
            } else {
                byte.is_ascii_digit()
            };
            if !valid {
                break;
            }
            cursor += 1;
        }
        if cursor == start {
            return None;
        }
        let digits = &rest[start..cursor];
        let code = u32::from_str_radix(digits, if hex { 16 } else { 10 }).ok()?;
        if bytes.get(cursor) == Some(&b';') {
            cursor += 1;
        }
        return Some((code_point_to_char(code), cursor));
    }

    let mut cursor = 0;
    while let Some(byte) = bytes.get(cursor) {
        if cursor >= 32 || !byte.is_ascii_alphanumeric() {
            break;
        }
        cursor += 1;
    }
    if cursor == 0 || bytes.get(cursor) != Some(&b';') {
        return None;
    }
    let name = &rest[..cursor];
    lookup(name).map(|ch| (ch, cursor + 1))
}

fn code_point_to_char(code: u32) -> char {
    if code == 0 || code > 0x10FFFF || (0xD800..=0xDFFF).contains(&code) {
        return '\u{FFFD}';
    }
    let mapped = if (0x80..=0x9F).contains(&code) {
        match code {
            0x80 => 0x20AC,
            0x82 => 0x201A,
            0x83 => 0x0192,
            0x84 => 0x201E,
            0x85 => 0x2026,
            0x86 => 0x2020,
            0x87 => 0x2021,
            0x88 => 0x02C6,
            0x89 => 0x2030,
            0x8A => 0x0160,
            0x8B => 0x2039,
            0x8C => 0x0152,
            0x8E => 0x017D,
            0x91 => 0x2018,
            0x92 => 0x2019,
            0x93 => 0x201C,
            0x94 => 0x201D,
            0x95 => 0x2022,
            0x96 => 0x2013,
            0x97 => 0x2014,
            0x98 => 0x02DC,
            0x99 => 0x2122,
            0x9A => 0x0161,
            0x9B => 0x203A,
            0x9C => 0x0153,
            0x9E => 0x017E,
            0x9F => 0x0178,
            other => other,
        }
    } else {
        code
    };
    char::from_u32(mapped).unwrap_or('\u{FFFD}')
}
