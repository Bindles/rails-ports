use std::collections::HashSet;

use money::{Currency, ExchangeRates, FormatOptions, Money, MoneyError, SymbolPosition};

fn usd(minor: i64) -> Money {
    Money::new(minor, Currency::USD)
}

// ---------------------------------------------------------------- currency

#[test]
fn currency_table_covers_required_currencies() {
    let usd = Currency::USD;
    assert_eq!(usd.code(), "USD");
    assert_eq!(usd.name(), "United States Dollar");
    assert_eq!(usd.symbol(), "$");
    assert_eq!(usd.exponent(), 2);

    let eur = Currency::EUR;
    assert_eq!(eur.code(), "EUR");
    assert_eq!(eur.name(), "Euro");
    assert_eq!(eur.symbol(), "€");
    assert_eq!(eur.exponent(), 2);

    let gbp = Currency::GBP;
    assert_eq!(gbp.code(), "GBP");
    assert_eq!(gbp.symbol(), "£");
    assert_eq!(gbp.exponent(), 2);

    let jpy = Currency::JPY;
    assert_eq!(jpy.code(), "JPY");
    assert_eq!(jpy.name(), "Japanese Yen");
    assert_eq!(jpy.symbol(), "¥");
    assert_eq!(jpy.exponent(), 0);

    assert_eq!(Currency::KRW.exponent(), 0);
    assert_eq!(Currency::KWD.exponent(), 3);
    assert_eq!(Currency::BHD.exponent(), 3);
    assert_eq!(Currency::TND.exponent(), 3);
    assert_eq!(Currency::CHF.exponent(), 2);
    assert_eq!(Currency::CAD.exponent(), 2);
    assert_eq!(Currency::CAD.symbol(), "C$");
    assert_eq!(Currency::AUD.exponent(), 2);
    assert_eq!(Currency::AUD.symbol(), "A$");
    assert_eq!(Currency::CNY.exponent(), 2);
    assert_eq!(Currency::INR.exponent(), 2);
    assert_eq!(Currency::INR.symbol(), "₹");
    assert_eq!(Currency::BRL.exponent(), 2);
    assert_eq!(Currency::BRL.symbol(), "R$");
    assert_eq!(Currency::CLF.exponent(), 4);
}

#[test]
fn currency_exponents_match_iso_categories() {
    for currency in [
        Currency::BIF,
        Currency::CLP,
        Currency::DJF,
        Currency::GNF,
        Currency::ISK,
        Currency::JPY,
        Currency::KMF,
        Currency::KRW,
        Currency::PYG,
        Currency::RWF,
        Currency::UGX,
        Currency::VND,
        Currency::VUV,
        Currency::XAF,
        Currency::XOF,
        Currency::XPF,
    ] {
        assert_eq!(
            currency.exponent(),
            0,
            "{} should have 0 decimals",
            currency
        );
    }
    for currency in [
        Currency::BHD,
        Currency::IQD,
        Currency::JOD,
        Currency::KWD,
        Currency::LYD,
        Currency::OMR,
        Currency::TND,
    ] {
        assert_eq!(
            currency.exponent(),
            3,
            "{} should have 3 decimals",
            currency
        );
    }
}

#[test]
fn currency_from_code_is_case_insensitive() {
    assert_eq!(Currency::from_code("usd"), Some(Currency::USD));
    assert_eq!(Currency::from_code("USD"), Some(Currency::USD));
    assert_eq!(Currency::from_code("Eur"), Some(Currency::EUR));
    assert_eq!(Currency::from_code("  jpy "), Some(Currency::JPY));
    assert_eq!(Currency::from_code("XYZ"), None);
    assert_eq!(Currency::from_code("US"), None);
    assert_eq!(Currency::from_code(""), None);
    assert_eq!(Currency::from_code("USDT"), None);
}

#[test]
fn currency_table_is_broad_and_unique() {
    assert!(
        Currency::all().len() >= 140,
        "expected the active ISO set, got {}",
        Currency::all().len()
    );
    assert_eq!(Currency::all(), Currency::ALL_CURRENCIES);
    let mut codes = HashSet::new();
    for &currency in Currency::ALL_CURRENCIES {
        let code = currency.code();
        assert_eq!(code.len(), 3, "code must be three letters: {code}");
        assert!(code.bytes().all(|b| b.is_ascii_uppercase()), "{code}");
        assert!(codes.insert(code), "duplicate currency code: {code}");
        assert!(!currency.name().is_empty(), "{code} has no name");
        assert!(!currency.symbol().is_empty(), "{code} has no symbol");
        assert!(currency.exponent() <= 4, "{code} has an odd exponent");
        assert_eq!(Currency::from_code(code), Some(currency));
    }
    assert_eq!(Currency::USD.to_string(), "USD");
    assert_eq!(Currency::JPY.to_string(), "JPY");
}

