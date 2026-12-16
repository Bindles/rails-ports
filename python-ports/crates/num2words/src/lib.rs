#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Convert numbers to words in English, French, German and Spanish.
//!
//! This crate ports the integer cardinal, ordinal and ordinal-numeral
//! behaviour of the Python [`num2words`](https://pypi.org/project/num2words/)
//! package for four languages over the range `-999_999_999_999` through
//! `999_999_999_999`.
//!
//! ```
//! use num2words::{num2words, Form, Lang, Num2Words};
//!
//! assert_eq!(Num2Words::new(42).to_words().unwrap(), "forty-two");
//! assert_eq!(
//!     num2words(42, Lang::Fr, Form::Cardinal).unwrap(),
//!     "quarante-deux"
//! );
//! assert_eq!(
//!     num2words(42, Lang::En, Form::Ordinal).unwrap(),
//!     "forty-second"
//! );
//! assert_eq!(
//!     num2words(42, Lang::En, Form::OrdinalNum).unwrap(),
//!     "42nd"
//! );
//! assert_eq!(Lang::parse("FR-fr").unwrap(), Lang::Fr);
//! ```

use thiserror::Error;

/// The largest supported absolute value (`10^12 - 1`).
const MAX_VALUE: i64 = 999_999_999_999;

/// A supported output language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// English (`en`, `en_US`, `en_GB`).
    En,
    /// French (`fr`, `fr_FR`).
    Fr,
    /// German (`de`, `de_DE`).
    De,
    /// Spanish (`es`, `es_ES`).
    Es,
}

impl Lang {
    /// Parse a language tag such as `en`, `en_US`, `en-GB` or `fr_FR`.
    ///
    /// Leading and trailing whitespace is ignored and `-` is treated like
    /// `_`. A language tag outside the supported set returns
    /// [`Num2WordsError::UnsupportedLanguage`] with the original input.
    pub fn parse(tag: &str) -> Result<Lang, Num2WordsError> {
        let normalized = tag.trim().replace('-', "_").to_ascii_lowercase();
        match normalized.as_str() {
            "en" | "en_us" | "en_gb" => Ok(Lang::En),
            "fr" | "fr_fr" => Ok(Lang::Fr),
            "de" | "de_de" => Ok(Lang::De),
            "es" | "es_es" => Ok(Lang::Es),
            _ => Err(Num2WordsError::UnsupportedLanguage(tag.to_string())),
        }
    }

    /// Return the lowercase base language code (`en`, `fr`, `de`, `es`).
    pub fn code(&self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Fr => "fr",
            Lang::De => "de",
            Lang::Es => "es",
        }
    }
}

/// The output form to produce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// Cardinal number words, for example `forty-two`.
    Cardinal,
    /// Ordinal words, for example `forty-second`.
    Ordinal,
    /// Ordinal numerals, for example `42nd` or `42º`.
    OrdinalNum,
}

/// Errors returned by the conversion functions.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Num2WordsError {
    /// The language tag is not supported by this port.
    #[error("unsupported language: {0}")]
    UnsupportedLanguage(String),
    /// The absolute value exceeds the supported maximum (`999_999_999_999`).
    #[error("number out of range: {0}")]
    OutOfRange(i64),
    /// An ordinal was requested for a negative value.
    #[error("negative ordinal: {0}")]
    InvalidOrdinal(i64),
}

/// A fluent builder for converting one integer into words.
///
/// The default language is English and the default form is cardinal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Num2Words {
    value: i64,
    lang: Lang,
    form: Form,
}

impl Num2Words {
    /// Start a conversion for `value` with English cardinal defaults.
    pub fn new(value: i64) -> Self {
        Self {
            value,
            lang: Lang::En,
            form: Form::Cardinal,
        }
    }

    /// Select the output language.
    pub fn lang(mut self, lang: Lang) -> Self {
        self.lang = lang;
        self
    }

    /// Select the output form.
    pub fn form(mut self, form: Form) -> Self {
        self.form = form;
        self
    }

    /// Convert the configured value to words.
    pub fn to_words(&self) -> Result<String, Num2WordsError> {
        num2words(self.value, self.lang, self.form)
    }
}

