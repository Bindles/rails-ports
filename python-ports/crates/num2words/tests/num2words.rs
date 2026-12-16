use num2words::{num2words, Form, Lang, Num2Words, Num2WordsError};

fn cardinal(value: i64, lang: Lang) -> String {
    num2words(value, lang, Form::Cardinal).unwrap()
}

fn ordinal(value: i64, lang: Lang) -> String {
    num2words(value, lang, Form::Ordinal).unwrap()
}

fn ordinal_num(value: i64, lang: Lang) -> String {
    num2words(value, lang, Form::OrdinalNum).unwrap()
}

#[test]
fn parse_lang_and_codes() {
    assert_eq!(Lang::parse("en").unwrap(), Lang::En);
    assert_eq!(Lang::parse("en_US").unwrap(), Lang::En);
    assert_eq!(Lang::parse("EN-gb").unwrap(), Lang::En);
    assert_eq!(Lang::parse(" en_us ").unwrap(), Lang::En);
    assert_eq!(Lang::parse("fr").unwrap(), Lang::Fr);
    assert_eq!(Lang::parse("FR-fr").unwrap(), Lang::Fr);
    assert_eq!(Lang::parse("de_DE").unwrap(), Lang::De);
    assert_eq!(Lang::parse("de-de").unwrap(), Lang::De);
    assert_eq!(Lang::parse("es_ES").unwrap(), Lang::Es);
    assert_eq!(Lang::parse("ES").unwrap(), Lang::Es);

    assert_eq!(Lang::En.code(), "en");
    assert_eq!(Lang::Fr.code(), "fr");
    assert_eq!(Lang::De.code(), "de");
    assert_eq!(Lang::Es.code(), "es");

    assert_eq!(
        Lang::parse("xx"),
        Err(Num2WordsError::UnsupportedLanguage("xx".to_string()))
    );
    assert_eq!(
        Lang::parse("en_US_POSIX"),
        Err(Num2WordsError::UnsupportedLanguage(
            "en_US_POSIX".to_string()
        ))
    );
    assert_eq!(
        Lang::parse(""),
        Err(Num2WordsError::UnsupportedLanguage(String::new()))
    );
}

#[test]
fn builder_defaults_and_chaining() {
    assert_eq!(Num2Words::new(42).to_words().unwrap(), "forty-two");
    assert_eq!(
        Num2Words::new(42)
            .lang(Lang::Fr)
            .form(Form::Cardinal)
            .to_words()
            .unwrap(),
        "quarante-deux"
    );
    assert_eq!(
        Num2Words::new(42)
            .lang(Lang::De)
            .form(Form::Ordinal)
            .to_words()
            .unwrap(),
        "zweiundvierzigste"
    );
    assert_eq!(
        Num2Words::new(42)
            .lang(Lang::Es)
            .form(Form::OrdinalNum)
            .to_words()
            .unwrap(),
        "42º"
    );
    assert_eq!(
        Num2Words::new(42).form(Form::Ordinal).to_words().unwrap(),
        "forty-second"
    );
    assert_eq!(
        Num2Words::new(42)
            .form(Form::OrdinalNum)
            .to_words()
            .unwrap(),
        "42nd"
    );
    assert_eq!(
        Num2Words::new(42).lang(Lang::Es).to_words().unwrap(),
        "cuarenta y dos"
    );

    // The builder is reusable and does not consume its input on conversion.
    let converter = Num2Words::new(21).lang(Lang::Fr);
    assert_eq!(converter.to_words().unwrap(), "vingt et un");
    assert_eq!(converter.to_words().unwrap(), "vingt et un");
    assert_eq!(
        converter.form(Form::Ordinal).to_words().unwrap(),
        "vingt et unième"
    );
}