// -------------------------------------------------------------- arithmetic

#[test]
fn constructors_and_accessors() {
    let money = Money::new(500, Currency::USD);
    assert_eq!(money.minor(), 500);
    assert_eq!(money.currency(), Currency::USD);
    assert_eq!(Money::zero(Currency::EUR).minor(), 0);
    assert_eq!(Money::zero(Currency::EUR).currency(), Currency::EUR);
}

#[test]
fn checked_add_and_sub() {
    let a = usd(500);
    let b = usd(250);
    assert_eq!(a.checked_add(b), Ok(usd(750)));
    assert_eq!(a.checked_sub(b), Ok(usd(250)));
    assert_eq!(b.checked_sub(a), Ok(usd(-250)));

    let mismatch = a.checked_add(Money::new(100, Currency::EUR));
    assert_eq!(
        mismatch,
        Err(MoneyError::CurrencyMismatch {
            left: Currency::USD,
            right: Currency::EUR,
        })
    );
    assert_eq!(
        a.checked_sub(Money::new(100, Currency::EUR)),
        Err(MoneyError::CurrencyMismatch {
            left: Currency::USD,
            right: Currency::EUR,
        })
    );

    assert_eq!(
        Money::new(i64::MAX, Currency::USD).checked_add(usd(1)),
        Err(MoneyError::Overflow)
    );
    assert_eq!(
        Money::new(i64::MIN, Currency::USD).checked_add(usd(-1)),
        Err(MoneyError::Overflow)
    );
    assert_eq!(
        Money::new(i64::MIN, Currency::USD).checked_sub(usd(1)),
        Err(MoneyError::Overflow)
    );
    assert_eq!(
        Money::new(i64::MAX, Currency::USD).checked_sub(usd(-1)),
        Err(MoneyError::Overflow)
    );
    assert_eq!(
        Money::new(i64::MAX, Currency::USD).checked_add(usd(0)),
        Ok(Money::new(i64::MAX, Currency::USD))
    );
}

#[test]
fn checked_mul_and_div() {
    assert_eq!(usd(250).checked_mul(3), Ok(usd(750)));
    assert_eq!(usd(-250).checked_mul(3), Ok(usd(-750)));
    assert_eq!(usd(250).checked_mul(0), Ok(usd(0)));
    assert_eq!(
        Money::new(i64::MAX, Currency::USD).checked_mul(2),
        Err(MoneyError::Overflow)
    );
    assert_eq!(
        Money::new(i64::MIN, Currency::USD).checked_mul(-1),
        Err(MoneyError::Overflow)
    );

    // Half away from zero for every sign combination.
    assert_eq!(usd(5).checked_div(2), Ok(usd(3)));
    assert_eq!(usd(-5).checked_div(2), Ok(usd(-3)));
    assert_eq!(usd(5).checked_div(-2), Ok(usd(-3)));
    assert_eq!(usd(-5).checked_div(-2), Ok(usd(3)));
    assert_eq!(usd(3).checked_div(2), Ok(usd(2)));
    assert_eq!(usd(1).checked_div(2), Ok(usd(1)));
    assert_eq!(usd(2).checked_div(5), Ok(usd(0)));
    assert_eq!(usd(-2).checked_div(5), Ok(usd(0)));
    assert_eq!(usd(-1).checked_div(2), Ok(usd(-1)));
    assert_eq!(usd(4).checked_div(2), Ok(usd(2)));
    assert_eq!(usd(0).checked_div(5), Ok(usd(0)));
    assert_eq!(usd(5).checked_div(1), Ok(usd(5)));
    assert_eq!(usd(5).checked_div(-1), Ok(usd(-5)));
    assert_eq!(usd(5).checked_div(0), Err(MoneyError::DivisionByZero));
    assert_eq!(
        Money::new(i64::MIN, Currency::USD).checked_div(1),
        Ok(Money::new(i64::MIN, Currency::USD))
    );
    assert_eq!(
        Money::new(i64::MIN, Currency::USD).checked_div(-1),
        Err(MoneyError::Overflow)
    );
    assert_eq!(
        Money::new(i64::MAX, Currency::USD).checked_div(2),
        Ok(Money::new(4_611_686_018_427_387_904, Currency::USD))
    );
}

#[test]
fn checked_neg_and_neg() {
    assert_eq!(usd(500).checked_neg(), Ok(usd(-500)));
    assert_eq!(usd(-500).checked_neg(), Ok(usd(500)));
    assert_eq!(usd(0).checked_neg(), Ok(usd(0)));
    assert_eq!(
        Money::new(i64::MIN, Currency::USD).checked_neg(),
        Err(MoneyError::Overflow)
    );
    assert_eq!(usd(500).neg(), usd(-500));
    assert_eq!(usd(-500).neg(), usd(500));
}