/// Convert `value` to cardinal, ordinal or ordinal-numeral text.
///
/// Cardinal values may be negative down to `-999_999_999_999`; ordinals and
/// ordinal numerals accept `0..=999_999_999_999`.
pub fn num2words(value: i64, lang: Lang, form: Form) -> Result<String, Num2WordsError> {
    if !(-MAX_VALUE..=MAX_VALUE).contains(&value) {
        return Err(Num2WordsError::OutOfRange(value));
    }

    match form {
        Form::Cardinal => {
            let magnitude = value.unsigned_abs();
            let words = cardinal(lang, magnitude);
            if value < 0 {
                let prefix = match lang {
                    Lang::En => "minus ",
                    Lang::Fr => "moins ",
                    Lang::De => "minus ",
                    Lang::Es => "menos ",
                };
                Ok(format!("{prefix}{words}"))
            } else {
                Ok(words)
            }
        }
        Form::Ordinal => {
            if value < 0 {
                return Err(Num2WordsError::InvalidOrdinal(value));
            }
            let v = value as u64;
            Ok(match lang {
                Lang::En => ordinal_en(v),
                Lang::Fr => ordinal_fr(v),
                Lang::De => ordinal_de(v),
                Lang::Es => ordinal_es(v),
            })
        }
        Form::OrdinalNum => {
            if value < 0 {
                return Err(Num2WordsError::InvalidOrdinal(value));
            }
            let v = value as u64;
            Ok(match lang {
                Lang::En => {
                    let ordinal = ordinal_en(v);
                    let start = ordinal.len().saturating_sub(2);
                    let suffix = ordinal.get(start..).unwrap_or(ordinal.as_str());
                    format!("{value}{suffix}")
                }
                Lang::Fr => {
                    if value == 1 {
                        "1er".to_string()
                    } else {
                        format!("{value}me")
                    }
                }
                Lang::De => format!("{value}."),
                Lang::Es => format!("{value}º"),
            })
        }
    }
}