#[test]
fn english_cardinals_pinned_and_boundaries() {
    let cases = [
        (0, "zero"),
        (1, "one"),
        (2, "two"),
        (3, "three"),
        (4, "four"),
        (5, "five"),
        (7, "seven"),
        (8, "eight"),
        (9, "nine"),
        (10, "ten"),
        (11, "eleven"),
        (12, "twelve"),
        (13, "thirteen"),
        (15, "fifteen"),
        (16, "sixteen"),
        (17, "seventeen"),
        (19, "nineteen"),
        (20, "twenty"),
        (21, "twenty-one"),
        (22, "twenty-two"),
        (26, "twenty-six"),
        (30, "thirty"),
        (40, "forty"),
        (42, "forty-two"),
        (60, "sixty"),
        (70, "seventy"),
        (80, "eighty"),
        (90, "ninety"),
        (99, "ninety-nine"),
        (100, "one hundred"),
        (101, "one hundred and one"),
        (110, "one hundred and ten"),
        (123, "one hundred and twenty-three"),
        (200, "two hundred"),
        (201, "two hundred and one"),
        (234, "two hundred and thirty-four"),
        (999, "nine hundred and ninety-nine"),
        (1000, "one thousand"),
        (1001, "one thousand and one"),
        (1100, "one thousand, one hundred"),
        (1234, "one thousand, two hundred and thirty-four"),
        (2000, "two thousand"),
        (2024, "two thousand and twenty-four"),
        (10000, "ten thousand"),
        (10001, "ten thousand and one"),
        (21000, "twenty-one thousand"),
        (24120, "twenty-four thousand, one hundred and twenty"),
        (80000, "eighty thousand"),
        (100000, "one hundred thousand"),
        (200000, "two hundred thousand"),
        (234567, "two hundred and thirty-four thousand, five hundred and sixty-seven"),
        (999999, "nine hundred and ninety-nine thousand, nine hundred and ninety-nine"),
        (1000000, "one million"),
        (1000001, "one million and one"),
        (2000000, "two million"),
        (1000000001, "one billion and one"),
        (1234567890, "one billion, two hundred and thirty-four million, five hundred and sixty-seven thousand, eight hundred and ninety"),
        (
            999_999_999_999,
            "nine hundred and ninety-nine billion, nine hundred and ninety-nine million, nine hundred and ninety-nine thousand, nine hundred and ninety-nine",
        ),
        (-21, "minus twenty-one"),
        (-42, "minus forty-two"),
        (-999_999_999_999, "minus nine hundred and ninety-nine billion, nine hundred and ninety-nine million, nine hundred and ninety-nine thousand, nine hundred and ninety-nine"),
    ];
    for (value, expected) in cases {
        assert_eq!(cardinal(value, Lang::En), expected, "value {value}");
    }
}

#[test]
fn english_ordinals_and_numerals() {
    let cases = [
        (0, "zeroth", "0th"),
        (1, "first", "1st"),
        (2, "second", "2nd"),
        (3, "third", "3rd"),
        (4, "fourth", "4th"),
        (5, "fifth", "5th"),
        (6, "sixth", "6th"),
        (7, "seventh", "7th"),
        (8, "eighth", "8th"),
        (9, "ninth", "9th"),
        (10, "tenth", "10th"),
        (11, "eleventh", "11th"),
        (12, "twelfth", "12th"),
        (13, "thirteenth", "13th"),
        (18, "eighteenth", "18th"),
        (20, "twentieth", "20th"),
        (21, "twenty-first", "21st"),
        (22, "twenty-second", "22nd"),
        (23, "twenty-third", "23rd"),
        (24, "twenty-fourth", "24th"),
        (30, "thirtieth", "30th"),
        (31, "thirty-first", "31st"),
        (40, "fortieth", "40th"),
        (42, "forty-second", "42nd"),
        (50, "fiftieth", "50th"),
        (60, "sixtieth", "60th"),
        (70, "seventieth", "70th"),
        (80, "eightieth", "80th"),
        (90, "ninetieth", "90th"),
        (99, "ninety-ninth", "99th"),
        (100, "one hundredth", "100th"),
        (101, "one hundred and first", "101st"),
        (110, "one hundred and tenth", "110th"),
        (111, "one hundred and eleventh", "111th"),
        (200, "two hundredth", "200th"),
        (1000, "one thousandth", "1000th"),
        (1001, "one thousand and first", "1001st"),
        (
            1234,
            "one thousand, two hundred and thirty-fourth",
            "1234th",
        ),
        (1000000, "one millionth", "1000000th"),
        (1000000000, "one billionth", "1000000000th"),
    ];
    for (value, words, numeral) in cases {
        assert_eq!(ordinal(value, Lang::En), words, "value {value}");
        assert_eq!(ordinal_num(value, Lang::En), numeral, "value {value}");
    }
}