// -------------------------------------------------------------- allocation

fn minors(money: &[Money]) -> Vec<i64> {
    money.iter().map(|part| part.minor()).collect()
}

#[test]
fn allocate_distributes_without_losing_units() {
    assert_eq!(minors(&usd(5).allocate(&[1, 1, 1]).unwrap()), vec![2, 2, 1]);
    assert_eq!(
        minors(&usd(100).allocate(&[1, 1, 1]).unwrap()),
        vec![34, 33, 33]
    );
    // floor(1234/6)=205, floor(2468/6)=411, floor(3702/6)=617, leftover 1 -> first
    assert_eq!(
        minors(&usd(1234).allocate(&[1, 2, 3]).unwrap()),
        vec![206, 411, 617]
    );
    assert_eq!(minors(&usd(0).allocate(&[1, 1, 1]).unwrap()), vec![0, 0, 0]);
    assert_eq!(
        minors(&usd(-5).allocate(&[1, 1, 1]).unwrap()),
        vec![-1, -2, -2]
    );
    assert_eq!(minors(&usd(5).allocate(&[0, 1, 1]).unwrap()), vec![0, 3, 2]);
    assert_eq!(minors(&usd(7).allocate(&[2, 0, 3]).unwrap()), vec![3, 0, 4]);
    assert_eq!(
        minors(&usd(100).allocate(&[1, 1, 1, 1, 1, 1, 1]).unwrap()),
        vec![15, 15, 14, 14, 14, 14, 14]
    );
    let eur = Money::new(1000, Currency::EUR);
    let parts = eur.allocate(&[1, 1]).unwrap();
    assert!(parts.iter().all(|part| part.currency() == Currency::EUR));
}

#[test]
fn allocate_errors_and_conservation() {
    assert_eq!(usd(100).allocate(&[]), Err(MoneyError::InvalidRatio));
    assert_eq!(usd(100).allocate(&[0, 0]), Err(MoneyError::InvalidRatio));

    let ratios: [&[u64]; 4] = [&[1, 1, 1], &[1, 2, 3], &[5, 1, 0, 2], &[7]];
    for total in [-99_i64, -10, -1, 0, 1, 7, 99, 12_345] {
        for ratio in ratios {
            let parts = usd(total).allocate(ratio).unwrap();
            assert_eq!(parts.len(), ratio.len());
            assert_eq!(parts.iter().map(|part| part.minor()).sum::<i64>(), total);
            for (part, &r) in parts.iter().zip(ratio) {
                if r == 0 {
                    assert_eq!(part.minor(), 0);
                }
            }
        }
    }
}

// --------------------------------------------------------------- formatting

#[test]
fn default_formatting() {
    assert_eq!(usd(123_456).format(), "$1,234.56");
    assert_eq!(usd(0).format(), "$0.00");
    assert_eq!(usd(5).format(), "$0.05");
    assert_eq!(usd(-500).format(), "-$5.00");
    assert_eq!(usd(100_000_000).format(), "$1,000,000.00");
    assert_eq!(Money::new(1234, Currency::EUR).format(), "€12.34");
    assert_eq!(Money::new(100, Currency::GBP).format(), "£1.00");
    assert_eq!(Money::new(1235, Currency::JPY).format(), "¥1,235");
    assert_eq!(Money::new(-1235, Currency::JPY).format(), "-¥1,235");
    assert_eq!(Money::new(12_345, Currency::KRW).format(), "₩12,345");
    assert_eq!(Money::new(1235, Currency::KWD).format(), "KD 1.235");
    assert_eq!(Money::new(1235, Currency::BHD).format(), "BD 1.235");
    assert_eq!(Money::new(1234, Currency::CHF).format(), "CHF 12.34");
    assert_eq!(Money::new(123_456, Currency::INR).format(), "₹1,234.56");
    assert_eq!(Money::new(1234, Currency::CNY).format(), "¥12.34");
    assert_eq!(Money::new(12_345, Currency::CLF).format(), "CLF 1.2345");
    assert_eq!(Money::new(1234, Currency::USD).to_string(), "$12.34");
}