type Pair = (String, u64);
type Card = (u64, &'static str);
type MergeFn = fn(Pair, Pair) -> Pair;

const EN_CARDS: &[Card] = &[
    (1_000_000_000, "billion"),
    (1_000_000, "million"),
    (1_000, "thousand"),
    (100, "hundred"),
    (90, "ninety"),
    (80, "eighty"),
    (70, "seventy"),
    (60, "sixty"),
    (50, "fifty"),
    (40, "forty"),
    (30, "thirty"),
    (20, "twenty"),
    (19, "nineteen"),
    (18, "eighteen"),
    (17, "seventeen"),
    (16, "sixteen"),
    (15, "fifteen"),
    (14, "fourteen"),
    (13, "thirteen"),
    (12, "twelve"),
    (11, "eleven"),
    (10, "ten"),
    (9, "nine"),
    (8, "eight"),
    (7, "seven"),
    (6, "six"),
    (5, "five"),
    (4, "four"),
    (3, "three"),
    (2, "two"),
    (1, "one"),
    (0, "zero"),
];

const FR_CARDS: &[Card] = &[
    (1_000_000_000, "milliard"),
    (1_000_000, "million"),
    (1_000, "mille"),
    (100, "cent"),
    (80, "quatre-vingts"),
    (60, "soixante"),
    (50, "cinquante"),
    (40, "quarante"),
    (30, "trente"),
    (20, "vingt"),
    (19, "dix-neuf"),
    (18, "dix-huit"),
    (17, "dix-sept"),
    (16, "seize"),
    (15, "quinze"),
    (14, "quatorze"),
    (13, "treize"),
    (12, "douze"),
    (11, "onze"),
    (10, "dix"),
    (9, "neuf"),
    (8, "huit"),
    (7, "sept"),
    (6, "six"),
    (5, "cinq"),
    (4, "quatre"),
    (3, "trois"),
    (2, "deux"),
    (1, "un"),
    (0, "zéro"),
];

const DE_CARDS: &[Card] = &[
    (1_000_000_000, "Milliarde"),
    (1_000_000, "Million"),
    (1_000, "tausend"),
    (100, "hundert"),
    (90, "neunzig"),
    (80, "achtzig"),
    (70, "siebzig"),
    (60, "sechzig"),
    (50, "fünfzig"),
    (40, "vierzig"),
    (30, "dreißig"),
    (20, "zwanzig"),
    (19, "neunzehn"),
    (18, "achtzehn"),
    (17, "siebzehn"),
    (16, "sechzehn"),
    (15, "fünfzehn"),
    (14, "vierzehn"),
    (13, "dreizehn"),
    (12, "zwölf"),
    (11, "elf"),
    (10, "zehn"),
    (9, "neun"),
    (8, "acht"),
    (7, "sieben"),
    (6, "sechs"),
    (5, "fünf"),
    (4, "vier"),
    (3, "drei"),
    (2, "zwei"),
    (1, "eins"),
    (0, "null"),
];

const ES_CARDS: &[Card] = &[
    (1_000_000, "millón"),
    (1_000, "mil"),
    (100, "cien"),
    (90, "noventa"),
    (80, "ochenta"),
    (70, "setenta"),
    (60, "sesenta"),
    (50, "cincuenta"),
    (40, "cuarenta"),
    (30, "treinta"),
    (29, "veintinueve"),
    (28, "veintiocho"),
    (27, "veintisiete"),
    (26, "veintiséis"),
    (25, "veinticinco"),
    (24, "veinticuatro"),
    (23, "veintitrés"),
    (22, "veintidós"),
    (21, "veintiuno"),
    (20, "veinte"),
    (19, "diecinueve"),
    (18, "dieciocho"),
    (17, "diecisiete"),
    (16, "dieciséis"),
    (15, "quince"),
    (14, "catorce"),
    (13, "trece"),
    (12, "doce"),
    (11, "once"),
    (10, "diez"),
    (9, "nueve"),
    (8, "ocho"),
    (7, "siete"),
    (6, "seis"),
    (5, "cinco"),
    (4, "cuatro"),
    (3, "tres"),
    (2, "dos"),
    (1, "uno"),
    (0, "cero"),
];

fn eval_split(value: u64, cards: &[Card], unit: &str, merge: MergeFn) -> Pair {
    if value == 0 {
        let zero = cards
            .iter()
            .find(|(number, _)| *number == 0)
            .map(|(_, word)| *word)
            .unwrap_or("");
        return (zero.to_string(), 0);
    }

    let mut chosen: Option<(u64, &'static str)> = None;
    for &(number, word) in cards {
        if number <= value {
            chosen = Some((number, word));
            break;
        }
    }
    let (card_value, card_word) = match chosen {
        Some(card) if card.0 > 0 => card,
        _ => return (String::new(), 0),
    };

    let div = value / card_value;
    let rem = value % card_value;

    let div_pair = if div == 1 {
        (unit.to_string(), 1)
    } else {
        eval_split(div, cards, unit, merge)
    };

    let mut pair = merge(div_pair, (card_word.to_string(), card_value));
    if rem != 0 {
        let rem_pair = eval_split(rem, cards, unit, merge);
        pair = merge(pair, rem_pair);
    }
    pair
}

fn merge_en(left: Pair, right: Pair) -> Pair {
    let (ltext, lnum) = left;
    let (rtext, rnum) = right;
    if lnum == 1 && rnum < 100 {
        (rtext, rnum)
    } else if lnum < 100 && lnum > rnum {
        (format!("{ltext}-{rtext}"), lnum + rnum)
    } else if lnum >= 100 && rnum < 100 {
        (format!("{ltext} and {rtext}"), lnum + rnum)
    } else if rnum > lnum {
        (format!("{ltext} {rtext}"), lnum * rnum)
    } else {
        (format!("{ltext}, {rtext}"), lnum + rnum)
    }
}

fn merge_fr(left: Pair, right: Pair) -> Pair {
    let (mut ltext, lnum) = left;
    let (mut rtext, rnum) = right;

    if lnum == 1 && rnum < 1_000_000 {
        return (rtext, rnum);
    }

    if lnum != 1 {
        if lnum < 1_000_000
            && rnum < 1_000_000
            && (lnum % 100 == 80 || (lnum % 100 == 0 && lnum < 1000))
            && ltext.ends_with('s')
        {
            ltext.pop();
        }
        if lnum < 1000 && rnum != 1000 && !rtext.ends_with('s') && rnum % 100 == 0 {
            rtext.push('s');
        }
    } else {
        ltext = "un".to_string();
    }

    if rnum < lnum && lnum < 100 {
        if rnum % 10 == 1 && lnum != 80 {
            return (format!("{ltext} et {rtext}"), lnum + rnum);
        }
        return (format!("{ltext}-{rtext}"), lnum + rnum);
    }
    if rnum > lnum {
        return (format!("{ltext} {rtext}"), lnum * rnum);
    }
    (format!("{ltext} {rtext}"), lnum + rnum)
}

fn merge_de(left: Pair, right: Pair) -> Pair {
    let (mut ltext, lnum) = left;
    let (mut rtext, rnum) = right;

    if lnum == 1 {
        if rnum == 100 || rnum == 1000 {
            return (format!("ein{rtext}"), rnum);
        } else if rnum < 1_000_000 {
            return (rtext, rnum);
        }
        ltext = "eine".to_string();
    }

    if rnum > lnum {
        if rnum >= 1_000_000 {
            if lnum > 1 {
                if rtext.ends_with('e') {
                    rtext.push('n');
                } else {
                    rtext.push_str("en");
                }
            }
            ltext.push(' ');
        }
        (format!("{ltext}{rtext}"), lnum * rnum)
    } else if rnum < 10 && lnum > 10 && lnum < 100 {
        if rnum == 1 {
            rtext = "ein".to_string();
        }
        (format!("{rtext}und{ltext}"), lnum + rnum)
    } else {
        if lnum >= 1_000_000 {
            ltext.push(' ');
        }
        (format!("{ltext}{rtext}"), lnum + rnum)
    }
}

fn merge_es(left: Pair, right: Pair) -> Pair {
    let (mut ltext, lnum) = left;
    let (mut rtext, rnum) = right;

    if lnum == 1 {
        if rnum < 1_000_000 {
            return (rtext, rnum);
        }
        ltext = "un".to_string();
    } else if lnum == 100 && rnum % 1000 != 0 {
        ltext.push_str("to");
    }

    if rnum < lnum {
        if lnum < 100 {
            return (format!("{ltext} y {rtext}"), lnum + rnum);
        }
        return (format!("{ltext} {rtext}"), lnum + rnum);
    }

    if rnum % 1_000_000 == 0 && lnum > 1 {
        let chars: Vec<char> = rtext.chars().collect();
        if chars.len() >= 3 {
            let prefix: String = chars[..chars.len() - 3].iter().collect();
            rtext = format!("{prefix}lones");
        }
    }

    if rnum == 100 {
        match lnum {
            5 => {
                ltext = "quinien".to_string();
                rtext.clear();
            }
            7 => ltext = "sete".to_string(),
            9 => ltext = "nove".to_string(),
            _ => {}
        }
        rtext.push_str("tos");
    } else {
        rtext = format!(" {rtext}");
    }

    (format!("{ltext}{rtext}"), lnum * rnum)
}

fn cardinal(lang: Lang, value: u64) -> String {
    match lang {
        Lang::En => eval_split(value, EN_CARDS, "one", merge_en).0,
        Lang::Fr => eval_split(value, FR_CARDS, "un", merge_fr).0,
        Lang::De => eval_split(value, DE_CARDS, "eins", merge_de).0,
        Lang::Es => eval_split(value, ES_CARDS, "uno", merge_es).0,
    }
}

fn ordinal_en(value: u64) -> String {
    let text = cardinal(Lang::En, value);
    let mut parts: Vec<&str> = text.split(' ').collect();
    let last = match parts.pop() {
        Some(word) => word,
        None => return text,
    };
    let mut hyphen_parts: Vec<String> = last.split('-').map(str::to_string).collect();
    let final_word = match hyphen_parts.pop() {
        Some(word) => word,
        None => return text,
    };

    let transformed = match final_word.as_str() {
        "one" => "first".to_string(),
        "two" => "second".to_string(),
        "three" => "third".to_string(),
        "five" => "fifth".to_string(),
        "eight" => "eighth".to_string(),
        "nine" => "ninth".to_string(),
        "twelve" => "twelfth".to_string(),
        _ => {
            if let Some(stem) = final_word.strip_suffix('y') {
                format!("{stem}ieth")
            } else {
                format!("{final_word}th")
            }
        }
    };
    hyphen_parts.push(transformed);
    let new_last = hyphen_parts.join("-");

    if parts.is_empty() {
        new_last
    } else {
        format!("{} {new_last}", parts.join(" "))
    }
}

fn ordinal_fr(value: u64) -> String {
    if value == 1 {
        return "premier".to_string();
    }
    let mut word = cardinal(Lang::Fr, value);
    if let Some(base) = word.strip_suffix("cinq") {
        word = format!("{base}cinquième");
    } else if let Some(base) = word.strip_suffix("neuf") {
        word = format!("{base}neuvième");
    } else {
        if let Some(base) = word.strip_suffix('e') {
            word = base.to_string();
        }
        word.push_str("ième");
    }
    word
}

fn ends_with_scale_ordinal(word: &str) -> bool {
    word.chars().all(|c| c.is_ascii_lowercase())
        && (word
            .strip_suffix("illionste")
            .is_some_and(|prefix| !prefix.is_empty())
            || word
                .strip_suffix("illiardste")
                .is_some_and(|prefix| !prefix.is_empty()))
}

fn ordinal_de(value: u64) -> String {
    const ORDS: &[(&str, &str)] = &[
        ("eins", "ers"),
        ("drei", "drit"),
        ("acht", "ach"),
        ("sieben", "sieb"),
        ("ig", "igs"),
        ("ert", "erts"),
        ("end", "ends"),
        ("ion", "ions"),
        ("nen", "ns"),
        ("rde", "rds"),
        ("rden", "rds"),
    ];

    let mut word = cardinal(Lang::De, value).to_lowercase();
    for &(suffix, replacement) in ORDS {
        if let Some(base) = word.strip_suffix(suffix) {
            word = format!("{base}{replacement}");
            break;
        }
    }

    let mut result = format!("{word}te");
    if result == "eintausendste" || result == "einhundertste" {
        if let Some(stripped) = result.strip_prefix("ein") {
            result = stripped.to_string();
        }
    }
    if let Some(rest) = result.strip_prefix("eine ") {
        if ends_with_scale_ordinal(rest) {
            result = rest.to_string();
        }
    }
    if let Some(space) = result.rfind(' ') {
        if ends_with_scale_ordinal(&result[space + 1..]) {
            result.remove(space);
        }
    }
    result
}

fn ordinal_stem_es(value: u64) -> Option<&'static str> {
    match value {
        10 => Some("décim"),
        20 => Some("vigésim"),
        30 => Some("trigésim"),
        40 => Some("cuadragésim"),
        50 => Some("quincuagésim"),
        60 => Some("sexagésim"),
        70 => Some("septuagésim"),
        80 => Some("octogésim"),
        90 => Some("nonagésim"),
        100 => Some("centésim"),
        200 => Some("ducentésim"),
        300 => Some("tricentésim"),
        400 => Some("cuadrigentésim"),
        500 => Some("quingentésim"),
        600 => Some("sexcentésim"),
        700 => Some("septigentésim"),
        800 => Some("octigentésim"),
        900 => Some("noningentésim"),
        1_000 => Some("milésim"),
        1_000_000 => Some("millonésim"),
        1_000_000_000 => Some("billonésim"),
        _ => None,
    }
}

fn ordinal_small_es(value: u64) -> Option<&'static str> {
    match value {
        1 => Some("primer"),
        2 => Some("segund"),
        3 => Some("tercer"),
        4 => Some("cuart"),
        5 => Some("quint"),
        6 => Some("sext"),
        7 => Some("séptim"),
        8 => Some("octav"),
        9 => Some("noven"),
        10 => Some("décim"),
        _ => None,
    }
}