#[test]
fn french_cardinals_pinned_and_boundaries() {
    let cases = [
        (0, "zéro"),
        (1, "un"),
        (2, "deux"),
        (5, "cinq"),
        (10, "dix"),
        (11, "onze"),
        (16, "seize"),
        (17, "dix-sept"),
        (19, "dix-neuf"),
        (20, "vingt"),
        (21, "vingt et un"),
        (22, "vingt-deux"),
        (30, "trente"),
        (42, "quarante-deux"),
        (60, "soixante"),
        (61, "soixante et un"),
        (70, "soixante-dix"),
        (71, "soixante et onze"),
        (72, "soixante-douze"),
        (79, "soixante-dix-neuf"),
        (80, "quatre-vingts"),
        (81, "quatre-vingt-un"),
        (90, "quatre-vingt-dix"),
        (91, "quatre-vingt-onze"),
        (99, "quatre-vingt-dix-neuf"),
        (100, "cent"),
        (101, "cent un"),
        (110, "cent dix"),
        (200, "deux cents"),
        (201, "deux cent un"),
        (234, "deux cent trente-quatre"),
        (999, "neuf cent quatre-vingt-dix-neuf"),
        (1000, "mille"),
        (1001, "mille un"),
        (1100, "mille cent"),
        (1234, "mille deux cent trente-quatre"),
        (2000, "deux mille"),
        (10000, "dix mille"),
        (21000, "vingt et un mille"),
        (24120, "vingt-quatre mille cent vingt"),
        (71000, "soixante et onze mille"),
        (80000, "quatre-vingt mille"),
        (200000, "deux cent mille"),
        (234567, "deux cent trente-quatre mille cinq cent soixante-sept"),
        (999999, "neuf cent quatre-vingt-dix-neuf mille neuf cent quatre-vingt-dix-neuf"),
        (1000000, "un million"),
        (1000001, "un million un"),
        (2000000, "deux millions"),
        (21000000, "vingt et un millions"),
        (200000000, "deux cents millions"),
        (1000000000, "un milliard"),
        (1000000001, "un milliard un"),
        (1234567890, "un milliard deux cent trente-quatre millions cinq cent soixante-sept mille huit cent quatre-vingt-dix"),
        (
            999_999_999_999,
            "neuf cent quatre-vingt-dix-neuf milliards neuf cent quatre-vingt-dix-neuf millions neuf cent quatre-vingt-dix-neuf mille neuf cent quatre-vingt-dix-neuf",
        ),
        (-21, "moins vingt et un"),
        (-42, "moins quarante-deux"),
    ];
    for (value, expected) in cases {
        assert_eq!(cardinal(value, Lang::Fr), expected, "value {value}");
    }
}