#[test]
fn format_with_options() {
    let options = FormatOptions {
        symbol: Some("USD".to_string()),
        ..FormatOptions::default()
    };
    assert_eq!(usd(500).format_with(&options), "USD 5.00");

    let no_symbol = FormatOptions {
        symbol: Some(String::new()),
        ..FormatOptions::default()
    };
    assert_eq!(usd(500).format_with(&no_symbol), "5.00");

    let european = FormatOptions {
        thousands_separator: ".".to_string(),
        decimal_separator: ",".to_string(),
        ..FormatOptions::default()
    };
    assert_eq!(
        Money::new(123_456, Currency::EUR).format_with(&european),
        "€1.234,56"
    );

    let spaces = FormatOptions {
        thousands_separator: " ".to_string(),
        ..FormatOptions::default()
    };
    assert_eq!(usd(123_456_789).format_with(&spaces), "$1 234 567.89");

    let zero_places = FormatOptions {
        decimal_places: Some(0),
        ..FormatOptions::default()
    };
    assert_eq!(usd(1250).format_with(&zero_places), "$13");
    assert_eq!(usd(1235).format_with(&zero_places), "$12");
    assert_eq!(usd(-1250).format_with(&zero_places), "-$13");

    let one_place = FormatOptions {
        decimal_places: Some(1),
        ..FormatOptions::default()
    };
    assert_eq!(usd(1235).format_with(&one_place), "$12.4");
    assert_eq!(usd(1234).format_with(&one_place), "$12.3");

    let three_places = FormatOptions {
        decimal_places: Some(3),
        ..FormatOptions::default()
    };
    assert_eq!(usd(1234).format_with(&three_places), "$12.340");
    assert_eq!(
        Money::new(1235, Currency::JPY).format_with(&FormatOptions {
            decimal_places: Some(2),
            ..FormatOptions::default()
        }),
        "¥1,235.00"
    );

    let after = FormatOptions {
        symbol_position: SymbolPosition::After,
        ..FormatOptions::default()
    };
    assert_eq!(usd(1234).format_with(&after), "12.34 $");
    assert_eq!(
        Money::new(1234, Currency::EUR).format_with(&after),
        "12.34 €"
    );

    let sign_after_symbol = FormatOptions {
        negative_sign_before: false,
        ..FormatOptions::default()
    };
    assert_eq!(usd(-500).format_with(&sign_after_symbol), "$-5.00");
}

// ------------------------------------------------------------------ parsing

#[test]
fn parse_accepts_symbols_codes_signs_and_separators() {
    let cases: &[(&str, Currency, i64)] = &[
        ("$1,234.56", Currency::USD, 123_456),
        ("1234.56", Currency::USD, 123_456),
        ("USD 10.00", Currency::USD, 1000),
        ("10.00 USD", Currency::USD, 1000),
        ("USD10.00", Currency::USD, 1000),
        ("10.00USD", Currency::USD, 1000),
        ("-$5.00", Currency::USD, -500),
        ("$-5.00", Currency::USD, -500),
        ("+$5.00", Currency::USD, 500),
        ("+5", Currency::USD, 500),
        ("(1.00)", Currency::USD, -100),
        ("($1,234.56)", Currency::USD, -123_456),
        ("$ 5.00", Currency::USD, 500),
        ("  $ 5.00  ", Currency::USD, 500),
        ("12", Currency::USD, 1200),
        ("12.5", Currency::USD, 1250),
        ("12.345", Currency::USD, 1235),
        ("12.344", Currency::USD, 1234),
        ("12.3449", Currency::USD, 1234),
        ("12.3450", Currency::USD, 1235),
        (".50", Currency::USD, 50),
        ("10.", Currency::USD, 1000),
        ("0.005", Currency::USD, 1),
        ("€12.34", Currency::EUR, 1234),
        ("12.34 EUR", Currency::EUR, 1234),
        ("12.34€", Currency::EUR, 1234),
        ("¥1,235", Currency::JPY, 1235),
        ("1,235", Currency::JPY, 1235),
        ("1235.6", Currency::JPY, 1236),
        ("1235.4", Currency::JPY, 1235),
        ("KD 1.235", Currency::KWD, 1235),
        ("1.2345", Currency::KWD, 1235),
        ("1.2344", Currency::KWD, 1234),
    ];
    for &(input, currency, expected) in cases {
        let parsed = Money::parse(input, currency)
            .unwrap_or_else(|err| panic!("failed to parse {input:?}: {err}"));
        assert_eq!(parsed, Money::new(expected, currency), "input {input:?}");
    }
}

#[test]
fn parse_rejects_malformed_input() {
    for input in [
        "", "   ", "abc", "$", "1.2.3", "12abc", "$$5", "--5", "++5", "5..0", "(1.00", "1.00)",
    ] {
        assert_eq!(
            Money::parse(input, Currency::USD),
            Err(MoneyError::InvalidFormat),
            "input {input:?} should be invalid"
        );
    }

    assert_eq!(
        Money::parse("$12.00", Currency::EUR),
        Err(MoneyError::InvalidFormat)
    );
    assert_eq!(
        Money::parse("12.00 USD", Currency::EUR),
        Err(MoneyError::InvalidFormat)
    );
    assert_eq!(
        Money::parse("USD", Currency::USD),
        Err(MoneyError::InvalidFormat)
    );
}

