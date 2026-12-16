use babel::{
    format_currency, format_date, format_date_pattern, format_datetime, format_datetime_pattern,
    format_decimal, format_decimal_with_grouping, format_percent, format_scientific, format_time,
    get_currency_symbol, get_decimal_symbol, get_group_symbol, parse_decimal, BabelError, Format,
    Locale,
};
use chrono::{NaiveDate, NaiveTime};

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("valid date")
}

fn time(h: u32, m: u32, s: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(h, m, s).expect("valid time")
}

#[test]
fn locale_parsing_tags_and_symbols() {
    assert_eq!(Locale::parse("en"), Ok(Locale::EnUs));
    assert_eq!(Locale::parse(" EN-us "), Ok(Locale::EnUs));
    assert_eq!(Locale::parse("de_DE"), Ok(Locale::DeDe));
    assert_eq!(Locale::parse("fr-fr"), Ok(Locale::FrFr));
    assert_eq!(Locale::parse("es"), Ok(Locale::EsEs));
    assert_eq!(Locale::parse("ja_JP"), Ok(Locale::JaJp));
    assert_eq!(
        Locale::parse("xx_YY"),
        Err(BabelError::UnsupportedLocale("xx_YY".to_string()))
    );
    assert_eq!(Locale::EnUs.tag(), "en_US");
    assert_eq!(Locale::DeDe.tag(), "de_DE");
    assert_eq!(Locale::FrFr.tag(), "fr_FR");
    assert_eq!(Locale::EsEs.tag(), "es_ES");
    assert_eq!(Locale::JaJp.tag(), "ja_JP");

    assert_eq!(get_decimal_symbol(Locale::EnUs), ".");
    assert_eq!(get_decimal_symbol(Locale::DeDe), ",");
    assert_eq!(get_group_symbol(Locale::EnUs), ",");
    assert_eq!(get_group_symbol(Locale::DeDe), ".");
    assert_eq!(get_group_symbol(Locale::FrFr), "\u{202f}");
    assert_eq!(get_group_symbol(Locale::EsEs), ".");
    assert_eq!(get_group_symbol(Locale::JaJp), ",");
}

#[test]
fn currency_symbols_and_errors() {
    assert_eq!(get_currency_symbol("usd", Locale::EnUs), Ok("$"));
    assert_eq!(get_currency_symbol(" EUR ", Locale::DeDe), Ok("€"));
    assert_eq!(get_currency_symbol("GBP", Locale::FrFr), Ok("£GB"));
    assert_eq!(get_currency_symbol("USD", Locale::FrFr), Ok("$US"));
    assert_eq!(get_currency_symbol("USD", Locale::EsEs), Ok("US$"));
    assert_eq!(get_currency_symbol("JPY", Locale::JaJp), Ok("¥"));
    assert_eq!(
        get_currency_symbol("XXX", Locale::EnUs),
        Err(BabelError::UnknownCurrency("XXX".to_string()))
    );
}

#[test]
fn format_decimal_pinned_examples() {
    assert_eq!(format_decimal(1.2345, Locale::EnUs), "1.234");
    assert_eq!(format_decimal(1.2346, Locale::EnUs), "1.235");
    assert_eq!(format_decimal(-1.2346, Locale::EnUs), "-1.235");
    assert_eq!(format_decimal(12345.5, Locale::EnUs), "12,345.5");
    assert_eq!(format_decimal(12345.0, Locale::EnUs), "12,345");
    assert_eq!(format_decimal(1.2345, Locale::DeDe), "1,234");
    assert_eq!(format_decimal(12345.0, Locale::DeDe), "12.345");
    assert_eq!(format_decimal(12345678.0, Locale::DeDe), "12.345.678");
    assert_eq!(format_decimal(12345.5, Locale::FrFr), "12\u{202f}345,5");
    assert_eq!(format_decimal(12345.5, Locale::EsEs), "12.345,5");
    assert_eq!(format_decimal(12345.5, Locale::JaJp), "12,345.5");
    assert_eq!(format_decimal(-0.0, Locale::EnUs), "0");
    assert_eq!(format_decimal(0.0, Locale::EnUs), "0");
    assert_eq!(format_decimal(999.9996, Locale::EnUs), "1,000");
    assert_eq!(format_decimal(0.0004, Locale::EnUs), "0");
    assert_eq!(format_decimal(0.0005, Locale::EnUs), "0");
    assert_eq!(format_decimal(0.0015, Locale::EnUs), "0.002");
    assert_eq!(format_decimal(2.5, Locale::EnUs), "2.5");

    assert_eq!(
        format_decimal_with_grouping(12345.67, Locale::EnUs, false),
        "12345.67"
    );
    assert_eq!(
        format_decimal_with_grouping(12345.67, Locale::FrFr, false),
        "12345,67"
    );
    assert_eq!(
        format_decimal_with_grouping(1234567.0, Locale::JaJp, true),
        "1,234,567"
    );

    assert_eq!(format_decimal(f64::NAN, Locale::EnUs), "NaN");
    assert_eq!(format_decimal(f64::INFINITY, Locale::EnUs), "inf");
    assert_eq!(format_decimal(f64::NEG_INFINITY, Locale::DeDe), "-inf");
}

