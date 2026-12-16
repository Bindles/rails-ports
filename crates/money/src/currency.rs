//! ISO 4217 currency table.

use std::fmt;

macro_rules! currencies {
    ($( $variant:ident => ($code:literal, $name:literal, $symbol:literal, $exponent:expr), )+) => {
        /// An active ISO 4217 currency.
        ///
        /// Variant names are the three-letter ISO codes (`Currency::USD`,
        /// `Currency::JPY`). `ALL` lists every supported currency.
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Currency {
            $(
                #[doc = concat!("The ", $name, " (ISO ", $code, ").")]
                $variant
            ),+
        }

        impl Currency {
            /// Every currency known to this crate.
            ///
            /// Named `ALL_CURRENCIES` rather than `ALL` because `ALL` is the
            /// ISO code for the Albanian Lek.
            pub const ALL_CURRENCIES: &'static [Currency] = &[$(Currency::$variant),+];

            /// Every currency known to this crate (same as `ALL_CURRENCIES`).
            pub fn all() -> &'static [Currency] {
                Self::ALL_CURRENCIES
            }

            /// The three-letter ISO 4217 code, e.g. `"USD"`.
            pub fn code(self) -> &'static str {
                match self {
                    $(Currency::$variant => $code),+
                }
            }

            /// The English currency name, e.g. `"United States Dollar"`.
            pub fn name(self) -> &'static str {
                match self {
                    $(Currency::$variant => $name),+
                }
            }

            /// The display symbol (e.g. `"$"`, `"€"`), or the ISO code when no
            /// widely used symbol exists.
            pub fn symbol(self) -> &'static str {
                match self {
                    $(Currency::$variant => $symbol),+
                }
            }

            /// Number of decimal digits in the minor unit (0 for JPY, 2 for
            /// USD, 3 for KWD, 4 for CLF).
            pub fn exponent(self) -> u8 {
                match self {
                    $(Currency::$variant => $exponent),+
                }
            }
        }
    };
}