fn ordinal_es(value: u64) -> String {
    let text = if value == 0 {
        String::new()
    } else if value <= 10 {
        match ordinal_small_es(value) {
            Some(stem) => format!("{stem}o"),
            None => String::new(),
        }
    } else if value <= 29 {
        let tens = (value / 10) * 10;
        let stem = ordinal_stem_es(tens).unwrap_or("");
        let stem = stem.replace('é', "e");
        format!("{stem}o{}", ordinal_es(value % 10))
    } else if value <= 100 {
        let tens = (value / 10) * 10;
        let stem = ordinal_stem_es(tens).unwrap_or("");
        format!("{stem}o {}", ordinal_es(value - tens))
    } else if value <= 1000 {
        let hundreds = (value / 100) * 100;
        let stem = ordinal_stem_es(hundreds).unwrap_or("");
        format!("{stem}o {}", ordinal_es(value - hundreds))
    } else {
        let mut dec = 1000_u64;
        while dec <= u64::MAX / 1000 && dec * 1000 <= value {
            dec *= 1000;
        }
        let high = value / dec;
        let low = value % dec;
        let cardinal_part = if high == 1 {
            String::new()
        } else {
            cardinal(Lang::Es, high)
        };
        let stem = ordinal_stem_es(dec).unwrap_or("");
        if stem.is_empty() {
            cardinal(Lang::Es, value)
        } else {
            format!("{cardinal_part}{stem}o {}", ordinal_es(low))
        }
    };
    text.trim().replace("oo", "o")
}
