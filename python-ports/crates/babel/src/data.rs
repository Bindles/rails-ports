use crate::{Format, Locale};

pub(crate) const NBSP: &str = "\u{00a0}";
pub(crate) const NNBSP: &str = "\u{202f}";

pub(crate) struct LocaleNames {
    pub months_wide: [&'static str; 12],
    pub months_abbr: [&'static str; 12],
    pub weekdays_wide: [&'static str; 7],
    pub weekdays_abbr: [&'static str; 7],
    pub am: &'static str,
    pub pm: &'static str,
}

static EN_US_NAMES: LocaleNames = LocaleNames {
    months_wide: [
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
    months_abbr: [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ],
    weekdays_wide: [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ],
    weekdays_abbr: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
    am: "AM",
    pm: "PM",
};

static DE_DE_NAMES: LocaleNames = LocaleNames {
    months_wide: [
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
    months_abbr: [
        "Jan.", "Feb.", "März", "Apr.", "Mai", "Juni", "Juli", "Aug.", "Sept.", "Okt.", "Nov.",
        "Dez.",
    ],
    weekdays_wide: [
        "Montag",
        "Dienstag",
        "Mittwoch",
        "Donnerstag",
        "Freitag",
        "Samstag",
        "Sonntag",
    ],
    weekdays_abbr: ["Mo.", "Di.", "Mi.", "Do.", "Fr.", "Sa.", "So."],
    am: "AM",
    pm: "PM",
};

static FR_FR_NAMES: LocaleNames = LocaleNames {
    months_wide: [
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
    months_abbr: [
        "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
        "déc.",
    ],
    weekdays_wide: [
        "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
    ],
    weekdays_abbr: ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."],
    am: "AM",
    pm: "PM",
};

static ES_ES_NAMES: LocaleNames = LocaleNames {
    months_wide: [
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
    months_abbr: [
        "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic",
    ],
    weekdays_wide: [
        "lunes",
        "martes",
        "miércoles",
        "jueves",
        "viernes",
        "sábado",
        "domingo",
    ],
    weekdays_abbr: ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"],
    am: "a.\u{202f}m.",
    pm: "p.\u{202f}m.",
};

static JA_JP_NAMES: LocaleNames = LocaleNames {
    months_wide: [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
    ],
    months_abbr: [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
    ],
    weekdays_wide: [
        "月曜日",
        "火曜日",
        "水曜日",
        "木曜日",
        "金曜日",
        "土曜日",
        "日曜日",
    ],
    weekdays_abbr: ["月", "火", "水", "木", "金", "土", "日"],
    am: "午前",
    pm: "午後",
};

pub(crate) fn names(locale: Locale) -> &'static LocaleNames {
    match locale {
        Locale::EnUs => &EN_US_NAMES,
        Locale::DeDe => &DE_DE_NAMES,
        Locale::FrFr => &FR_FR_NAMES,
        Locale::EsEs => &ES_ES_NAMES,
        Locale::JaJp => &JA_JP_NAMES,
    }
}

pub(crate) fn decimal_symbol(locale: Locale) -> &'static str {
    match locale {
        Locale::EnUs | Locale::JaJp => ".",
        Locale::DeDe | Locale::FrFr | Locale::EsEs => ",",
    }
}

pub(crate) fn group_symbol(locale: Locale) -> &'static str {
    match locale {
        Locale::EnUs | Locale::JaJp => ",",
        Locale::DeDe | Locale::EsEs => ".",
        Locale::FrFr => NNBSP,
    }
}

pub(crate) fn normalize_currency(input: &str) -> Option<&'static str> {
    let trimmed = input.trim();
    if trimmed.eq_ignore_ascii_case("USD") {
        Some("USD")
    } else if trimmed.eq_ignore_ascii_case("EUR") {
        Some("EUR")
    } else if trimmed.eq_ignore_ascii_case("GBP") {
        Some("GBP")
    } else if trimmed.eq_ignore_ascii_case("JPY") {
        Some("JPY")
    } else {
        None
    }
}

pub(crate) fn currency_symbol(code: &str, locale: Locale) -> Option<&'static str> {
    match (code, locale) {
        ("USD", Locale::EnUs | Locale::DeDe | Locale::JaJp) => Some("$"),
        ("USD", Locale::FrFr) => Some("$US"),
        ("USD", Locale::EsEs) => Some("US$"),
        ("EUR", _) => Some("€"),
        ("GBP", Locale::FrFr) => Some("£GB"),
        ("GBP", _) => Some("£"),
        ("JPY", _) => Some("¥"),
        _ => None,
    }
}

pub(crate) fn currency_precision(code: &str) -> usize {
    if code == "JPY" {
        0
    } else {
        2
    }
}

pub(crate) fn currency_is_prefix(locale: Locale) -> bool {
    matches!(locale, Locale::EnUs | Locale::JaJp)
}

pub(crate) fn percent_nbsp(locale: Locale) -> bool {
    matches!(locale, Locale::DeDe | Locale::FrFr | Locale::EsEs)
}

pub(crate) fn date_pattern(locale: Locale, format: Format) -> &'static str {
    match (locale, format) {
        (Locale::EnUs, Format::Short) => "M/d/yy",
        (Locale::EnUs, Format::Medium) => "MMM d, y",
        (Locale::EnUs, Format::Long) => "MMMM d, y",
        (Locale::EnUs, Format::Full) => "EEEE, MMMM d, y",
        (Locale::DeDe, Format::Short) => "dd.MM.yy",
        (Locale::DeDe, Format::Medium) => "dd.MM.y",
        (Locale::DeDe, Format::Long) => "d. MMMM y",
        (Locale::DeDe, Format::Full) => "EEEE, d. MMMM y",
        (Locale::FrFr, Format::Short) => "dd/MM/y",
        (Locale::FrFr, Format::Medium) => "d MMM y",
        (Locale::FrFr, Format::Long) => "d MMMM y",
        (Locale::FrFr, Format::Full) => "EEEE d MMMM y",
        (Locale::EsEs, Format::Short) => "d/M/yy",
        (Locale::EsEs, Format::Medium) => "d MMM y",
        (Locale::EsEs, Format::Long) => "d 'de' MMMM 'de' y",
        (Locale::EsEs, Format::Full) => "EEEE, d 'de' MMMM 'de' y",
        (Locale::JaJp, Format::Short | Format::Medium) => "y/MM/dd",
        (Locale::JaJp, Format::Long) => "y年M月d日",
        (Locale::JaJp, Format::Full) => "y年M月d日EEEE",
    }
}

pub(crate) fn time_pattern(locale: Locale, format: Format) -> &'static str {
    match (locale, format) {
        (Locale::EnUs, Format::Short) => "h:mm\u{202f}a",
        (Locale::EnUs, Format::Medium | Format::Long | Format::Full) => "h:mm:ss\u{202f}a",
        (Locale::DeDe | Locale::FrFr, Format::Short) => "HH:mm",
        (Locale::DeDe | Locale::FrFr, Format::Medium | Format::Long | Format::Full) => "HH:mm:ss",
        (Locale::EsEs | Locale::JaJp, Format::Short) => "H:mm",
        (Locale::EsEs | Locale::JaJp, Format::Medium | Format::Long | Format::Full) => "H:mm:ss",
    }
}

pub(crate) fn combine_datetime(locale: Locale, format: Format, date: &str, time: &str) -> String {
    let space_only = match locale {
        Locale::FrFr => format == Format::Short,
        Locale::JaJp => true,
        Locale::EnUs | Locale::DeDe | Locale::EsEs => false,
    };
    if space_only {
        format!("{date} {time}")
    } else {
        format!("{date}, {time}")
    }
}