#[test]
fn french_ordinals_and_numerals() {
    let cases = [
        (0, "zéroième", "0me"),
        (1, "premier", "1er"),
        (2, "deuxième", "2me"),
        (3, "troisième", "3me"),
        (4, "quatrième", "4me"),
        (5, "cinquième", "5me"),
        (9, "neuvième", "9me"),
        (10, "dixième", "10me"),
        (11, "onzième", "11me"),
        (17, "dix-septième", "17me"),
        (19, "dix-neuvième", "19me"),
        (20, "vingtième", "20me"),
        (21, "vingt et unième", "21me"),
        (25, "vingt-cinquième", "25me"),
        (30, "trentième", "30me"),
        (40, "quarantième", "40me"),
        (42, "quarante-deuxième", "42me"),
        (70, "soixante-dixième", "70me"),
        (80, "quatre-vingtsième", "80me"),
        (81, "quatre-vingt-unième", "81me"),
        (90, "quatre-vingt-dixième", "90me"),
        (99, "quatre-vingt-dix-neuvième", "99me"),
        (100, "centième", "100me"),
        (101, "cent unième", "101me"),
        (200, "deux centsième", "200me"),
        (1000, "millième", "1000me"),
        (1001, "mille unième", "1001me"),
        (1234, "mille deux cent trente-quatrième", "1234me"),
        (1000000, "un millionième", "1000000me"),
        (2000000, "deux millionsième", "2000000me"),
        (1000000000, "un milliardième", "1000000000me"),
    ];
    for (value, words, numeral) in cases {
        assert_eq!(ordinal(value, Lang::Fr), words, "value {value}");
        assert_eq!(ordinal_num(value, Lang::Fr), numeral, "value {value}");
    }
}

#[test]
fn german_cardinals_pinned_and_boundaries() {
    let cases = [
        (0, "null"),
        (1, "eins"),
        (2, "zwei"),
        (3, "drei"),
        (5, "fünf"),
        (7, "sieben"),
        (8, "acht"),
        (10, "zehn"),
        (11, "elf"),
        (12, "zwölf"),
        (16, "sechzehn"),
        (17, "siebzehn"),
        (20, "zwanzig"),
        (21, "einundzwanzig"),
        (22, "zweiundzwanzig"),
        (30, "dreißig"),
        (42, "zweiundvierzig"),
        (80, "achtzig"),
        (90, "neunzig"),
        (99, "neunundneunzig"),
        (100, "einhundert"),
        (101, "einhunderteins"),
        (110, "einhundertzehn"),
        (123, "einhundertdreiundzwanzig"),
        (200, "zweihundert"),
        (201, "zweihunderteins"),
        (234, "zweihundertvierunddreißig"),
        (999, "neunhundertneunundneunzig"),
        (1000, "eintausend"),
        (1001, "eintausendeins"),
        (1100, "eintausendeinhundert"),
        (1234, "eintausendzweihundertvierunddreißig"),
        (2000, "zweitausend"),
        (2024, "zweitausendvierundzwanzig"),
        (10000, "zehntausend"),
        (10001, "zehntausendeins"),
        (21000, "einundzwanzigtausend"),
        (24120, "vierundzwanzigtausendeinhundertzwanzig"),
        (71000, "einundsiebzigtausend"),
        (80000, "achtzigtausend"),
        (200000, "zweihunderttausend"),
        (234567, "zweihundertvierunddreißigtausendfünfhundertsiebenundsechzig"),
        (999999, "neunhundertneunundneunzigtausendneunhundertneunundneunzig"),
        (1000000, "eine Million"),
        (1000001, "eine Million eins"),
        (1234567, "eine Million zweihundertvierunddreißigtausendfünfhundertsiebenundsechzig"),
        (2000000, "zwei Millionen"),
        (21000000, "einundzwanzig Millionen"),
        (200000000, "zweihundert Millionen"),
        (1000000000, "eine Milliarde"),
        (1000000001, "eine Milliarde eins"),
        (2000000000, "zwei Milliarden"),
        (1234567890, "eine Milliarde zweihundertvierunddreißig Millionen fünfhundertsiebenundsechzigtausendachthundertneunzig"),
        (
            999_999_999_999,
            "neunhundertneunundneunzig Milliarden neunhundertneunundneunzig Millionen neunhundertneunundneunzigtausendneunhundertneunundneunzig",
        ),
        (-21, "minus einundzwanzig"),
        (-42, "minus zweiundvierzig"),
    ];
    for (value, expected) in cases {
        assert_eq!(cardinal(value, Lang::De), expected, "value {value}");
    }
}