currencies! {
    AED => ("AED", "United Arab Emirates Dirham", "AED", 2),
    AFN => ("AFN", "Afghan Afghani", "AFN", 2),
    ALL => ("ALL", "Albanian Lek", "ALL", 2),
    AMD => ("AMD", "Armenian Dram", "AMD", 2),
    ANG => ("ANG", "Netherlands Antillean Guilder", "ANG", 2),
    AOA => ("AOA", "Angolan Kwanza", "AOA", 2),
    ARS => ("ARS", "Argentine Peso", "ARS", 2),
    AUD => ("AUD", "Australian Dollar", "A$", 2),
    AWG => ("AWG", "Aruban Florin", "AWG", 2),
    AZN => ("AZN", "Azerbaijani Manat", "AZN", 2),
    BAM => ("BAM", "Bosnia-Herzegovina Convertible Mark", "BAM", 2),
    BBD => ("BBD", "Barbadian Dollar", "BBD", 2),
    BDT => ("BDT", "Bangladeshi Taka", "BDT", 2),
    BGN => ("BGN", "Bulgarian Lev", "BGN", 2),
    BHD => ("BHD", "Bahraini Dinar", "BD", 3),
    BIF => ("BIF", "Burundian Franc", "BIF", 0),
    BMD => ("BMD", "Bermudian Dollar", "BMD", 2),
    BND => ("BND", "Brunei Dollar", "BND", 2),
    BOB => ("BOB", "Bolivian Boliviano", "BOB", 2),
    BRL => ("BRL", "Brazilian Real", "R$", 2),
    BSD => ("BSD", "Bahamian Dollar", "BSD", 2),
    BTN => ("BTN", "Bhutanese Ngultrum", "BTN", 2),
    BWP => ("BWP", "Botswana Pula", "BWP", 2),
    BYN => ("BYN", "Belarusian Ruble", "BYN", 2),
    BZD => ("BZD", "Belize Dollar", "BZD", 2),
    CAD => ("CAD", "Canadian Dollar", "C$", 2),
    CDF => ("CDF", "Congolese Franc", "CDF", 2),
    CHF => ("CHF", "Swiss Franc", "CHF", 2),
    CLF => ("CLF", "Unidad de Fomento", "CLF", 4),
    CLP => ("CLP", "Chilean Peso", "CLP", 0),
    CNY => ("CNY", "Chinese Yuan", "¥", 2),
    COP => ("COP", "Colombian Peso", "COP", 2),
    CRC => ("CRC", "Costa Rican Colón", "CRC", 2),
    CUP => ("CUP", "Cuban Peso", "CUP", 2),
    CVE => ("CVE", "Cape Verdean Escudo", "CVE", 2),
    CZK => ("CZK", "Czech Koruna", "CZK", 2),
    DJF => ("DJF", "Djiboutian Franc", "DJF", 0),
    DKK => ("DKK", "Danish Krone", "DKK", 2),
    DOP => ("DOP", "Dominican Peso", "DOP", 2),
    DZD => ("DZD", "Algerian Dinar", "DZD", 2),
    EGP => ("EGP", "Egyptian Pound", "EGP", 2),
    ERN => ("ERN", "Eritrean Nakfa", "ERN", 2),
    ETB => ("ETB", "Ethiopian Birr", "ETB", 2),
    EUR => ("EUR", "Euro", "€", 2),
    FJD => ("FJD", "Fijian Dollar", "FJD", 2),
    FKP => ("FKP", "Falkland Islands Pound", "FKP", 2),
    GBP => ("GBP", "British Pound Sterling", "£", 2),
    GEL => ("GEL", "Georgian Lari", "GEL", 2),
    GHS => ("GHS", "Ghanaian Cedi", "GHS", 2),
    GIP => ("GIP", "Gibraltar Pound", "GIP", 2),
    GMD => ("GMD", "Gambian Dalasi", "GMD", 2),
    GNF => ("GNF", "Guinean Franc", "GNF", 0),
    GTQ => ("GTQ", "Guatemalan Quetzal", "GTQ", 2),
    GYD => ("GYD", "Guyanaese Dollar", "GYD", 2),
    HKD => ("HKD", "Hong Kong Dollar", "HK$", 2),
    HNL => ("HNL", "Honduran Lempira", "HNL", 2),
    HTG => ("HTG", "Haitian Gourde", "HTG", 2),
    HUF => ("HUF", "Hungarian Forint", "HUF", 2),
    IDR => ("IDR", "Indonesian Rupiah", "IDR", 2),
    ILS => ("ILS", "Israeli New Shekel", "₪", 2),
    INR => ("INR", "Indian Rupee", "₹", 2),
    IQD => ("IQD", "Iraqi Dinar", "IQD", 3),
    IRR => ("IRR", "Iranian Rial", "IRR", 2),
    ISK => ("ISK", "Icelandic Króna", "ISK", 0),
    JMD => ("JMD", "Jamaican Dollar", "JMD", 2),
    JOD => ("JOD", "Jordanian Dinar", "JD", 3),
    JPY => ("JPY", "Japanese Yen", "¥", 0),
    KES => ("KES", "Kenyan Shilling", "KES", 2),
    KGS => ("KGS", "Kyrgyzstani Som", "KGS", 2),
    KHR => ("KHR", "Cambodian Riel", "KHR", 2),
    KMF => ("KMF", "Comorian Franc", "KMF", 0),
    KPW => ("KPW", "North Korean Won", "KPW", 2),
    KRW => ("KRW", "South Korean Won", "₩", 0),
    KWD => ("KWD", "Kuwaiti Dinar", "KD", 3),
    KYD => ("KYD", "Cayman Islands Dollar", "KYD", 2),
    KZT => ("KZT", "Kazakhstani Tenge", "KZT", 2),
    LAK => ("LAK", "Lao Kip", "LAK", 2),
    LBP => ("LBP", "Lebanese Pound", "LBP", 2),
    LKR => ("LKR", "Sri Lankan Rupee", "LKR", 2),
    LRD => ("LRD", "Liberian Dollar", "LRD", 2),
    LSL => ("LSL", "Lesotho Loti", "LSL", 2),
    LYD => ("LYD", "Libyan Dinar", "LD", 3),
    MAD => ("MAD", "Moroccan Dirham", "MAD", 2),
    MDL => ("MDL", "Moldovan Leu", "MDL", 2),
    MGA => ("MGA", "Malagasy Ariary", "MGA", 2),
    MKD => ("MKD", "Macedonian Denar", "MKD", 2),
    MMK => ("MMK", "Myanmar Kyat", "MMK", 2),
    MNT => ("MNT", "Mongolian Tögrög", "MNT", 2),
    MOP => ("MOP", "Macanese Pataca", "MOP", 2),
    MRU => ("MRU", "Mauritanian Ouguiya", "MRU", 2),
    MUR => ("MUR", "Mauritian Rupee", "MUR", 2),
    MVR => ("MVR", "Maldivian Rufiyaa", "MVR", 2),
    MWK => ("MWK", "Malawian Kwacha", "MWK", 2),
    MXN => ("MXN", "Mexican Peso", "MX$", 2),
    MYR => ("MYR", "Malaysian Ringgit", "MYR", 2),
    MZN => ("MZN", "Mozambican Metical", "MZN", 2),
    NAD => ("NAD", "Namibian Dollar", "NAD", 2),
    NGN => ("NGN", "Nigerian Naira", "₦", 2),
    NIO => ("NIO", "Nicaraguan Córdoba", "NIO", 2),
    NOK => ("NOK", "Norwegian Krone", "NOK", 2),
    NPR => ("NPR", "Nepalese Rupee", "NPR", 2),
    NZD => ("NZD", "New Zealand Dollar", "NZ$", 2),
    OMR => ("OMR", "Omani Rial", "OMR", 3),
    PAB => ("PAB", "Panamanian Balboa", "PAB", 2),
    PEN => ("PEN", "Peruvian Sol", "PEN", 2),
    PGK => ("PGK", "Papua New Guinean Kina", "PGK", 2),
    PHP => ("PHP", "Philippine Peso", "₱", 2),
    PKR => ("PKR", "Pakistani Rupee", "PKR", 2),
    PLN => ("PLN", "Polish Złoty", "PLN", 2),
    PYG => ("PYG", "Paraguayan Guaraní", "PYG", 0),
    QAR => ("QAR", "Qatari Riyal", "QAR", 2),
    RON => ("RON", "Romanian Leu", "RON", 2),
    RSD => ("RSD", "Serbian Dinar", "RSD", 2),
    RUB => ("RUB", "Russian Ruble", "RUB", 2),
    RWF => ("RWF", "Rwandan Franc", "RWF", 0),
    SAR => ("SAR", "Saudi Riyal", "SAR", 2),
    SBD => ("SBD", "Solomon Islands Dollar", "SBD", 2),
    SCR => ("SCR", "Seychellois Rupee", "SCR", 2),
    SDG => ("SDG", "Sudanese Pound", "SDG", 2),
    SEK => ("SEK", "Swedish Krona", "SEK", 2),
    SGD => ("SGD", "Singapore Dollar", "SGD", 2),
    SHP => ("SHP", "Saint Helena Pound", "SHP", 2),
    SLE => ("SLE", "Sierra Leonean Leone", "SLE", 2),
    SOS => ("SOS", "Somali Shilling", "SOS", 2),
    SRD => ("SRD", "Surinamese Dollar", "SRD", 2),
    SSP => ("SSP", "South Sudanese Pound", "SSP", 2),
    STN => ("STN", "São Tomé and Príncipe Dobra", "STN", 2),
    SYP => ("SYP", "Syrian Pound", "SYP", 2),
    SZL => ("SZL", "Swazi Lilangeni", "SZL", 2),
    THB => ("THB", "Thai Baht", "฿", 2),
    TJS => ("TJS", "Tajikistani Somoni", "TJS", 2),
    TMT => ("TMT", "Turkmenistani Manat", "TMT", 2),
    TND => ("TND", "Tunisian Dinar", "TD", 3),
    TOP => ("TOP", "Tongan Paʻanga", "TOP", 2),
    TRY => ("TRY", "Turkish Lira", "TRY", 2),
    TTD => ("TTD", "Trinidad and Tobago Dollar", "TTD", 2),
    TWD => ("TWD", "New Taiwan Dollar", "NT$", 2),
    TZS => ("TZS", "Tanzanian Shilling", "TZS", 2),
    UAH => ("UAH", "Ukrainian Hryvnia", "UAH", 2),
    UGX => ("UGX", "Ugandan Shilling", "UGX", 0),
    USD => ("USD", "United States Dollar", "$", 2),
    UYU => ("UYU", "Uruguayan Peso", "UYU", 2),
    UZS => ("UZS", "Uzbekistani Soʻm", "UZS", 2),
    VES => ("VES", "Venezuelan Bolívar", "VES", 2),
    VND => ("VND", "Vietnamese Đồng", "₫", 0),
    VUV => ("VUV", "Vanuatu Vatu", "VUV", 0),
    WST => ("WST", "Samoan Tala", "WST", 2),
    XAF => ("XAF", "Central African CFA Franc", "FCFA", 0),
    XCD => ("XCD", "East Caribbean Dollar", "EC$", 2),
    XDR => ("XDR", "Special Drawing Rights", "XDR", 2),
    XOF => ("XOF", "West African CFA Franc", "CFA", 0),
    XPF => ("XPF", "CFP Franc", "CFPF", 0),
    YER => ("YER", "Yemeni Rial", "YER", 2),
    ZAR => ("ZAR", "South African Rand", "ZAR", 2),
    ZMW => ("ZMW", "Zambian Kwacha", "ZMW", 2),
    ZWL => ("ZWL", "Zimbabwean Dollar", "ZWL", 2),
}

impl Currency {
    /// Look up a currency by its three-letter code, case-insensitively.
    ///
    /// ```
    /// use money::Currency;
    /// assert_eq!(Currency::from_code("usd"), Some(Currency::USD));
    /// assert_eq!(Currency::from_code("EUR"), Some(Currency::EUR));
    /// assert_eq!(Currency::from_code("XYZ"), None);
    /// ```
    pub fn from_code(code: &str) -> Option<Currency> {
        let code = code.trim();
        if code.len() != 3 || !code.is_ascii() {
            return None;
        }
        Currency::ALL_CURRENCIES
            .iter()
            .copied()
            .find(|currency| currency.code().eq_ignore_ascii_case(code))
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}