#[test]
fn format_percent_and_scientific() {
    assert_eq!(format_percent(0.34, Locale::EnUs), "34%");
    assert_eq!(format_percent(25.1234, Locale::EnUs), "2,512%");
    assert_eq!(format_percent(0.34, Locale::DeDe), "34\u{00a0}%");
    assert_eq!(format_percent(0.34, Locale::FrFr), "34\u{00a0}%");
    assert_eq!(format_percent(0.34, Locale::EsEs), "34\u{00a0}%");
    assert_eq!(format_percent(0.34, Locale::JaJp), "34%");
    assert_eq!(format_percent(-0.34, Locale::EnUs), "-34%");
    assert_eq!(format_percent(-0.34, Locale::DeDe), "-34\u{00a0}%");
    assert_eq!(
        format_percent(12345.6, Locale::FrFr),
        "1\u{202f}234\u{202f}560\u{00a0}%"
    );

    assert_eq!(format_scientific(10000.0, Locale::EnUs), "1E4");
    assert_eq!(format_scientific(1234.5, Locale::DeDe), "1E3");
    assert_eq!(format_scientific(-0.00123, Locale::EnUs), "-1E-3");
    assert_eq!(format_scientific(0.0, Locale::JaJp), "0E0");
    assert_eq!(format_scientific(-0.0, Locale::EnUs), "0E0");
    assert_eq!(format_scientific(950.0, Locale::EnUs), "1E3");
    assert_eq!(format_scientific(850.0, Locale::EnUs), "8E2");
    assert_eq!(format_scientific(f64::INFINITY, Locale::EnUs), "inf");
}

#[test]
fn format_currency_pinned_examples() {
    assert_eq!(
        format_currency(1099.98, "USD", Locale::EnUs),
        Ok("$1,099.98".to_string())
    );
    assert_eq!(
        format_currency(1099.98, "EUR", Locale::DeDe),
        Ok("1.099,98\u{00a0}€".to_string())
    );
    assert_eq!(
        format_currency(1099.98, "USD", Locale::EsEs),
        Ok("1.099,98\u{00a0}US$".to_string())
    );
    assert_eq!(
        format_currency(1099.98, "EUR", Locale::FrFr),
        Ok("1\u{202f}099,98\u{00a0}€".to_string())
    );
    assert_eq!(
        format_currency(1099.98, "JPY", Locale::EnUs),
        Ok("¥1,100".to_string())
    );
    assert_eq!(
        format_currency(-1099.98, "USD", Locale::EnUs),
        Ok("-$1,099.98".to_string())
    );
    assert_eq!(
        format_currency(1.0, "usd", Locale::EnUs),
        Ok("$1.00".to_string())
    );
    assert_eq!(
        format_currency(1.0, "XXX", Locale::EnUs),
        Err(BabelError::UnknownCurrency("XXX".to_string()))
    );
    assert_eq!(
        format_currency(0.0, "JPY", Locale::JaJp),
        Ok("¥0".to_string())
    );
    assert_eq!(
        format_currency(-1.0, "EUR", Locale::DeDe),
        Ok("-1,00\u{00a0}€".to_string())
    );
    assert_eq!(
        format_currency(1.0, "GBP", Locale::FrFr),
        Ok("1,00\u{00a0}£GB".to_string())
    );
    assert_eq!(
        format_currency(1.0, "EUR", Locale::EsEs),
        Ok("1,00\u{00a0}€".to_string())
    );
    assert_eq!(
        format_currency(1099.98, "USD", Locale::FrFr),
        Ok("1\u{202f}099,98\u{00a0}$US".to_string())
    );
    assert_eq!(
        format_currency(f64::NAN, "USD", Locale::EnUs),
        Ok("NaN".to_string())
    );
}