#[test]
fn parse_handles_limits_and_overflow() {
    assert_eq!(
        Money::parse("92233720368547758.07", Currency::USD),
        Ok(Money::new(i64::MAX, Currency::USD))
    );
    assert_eq!(
        Money::parse("-92233720368547758.08", Currency::USD),
        Ok(Money::new(i64::MIN, Currency::USD))
    );
    assert_eq!(
        Money::parse("92233720368547758.08", Currency::USD),
        Err(MoneyError::InvalidAmount)
    );
    assert_eq!(
        Money::parse("999999999999999999999999999", Currency::USD),
        Err(MoneyError::InvalidAmount)
    );
}

#[test]
fn parse_with_currency_detects_codes_and_symbols() {
    let cases: &[(&str, Currency, i64)] = &[
        ("USD 10.00", Currency::USD, 1000),
        ("10.00 EUR", Currency::EUR, 1000),
        ("usd 10.00", Currency::USD, 1000),
        ("10.00 eur", Currency::EUR, 1000),
        ("USD10.00", Currency::USD, 1000),
        ("10.00EUR", Currency::EUR, 1000),
        ("$5.00", Currency::USD, 500),
        ("€10.00", Currency::EUR, 1000),
        ("£1.50", Currency::GBP, 150),
        ("¥1,235", Currency::JPY, 1235),
        ("₹100", Currency::INR, 10_000),
        ("C$12.50", Currency::CAD, 1250),
        ("A$12.50", Currency::AUD, 1250),
        ("HK$12.50", Currency::HKD, 1250),
        ("R$5.00", Currency::BRL, 500),
        ("CHF 10.00", Currency::CHF, 1000),
        ("10.00 CHF", Currency::CHF, 1000),
        ("-$5.00", Currency::USD, -500),
        ("($5.00)", Currency::USD, -500),
        ("€ -10.00", Currency::EUR, -1000),
        ("10.00 €", Currency::EUR, 1000),
        ("12.50 C$", Currency::CAD, 1250),
    ];
    for &(input, currency, expected) in cases {
        let parsed = Money::parse_with_currency(input)
            .unwrap_or_else(|err| panic!("failed to parse {input:?}: {err}"));
        assert_eq!(parsed, Money::new(expected, currency), "input {input:?}");
    }
}

#[test]
fn parse_with_currency_reports_missing_or_unknown_currency() {
    assert_eq!(
        Money::parse_with_currency("10.00"),
        Err(MoneyError::InvalidFormat)
    );
    assert_eq!(
        Money::parse_with_currency("   "),
        Err(MoneyError::InvalidFormat)
    );
    assert_eq!(
        Money::parse_with_currency(""),
        Err(MoneyError::InvalidFormat)
    );
    assert_eq!(
        Money::parse_with_currency("€"),
        Err(MoneyError::InvalidFormat)
    );
    assert_eq!(
        Money::parse_with_currency("EUR"),
        Err(MoneyError::InvalidFormat)
    );
    assert_eq!(
        Money::parse_with_currency("$abc"),
        Err(MoneyError::InvalidFormat)
    );
    assert_eq!(
        Money::parse_with_currency("XYZ 10.00"),
        Err(MoneyError::UnknownCurrency)
    );
    assert_eq!(
        Money::parse_with_currency("10.00 XYZ"),
        Err(MoneyError::UnknownCurrency)
    );
    assert_eq!(
        Money::parse_with_currency("abc"),
        Err(MoneyError::UnknownCurrency)
    );
}

// ------------------------------------------------------------ exchange rates

#[test]
fn exchange_rates_convert_direct_and_inverse() {
    let mut rates = ExchangeRates::new();
    rates.set_rate(Currency::USD, Currency::EUR, 0.9).unwrap();
    assert_eq!(rates.rate(Currency::USD, Currency::EUR), Some(0.9));
    assert_eq!(rates.rate(Currency::EUR, Currency::EUR), Some(1.0));

    // Identity works even without a table entry.
    assert_eq!(rates.convert(&usd(1234), Currency::USD), Ok(usd(1234)));

    assert_eq!(
        rates.convert(&usd(1000), Currency::EUR),
        Ok(Money::new(900, Currency::EUR))
    );
    // Inverse: 1000 * (1 / 0.9) = 1111.11... -> 1111
    assert_eq!(
        rates.convert(&Money::new(1000, Currency::EUR), Currency::USD),
        Ok(usd(1111))
    );
}

#[test]
fn exchange_rates_round_half_away_from_zero() {
    let mut rates = ExchangeRates::new();
    rates.set_rate(Currency::USD, Currency::EUR, 0.5).unwrap();
    assert_eq!(
        rates.convert(&usd(1235), Currency::EUR),
        Ok(Money::new(618, Currency::EUR))
    );
    assert_eq!(
        rates.convert(&usd(1234), Currency::EUR),
        Ok(Money::new(617, Currency::EUR))
    );
    assert_eq!(
        rates.convert(&usd(-1235), Currency::EUR),
        Ok(Money::new(-618, Currency::EUR))
    );
}