#[test]
fn german_ordinals_and_numerals() {
    let cases = [
        (0, "nullte", "0."),
        (1, "erste", "1."),
        (2, "zweite", "2."),
        (3, "dritte", "3."),
        (4, "vierte", "4."),
        (7, "siebte", "7."),
        (8, "achte", "8."),
        (10, "zehnte", "10."),
        (11, "elfte", "11."),
        (12, "zwölfte", "12."),
        (13, "dreizehnte", "13."),
        (17, "siebzehnte", "17."),
        (19, "neunzehnte", "19."),
        (20, "zwanzigste", "20."),
        (21, "einundzwanzigste", "21."),
        (22, "zweiundzwanzigste", "22."),
        (25, "fünfundzwanzigste", "25."),
        (30, "dreißigste", "30."),
        (40, "vierzigste", "40."),
        (42, "zweiundvierzigste", "42."),
        (70, "siebzigste", "70."),
        (80, "achtzigste", "80."),
        (90, "neunzigste", "90."),
        (99, "neunundneunzigste", "99."),
        (100, "hundertste", "100."),
        (101, "einhunderterste", "101."),
        (110, "einhundertzehnte", "110."),
        (111, "einhundertelfte", "111."),
        (200, "zweihundertste", "200."),
        (1000, "tausendste", "1000."),
        (1001, "eintausenderste", "1001."),
        (1234, "eintausendzweihundertvierunddreißigste", "1234."),
        (2000, "zweitausendste", "2000."),
        (10000, "zehntausendste", "10000."),
        (1000000, "millionste", "1000000."),
        (2000000, "zweimillionste", "2000000."),
        (1000000000, "milliardste", "1000000000."),
    ];
    for (value, words, numeral) in cases {
        assert_eq!(ordinal(value, Lang::De), words, "value {value}");
        assert_eq!(ordinal_num(value, Lang::De), numeral, "value {value}");
    }
}

#[test]
fn spanish_cardinals_pinned_and_boundaries() {
    let cases = [
        (0, "cero"),
        (1, "uno"),
        (2, "dos"),
        (10, "diez"),
        (11, "once"),
        (15, "quince"),
        (16, "dieciséis"),
        (20, "veinte"),
        (21, "veintiuno"),
        (22, "veintidós"),
        (23, "veintitrés"),
        (26, "veintiséis"),
        (29, "veintinueve"),
        (30, "treinta"),
        (31, "treinta y uno"),
        (40, "cuarenta"),
        (42, "cuarenta y dos"),
        (60, "sesenta"),
        (70, "setenta"),
        (80, "ochenta"),
        (90, "noventa"),
        (99, "noventa y nueve"),
        (100, "cien"),
        (101, "ciento uno"),
        (110, "ciento diez"),
        (123, "ciento veintitrés"),
        (200, "doscientos"),
        (201, "doscientos uno"),
        (234, "doscientos treinta y cuatro"),
        (500, "quinientos"),
        (700, "setecientos"),
        (900, "novecientos"),
        (999, "novecientos noventa y nueve"),
        (1000, "mil"),
        (1001, "mil uno"),
        (1100, "mil cien"),
        (1234, "mil doscientos treinta y cuatro"),
        (2000, "dos mil"),
        (10000, "diez mil"),
        (21000, "veintiuno mil"),
        (24120, "veinticuatro mil ciento veinte"),
        (71000, "setenta y uno mil"),
        (80000, "ochenta mil"),
        (100000, "cien mil"),
        (101000, "ciento uno mil"),
        (200000, "doscientos mil"),
        (234567, "doscientos treinta y cuatro mil quinientos sesenta y siete"),
        (999999, "novecientos noventa y nueve mil novecientos noventa y nueve"),
        (1000000, "un millón"),
        (1000001, "un millón uno"),
        (2000000, "dos millones"),
        (21000000, "veintiuno millones"),
        (200000000, "doscientos millones"),
        (1000000000, "mil millones"),
        (1000000001, "mil millones uno"),
        (1234567890, "mil doscientos treinta y cuatro millones quinientos sesenta y siete mil ochocientos noventa"),
        (
            999_999_999_999,
            "novecientos noventa y nueve mil novecientos noventa y nueve millones novecientos noventa y nueve mil novecientos noventa y nueve",
        ),
        (-21, "menos veintiuno"),
        (-42, "menos cuarenta y dos"),
    ];
    for (value, expected) in cases {
        assert_eq!(cardinal(value, Lang::Es), expected, "value {value}");
    }
}