#[test]
fn parse_decimal_pinned_and_strict_modes() {
    assert_eq!(parse_decimal("1,099.98", Locale::EnUs, false), Ok(1099.98));
    assert_eq!(parse_decimal("1.099,98", Locale::DeDe, false), Ok(1099.98));
    assert_eq!(
        parse_decimal("12 345,123", Locale::FrFr, false),
        Ok(12345.123)
    );
    assert_eq!(
        parse_decimal("1\u{202f}099,98", Locale::FrFr, false),
        Ok(1099.98)
    );
    assert_eq!(parse_decimal("-1.234,50", Locale::DeDe, true), Ok(-1234.5));
    assert_eq!(parse_decimal("30,00", Locale::DeDe, true), Ok(30.0));
    assert_eq!(parse_decimal("1,099.98", Locale::EnUs, true), Ok(1099.98));
    assert_eq!(parse_decimal("+1,234.50", Locale::EnUs, true), Ok(1234.5));
    assert_eq!(parse_decimal("0", Locale::EnUs, true), Ok(0.0));
    assert_eq!(parse_decimal(" 42 ", Locale::DeDe, true), Ok(42.0));
    assert_eq!(
        parse_decimal("2,109,998", Locale::DeDe, false),
        Err(BabelError::InvalidNumber("2,109,998".to_string()))
    );
    assert_eq!(
        parse_decimal("30.00", Locale::DeDe, true),
        Err(BabelError::InvalidNumber("30.00".to_string()))
    );
    assert_eq!(
        parse_decimal("12,34.56", Locale::EnUs, true),
        Err(BabelError::InvalidNumber("12,34.56".to_string()))
    );
    assert_eq!(
        parse_decimal("", Locale::EnUs, false),
        Err(BabelError::InvalidNumber(String::new()))
    );
    assert_eq!(
        parse_decimal("01", Locale::EnUs, true),
        Err(BabelError::InvalidNumber("01".to_string()))
    );
    assert_eq!(parse_decimal("1.234", Locale::DeDe, true), Ok(1234.0));
    assert_eq!(
        parse_decimal("12.34", Locale::DeDe, true),
        Err(BabelError::InvalidNumber("12.34".to_string()))
    );
    assert_eq!(
        parse_decimal("1,234.5,6", Locale::EnUs, false),
        Err(BabelError::InvalidNumber("1,234.5,6".to_string()))
    );
    assert_eq!(
        parse_decimal("abc", Locale::EnUs, false),
        Err(BabelError::InvalidNumber("abc".to_string()))
    );
    assert_eq!(parse_decimal("1 234,5", Locale::DeDe, true), Ok(1234.5));
}

#[test]
fn built_in_dates_for_april_2007() {
    let d = date(2007, 4, 1);
    let cases = [
        (
            Locale::EnUs,
            [
                "4/1/07",
                "Apr 1, 2007",
                "April 1, 2007",
                "Sunday, April 1, 2007",
            ],
        ),
        (
            Locale::DeDe,
            [
                "01.04.07",
                "01.04.2007",
                "1. April 2007",
                "Sonntag, 1. April 2007",
            ],
        ),
        (
            Locale::FrFr,
            [
                "01/04/2007",
                "1 avr. 2007",
                "1 avril 2007",
                "dimanche 1 avril 2007",
            ],
        ),
        (
            Locale::EsEs,
            [
                "1/4/07",
                "1 abr 2007",
                "1 de abril de 2007",
                "domingo, 1 de abril de 2007",
            ],
        ),
        (
            Locale::JaJp,
            [
                "2007/04/01",
                "2007/04/01",
                "2007年4月1日",
                "2007年4月1日日曜日",
            ],
        ),
    ];
    for (locale, expected) in cases {
        assert_eq!(format_date(d, Format::Short, locale), expected[0]);
        assert_eq!(format_date(d, Format::Medium, locale), expected[1]);
        assert_eq!(format_date(d, Format::Long, locale), expected[2]);
        assert_eq!(format_date(d, Format::Full, locale), expected[3]);
    }
}