#[test]
fn exchange_rates_respect_minor_unit_exponents() {
    let mut rates = ExchangeRates::new();
    rates.set_rate(Currency::USD, Currency::JPY, 150.0).unwrap();
    // $10.00 * 150 = 1500 yen
    assert_eq!(
        rates.convert(&usd(1000), Currency::JPY),
        Ok(Money::new(1500, Currency::JPY))
    );
    // $0.01 * 150 = 1.5 yen -> 2 yen
    assert_eq!(
        rates.convert(&usd(1), Currency::JPY),
        Ok(Money::new(2, Currency::JPY))
    );
    // 150 yen / 150 = $1.00
    assert_eq!(
        rates.convert(&Money::new(150, Currency::JPY), Currency::USD),
        Ok(usd(100))
    );
}

#[test]
fn exchange_rates_errors_and_precedence() {
    let mut rates = ExchangeRates::new();
    assert_eq!(
        rates.set_rate(Currency::USD, Currency::EUR, f64::NAN),
        Err(MoneyError::InvalidRate)
    );
    assert_eq!(
        rates.set_rate(Currency::USD, Currency::EUR, f64::INFINITY),
        Err(MoneyError::InvalidRate)
    );
    assert_eq!(
        rates.set_rate(Currency::USD, Currency::EUR, 0.0),
        Err(MoneyError::InvalidRate)
    );
    assert_eq!(
        rates.set_rate(Currency::USD, Currency::EUR, -0.5),
        Err(MoneyError::InvalidRate)
    );
    assert_eq!(
        rates.convert(&usd(100), Currency::GBP),
        Err(MoneyError::MissingRate)
    );

    rates.set_rate(Currency::USD, Currency::EUR, 0.9).unwrap();
    rates.set_rate(Currency::EUR, Currency::USD, 1.5).unwrap();
    // Direct rates win over the inverse of the opposite entry.
    assert_eq!(
        rates.convert(&usd(1000), Currency::EUR),
        Ok(Money::new(900, Currency::EUR))
    );
    assert_eq!(
        rates.convert(&Money::new(1000, Currency::EUR), Currency::USD),
        Ok(usd(1500))
    );

    rates
        .set_rate(Currency::USD, Currency::JPY, 1.0e12)
        .unwrap();
    assert_eq!(
        rates.convert(&Money::new(i64::MAX, Currency::USD), Currency::JPY),
        Err(MoneyError::Overflow)
    );
}

// -------------------------------------------------------------------- serde

mod wire {
    use std::fmt;

    use serde::de::{self, Deserialize, Deserializer, MapAccess, Visitor};
    use serde::ser::{self, Serialize, SerializeStruct, Serializer};

    #[derive(Debug)]
    pub struct Error(pub String);