#[test]
fn spanish_ordinals_and_numerals() {
    let cases = [
        (0, "", "0º"),
        (1, "primero", "1º"),
        (2, "segundo", "2º"),
        (3, "tercero", "3º"),
        (4, "cuarto", "4º"),
        (6, "sexto", "6º"),
        (7, "séptimo", "7º"),
        (8, "octavo", "8º"),
        (9, "noveno", "9º"),
        (10, "décimo", "10º"),
        (11, "decimoprimero", "11º"),
        (12, "decimosegundo", "12º"),
        (13, "decimotercero", "13º"),
        (17, "decimoséptimo", "17º"),
        (18, "decimoctavo", "18º"),
        (19, "decimonoveno", "19º"),
        (20, "vigesimo", "20º"),
        (21, "vigesimoprimero", "21º"),
        (22, "vigesimosegundo", "22º"),
        (25, "vigesimoquinto", "25º"),
        (30, "trigésimo", "30º"),
        (31, "trigésimo primero", "31º"),
        (40, "cuadragésimo", "40º"),
        (42, "cuadragésimo segundo", "42º"),
        (50, "quincuagésimo", "50º"),
        (60, "sexagésimo", "60º"),
        (70, "septuagésimo", "70º"),
        (80, "octogésimo", "80º"),
        (90, "nonagésimo", "90º"),
        (99, "nonagésimo noveno", "99º"),
        (100, "centésimo", "100º"),
        (101, "centésimo primero", "101º"),
        (110, "centésimo décimo", "110º"),
        (111, "centésimo decimoprimero", "111º"),
        (200, "ducentésimo", "200º"),
        (1000, "milésimo", "1000º"),
        (1001, "milésimo primero", "1001º"),
        (1234, "milésimo ducentésimo trigésimo cuarto", "1234º"),
        (2000, "dosmilésimo", "2000º"),
        (10000, "diezmilésimo", "10000º"),
        (1000000, "millonésimo", "1000000º"),
        (2000000, "dosmillonésimo", "2000000º"),
        (1000000000, "billonésimo", "1000000000º"),
    ];
    for (value, words, numeral) in cases {
        assert_eq!(ordinal(value, Lang::Es), words, "value {value}");
        assert_eq!(ordinal_num(value, Lang::Es), numeral, "value {value}");
    }
}

#[test]
fn all_languages_zero_and_negative_cardinals() {
    assert_eq!(cardinal(0, Lang::En), "zero");
    assert_eq!(cardinal(0, Lang::Fr), "zéro");
    assert_eq!(cardinal(0, Lang::De), "null");
    assert_eq!(cardinal(0, Lang::Es), "cero");
    assert_eq!(cardinal(-42, Lang::En), "minus forty-two");
    assert_eq!(cardinal(-42, Lang::Fr), "moins quarante-deux");
    assert_eq!(cardinal(-42, Lang::De), "minus zweiundvierzig");
    assert_eq!(cardinal(-42, Lang::Es), "menos cuarenta y dos");
}