#[test]
fn built_in_times_and_datetimes() {
    let d = date(2007, 4, 1);
    let t = time(15, 30, 0);
    let dt = d.and_time(t);

    assert_eq!(
        format_time(t, Format::Short, Locale::EnUs),
        "3:30\u{202f}PM"
    );
    assert_eq!(
        format_time(t, Format::Medium, Locale::EnUs),
        "3:30:00\u{202f}PM"
    );
    assert_eq!(
        format_time(t, Format::Full, Locale::EnUs),
        "3:30:00\u{202f}PM"
    );
    assert_eq!(format_time(t, Format::Short, Locale::DeDe), "15:30");
    assert_eq!(format_time(t, Format::Medium, Locale::DeDe), "15:30:00");
    assert_eq!(format_time(t, Format::Short, Locale::FrFr), "15:30");
    assert_eq!(format_time(t, Format::Short, Locale::EsEs), "15:30");
    assert_eq!(format_time(t, Format::Short, Locale::JaJp), "15:30");

    assert_eq!(
        format_time(time(0, 5, 0), Format::Short, Locale::EnUs),
        "12:05\u{202f}AM"
    );
    assert_eq!(
        format_time(time(0, 5, 0), Format::Short, Locale::DeDe),
        "00:05"
    );
    assert_eq!(
        format_time(time(0, 5, 0), Format::Short, Locale::EsEs),
        "0:05"
    );

    assert_eq!(
        format_datetime(dt, Format::Medium, Locale::EnUs),
        "Apr 1, 2007, 3:30:00\u{202f}PM"
    );
    assert_eq!(
        format_datetime(dt, Format::Medium, Locale::DeDe),
        "01.04.2007, 15:30:00"
    );
    assert_eq!(
        format_datetime(dt, Format::Short, Locale::FrFr),
        "01/04/2007 15:30"
    );
    assert_eq!(
        format_datetime(dt, Format::Medium, Locale::FrFr),
        "1 avr. 2007, 15:30:00"
    );
    assert_eq!(
        format_datetime(dt, Format::Short, Locale::EsEs),
        "1/4/07, 15:30"
    );
    assert_eq!(
        format_datetime(dt, Format::Short, Locale::JaJp),
        "2007/04/01 15:30"
    );
    assert_eq!(
        format_datetime(dt, Format::Full, Locale::JaJp),
        "2007年4月1日日曜日 15:30:00"
    );
}

#[test]
fn custom_patterns_and_day_periods() {
    let d = date(2007, 4, 1);
    let t = time(15, 30, 0);
    let dt = d.and_time(t);
    assert_eq!(
        format_date_pattern(d, "EEE, MMM d, ''yy", Locale::EnUs),
        Ok("Sun, Apr 1, '07".to_string())
    );
    assert_eq!(
        format_date_pattern(d, "yyyy-MM-dd", Locale::JaJp),
        Ok("2007-04-01".to_string())
    );
    assert_eq!(
        format_date_pattern(d, "EEE d MMM yyyy", Locale::FrFr),
        Ok("dim. 1 avr. 2007".to_string())
    );
    assert_eq!(
        format_date_pattern(d, "EEEE, d 'de' MMMM 'de' y", Locale::EsEs),
        Ok("domingo, 1 de abril de 2007".to_string())
    );
    assert_eq!(
        format_date_pattern(d, "d. MMMM y", Locale::DeDe),
        Ok("1. April 2007".to_string())
    );
    assert_eq!(
        format_date_pattern(d, "''", Locale::EnUs),
        Ok("'".to_string())
    );
    assert_eq!(
        format_date_pattern(d, "y年M月d日", Locale::JaJp),
        Ok("2007年4月1日".to_string())
    );
    assert_eq!(
        format_datetime_pattern(dt, "yyyy-MM-dd'T'HH:mm:ss", Locale::EnUs),
        Ok("2007-04-01T15:30:00".to_string())
    );
    assert_eq!(
        format_datetime_pattern(dt, "h:mm a", Locale::EnUs),
        Ok("3:30 PM".to_string())
    );
    assert_eq!(
        format_datetime_pattern(dt, "h:mm a", Locale::EsEs),
        Ok("3:30 p.\u{202f}m.".to_string())
    );
    assert_eq!(
        format_datetime_pattern(dt, "a HH:mm", Locale::DeDe),
        Ok("PM 15:30".to_string())
    );
    assert_eq!(
        format_datetime_pattern(dt, "a H:mm", Locale::JaJp),
        Ok("午後 15:30".to_string())
    );

    let midnight = d.and_hms_opt(0, 5, 0).expect("valid datetime");
    assert_eq!(
        format_datetime_pattern(midnight, "h:mm a", Locale::EnUs),
        Ok("12:05 AM".to_string())
    );
    assert_eq!(
        format_datetime_pattern(midnight, "h:mm a", Locale::EsEs),
        Ok("12:05 a.\u{202f}m.".to_string())
    );

    assert_eq!(
        format_datetime_pattern(dt, "hh:mm:ss", Locale::EnUs),
        Ok("03:30:00".to_string())
    );
    assert_eq!(
        format_datetime_pattern(dt, "hh:mm:ss", Locale::DeDe),
        Ok("03:30:00".to_string())
    );
    assert_eq!(
        format_datetime_pattern(dt, "HH:mm:ss", Locale::DeDe),
        Ok("15:30:00".to_string())
    );
}