    impl fmt::Display for Error {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(&self.0)
        }
    }

    impl std::error::Error for Error {}

    impl ser::Error for Error {
        fn custom<T: fmt::Display>(msg: T) -> Self {
            Error(msg.to_string())
        }
    }

    impl de::Error for Error {
        fn custom<T: fmt::Display>(msg: T) -> Self {
            Error(msg.to_string())
        }
    }

    fn unsupported(name: &str) -> Error {
        Error(format!("unsupported in test serializer: {name}"))
    }

    pub struct TestSerializer;

    pub struct StructSerializer {
        out: String,
        first: bool,
    }

    impl SerializeStruct for StructSerializer {
        type Ok = String;
        type Error = Error;

        fn serialize_field<T: ?Sized + Serialize>(
            &mut self,
            key: &'static str,
            value: &T,
        ) -> Result<(), Error> {
            if !self.first {
                self.out.push(',');
            }
            self.first = false;
            self.out.push('"');
            self.out.push_str(key);
            self.out.push_str("\":");
            let rendered = value.serialize(TestSerializer)?;
            self.out.push_str(&rendered);
            Ok(())
        }

        fn end(mut self) -> Result<String, Error> {
            self.out.push('}');
            Ok(self.out)
        }
    }

    impl Serializer for TestSerializer {
        type Ok = String;
        type Error = Error;
        type SerializeSeq = ser::Impossible<String, Error>;
        type SerializeTuple = ser::Impossible<String, Error>;
        type SerializeTupleStruct = ser::Impossible<String, Error>;
        type SerializeTupleVariant = ser::Impossible<String, Error>;
        type SerializeMap = ser::Impossible<String, Error>;
        type SerializeStruct = StructSerializer;
        type SerializeStructVariant = ser::Impossible<String, Error>;

        fn serialize_bool(self, _v: bool) -> Result<String, Error> {
            Err(unsupported("bool"))
        }
        fn serialize_i8(self, _v: i8) -> Result<String, Error> {
            Err(unsupported("i8"))
        }
        fn serialize_i16(self, _v: i16) -> Result<String, Error> {
            Err(unsupported("i16"))
        }
        fn serialize_i32(self, _v: i32) -> Result<String, Error> {
            Err(unsupported("i32"))
        }
        fn serialize_i64(self, v: i64) -> Result<String, Error> {
            Ok(v.to_string())
        }
        fn serialize_i128(self, _v: i128) -> Result<String, Error> {
            Err(unsupported("i128"))
        }
        fn serialize_u8(self, _v: u8) -> Result<String, Error> {
            Err(unsupported("u8"))
        }
        fn serialize_u16(self, _v: u16) -> Result<String, Error> {
            Err(unsupported("u16"))
        }
        fn serialize_u32(self, _v: u32) -> Result<String, Error> {
            Err(unsupported("u32"))
        }
        fn serialize_u64(self, _v: u64) -> Result<String, Error> {
            Err(unsupported("u64"))
        }
        fn serialize_u128(self, _v: u128) -> Result<String, Error> {
            Err(unsupported("u128"))
        }
        fn serialize_f32(self, _v: f32) -> Result<String, Error> {
            Err(unsupported("f32"))
        }
        fn serialize_f64(self, _v: f64) -> Result<String, Error> {
            Err(unsupported("f64"))
        }
        fn serialize_char(self, _v: char) -> Result<String, Error> {
            Err(unsupported("char"))
        }
        fn serialize_str(self, v: &str) -> Result<String, Error> {
            Ok(format!(
                "\"{}\"",
                v.replace('\\', "\\\\").replace('"', "\\\"")
            ))
        }
        fn serialize_bytes(self, _v: &[u8]) -> Result<String, Error> {
            Err(unsupported("bytes"))
        }
        fn serialize_none(self) -> Result<String, Error> {
            Err(unsupported("none"))
        }
        fn serialize_some<T: ?Sized + Serialize>(self, _value: &T) -> Result<String, Error> {
            Err(unsupported("some"))
        }
        fn serialize_unit(self) -> Result<String, Error> {
            Err(unsupported("unit"))
        }
        fn serialize_unit_struct(self, _name: &'static str) -> Result<String, Error> {
            Err(unsupported("unit_struct"))
        }
        fn serialize_unit_variant(
            self,
            _name: &'static str,
            _index: u32,
            _variant: &'static str,
        ) -> Result<String, Error> {
            Err(unsupported("unit_variant"))
        }
        fn serialize_newtype_struct<T: ?Sized + Serialize>(
            self,
            _name: &'static str,
            _value: &T,
        ) -> Result<String, Error> {
            Err(unsupported("newtype_struct"))
        }
        fn serialize_newtype_variant<T: ?Sized + Serialize>(
            self,
            _name: &'static str,
            _index: u32,
            _variant: &'static str,
            _value: &T,
        ) -> Result<String, Error> {
            Err(unsupported("newtype_variant"))
        }
        fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq, Error> {
            Err(unsupported("seq"))
        }
        fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, Error> {
            Err(unsupported("tuple"))
        }
        fn serialize_tuple_struct(
            self,
            _name: &'static str,
            _len: usize,
        ) -> Result<Self::SerializeTupleStruct, Error> {
            Err(unsupported("tuple_struct"))
        }
        fn serialize_tuple_variant(
            self,
            _name: &'static str,
            _index: u32,
            _variant: &'static str,
            _len: usize,
        ) -> Result<Self::SerializeTupleVariant, Error> {
            Err(unsupported("tuple_variant"))
        }
        fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, Error> {
            Err(unsupported("map"))
        }
        fn serialize_struct(
            self,
            _name: &'static str,
            _len: usize,
        ) -> Result<StructSerializer, Error> {
            Ok(StructSerializer {
                out: String::from("{"),
                first: true,
            })
        }
        fn serialize_struct_variant(
            self,
            _name: &'static str,
            _index: u32,
            _variant: &'static str,
            _len: usize,
        ) -> Result<Self::SerializeStructVariant, Error> {
            Err(unsupported("struct_variant"))
        }
    }

    #[derive(Clone)]
    pub enum Value {
        Int(i64),
        Str(String),
    }

    impl<'de> Deserializer<'de> for Value {
        type Error = Error;

        fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
            match self {
                Value::Int(v) => visitor.visit_i64(v),
                Value::Str(v) => visitor.visit_string(v),
            }
        }

        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
            bytes byte_buf option unit unit_struct newtype_struct seq tuple
            tuple_struct map struct enum identifier ignored_any
        }
    }

    struct Key(&'static str);

    impl<'de> Deserializer<'de> for Key {
        type Error = Error;

        fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
            visitor.visit_str(self.0)
        }

        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
            bytes byte_buf option unit unit_struct newtype_struct seq tuple
            tuple_struct map struct enum identifier ignored_any
        }
    }

    pub struct TestMap {
        pub entries: Vec<(&'static str, Value)>,
    }

    impl<'de> Deserializer<'de> for TestMap {
        type Error = Error;

        fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
            visitor.visit_map(Access {
                entries: self.entries,
                index: 0,
                current: None,
            })
        }

        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
            bytes byte_buf option unit unit_struct newtype_struct seq tuple
            tuple_struct map struct enum identifier ignored_any
        }
    }

    struct Access {
        entries: Vec<(&'static str, Value)>,
        index: usize,
        current: Option<Value>,
    }

    impl<'de> MapAccess<'de> for Access {
        type Error = Error;

        fn next_key_seed<K: de::DeserializeSeed<'de>>(
            &mut self,
            seed: K,
        ) -> Result<Option<K::Value>, Error> {
            if self.index >= self.entries.len() {
                return Ok(None);
            }
            let (key, value) = &self.entries[self.index];
            self.current = Some(value.clone());
            seed.deserialize(Key(key)).map(Some)
        }

        fn next_value_seed<V: de::DeserializeSeed<'de>>(
            &mut self,
            seed: V,
        ) -> Result<V::Value, Error> {
            let value = self
                .current
                .take()
                .ok_or_else(|| Error(String::from("value requested before key")))?;
            self.index += 1;
            seed.deserialize(value)
        }
    }

    pub fn to_wire<T: Serialize>(value: &T) -> String {
        value
            .serialize(TestSerializer)
            .expect("wire serialization should succeed")
    }

    pub fn money_from(entries: Vec<(&'static str, Value)>) -> Result<money::Money, Error> {
        money::Money::deserialize(TestMap { entries })
    }
}