#[test]
fn out_of_range_errors() {
    for lang in [Lang::En, Lang::Fr, Lang::De, Lang::Es] {
        for form in [Form::Cardinal, Form::Ordinal, Form::OrdinalNum] {
            assert_eq!(
                num2words(1_000_000_000_000, lang, form),
                Err(Num2WordsError::OutOfRange(1_000_000_000_000))
            );
            assert_eq!(
                num2words(-1_000_000_000_000, lang, form),
                Err(Num2WordsError::OutOfRange(-1_000_000_000_000))
            );
            assert_eq!(
                num2words(i64::MAX, lang, form),
                Err(Num2WordsError::OutOfRange(i64::MAX))
            );
            assert_eq!(
                num2words(i64::MIN, lang, form),
                Err(Num2WordsError::OutOfRange(i64::MIN))
            );
        }
    }
    assert!(num2words(999_999_999_999, Lang::En, Form::Cardinal).is_ok());
    assert!(num2words(-999_999_999_999, Lang::En, Form::Cardinal).is_ok());
    assert!(num2words(999_999_999_999, Lang::En, Form::Ordinal).is_ok());
    assert!(num2words(999_999_999_999, Lang::En, Form::OrdinalNum).is_ok());
    assert_eq!(
        Num2Words::new(1_000_000_000_000).to_words(),
        Err(Num2WordsError::OutOfRange(1_000_000_000_000))
    );
}

#[test]
fn invalid_ordinal_errors() {
    for lang in [Lang::En, Lang::Fr, Lang::De, Lang::Es] {
        assert_eq!(
            num2words(-1, lang, Form::Ordinal),
            Err(Num2WordsError::InvalidOrdinal(-1))
        );
        assert_eq!(
            num2words(-1, lang, Form::OrdinalNum),
            Err(Num2WordsError::InvalidOrdinal(-1))
        );
        assert_eq!(
            num2words(-999_999_999_999, lang, Form::Ordinal),
            Err(Num2WordsError::InvalidOrdinal(-999_999_999_999))
        );
    }
    assert_eq!(
        Num2Words::new(-21).form(Form::Ordinal).to_words(),
        Err(Num2WordsError::InvalidOrdinal(-21))
    );
    assert_eq!(
        num2words(-1, Lang::En, Form::Cardinal).unwrap(),
        "minus one"
    );
}

#[test]
fn max_value_ordinals_do_not_panic_or_error() {
    for lang in [Lang::En, Lang::Fr, Lang::De, Lang::Es] {
        let words = ordinal(999_999_999_999, lang);
        assert!(!words.is_empty(), "{lang:?}");
        let numeral = ordinal_num(999_999_999_999, lang);
        assert!(numeral.starts_with("999999999999"), "{lang:?}: {numeral}");
    }
}

#[test]
fn output_grid_is_clean_and_non_empty_across_languages_and_forms() {
    for lang in [Lang::En, Lang::Fr, Lang::De, Lang::Es] {
        for form in [Form::Cardinal, Form::Ordinal, Form::OrdinalNum] {
            for value in [
                0i64, 1, 5, 11, 16, 21, 42, 80, 81, 99, 100, 101, 200, 201, 1000, 1001, 1100, 2000,
                21000, 71000, 100000, 1000000, 1000001, 2000000, 1000000000, 1000000001,
            ] {
                let rendered = num2words(value, lang, form).unwrap();
                if lang == Lang::Es && form == Form::Ordinal && value == 0 {
                    assert_eq!(rendered, "", "Spanish zero ordinal is empty by design");
                    continue;
                }
                assert!(!rendered.is_empty(), "{lang:?} {form:?} {value}");
                assert_eq!(rendered.trim(), rendered, "{lang:?} {form:?} {value}");
                assert!(
                    !rendered.contains("  "),
                    "{lang:?} {form:?} {value}: {rendered}"
                );
            }
        }
    }
}