#[test]
fn all_month_and_weekday_names() {
    let months_wide = [
        (
            Locale::EnUs,
            [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ],
        ),
        (
            Locale::DeDe,
            [
                "Januar",
                "Februar",
                "März",
                "April",
                "Mai",
                "Juni",
                "Juli",
                "August",
                "September",
                "Oktober",
                "November",
                "Dezember",
            ],
        ),
        (
            Locale::FrFr,
            [
                "janvier",
                "février",
                "mars",
                "avril",
                "mai",
                "juin",
                "juillet",
                "août",
                "septembre",
                "octobre",
                "novembre",
                "décembre",
            ],
        ),
        (
            Locale::EsEs,
            [
                "enero",
                "febrero",
                "marzo",
                "abril",
                "mayo",
                "junio",
                "julio",
                "agosto",
                "septiembre",
                "octubre",
                "noviembre",
                "diciembre",
            ],
        ),
        (
            Locale::JaJp,
            [
                "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月",
                "12月",
            ],
        ),
    ];
    let months_abbr = [
        (
            Locale::EnUs,
            [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ],
        ),
        (
            Locale::DeDe,
            [
                "Jan.", "Feb.", "März", "Apr.", "Mai", "Juni", "Juli", "Aug.", "Sept.", "Okt.",
                "Nov.", "Dez.",
            ],
        ),
        (
            Locale::FrFr,
            [
                "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.",
                "nov.", "déc.",
            ],
        ),
        (
            Locale::EsEs,
            [
                "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic",
            ],
        ),
        (
            Locale::JaJp,
            [
                "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月",
                "12月",
            ],
        ),
    ];
    for (locale, names) in months_wide {
        for (idx, expected) in names.iter().enumerate() {
            let d = date(2007, idx as u32 + 1, 15);
            assert_eq!(
                format_date_pattern(d, "MMMM", locale),
                Ok((*expected).to_string())
            );
        }
    }
    for (locale, names) in months_abbr {
        for (idx, expected) in names.iter().enumerate() {
            let d = date(2007, idx as u32 + 1, 15);
            assert_eq!(
                format_date_pattern(d, "MMM", locale),
                Ok((*expected).to_string())
            );
        }
    }

    let weekdays_wide = [
        (
            Locale::EnUs,
            [
                "Monday",
                "Tuesday",
                "Wednesday",
                "Thursday",
                "Friday",
                "Saturday",
                "Sunday",
            ],
        ),
        (
            Locale::DeDe,
            [
                "Montag",
                "Dienstag",
                "Mittwoch",
                "Donnerstag",
                "Freitag",
                "Samstag",
                "Sonntag",
            ],
        ),
        (
            Locale::FrFr,
            [
                "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
            ],
        ),
        (
            Locale::EsEs,
            [
                "lunes",
                "martes",
                "miércoles",
                "jueves",
                "viernes",
                "sábado",
                "domingo",
            ],
        ),
        (
            Locale::JaJp,
            [
                "月曜日",
                "火曜日",
                "水曜日",
                "木曜日",
                "金曜日",
                "土曜日",
                "日曜日",
            ],
        ),
    ];
    let weekdays_abbr = [
        (
            Locale::EnUs,
            ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
        ),
        (
            Locale::DeDe,
            ["Mo.", "Di.", "Mi.", "Do.", "Fr.", "Sa.", "So."],
        ),
        (
            Locale::FrFr,
            ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."],
        ),
        (
            Locale::EsEs,
            ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"],
        ),
        (Locale::JaJp, ["月", "火", "水", "木", "金", "土", "日"]),
    ];
    for (locale, names) in weekdays_wide {
        for (offset, expected) in names.iter().enumerate() {
            let d = date(2007, 4, 2 + offset as u32);
            assert_eq!(
                format_date_pattern(d, "EEEE", locale),
                Ok((*expected).to_string())
            );
        }
    }
    for (locale, names) in weekdays_abbr {
        for (offset, expected) in names.iter().enumerate() {
            let d = date(2007, 4, 2 + offset as u32);
            assert_eq!(
                format_date_pattern(d, "EEE", locale),
                Ok((*expected).to_string())
            );
            assert_eq!(
                format_date_pattern(d, "E", locale),
                Ok((*expected).to_string())
            );
        }
    }
}