#[test]
fn serde_shape_and_roundtrip() {
    let money = usd(1234);
    assert_eq!(wire::to_wire(&money), r#"{"minor":1234,"currency":"USD"}"#);
    let back = wire::money_from(vec![
        ("minor", wire::Value::Int(1234)),
        ("currency", wire::Value::Str("USD".to_string())),
    ])
    .unwrap();
    assert_eq!(back, money);

    let yen = wire::money_from(vec![
        ("minor", wire::Value::Int(-500)),
        ("currency", wire::Value::Str("JPY".to_string())),
    ])
    .unwrap();
    assert_eq!(yen, Money::new(-500, Currency::JPY));

    // Field order does not matter on the wire.
    let eur = wire::money_from(vec![
        ("currency", wire::Value::Str("EUR".to_string())),
        ("minor", wire::Value::Int(99)),
    ])
    .unwrap();
    assert_eq!(eur, Money::new(99, Currency::EUR));
}

#[test]
fn serde_rejects_unknown_currency_and_bad_shape() {
    assert!(wire::money_from(vec![
        ("minor", wire::Value::Int(1)),
        ("currency", wire::Value::Str("XYZ".to_string())),
    ])
    .is_err());
    assert!(wire::money_from(vec![("minor", wire::Value::Int(1))]).is_err());
    assert!(wire::money_from(vec![
        ("minor", wire::Value::Str("1".to_string())),
        ("currency", wire::Value::Str("USD".to_string())),
    ])
    .is_err());
    // Unknown extra fields are ignored by the derive.
    assert!(wire::money_from(vec![
        ("minor", wire::Value::Int(1)),
        ("currency", wire::Value::Str("USD".to_string())),
        ("extra", wire::Value::Int(2)),
    ])
    .is_ok());
}

#[test]
fn parse_rounding_overflow_is_an_error_not_a_panic() {
    let huge = "170141183460469231731687303715884105727";
    for text in [
        format!("{huge}.5"),
        format!("{huge}.4"),
        format!("-{huge}.5"),
    ] {
        assert_eq!(
            Money::parse(&text, Currency::JPY),
            Err(MoneyError::InvalidAmount),
            "text: {text}"
        );
    }
    assert_eq!(
        Money::parse(&format!("{huge}.5"), Currency::USD),
        Err(MoneyError::InvalidAmount)
    );
}

#[test]
fn formatting_and_division_handle_extreme_amounts() {
    let min = Money::new(i64::MIN, Currency::USD);
    let options = FormatOptions {
        decimal_places: Some(usize::MAX),
        ..FormatOptions::default()
    };
    let formatted = min.format_with(&options);
    assert!(
        formatted.starts_with("-$92,233,720,368,547,758.08"),
        "unexpected format: {formatted}"
    );
    assert_eq!(min.checked_neg(), Err(MoneyError::Overflow));
    assert_eq!(min.checked_div(-1), Err(MoneyError::Overflow));
}