#[test]
fn invalid_patterns_return_errors() {
    let d = date(2007, 4, 1);
    assert_eq!(
        format_date_pattern(d, "", Locale::EnUs),
        Err(BabelError::InvalidPattern(String::new()))
    );
    assert_eq!(
        format_date_pattern(d, "yyyy-MM-dd HH:mm", Locale::EnUs),
        Err(BabelError::InvalidPattern("yyyy-MM-dd HH:mm".to_string()))
    );
    assert_eq!(
        format_date_pattern(d, "Q", Locale::EnUs),
        Err(BabelError::InvalidPattern("Q".to_string()))
    );
    assert_eq!(
        format_date_pattern(d, "yyyyy", Locale::EnUs),
        Err(BabelError::InvalidPattern("yyyyy".to_string()))
    );
    assert_eq!(
        format_date_pattern(d, "yyy", Locale::EnUs),
        Err(BabelError::InvalidPattern("yyy".to_string()))
    );
    assert_eq!(
        format_date_pattern(d, "EEEEE", Locale::EnUs),
        Err(BabelError::InvalidPattern("EEEEE".to_string()))
    );
    assert_eq!(
        format_date_pattern(d, "a", Locale::EnUs),
        Err(BabelError::InvalidPattern("a".to_string()))
    );
    assert_eq!(
        format_date_pattern(d, "'unterminated", Locale::EnUs),
        Err(BabelError::InvalidPattern("'unterminated".to_string()))
    );
    let dt = d.and_time(time(15, 30, 0));
    assert_eq!(
        format_datetime_pattern(dt, "MMM Q", Locale::EnUs),
        Err(BabelError::InvalidPattern("MMM Q".to_string()))
    );
}

#[test]
fn rounding_and_scientific_edge_cases() {
    assert_eq!(format_decimal(999.9994, Locale::EnUs), "999.999");
    assert_eq!(format_decimal(999.9995, Locale::EnUs), "1,000");
    assert_eq!(format_decimal(-0.0004, Locale::EnUs), "0");
    assert_eq!(format_decimal(-0.0006, Locale::EnUs), "-0.001");
    assert_eq!(format_scientific(9.5, Locale::EnUs), "1E1");
    assert_eq!(format_scientific(8.5, Locale::EnUs), "8E0");
    assert_eq!(format_scientific(-9.5, Locale::EnUs), "-1E1");
    assert_eq!(format_scientific(f64::NAN, Locale::EnUs), "NaN");
    assert_eq!(format_scientific(f64::NEG_INFINITY, Locale::EnUs), "-inf");
    assert_eq!(format_percent(0.0001, Locale::EnUs), "0%");
    assert_eq!(
        format_currency(-1099.98, "EUR", Locale::DeDe),
        Ok("-1.099,98\u{00a0}€".to_string())
    );
    assert_eq!(parse_decimal("0", Locale::EnUs, true), Ok(0.0));
    assert_eq!(parse_decimal("-0.50", Locale::EnUs, true), Ok(-0.5));
    assert_eq!(
        parse_decimal("0,123", Locale::EnUs, true),
        Err(BabelError::InvalidNumber("0,123".to_string()))
    );
}
