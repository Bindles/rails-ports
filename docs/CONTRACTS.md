# Crate contracts

This file is the seam between cards. A card implements the public API below
for the crates it owns. Names and signatures here are required unless marked
"optional"; extra helpers are welcome. Read `AGENTS.md` for the hard rules
(owned paths only, frozen `Cargo.toml`, no `unsafe`, no panics on input, tests
and docs required).

Common to every crate:

- Crate root starts with `#![forbid(unsafe_code)]` and crate-level `//!` docs
  that describe the ported gem, show one runnable doctest, and list limits.
- Public errors implement `std::error::Error + Display` (use `thiserror`)
  unless the contract says otherwise. No panics on user input.
- `README.md` in the crate: title, one-line purpose, "Ports: <gem>",
  install/path note, quick-start Rust example, API table, behaviour notes and
  divergences, limits, license line (MIT).
- Tests: at least 20 focused assertions per crate (more where the contract
  lists many behaviours), asserting exact values. No network at test time.
- Optional axum integrations use the existing optional `axum` dependency and
  live behind `#[cfg(feature = "axum")]`. Test with `--all-features`.

---

## Wave 1

### W1-A · `inflector` (ports ActiveSupport::Inflector)

Free functions in the crate root:

```rust
pub fn pluralize(word: &str) -> String;
pub fn singularize(word: &str) -> String;
pub fn camelize(word: &str) -> String;        // upper camel; "/" -> "::"
pub fn camelize_lower(word: &str) -> String;  // lower camel
pub fn underscore(word: &str) -> String;
pub fn humanize(word: &str) -> String;
pub fn titleize(word: &str) -> String;
pub fn tableize(word: &str) -> String;
pub fn classify(word: &str) -> String;
pub fn dasherize(word: &str) -> String;
pub fn demodulize(path: &str) -> String;
pub fn deconstantize(path: &str) -> String;
pub fn foreign_key(class_name: &str) -> String;
pub fn parameterize(input: &str, separator: &str) -> String;
pub fn ordinalize(number: i64) -> String;
```

Required behaviour (ActiveSupport's documented English defaults):

- `pluralize`: port the default English rules and irregulars (`person`/`people`,
  `man`/`men`, `child`/`children`, `sex`/`sexes`, `move`/`moves`,
  `zombie`/`zombies`, `mouse`/`mice`, `louse`/`lice`, `ox`/`oxen`,
  `quiz`/`quizzes`), consonant+y -> `ies`, `s/x/z/ch/sh` -> `es`, `f/fe` -> `ves`
  where ActiveSupport does, and uncountables (`equipment`, `information`,
  `rice`, `money`, `species`, `series`, `fish`, `sheep`, `jeans`, `police`,
  `news`). Multi-word input inflects the last word (`"red_ball"` -> `"red_balls"`).
- `singularize`: inverse rules (`categories` -> `category`, `quizzes` -> `quiz`,
  `matrices` -> `matrix`, `indices` -> `index`, `people` -> `person`,
  `children` -> `child`, `statuses` -> `status`, `databases` -> `database`,
  `analyses` -> `analysis`, `news` -> `news`).
- `camelize("active_record") == "ActiveRecord"`,
  `camelize("active_record/errors") == "ActiveRecord::Errors"`,
  `camelize_lower("active_record") == "activeRecord"`.
- `underscore("ActiveRecord::Errors") == "active_record/errors"`,
  `underscore("HTMLTidy") == "html_tidy"`, `underscore("SSLError") == "ssl_error"`.
- `humanize("employee_salary") == "Employee salary"`,
  `humanize("author_id") == "Author"`, `humanize("_id") == "Id"`.
- `titleize("man from the boondocks") == "Man From The Boondocks"`,
  `titleize("x-men: the last stand") == "X Men: The Last Stand"`,
  `titleize("raiders_of_the_lost_ark") == "Raiders Of The Lost Ark"`.
- `tableize("RawScaledScorer") == "raw_scaled_scorers"`,
  `tableize("egg_and_ham") == "egg_and_hams"`,
  `tableize("fancyCategory") == "fancy_categories"`.
- `classify("egg_and_hams") == "EggAndHam"`, `classify("posts") == "Post"`,
  `classify("admin/posts") == "Admin::Post"`.
- `dasherize("puni_puni") == "puni-puni"`.
- `demodulize("ActiveRecord::CoreExt") == "CoreExt"`;
  `deconstantize("Net::HTTP") == "Net"`, `deconstantize("Foo") == ""`.
- `foreign_key("Message") == "message_id"`,
  `foreign_key("Admin::Post") == "post_id"`,
  `foreign_key("Admin::PostComment") == "post_comment_id"`.
- `parameterize`: transliterate to ASCII (`deunicode`), lowercase, replace runs
  of non-alphanumeric characters with `separator`, trim leading/trailing
  separators, collapse repeats. `parameterize("Donald E. Knuth", "-") ==
  "donald-e-knuth"`, `parameterize("Café Münster", "_") == "cafe_munster"`.
  Empty separator joins words (`"foo bar"` -> `"foobar"`).
- `ordinalize(1) == "1st"`, `2 == "2nd"`, `3 == "3rd"`, `4 == "4th"`,
  `11 == "11th"`, `12 == "12th"`, `13 == "13th"`, `21 == "21st"`,
  `100 == "100th"`, `111 == "111th"`, `1001 == "1001st"`, `0 == "0th"`,
  `-1 == "-1st"`.
- Tests must cover all examples above plus irregular / uncountable round trips.
  Document any ActiveSupport edge case you do not port in README limits.

### W1-B · `hashid` (ports hashids / hashid-rails)

Implement the Hashids algorithm (hashids.org) faithfully, not a custom codec.

```rust
pub struct Hashids; // Clone + Debug
pub enum HashidsError { InvalidAlphabet(String), EncodeOverflow?, InvalidHash }
impl Hashids {
    pub fn new(salt: &str, min_length: usize, alphabet: &str) -> Result<Hashids, HashidsError>;
    pub fn default() -> Hashids; // no salt, min_length 0, default alphabet
    pub fn encode(&self, numbers: &[u64]) -> Result<String, HashidsError>;
    pub fn encode_one(&self, number: u64) -> Result<String, HashidsError>;
    pub fn decode(&self, hash: &str) -> Result<Vec<u64>, HashidsError>;
    pub fn decode_one(&self, hash: &str) -> Result<u64, HashidsError>;
}
```

- Default alphabet: `abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890`.
  An empty alphabet argument means the default. Validate: at least 16 unique
  characters after removing spaces and reserved separators; no spaces; unique
  chars only (error otherwise). Alphabet shorter than 16 unique chars is an
  error.
- Reference algorithm: separators from `cfhistuCFHISTU`, guard calculation,
  consistent shuffle with salt, lottery character, min_length padding with
  guard characters, and the standard encode/decode loop. `encode(&[])` and
  `decode("")` return `Ok(vec![])`; invalid/tampered hashes return
  `Err(InvalidHash)` (documented divergence: the Ruby gem returns `[]`; we use
  an error).
- Verify against official Hashids reference vectors. Download the official
  test vectors if the network is available (e.g. from the hashids GitHub
  repositories) and put at least 10 vectors in tests with salt
  `"this is my salt"`, plus custom alphabet/min_length cases. If the network
  is unavailable, say so in the report; do not invent reference values.
  Round-trip tests for `0`, single values, lists, large values (up to
  `u64::MAX`), salt/changed-alphabet effects, min_length enforcement.
- Do not add dependencies.

### W1-C · `money` (ports money + monetize)

```rust
pub enum Currency { /* all active ISO 4217 codes */ }
impl Currency {
    pub fn code(self) -> &'static str;        // "USD"
    pub fn name(self) -> &'static str;        // "United States Dollar"
    pub fn symbol(self) -> &'static str;      // "$", "€", "£", "¥"; code if none
    pub fn exponent(self) -> u8;              // minor units: 2 default, 0 JPY/KRW/..., 3 KWD/BHD/...
    pub fn from_code(code: &str) -> Option<Currency>; // case-insensitive
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Money { /* private */ }
pub enum MoneyError {
    CurrencyMismatch { left: Currency, right: Currency },
    Overflow, DivisionByZero, InvalidAmount,
    NegativeAllocation?, InvalidRatio, MissingRate, InvalidRate, UnknownCurrency, InvalidFormat,
}
impl Money {
    pub fn new(minor: i64, currency: Currency) -> Money;
    pub fn zero(currency: Currency) -> Money;
    pub fn minor(self) -> i64;
    pub fn currency(self) -> Currency;
    pub fn checked_add(self, other: Money) -> Result<Money, MoneyError>;
    pub fn checked_sub(self, other: Money) -> Result<Money, MoneyError>;
    pub fn checked_mul(self, n: i64) -> Result<Money, MoneyError>;
    pub fn checked_div(self, n: i64) -> Result<Money, MoneyError>; // half away from zero
    pub fn neg(self) -> Money; // or checked_neg
    pub fn allocate(&self, ratios: &[u64]) -> Result<Vec<Money>, MoneyError>;
    pub fn format(&self) -> String;
    pub fn format_with(&self, options: &FormatOptions) -> String;
    pub fn parse(input: &str, currency: Currency) -> Result<Money, MoneyError>;
    pub fn parse_with_currency(input: &str) -> Result<Money, MoneyError>;
}
pub struct FormatOptions { /* symbol: Option<String>, thousands_separator: String, decimal_separator: String,
    decimal_places: Option<usize>, symbol_position: SymbolPosition, negative_sign_before: bool */ }
pub struct ExchangeRates; // new(), set_rate(from, to, f64) -> Result<(), MoneyError>, convert(&Money, Currency) -> Result<Money, MoneyError>
```

- Currencies: include the active ISO 4217 set (not a tiny subset): at least all
  major trading currencies plus the 0-exponent and 3-exponent lists. Test
  USD/EUR/GBP/JPY/KRW/KWD/BHD/TND/CHF/CAD/AUD/CNY/INR/BRL and `from_code("usd")`.
- `checked_*`: exact arithmetic; overflow is `Overflow`; mismatched currencies
  is `CurrencyMismatch`; `checked_mul` exact integer multiply in minor units
  (no rounding needed); `checked_div` divides the minor amount with rounding
  half away from zero; divide by zero is `DivisionByZero`.
- `allocate`: sums to the original with no lost minor units; floor share then
  distribute leftover one unit at a time to the first shares (e.g. 5 minor /
  `[1,1,1]` -> 2,2,1); works for negative amounts and zero; empty ratios or
  all-zero ratios is `InvalidRatio`.
- `format()` defaults: symbol before, `,` thousands, `.` decimal, currency
  exponent decimals, negative sign before symbol (`-$1,234.56`); JPY shows no
  decimals (`¥1,235`); KWD shows 3 (`KD 1.235` or its symbol if defined).
  `format_with` overrides separators/places/symbol/position.
- `parse(input, currency)`: trims; accepts optional matching symbol or code
  before/after the number, optional sign or accounting parentheses `(1.00)`,
  thousands separators and decimal part; no digits/garbage -> `InvalidFormat`;
  extra fractional digits round half away from zero; missing decimals are
  zero; empty string is `InvalidFormat`.
- `parse_with_currency`: detects ISO code (`"USD 10.00"`, `"10.00 EUR"`) or an
  unambiguous symbol (`$`->USD, `€`->EUR, `£`->GBP, `¥`->JPY, `₹`->INR,
  `C$`->CAD, `A$`->AUD, `CHF` code); ambiguous/unknown -> `UnknownCurrency` or
  `InvalidFormat`. Document ambiguity limits.
- `ExchangeRates`: `set_rate` rejects non-finite or non-positive rate; `convert`
  same currency is identity; direct rate, else inverse rate; otherwise
  `MissingRate`; result rounded half away from zero to the target's exponent.
- Serde: `Money` serializes as `{"minor": 1234, "currency": "USD"}` and
  deserializes from the same shape (unknown currency -> error).

### W1-D · `rotp` (ports rotp)

```rust
pub enum Algorithm { Sha1, Sha256, Sha512 } // Default Sha1
pub mod base32 {
    pub fn encode(input: &[u8]) -> String;             // RFC 4648 uppercase, padded
    pub fn decode(input: &str) -> Result<Vec<u8>, RotpError>; // case-insensitive, ignores spaces, optional padding
}
pub struct Totp; // Clone + Debug
pub struct Hotp; // Clone + Debug
impl Totp {
    pub fn new(secret: impl AsRef<[u8]>) -> Totp;      // 6 digits, 30s, SHA1
    pub fn from_base32(secret: &str) -> Result<Totp, RotpError>;
    pub fn builder(secret: impl AsRef<[u8]>) -> TotpBuilder;
    pub fn digits(&self) -> usize;
    pub fn period(&self) -> u64;
    pub fn algorithm(&self) -> Algorithm;
    pub fn generate_at(&self, unix_seconds: u64) -> String;
    pub fn verify_at(&self, code: &str, unix_seconds: u64, drift: u32) -> bool; // +/- drift steps
    pub fn provisioning_uri(&self, account: &str, issuer: &str) -> String;
}
// TotpBuilder: .digits(usize) -> Self, .period(u64) -> Self, .algorithm(Algorithm) -> Self,
// .build() -> Result<Totp, RotpError> (digits must be 6..=8, period >= 1)
impl Hotp {
    pub fn new(secret: impl AsRef<[u8]>) -> Hotp;
    pub fn from_base32(secret: &str) -> Result<Hotp, RotpError>;
    pub fn builder(secret: impl AsRef<[u8]>) -> HotpBuilder; // same options as TotpBuilder, build() -> Result<Hotp, RotpError>
    pub fn generate(&self, counter: u64) -> String;
    pub fn verify(&self, code: &str, counter: u64) -> bool;
}
pub enum RotpError { InvalidBase32, InvalidDigits(usize), InvalidPeriod, InvalidCode? }
```

- HOTP/TOTP per RFC 4226 / 6238: HMAC over the 8-byte big-endian counter,
  dynamic truncation, modulo 10^digits, zero-padded; TOTP counter =
  `unix_seconds / period`.
- Test vectors: RFC 4226 (secret `12345678901234567890`, counters 0..=9:
  `755224 287082 359152 969429 338314 254676 287922 162583 399871 520489`)
  and RFC 6238 (SHA1/SHA256/SHA512 secrets of 20/32/64 bytes at times 59,
  1111111109, 1111111111, 1234567890, 2000000000, 20000000000, 8 digits).
  Also Base32 RFC 4648 vectors (`f`->`MY======`, `fo`->`MZXQ====`,
  `foo`->`MZXW6===`, `foob`->`MZXW6YQ=`, `fooba`->`MZXW6YTB`,
  `foobar`->`MZXW6YTBOI======`), decode lowercase/unpadded, invalid base32.
- `verify_*`: trim whitespace, require exact digit count, compare in constant
  time; drift checks counters `counter.saturating_sub(drift)..=counter+drift`.
- `provisioning_uri`: `otpauth://totp/{issuer}:{account}?secret={BASE32}&issuer={issuer}&algorithm={SHA1|SHA256|SHA512}&digits={n}&period={secs}`
  with percent-encoding of label and query values (spaces `%20`, `:` in label
  allowed as separator; `/`, `?`, `&`, `=`, `#` escaped). Tests for default and
  custom options.
- Tests for builder validation, wrong code, drift window edges.

### W1-E · `email-address` (ports email_address)

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailAddress { /* private */ }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Provider { Gmail, Outlook, Yahoo, ICloud, Protonmail, Aol, Hey, Fastmail, Unknown }
impl Provider { pub fn name(self) -> &'static str; } // "gmail", "outlook", ...
pub enum EmailAddressError { /* thiserror variants */ }
impl EmailAddress {
    pub fn parse(input: &str) -> Result<EmailAddress, EmailAddressError>;
    pub fn original(&self) -> &str;      // trimmed input (local@lowercased-domain)
    pub fn local(&self) -> &str;         // local part incl. tag, case preserved
    pub fn mailbox(&self) -> &str;       // local before the first '+'
    pub fn tag(&self) -> Option<&str>;   // text after the first '+' (may be "")
    pub fn domain(&self) -> &str;        // lowercase
    pub fn tld(&self) -> &str;           // last label
    pub fn sld(&self) -> &str;           // label before the TLD
    pub fn canonical(&self) -> String;
    pub fn redact(&self) -> String;
    pub fn provider(&self) -> Provider;
}
impl std::str::FromStr for EmailAddress { type Err = EmailAddressError; }
```

Validation (strict, gem-shaped):

- Trim outer whitespace. No display names, angle brackets, comments or spaces:
  those are `InvalidFormat`. Reject control characters and CR/LF.
- Exactly one `@` (0 -> `MissingAt`, >1 -> `MultipleAt`). Local part 1..=64
  bytes: ASCII atext letters/digits and `!#$%&'*+-/=?^_`{|}~` plus `.`, and
  non-ASCII UTF-8 characters allowed (not whitespace/control); dot rules: no
  leading, trailing or consecutive dots. No quoted local parts (documented
  limit -> `InvalidLocal`).
- Domain: ASCII only (non-ASCII -> `NonAsciiDomain`), lowercased, 1..=253
  bytes, at least two labels, each 1..=63 chars `[a-z0-9-]` with no leading or
  trailing hyphen; TLD 2..=63 ASCII letters only. Total address <= 254 bytes.
- Tag: first `+` splits mailbox and tag; mailbox must be non-empty.
- Provider by domain: gmail.com/googlemail.com -> Gmail; outlook.com,
  hotmail.com, live.com, msn.com -> Outlook; yahoo.* -> Yahoo;
  icloud.com/me.com/mac.com -> ICloud; protonmail.com/proton.me -> Protonmail;
  aol.com -> Aol; hey.com -> Hey; fastmail.com/fastmail.fm -> Fastmail; else
  Unknown.
- `canonical()`: lowercase mailbox and domain; drop the tag; Gmail additionally
  removes all dots from the mailbox; `mailbox@domain`.
- `redact()`: first character of mailbox (or `*` if somehow empty) + `***@` +
  domain. `Display` prints `local@domain` (tag preserved, domain lowercase).
- Tests: valid plain/plus/dotted/unicode local, all providers (lookup of each
  known domain), canonical (Gmail dots+tag, googlemail, Yahoo keeps dots drops
  tag, unknown drops tag), redact, Display/FromStr, and every invalid shape
  above with the error variant.

### W1-F · `public-suffix` (ports public_suffix)

Vendor the real Public Suffix List at
`crates/public-suffix/data/public_suffix_list.dat` (download from
<https://publicsuffix.org/list/public_suffix_list.dat> while working; commit
the file; keep the MPL 2.0 attribution in README). Parse both ICANN and PRIVATE
sections.

```rust
pub struct Domain; // Clone + Debug + PartialEq + Eq
pub enum PublicSuffixError { Empty, InvalidLabel, LabelTooLong, DomainTooLong, InvalidCharacters, NonAscii?, Idna? }
impl Domain {
    pub fn parse(input: &str) -> Result<Domain, PublicSuffixError>; // + FromStr
    pub fn name(&self) -> &str;       // normalized: ASCII/punycode, lowercase, no trailing dot
    pub fn tld(&self) -> &str;        // public suffix, e.g. "co.uk", "github.io"
    pub fn sld(&self) -> &str;        // registrable label before suffix, "" if none
    pub fn trd(&self) -> &str;        // everything before sld+suffix, "" if none
    pub fn domain(&self) -> Option<&str>;   // sld + "." + tld; None when host is itself a public suffix
    pub fn subdomain(&self) -> &str;        // same as trd() (kept for gem parity)
    pub fn is_public_suffix(&self) -> bool; // domain().is_none()
}
pub fn public_suffix_of(host: &str) -> Result<String, PublicSuffixError>; // or method on Domain
```

- Normalize: trim, strip one trailing dot, lowercase, Unicode -> ASCII via
  `idna::domain_to_ascii` (use `idna` dependency). Validate labels: non-empty,
  <= 63 bytes, no leading/trailing hyphen for ASCII, no spaces/control; total
  <= 253. Empty input is `Empty`.
- PSL algorithm: match exact rules, wildcard rules (`*.ck`), exception rules
  (`!www.ck`); prevailing rule = exception if one matches, otherwise the
  matching rule with the most labels; no match -> implicit `*` rule (last
  label). A host that equals a public suffix has `domain() == None`,
  `sld() == ""`, `trd()` = the labels before the suffix (may be ""), and
  `is_public_suffix() == true`. For a registrable host, `domain()` is
  `sld.tld`, `trd()`/`subdomain()` are the leading labels joined by ".".
- Tests: `www.example.com`, `a.b.example.co.uk`, `example.com`, `com`,
  `co.uk`, wildcard `www.ck` / `foo.www.ck` vs `foo.ck`, exception `www.ck`
  rule (PSL has both `*.ck` and `!www.ck`), `city.kawasaki.jp` exception,
  private suffix `foo.blogspot.com` (suffix `blogspot.com`, domain
  `foo.blogspot.com`), `a.b.unknown` (implicit `*`), uppercase input, trailing
  dot, unicode IDN (`www.食狮.中国` -> ASCII punycode name), invalid inputs
  (empty, `a..b`, `-a.com`, `a-.com`, 64-char label, spaces). Also
  `is_public_suffix()` true/false cases.
- Load the list once with `LazyLock` and `include_str!("../data/public_suffix_list.dat")`.
  Tests must pass with `--offline` (data is local).

## Wave 2

### W2-A · `fugit` (ports fugit: cron + duration + natural language)

```rust
pub struct Cron; // Clone + Debug + PartialEq
pub enum FugitError { /* thiserror variants with context */ }
impl Cron {
    pub fn parse(expr: &str) -> Result<Cron, FugitError>;
    pub fn next_time(&self, after: chrono::DateTime<chrono::Utc>) -> Option<chrono::DateTime<chrono::Utc>>; // strictly after
    pub fn next_times(&self, after: DateTime<Utc>, n: usize) -> Vec<DateTime<Utc>>;
    pub fn previous_time(&self, before: DateTime<Utc>) -> Option<DateTime<Utc>>; // strictly before
    pub fn matches(&self, at: DateTime<Utc>) -> bool;
}
pub struct Duration; // Clone + Copy + Debug + PartialEq
impl Duration {
    pub fn parse(input: &str) -> Result<Duration, FugitError>;
    pub fn seconds(&self) -> f64;
    // Display prints compact canonical form, e.g. "1d12h30m"
}
pub struct EtOrbi; // namespace/type for natural language
impl EtOrbi {
    pub fn parse(input: &str) -> Result<Cron, FugitError>;
}
```

Cron syntax:

- 5 fields `minute hour day-of-month month day-of-week`, or 6 fields
  `second minute hour day-of-month month day-of-week`.
- Each field: `*`, `?` (DOM/DOW only, same as `*`), lists `a,b`, ranges
  `a-b`, steps `*/n`, `a-b/n`; values validated per field (minutes 0-59,
  hours 0-23, DOM 1-31, month 1-12 or JAN-DEC case-insensitive, DOW 0-7
  (0 and 7 = Sunday) or SUN-SAT). `L` in DOM = last day of month; `nL` in DOW
  = last nth weekday of month (e.g. `5L` = last Friday); `n#k` in DOW = kth
  weekday (e.g. `5#2` = second Friday; `0#1` = first Sunday). Support these;
  reject unknown syntax, empty/wrong field count, out-of-range values with
  `FugitError`.
- Macros: `@yearly`/`@annually` (`0 0 1 1 *`), `@monthly` (`0 0 1 * *`),
  `@weekly` (`0 0 * * 0`), `@daily`/`@midnight` (`0 0 * * *`),
  `@hourly` (`0 * * * *`). `@reboot` is an error.
- DOM + DOW semantics follow Vixie cron: if both fields are restricted (neither
  is `*`/`?`), a date matches when EITHER matches (e.g. `0 0 13 * 5` = every
  Friday OR the 13th, i.e. Friday the 13th). If one is unrestricted, only the
  other constrains.
- `next_time` strictly after `after` (e.g. `0 * * * *` from 10:00:00 ->
  11:00:00; 5-field expressions have second 0). Must jump by dates, not scan
  seconds, and return `None` quickly for impossible schedules like
  `0 0 30 2 *` (bound the search to 400 years). `previous_time` strictly before.
  Times are UTC; timezone/DST-aware scheduling is a documented limit.
- Tests: at least 25 exact next/previous/matches cases: every-15-min in work
  hours, weekday-only, month rollover, year rollover, leap day `0 0 29 2 *`,
  daily, 6-field seconds, named months/days, lists/ranges/steps, DOM/DOW OR,
  L, nL, n#, macros, impossible date -> None, malformed expressions.

Duration:

- Units: `s`/sec/second(s), `m`/min/minute(s), `h`/hr/hour(s), `d`/day(s),
  `w`/week(s), `mo`/month(s) = 30 days, `y`/year(s) = 365 days. Decimal values
  allowed (`1.5h` = 5400). Combined segments (`1d12h30m`, `1h 30m`). Reject
  empty, negative or unknown units. `seconds()` returns f64; Display drops
  zero units and prints whole numbers without decimals (`90m` -> `1h30m`,
  `5400` -> `1h30m`). Tests for each unit and errors.

EtOrbi subset (case-insensitive, trim/collapse spaces; reject the rest with an
error that names the input): `every second`, `every N seconds` (also `Ns`),
`every minute`, `every N minutes` (`Nm`), `every hour`, `every N hours`
(`Nh`), `every day at noon` (12:00), `every day at midnight` (00:00),
`every day at HH:MM`, `at HH:MM` / `daily at HH:MM` (same as every day),
`every weekday at HH:MM` (Mon-Fri), `every <weekday> at HH:MM`
(`monday`..`sunday`, also short `mon`..`sun`), `every month on the Nth at
HH:MM` (1st..31st ordinal). Tests for each pattern plus next-time checks and
rejections.

### W2-B · `ice-cube` (ports ice_cube)

```rust
pub enum Weekday { Mon, Tue, Wed, Thu, Fri, Sat, Sun } // + from_chrono / to_chrono
pub enum Frequency { Secondly, Minutely, Hourly, Daily, Weekly, Monthly, Yearly }
pub struct Rule; // Clone + Debug (builder consumes self; validation on Schedule)
impl Rule {
    pub fn new(frequency: Frequency) -> Rule; // interval 1
    pub fn secondly() -> Rule; pub fn minutely() -> Rule; pub fn hourly() -> Rule;
    pub fn daily() -> Rule; pub fn weekly() -> Rule; pub fn monthly() -> Rule; pub fn yearly() -> Rule;
    pub fn interval(self, n: u32) -> Rule;
    pub fn day_of_week(self, day: Weekday) -> Rule;      // call repeatedly to add
    pub fn nth_day_of_week(self, ordinal: i8, day: Weekday) -> Rule; // +2TU, -1FR (monthly only)
    pub fn day_of_month(self, day: i32) -> Rule;        // 1..=31 or -31..=-1 (last day = -1)
    pub fn day_of_year(self, day: u32) -> Rule;
    pub fn month_of_year(self, month: u32) -> Rule;     // 1..=12
    pub fn hour_of_day(self, hour: u32) -> Rule;
    pub fn minute_of_hour(self, minute: u32) -> Rule;
    pub fn second_of_minute(self, second: u32) -> Rule;
    pub fn count(self, n: u32) -> Rule;                 // >= 1
    pub fn until(self, at: DateTime<Utc>) -> Rule;
    pub fn to_rrule(&self) -> String;
}
pub struct Schedule; // Clone + Debug
impl Schedule {
    pub fn new(start: DateTime<Utc>) -> Schedule;
    pub fn rule(self, rule: Rule) -> Result<Schedule, IceCubeError>;
    pub fn add_rule(&mut self, rule: Rule) -> Result<(), IceCubeError>;
    pub fn add_exception(&mut self, at: DateTime<Utc>);
    pub fn next_occurrence(&self, after: DateTime<Utc>) -> Option<DateTime<Utc>>; // strictly after
    pub fn previous_occurrence(&self, before: DateTime<Utc>) -> Option<DateTime<Utc>>; // >= start, strictly before
    pub fn occurrences(&self, after: DateTime<Utc>, limit: usize) -> Vec<DateTime<Utc>>; // strictly after
    pub fn occurring_between(&self, after: DateTime<Utc>, before: DateTime<Utc>) -> Vec<DateTime<Utc>>; // inclusive [after, before]
    pub fn from_rrule_line(line: &str, start: DateTime<Utc>) -> Result<Schedule, IceCubeError>;
    pub fn to_rrule_line(&self) -> Option<String>; // Some only when exactly one rule
}
pub enum IceCubeError { /* thiserror; invalid field values, unsupported RRULE parts, no rules */ }
```

Semantics (UTC only, document this limit):

- Base time-of-day comes from `start`. Interval steps count from the start's
  period: days/months/years from start's date; weeks from the Monday of the
  week containing start; hours/minutes/seconds likewise. The start itself is
  an occurrence only when it matches the rule; for simple rules (daily, weekly
  on start weekday, monthly on start day, yearly on start date) it matches.
- Daily: every N days. Weekly: every N weeks on the listed days of week (if
  none, start's weekday). Monthly: every N months on the listed days of month
  (if none, start's day); negative days count from month end (`-1` = last
  day); months without that day are skipped (no clamping); `nth_day_of_week`
  picks the nth weekday of the month (negative from end); plain `day_of_week`
  on monthly matches every such weekday of the month. Yearly: every N years in
  listed `month_of_year` (or start's month) on listed `day_of_month` (or start's
  day) / `day_of_year`; invalid dates like Feb 30 are skipped, Feb 29 only in
  leap years. `day_of_year` (1..=366) selects that ordinal day of the year.
  `hour_of_day`/`minute_of_hour`/`second_of_minute`, when set, replace the
  start's time fields as the allowed sets (cartesian product of allowed times
  within the matching day). Reject combinations the contract does not define
  (e.g. `nth_day_of_week` on non-monthly) with an error.
- `count(n)` limits that rule to its first n occurrences from `start`
  (inclusive); `until(t)` limits to occurrences `<= t`; `occurrences(after,..)`
  and `next_occurrence(after)` are strictly after `after`, while count is
  still consumed from the beginning. `occurring_between(a, b)` is inclusive on
  both ends and honors start, count, until and exceptions. Exceptions remove
  exact matching instants. Multiple rules merge, sort ascending and dedupe.
- RRULE: `FREQ=SECONDLY|MINUTELY|HOURLY|DAILY|WEEKLY|MONTHLY|YEARLY` required;
  support `INTERVAL`, `COUNT`, `UNTIL` (`YYYYMMDD` or `YYYYMMDDTHHMMSSZ`),
  `BYDAY` (with optional +/- ordinal), `BYMONTHDAY` (negatives allowed),
  `BYMONTH`, `BYHOUR`, `BYMINUTE`, `BYSECOND`. Reject unknown keys and `WKST`
  other than `MO` with an error. `to_rrule` emits uppercase canonical order:
  `FREQ;INTERVAL;BYDAY;BYMONTHDAY;BYMONTH;BYHOUR;BYMINUTE;BYSECOND;COUNT;UNTIL`
  (omit defaults; `INTERVAL=1` omitted). Parse/serialize round trip tests.
- Tests: daily interval, weekly MWF every 2 weeks, hourly/minutely/secondly,
  monthly 31st skip, last day, 2nd Tuesday, last Friday, yearly Feb 29,
  BYHOUR times, count with `occurrences(after)`, until, exdates, multiple rules
  merged/deduped, next/previous strictly, occurring_between inclusive, RRULE
  parse/serialize roundtrip, malformed/unsupported RRULE and rule validation
  errors (interval 0, day 0/32, month 13, hour 24, count 0, nth on non-monthly,
  schedule with no rules).

### W2-C · `fastimage` + `marcel` (ports fastimage and marcel)

`fastimage`:

```rust
pub enum ImageFormat { Png, Gif, Jpeg, Webp, Bmp, Tiff, Ico, Svg, Psd, Avif } // Display -> "png", "gif", "jpeg", ...
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageInfo {
    pub format: ImageFormat,
    pub width: u32,
    pub height: u32,
    pub animated: bool,
    pub orientation: Option<u8>, // JPEG EXIF orientation (1..=8) when present
}
pub enum FastImageError { UnknownFormat, Truncated, Io(std::io::Error), Invalid(&'static str) }
pub struct FastImage;
impl FastImage {
    pub fn from_bytes(bytes: &[u8]) -> Result<ImageInfo, FastImageError>;
    pub fn from_path(path: impl AsRef<std::path::Path>) -> Result<ImageInfo, FastImageError>;
}
```

Detect and parse: PNG (IHDR width/height BE; APNG `acTL` chunk => animated),
GIF (logical screen size; animated when more than one image or loop
application extension), JPEG (marker walk to SOF0/1/2/3/5/6/7/9/10/11/13/14/15;
EXIF APP1 orientation tag 0x0112), WebP (RIFF/WEBP; VP8 lossy, VP8L lossless,
VP8X extended width/height and animation flag/ANIM chunk), BMP (DIB header,
signed height), TIFF (II/MM, IFD tags 256/257 as SHORT or LONG), ICO (first
entry, 0 = 256), SVG (text: width/height in px or unitless, else viewBox),
PSD (8BPS, height then width u32 BE), AVIF (ftyp brand avif/avis; locate the
`ispe` box for width/height; avis => animated). Unknown/empty ->
`UnknownFormat`; truncated headers -> `Truncated` or `Invalid`; never panic.
Tests synthesize byte fixtures for every format (incl. animated GIF and
animated WebP, JPEG with EXIF orientation, TIFF LE + BE, SVG width/height and
viewBox-only, AVIF) plus truncated/unknown/empty inputs and `from_path` with a
file written under `std::env::temp_dir` and removed.

`marcel`:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marcel; // private mime field
impl Marcel {
    pub fn from_bytes(bytes: &[u8]) -> Marcel;
    pub fn from_name(name: &str) -> Marcel;           // extension only, case-insensitive
    pub fn from_bytes_and_name(bytes: &[u8], name: &str) -> Marcel; // magic first, then extension
    pub fn mime_type(&self) -> &'static str;        // default "application/octet-stream"
    pub fn media_type(&self) -> &'static str;       // part before '/'
}
```

Magic detection (prefix bytes; never panic on short input): PNG, JPEG, GIF87a/
GIF89a, WebP, BMP, TIFF, ICO, PDF, ZIP, GZIP, BZIP2, XZ, 7Z, RAR, TAR (`ustar`
at offset 257), ELF, Mach-O, PE (`MZ` + PE header), SQLite, WASM, MP3 (ID3 or
frame sync), OGG, FLAC, WAV, AVI, WebM/MKV (EBML, distinguish by `webm` in the
DocType within the first 64 bytes else `video/x-matroska`), MP4 family
(`ftyp` at offset 4: isom/mp42 -> video/mp4, M4A -> audio/mp4, qt ->
video/quicktime, 3gp -> video/3gpp, heic/heif -> image/heic, avif/avis ->
image/avif), and text-start detection: leading BOM/whitespace + `<!doctype
html`/`<html` -> text/html; `<svg` or XML containing `<svg` in first 1024
bytes -> image/svg+xml; `<?xml` -> application/xml. SVG/HTML/XML checks are
case-insensitive and must not misclassify binary magic that comes earlier.
Extension fallback table (at least 70 common extensions): jpg/jpeg/jpe, png,
gif, webp, svg/svgz, ico, bmp, tif/tiff, avif, heic/heif, pdf, txt/text/log,
md, csv, tsv, html/htm, css, js/mjs, json, xml, yaml/yml, toml, wasm, zip,
gz/gzip, tar, 7z, rar, bz2, xz, mp3, wav, ogg/oga, opus, flac, m4a, mp4/m4v,
mov, webm, mkv, avi, mpeg/mpg, doc/docx, xls/xlsx, ppt/pptx, odt/ods/odp,
ics, vcf, eml, rtf, epub, sql, sh. Unknown extension -> octet-stream.
Tests: magic prefix for every magic family, extension lookup/case-insensitivity,
bytes beat name (PNG bytes named `x.txt`), OOXML names, SVG/XML/HTML text,
empty/tiny input, `media_type()`.

### W2-D · `secure-headers` (ports secure_headers; axum feature)

```rust
#[derive(Clone, Debug)]
pub struct SecureHeaders;
impl Default for SecureHeaders { /* secure defaults */ }
impl SecureHeaders {
    pub fn new() -> SecureHeaders;
    pub fn csp(self, csp: Csp) -> SecureHeaders;
    pub fn csp_report_only(self, csp: Csp) -> SecureHeaders;
    pub fn hsts(self, hsts: Hsts) -> SecureHeaders;
    pub fn x_frame_options(self, value: FrameOptions) -> SecureHeaders;
    pub fn x_content_type_options(self, enabled: bool) -> SecureHeaders;
    pub fn referrer_policy(self, value: ReferrerPolicy) -> SecureHeaders;
    pub fn permissions_policy(self, value: PermissionsPolicy) -> SecureHeaders;
    pub fn cross_origin_opener_policy(self, value: CrossOriginPolicy) -> SecureHeaders;
    pub fn cross_origin_resource_policy(self, value: CrossOriginResourcePolicy) -> SecureHeaders;
    pub fn headers(&self) -> http::HeaderMap;               // all except HSTS
    pub fn hsts_header(&self) -> Option<http::HeaderValue>; // configured HSTS
    pub fn headers_for(&self, secure_request: bool) -> http::HeaderMap; // adds HSTS when secure
}
pub struct Hsts { pub max_age: u64, pub include_subdomains: bool, pub preload: bool }
impl Hsts { pub fn new(max_age: u64) -> Hsts; pub fn one_year() -> Hsts; pub fn include_subdomains(self) -> Hsts; pub fn preload(self) -> Hsts; }
pub enum FrameOptions { Deny, SameOrigin }
pub enum ReferrerPolicy { NoReferrer, NoReferrerWhenDowngrade, Origin, StrictOrigin, OriginWhenCrossOrigin, StrictOriginWhenCrossOrigin, SameOrigin, UnsafeUrl }
pub enum CrossOriginPolicy { UnsafeNone, SameOrigin, SameOriginAllowPopups }
pub enum CrossOriginResourcePolicy { SameSite, SameOrigin, CrossOrigin }
pub struct PermissionsPolicy; // builder: new(), feature(name: &str, allow: &[&str]) -> Self
pub struct Csp;
impl Csp {
    pub fn new() -> Csp;
    pub fn default_src(self, sources: &[&str]) -> Csp;
    // same for script_src, style_src, img_src, connect_src, font_src, object_src,
    // frame_src, frame_ancestors, base_uri, form_action, media_src, worker_src, manifest_src
    pub fn upgrade_insecure_requests(self) -> Csp;
    pub fn report_uri(self, uri: &str) -> Csp;
    pub fn report_to(self, group: &str) -> Csp;
    pub fn directive(self, name: &str, sources: &[&str]) -> Csp; // empty sources => bare directive
    pub fn to_header_value(&self) -> String; // "; "-joined directives
}
```

- Secure defaults (`SecureHeaders::new()`): CSP `default-src 'self'; object-src
  'none'; base-uri 'self'; frame-ancestors 'self'`; `x-content-type-options:
  nosniff`; `x-frame-options: SAMEORIGIN`; `referrer-policy:
  strict-origin-when-cross-origin`. No HSTS, no permissions policy, no COOP/CORP
  unless configured. (Defaults are deliberately stricter than the gem's legacy
  defaults; say so in README.)
- HSTS value: `max-age=<n>` plus `; includeSubDomains` and `; preload`.
  `headers_for(true)` includes the HSTS header when configured; `headers_for(false)`
  omits it. `headers()` never includes HSTS.
- CSP rendering: `default-src 'self'; object-src 'none'; base-uri 'self'` —
  directives joined by `; `. Values cannot contain CR/LF (strip them or reject;
  must not allow header injection through `directive`/`report_uri`).
  `upgrade-insecure-requests` renders bare; `report-uri <uri>`; `report-to <group>`.
- PermissionsPolicy rendering: `camera=(), geolocation=(self "https://example.com")`
  for feature("camera", &[]) and feature("geolocation", &["self", "\"https://example.com\""]);
  join with `, `. Values are emitted as given (empty list -> `()`).
- Axum feature (`#[cfg(feature = "axum")]`):
  `pub async fn middleware(State(policy): State<SecureHeaders>, req: Request, next: Next) -> Response`
  documented for use with `axum::middleware::from_fn_with_state(policy, secure_headers::middleware)`;
  it calls `next.run(req)`, then inserts policy headers for the response, treating
  the request as secure when the URI scheme is `https` or `x-forwarded-proto`
  equals `https` (case-insensitive, first comma-separated value).
- Tests: default header set exact values, every toggle, CSP builder each
  directive + bare directives + custom `directive`, CR/LF injection stripped,
  permissions policy rendering, HSTS variants, `headers_for` secure flag,
  axum middleware with plain http (no HSTS) and https URI / x-forwarded-proto
  (HSTS present), custom policy overrides defaults.

### W2-E · `turbo-rails` (ports turbo-rails server helpers; axum feature)

```rust
pub mod turbo_stream {
    pub fn append(target: &str, content: &str) -> String;
    pub fn prepend(target: &str, content: &str) -> String;
    pub fn replace(target: &str, content: &str) -> String;
    pub fn update(target: &str, content: &str) -> String;
    pub fn remove(target: &str) -> String;
    pub fn before(target: &str, content: &str) -> String;
    pub fn after(target: &str, content: &str) -> String;
    pub fn morph(target: &str, content: &str) -> String;
    pub fn refresh() -> String;
    // *_targets variants for append/prepend/replace/update/before/after/morph take a CSS selector
    pub fn append_targets(selector: &str, content: &str) -> String; // targets="..."
    // ... same for prepend_targets, replace_targets, update_targets, before_targets, after_targets, morph_targets
}
#[derive(Default, Clone, Debug)]
pub struct TurboStream;
impl TurboStream {
    pub fn new() -> TurboStream;
    // .append(target, content), .prepend, .replace, .update, .before, .after, .morph -> Self
    // .remove(target), .refresh() -> Self
    // .append_targets(selector, content), .prepend_targets, .replace_targets, .update_targets, .before_targets, .after_targets, .morph_targets -> Self
    pub fn render(&self) -> String; // multiple streams joined with "\n"
}
pub mod turbo_frame {
    pub fn frame(id: &str, content: &str) -> String;       // <turbo-frame id="..">content</turbo-frame>
    pub fn frame_with_src(id: &str, src: &str) -> String;  // <turbo-frame id=".." src=".."></turbo-frame>
}
pub struct TurboRequest { pub frame: Option<String>, pub stream: bool }
pub fn detect(headers: &http::HeaderMap) -> TurboRequest;
pub const STREAM_CONTENT_TYPE: &str = "text/vnd.turbo-stream.html; charset=utf-8";
```

- Stream element: `<turbo-stream action="append" target="posts"><template>...content...</template></turbo-stream>`;
  `remove` has an empty `<template></template>`; `refresh` is
  `<turbo-stream action="refresh"></turbo-stream>` (no target/template).
  Target/targets attribute values are HTML-escaped (`&`, `"`, `<`, `>`);
  `content` is raw HTML and never escaped. Attribute `target` for target
  functions, `targets` for selector functions.
- `detect`: frame = `Turbo-Frame` header value when present and non-empty;
  stream = any `Accept` header value contains `text/vnd.turbo-stream.html`
  case-insensitively (parameters allowed). Header lookups are case-insensitive
  via `HeaderMap`.
- Axum feature (`#[cfg(feature = "axum")]`):
  `pub fn stream_response(body: impl Into<String>) -> axum::response::Response`
  (200, `content-type: STREAM_CONTENT_TYPE`);
  `pub fn frame_response(body: impl Into<String>) -> Response` (200,
  `content-type: text/html; charset=utf-8`);
  `pub fn redirect_to(location: &str) -> Response` (303 See Other + `location`).
- Tests: exact strings for all 8 actions + refresh + targets forms,
  attribute escaping, multiple streams joined by newline, builder order,
  frame tags with escaped id/src, detect cases (accept with q params,
  multiple accept headers, uppercase, Turbo-Frame empty/missing), axum
  response status/content-type/body/location via Router + oneshot.

### W2-F · `pagy` (ports pagy; axum feature)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overflow { Error, LastPage, EmptyPage } // Default: Error
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PagyError { PerZero, PageOutOfRange { page: u32, last: u32 } } // thiserror
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeriesItem { Page(u32), Gap }
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PagyMeta {
    pub count: u64, pub page: u32, pub per: u32, pub last: u32,
    pub offset: u64, pub from: u64, pub to: u64,
    pub prev: Option<u32>, pub next: Option<u32>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pagy; // private fields
impl Pagy {
    pub fn new(count: u64, page: u32, per: u32) -> Result<Pagy, PagyError>;
    pub fn with_overflow(count: u64, page: u32, per: u32, overflow: Overflow) -> Result<Pagy, PagyError>;
    pub fn count(&self) -> u64; pub fn page(&self) -> u32; pub fn per(&self) -> u32;
    pub fn last(&self) -> u32; // max(1, ceil(count / per)); 1 when count == 0
    pub fn offset(&self) -> u64; // (page - 1) * per
    pub fn from(&self) -> u64;   // 0 when count == 0, else offset + 1
    pub fn to(&self) -> u64;     // min(offset + per, count), 0 when count == 0
    pub fn prev_page(&self) -> Option<u32>;
    pub fn next_page(&self) -> Option<u32>;
    pub fn empty(&self) -> bool; // count == 0
    pub fn series(&self) -> Vec<SeriesItem>;
    pub fn metadata(&self) -> PagyMeta;
    pub fn link_header(&self, base_url: &str) -> Option<String>;
}
```

- `new`: per == 0 -> `PerZero`; page 0 is treated as 1; page > last ->
  `PageOutOfRange`. `with_overflow`: Error -> Err; LastPage -> clamps page to
  last; EmptyPage -> returns a pagy with count 0, page 1, per unchanged (empty
  result) when page > last (when count==0, an out-of-range page also yields the
  empty pagy under LastPage/EmptyPage; under Error, count==0 has last==1 so
  page 1 is Ok and page>1 errors).
- `series`: pages = `{1, last}` ∪ `[page.saturating_sub(2) ..= min(last, page+2)]`,
  sorted; consecutive pages become `Page(n)`, skipped runs become one `Gap`.
  Examples: last=10,page=5 -> [1,Gap,3,4,5,6,7,Gap,10]; last=10,page=1 ->
  [1,2,3,Gap,10]; last=5,page=4 -> [1,2,3,4,5]; last=1 -> [1].
- `metadata`: exact fields above; JSON keys as named (`"prev":null` when none).
- `link_header(base_url)`: None when last <= 1. Otherwise RFC 8288 links in
  order first, prev (if any), next (if any), last: `<url>; rel="first"`,
  comma-space separated. `url` = base_url with the `page` query parameter set
  to N, preserving other query parameters (replace existing `page`, else
  append with `?` or `&`); strip any `#fragment`. Implement with
  `form_urlencoded`.
- Axum feature (`#[cfg(feature = "axum")]`): `pub struct PageQuery { /* private */ }`
  implementing `FromRequestParts<S>` with `Rejection = Infallible` (never
  rejects), parsing the request query string: `page` (default 1; non-numeric
  or < 1 -> 1), `per` (Option<u32>; non-numeric or 0 -> None). Methods:
  `page(&self) -> u32`, `per(&self) -> Option<u32>`,
  `into_pagy(&self, count: u64, default_per: u32) -> Result<Pagy, PagyError>`
  (per = self.per.unwrap_or(default_per), page = self.page).
- Tests: math for several counts/pages, zero count, page 0, out-of-range
  errors, overflow clamps/empty, every method, series examples + gaps,
  metadata JSON, link_header (no query, existing query, existing page replaced,
  fragment stripped, single page -> None), axum extractor via Router + oneshot
  (query, missing, invalid, into_pagy).

## Wave 3

### W3-A · `state-machine` + `interactor` (ports aasm and interactor)

`state-machine`:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionRecord { pub event: String, pub from: String, pub to: String }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateMachineError {
    Builder(String), UnknownEvent(String),
    InvalidTransition { event: String, state: String },
    GuardFailed { event: String, state: String },
}
pub struct StateMachine<C = ()>; // Clone not required
pub struct StateMachineBuilder<C = ()>;
impl<C> StateMachine<C> {
    pub fn builder(initial: &str) -> StateMachineBuilder<C>;
    pub fn initial_state(&self) -> &str;
    pub fn states(&self) -> &[String];
    pub fn events(&self) -> Vec<&str>; // insertion order
}
impl<C> StateMachineBuilder<C> {
    pub fn state(self, name: &str) -> Self;
    pub fn event(self, name: &str, from: &[&str], to: &str) -> Self; // unconditional; repeat to add more transitions
    pub fn guarded_event<F>(self, name: &str, from: &str, to: &str, guard: F) -> Self
        where F: Fn(&C) -> bool + Send + Sync + 'static;
    pub fn before<F>(self, event: &str, f: F) -> Self where F: Fn(&C, &TransitionRecord) + Send + Sync + 'static;
    pub fn after<F>(self, event: &str, f: F) -> Self where F: Fn(&C, &TransitionRecord) + Send + Sync + 'static;
    pub fn before_all<F>(self, f: F) -> Self where F: Fn(&C, &TransitionRecord) + Send + Sync + 'static;
    pub fn after_all<F>(self, f: F) -> Self where F: Fn(&C, &TransitionRecord) + Send + Sync + 'static;
    pub fn on_enter<F>(self, state: &str, f: F) -> Self where F: Fn(&C, &TransitionRecord) + Send + Sync + 'static;
    pub fn on_exit<F>(self, state: &str, f: F) -> Self where F: Fn(&C, &TransitionRecord) + Send + Sync + 'static;
    pub fn build(self) -> Result<StateMachine<C>, StateMachineError>;
}
pub struct Instance<'a, C>;
impl<'a, C> Instance<'a, C> {
    pub fn state(&self) -> &str;
    pub fn may(&self, event: &str, ctx: &C) -> bool;
    pub fn available_events(&self, ctx: &C) -> Vec<&str>;
    pub fn fire(&mut self, event: &str, ctx: &C) -> Result<&TransitionRecord, StateMachineError>;
    pub fn history(&self) -> &[TransitionRecord];
}
// StateMachine::instance(&self) -> Instance<'_, C>
```

- `builder(initial)` registers the initial state. `build()` validates: every
  transition's `from` and `to` is a declared state (the initial state counts);
  every callback's event/state exists; event names non-empty; duplicate event
  names are allowed (they add transitions). Unknown reference ->
  `StateMachineError::Builder(message)`.
- `may(event, ctx)`: true iff the event exists and at least one transition from
  the current state has no guard or its guard returns true. `fire` picks the
  first enabled transition in declaration order. Errors: unknown event ->
  `UnknownEvent`; event exists but no transition from current state ->
  `InvalidTransition`; transitions exist from current state but all guards
  return false -> `GuardFailed`.
- `fire` callback order: `before_all`, `before(event)`, `on_exit(from)`,
  change state, `on_enter(to)`, `after(event)`, `after_all`. Every callback
  receives the same `TransitionRecord { event, from, to }` and `&C`. Record is
  pushed to history after callbacks; `fire` returns a reference to the pushed
  record. Denied events change nothing and add no history.
- Tests: full lifecycle with a callback-order log (context holds
  `Mutex<Vec<String>>`), guards allow/deny, `may` vs `fire`, first enabled
  transition wins, invalid transition / guard failed / unknown event, available
  events, history, independent instances, build validation errors, all
  callback kinds, state/events accessors.

`interactor`:

```rust
#[derive(Debug, Clone)]
pub struct Context; // private fields
impl Context {
    pub fn new() -> Context;
    pub fn set(&mut self, key: &str, value: impl Into<serde_json::Value>);
    pub fn get(&self, key: &str) -> Option<&serde_json::Value>;
    pub fn get_str(&self, key: &str) -> Option<&str>;
    pub fn get_i64(&self, key: &str) -> Option<i64>;
    pub fn get_bool(&self, key: &str) -> Option<bool>;
    pub fn remove(&mut self, key: &str) -> Option<serde_json::Value>;
    pub fn contains(&self, key: &str) -> bool;
    pub fn fail(&mut self, key: &str, message: impl Into<String>) -> Error; // records failure, returns Error to return
    pub fn failure(&self) -> Option<&Error>;
    pub fn is_failure(&self) -> bool;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error { /* private key: Option<String>, message: String */ }
impl Error {
    pub fn new(message: impl Into<String>) -> Error;
    pub fn with_key(key: &str, message: impl Into<String>) -> Error;
    pub fn key(&self) -> Option<&str>;
    pub fn message(&self) -> &str;
}
// Error implements Display + std::error::Error (thiserror)
pub trait Interactor {
    fn call(&self, ctx: &mut Context) -> Result<(), Error>;
    fn rollback(&self, _ctx: &mut Context) {} // default no-op
}
pub struct Organizer; // new(interactors: Vec<Box<dyn Interactor>>)
impl Organizer {
    pub fn new(interactors: Vec<Box<dyn Interactor>>) -> Organizer;
    pub fn call(&self, ctx: &mut Context) -> Result<(), Error>;
    pub fn len(&self) -> usize;
}
```

- `Organizer::call` runs interactors in order; on the first error at index i it
  calls `rollback(ctx)` on indices i-1 down to 0 (reverse), never on the
  failing one or later ones. The original error is returned; if it was not
  already recorded on the context (e.g. returned from `Error::new`), record it
  as the context failure. On success `ctx.failure()` is None (Context starts
  fresh; Organizer does not clear a prior failure? define: Organizer clears any
  previous failure at the start of `call`). Rollback return values are ignored;
  rollbacks share the same context.
- Tests: context set/get/get_str/get_i64/get_bool/remove/contains, `fail` sets
  context failure and returns matching Error, Display, organizer order on
  success, short-circuit on failure, rollback reverse order and set of rolled
  back interactors (log in context via interior mutability or JSON array),
  rollback sees shared context, error key/message preserved, len.

### W3-B · `blueprinter` (ports blueprinter)

```rust
#[derive(Clone)]
pub struct Blueprint<T>; // holds Arc'd field closures
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlueprintError { UnknownView(String), UnknownField(String) }
pub struct ViewConfig; // include(&[&str]) -> Self, exclude(&[&str]) -> Self
impl<T> Blueprint<T> {
    pub fn new() -> Blueprint<T>;
    pub fn field<F>(self, name: &str, extractor: F) -> Blueprint<T> where F: Fn(&T) -> serde_json::Value + Send + Sync + 'static;
    pub fn identifier<F>(self, name: &str, extractor: F) -> Blueprint<T> where F: Fn(&T) -> serde_json::Value + Send + Sync + 'static;
    pub fn view(self, name: &str, configure: impl FnOnce(ViewConfig) -> ViewConfig) -> Blueprint<T>;
    pub fn has_one<U, F>(self, name: &str, extractor: F, blueprint: Blueprint<U>) -> Blueprint<T>
        where F: Fn(&T) -> Option<U> + Send + Sync + 'static;
    pub fn has_many<U, F>(self, name: &str, extractor: F, blueprint: Blueprint<U>) -> Blueprint<T>
        where F: Fn(&T) -> Vec<U> + Send + Sync + 'static;
    pub fn render(&self, record: &T) -> serde_json::Value; // base: identifier + fields + associations, no root
    pub fn render_view(&self, record: &T, view: &str) -> Result<serde_json::Value, BlueprintError>;
    pub fn render_with_root(&self, record: &T, root: &str) -> serde_json::Value; // {"<root>": {...}}
    pub fn render_view_with_root(&self, record: &T, view: &str, root: &str) -> Result<serde_json::Value, BlueprintError>;
    pub fn render_many(&self, records: &[T]) -> Vec<serde_json::Value>;
    pub fn render_many_view(&self, records: &[T], view: &str) -> Result<Vec<serde_json::Value>, BlueprintError>;
    pub fn render_many_with_root(&self, records: &[T], root: &str) -> serde_json::Value; // {"<root>": [...]}
}
```

- `Default` for `Blueprint<T>` returns `new()`. Duplicate field/identifier names:
  last declaration replaces the earlier one. Identifier is always rendered and
  cannot be excluded by views (including it in exclude is ignored).
- View semantics: base = identifier + all fields + all associations. A view has
  optional `include` list and `exclude` list (built with `ViewConfig::default()`
  then `.include(&[...])` / `.exclude(&[...])`; both may be used). If `include`
  is non-empty, result keeps identifier + only the listed field/association
  names; then `exclude` removes listed names. Include/exclude names that are
  not declared fields/associations -> `BlueprintError::UnknownField(name)`
  (identifier name is valid). Unknown view -> `BlueprintError::UnknownView`.
- Association rendering: `has_one` renders `null` when extractor returns None
  else the child blueprint's base object; `has_many` renders an array in order.
  Nested blueprints use their base view (no view propagation). `render_many_*
  with a view validates the view even for an empty slice (so unknown views
  still error).
- Tests: base render, identifier always present, view include-only, view
  exclude, view include+exclude, exclude association, unknown view/field
  errors (also on empty render_many_view), has_one Some/None, has_many order and
  empty, nested blueprints, roots single/many, render_many, duplicate field
  last-wins, clone and reuse.

### W3-C · `ransack` (ports ransack parsing + in-memory filtering)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Predicate {
    Eq, NotEq, Cont, NotCont, ICont, NotICont, Start, NotStart, End, NotEnd,
    Gt, Gteq, Lt, Lteq, In, NotIn, Null, NotNull, Present, Blank, True, False,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection { Asc, Desc }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sort { pub field: String, pub direction: SortDirection }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Condition { pub fields: Vec<String>, pub predicate: Predicate, pub value: String }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RansackError { UnknownPredicate(String), InvalidQuery(String) }
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ransack;
impl Ransack {
    pub fn new() -> Ransack;
    pub fn parse(query: &str) -> Result<Ransack, RansackError>;
    pub fn condition(self, field: &str, predicate: Predicate, value: &str) -> Ransack;
    pub fn or_condition(self, fields: &[&str], predicate: Predicate, value: &str) -> Ransack;
    pub fn sort(self, field: &str, direction: SortDirection) -> Ransack;
    pub fn conditions(&self) -> &[Condition];
    pub fn sorts(&self) -> &[Sort];
    pub fn apply<'a>(&self, records: &'a [serde_json::Value]) -> Vec<&'a serde_json::Value>;
    pub fn apply_owned(&self, records: &[serde_json::Value]) -> Vec<serde_json::Value>;
}
```

Parsing `q[...]` params from a query string with `form_urlencoded::parse`
(ignore all other params; URL-encoded brackets arrive decoded):

- `q[s]=name asc,age desc` -> sorts in order; direction optional (default asc),
  invalid direction -> `InvalidQuery`. Multiple `q[s]` entries append.
- `q[<field>_<predicate>]=value`: predicate is the longest matching suffix
  from the `Predicate` list (snake_case names as in the enum: `eq`, `not_eq`,
  `cont`, `not_cont`, `i_cont`, `not_i_cont`, `start`, `not_start`, `end`,
  `not_end`, `gt`, `gteq`, `lt`, `lteq`, `in`, `not_in`, `null`, `not_null`,
  `present`, `blank`, `true`, `false`); the part before it is the field (may
  contain underscores). Unknown suffix -> `UnknownPredicate`. Missing field or
  empty field name -> `InvalidQuery`.
- Field part may contain `_or_` (`q[title_or_body_cont]=x`) -> one condition
  with `fields = ["title", "body"]` (OR). `_or_` with empty segment is
  `InvalidQuery`.
- Array params: `q[id_in][]=1&q[id_in][]=2` (key ends with `[]`) collects
  repeated values; repeated `q[...]` values for any predicate are joined with
  commas. For `In`/`NotIn`, the value string is split on commas and trimmed.
  `null`/`not_null`/`present`/`blank`/`true`/`false` ignore the value string.
- Evaluation (document this table in the crate docs): a missing field behaves
  like JSON null. Matching a field name traverses dotted paths (`author.name`)
  into nested objects; if an intermediate is not an object, treat as missing.
  - `Eq`: present non-null value equals target (string exact; number numeric
    coercion so `"42"` equals 42; bool equals `"true"`/`"false"` case-insens);
    null/missing never match. `NotEq`: present non-null and not equal; null or
    missing -> false.
  - `Cont`/`NotCont`: string field contains target (exact case).
    `ICont`/`NotICont`: ASCII case-insensitive contains. Non-string fields ->
    false; null/missing -> false (including the Not* forms).
  - `Start`/`NotStart`, `End`/`NotEnd`: string prefix/suffix (case-sensitive);
    non-string/null/missing -> false.
  - `Gt`/`Gteq`/`Lt`/`Lteq`: field non-null; both numbers (after numeric
    coercion) compare numerically; else both strings compare lexicographically;
    else both bools (`false < true`); otherwise false.
  - `In`/`NotIn`: field equals any comma-separated trimmed target (Eq
    semantics); `NotIn` requires present non-null value and no match.
  - `Null`: missing or JSON null. `NotNull`: present and not null.
    `Present`: not null/missing and not an empty/whitespace-only string.
    `Blank`: null, missing, or whitespace-only string.
    `True`: JSON true or string `"true"` (case-insensitive). `False`: JSON
    false or string `"false"`.
  - A condition with multiple fields is true if ANY field matches. Conditions
    are combined with AND. Filter first, then sort stably by each sort key in
    order. Value ordering for sorting: null/missing < bool < number < string <
    other; natural order within a type; `Desc` reverses the comparison
    (missing sorts last under Desc). No sorts -> original order.
- Tests: parse/eval each predicate positive + negative, null/missing cases, OR
  groups, AND of multiple conditions, `in` via repeated `[]` and comma forms,
  sorting single/multi/desc/missing, numeric coercion, i_cont, true/false,
  present/blank, dotted paths, non-q params ignored, parse errors for unknown
  predicate / empty field / bad sort direction, apply and apply_owned.

### W3-D · `lockbox` (ports lockbox)

```rust
#[derive(Clone)]
pub struct Lockbox; // Debug must redact the key
pub enum LockboxError { InvalidKey, InvalidFormat, DecryptionFailed, Random }
impl Lockbox {
    pub fn generate() -> Result<Lockbox, LockboxError>;
    pub fn from_key(key: [u8; 32]) -> Lockbox;
    pub fn from_base64(encoded: &str) -> Result<Lockbox, LockboxError>;
    pub fn key_base64(&self) -> String;
    pub fn key_bytes(&self) -> &[u8; 32];
    pub fn encrypt(&self, plaintext: &str) -> Result<String, LockboxError>;
    pub fn decrypt(&self, ciphertext: &str) -> Result<String, LockboxError>;
    pub fn encrypt_with_context(&self, plaintext: &str, context: &str) -> Result<String, LockboxError>;
    pub fn decrypt_with_context(&self, ciphertext: &str, context: &str) -> Result<String, LockboxError>;
    pub fn blind_index(&self, value: &str) -> String;
    pub fn blind_index_normalized(&self, value: &str) -> String; // trim + lowercase first
}
```

- Encryption: AES-256-GCM with a fresh random 12-byte nonce from `getrandom`;
  key is the 32-byte master key; context (if non-empty) is authenticated as
  AAD (use `aead::Payload`). Stored format: `"v1:" + standard base64(nonce ||
  ciphertext+tag)` (standard alphabet, with padding). `encrypt("")` returns
  `Ok("")` and `decrypt("")` returns `Ok("")` (blank passthrough, as the gem's
  attribute helper does); non-empty ciphertext without `v1:` -> `InvalidFormat`;
  bad base64/too short -> `InvalidFormat`; wrong key, wrong context or tampered
  bytes -> `DecryptionFailed`. `encrypt` = `encrypt_with_context(_, "")`.
- Key handling: `from_base64` decodes standard base64 and requires exactly 32
  bytes (`InvalidKey` otherwise); `key_base64` encodes with padding.
- Blind indexes: derived key = HMAC-SHA256(key = master key, message =
  `b"lockbox blind index v1"`); index = HMAC-SHA256(key = derived key, message
  = value bytes) as 64 lowercase hex chars. `blind_index` hashes the exact
  value; `blind_index_normalized` hashes `value.trim().to_lowercase()`. Both
  are deterministic for the same key, differ across keys, and never contain
  the plaintext. Document why derivation exists (rotation/domain separation).
- `Debug` for `Lockbox` must not print the key (e.g. `Lockbox { .. }`).
- Tests: generated keys differ, export/import base64 roundtrip and decrypt
  across instances, roundtrip ASCII/unicode/long text, empty passthrough,
  tamper/wrong key/wrong context/truncated/garbage all fail appropriately,
  invalid key base64/length, blind index determinism, hex shape, normalized
  case/trim equivalence, raw case sensitivity, key separation, Debug redaction.

### W3-E · `icalendar` + `vcard` (ports icalendar and vcard)

`icalendar`:

```rust
pub enum DateTimeSpec { Utc(DateTime<Utc>), Floating(NaiveDateTime), Date(NaiveDate), Zoned { local: NaiveDateTime, tzid: String } }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Property { pub name: String, pub params: Vec<(String, String)>, pub value: String }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trigger { Relative(String), Absolute(DateTimeSpec) }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alarm { pub action: String, pub trigger: Trigger, pub description: Option<String>, pub summary: Option<String> }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub uid: Option<String>, pub summary: Option<String>, pub description: Option<String>,
    pub location: Option<String>, pub start: DateTimeSpec, pub end: Option<DateTimeSpec>,
    pub duration: Option<String>, pub dtstamp: Option<DateTime<Utc>>, pub created: Option<DateTime<Utc>>,
    pub last_modified: Option<DateTime<Utc>>, pub sequence: Option<u32>, pub status: Option<String>,
    pub categories: Vec<String>, pub url: Option<String>, pub rrule: Option<String>,
    pub exdates: Vec<DateTimeSpec>, pub alarms: Vec<Alarm>, pub custom: Vec<Property>,
}
impl Event { pub fn new(summary: impl Into<String>, start: DateTimeSpec) -> Event; }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Todo {
    pub uid: Option<String>, pub summary: Option<String>, pub description: Option<String>,
    pub due: Option<DateTimeSpec>, pub start: Option<DateTimeSpec>, pub status: Option<String>,
    pub percent_complete: Option<u8>, pub completed: Option<DateTime<Utc>>, pub priority: Option<u8>,
    pub rrule: Option<String>, pub custom: Vec<Property>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Calendar {
    pub prodid: String, pub version: String, pub calscale: Option<String>, pub method: Option<String>,
    pub events: Vec<Event>, pub todos: Vec<Todo>, pub custom: Vec<Property>,
}
impl Calendar {
    pub fn new() -> Calendar; // prodid "-//rails-ports//icalendar 0.1//EN", version "2.0"
    pub fn parse(input: &str) -> Result<Calendar, IcalError>;
    pub fn to_ical(&self) -> String;
    pub fn add_event(&mut self, event: Event);
    pub fn add_todo(&mut self, todo: Todo);
}
pub enum IcalError { MissingCalendar, MalformedLine(String), InvalidDateTime(String), MissingStart, MismatchedEnd(String), /* + others as needed */ }
```

- Parsing: accept CRLF or LF; unfold continuation lines beginning with one
  space or tab; parse `NAME;PARAM=VAL;PARAM="quoted":value` (params
  case-insensitive keys, quoted values may contain `:;,`); property/component
  names case-insensitive -> uppercase. Handle VCALENDAR, VEVENT, VTODO, VALARM
  (nested in VEVENT/VTODO); skip VTIMEZONE and unknown components including
  nested lines up to their matching END. Unknown properties inside events/todos
  are preserved in `custom` (name, params, raw value). Text values unescape
  `\n`/`\N` -> newline, `\,` -> `,`, `\;` -> `;`, `\\` -> `\`.
- Date-time forms: `YYYYMMDDTHHMMSSZ` -> Utc; `YYYYMMDDTHHMMSS` -> Floating;
  `YYYYMMDD` or `VALUE=DATE` -> Date; with `TZID=...` param -> Zoned (strip
  surrounding quotes from tzid). DTSTART is required on VEVENT ->
  `MissingStart`. Multiple values for EXDATE (comma separated) and categories.
  Missing BEGIN:VCALENDAR -> `MissingCalendar`; mismatched END -> "
  `MismatchedEnd`; malformed line/bad date -> respective errors.
- Serialization: CRLF line endings; lines folded at 75 octets (first line up
  to 75 bytes, continuation lines ` ` + up to 74 bytes; never split inside a
  UTF-8 character); text escaping for summary/description/location/categories
  (`\\`, `\;`, `\,`, newline -> `\n`); emit UID/DTSTAMP when set; events, then
  todos, then custom calendar properties inside BEGIN:VCALENDAR/END:VCALENDAR;
  alarms nested in their event/todo as BEGIN:VALARM ... END:VALARM with
  `ACTION`, `TRIGGER` (relative raw string or absolute datetime), optional
  DESCRIPTION/SUMMARY. Zoned datetimes emit `;TZID=...` param.
- Tests: parse a multi-event calendar with alarm, todo, rrule, exdates,
  categories, custom props, VTIMEZONE skipped; folded + LF-only input; quoted
  params; all datetime kinds; text unescape/escape; serialize roundtrip
  (parse(to_ical()) == original); folding with multibyte text and line length
  <= 75 octets; CRLF endings; error cases (missing calendar, missing DTSTART,
  mismatched END, malformed line, bad date); empty calendar roundtrip.

`vcard`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VCardVersion { V3_0, V4_0 }
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TypedValue { pub value: String, pub types: Vec<String> }
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Name { pub family: String, pub given: String, pub additional: Vec<String>, pub prefixes: Vec<String>, pub suffixes: Vec<String> }
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Address { pub pobox: String, pub extended: String, pub street: String, pub locality: String, pub region: String, pub postal_code: String, pub country: String, pub types: Vec<String> }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Property { pub name: String, pub params: Vec<(String, String)>, pub value: String }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VCard {
    pub version: VCardVersion, pub formatted_name: String, pub name: Option<Name>, pub org: Option<String>,
    pub title: Option<String>, pub emails: Vec<TypedValue>, pub phones: Vec<TypedValue>, pub addresses: Vec<Address>,
    pub urls: Vec<String>, pub birthday: Option<String>, pub note: Option<String>, pub uid: Option<String>,
    pub rev: Option<String>, pub custom: Vec<Property>,
}
impl VCard {
    pub fn new(formatted_name: impl Into<String>) -> VCard; // V4_0
    pub fn parse(input: &str) -> Result<VCard, VCardError>;
    pub fn to_vcard(&self) -> String;
}
pub enum VCardError { MissingBegin, MissingEnd, MissingVersion, UnsupportedVersion(String), MissingFormattedName, MalformedLine(String) }
```

- Parsing: accept CRLF or LF, unfold lines starting with space/tab; split
  property `NAME;PARAMS:value`; property/param names case-insensitive; strip a
  leading group (`item1.EMAIL:` -> EMAIL); support vCard 3.0 bare type params
  (`TEL;CELL:`) and `TYPE=WORK,VOICE` / multiple TYPE params (uppercase types).
  Unescape `\n`/`\N`, `\,`, `\;`, `\\`. Structured N (5 components) and ADR
  (7 components) split on unescaped `;`. VERSION must be 3.0 or 4.0; FN
  required. Unknown properties -> `custom`. Missing END/BEGIN/VERSION/FN ->
  their errors.
- Serialization: CRLF, fold at 75 octets (continuation CRLF + space; safe on
  UTF-8 boundaries), escape text values; order: BEGIN:VCARD, VERSION, FN, N,
  ORG, TITLE, TEL(s), EMAIL(s), ADR(s), URL(s), BDAY, NOTE, UID, REV, custom,
  END:VCARD. TEL/EMAIL render `;TYPE=WORK,VOICE` (v4.0) or `;TYPE=CELL` etc.
  in uppercase; ADR renders 7 components + `;TYPE=...`. N components joined by
  `;` with empty components for missing prefixes/suffixes in order
  family;given;additional;prefix;suffix.
- Tests: full vCard 4.0 parse (FN, N, ORG, TITLE, multiple TEL/EMAIL, ADR, URL,
  BDAY, NOTE, UID, REV, custom), vCard 3.0 with bare params, folded lines,
  escaped values and escaped semicolons in N/ADR, roundtrip parse(to_vcard()),
  folding long unicode line, errors (missing FN/VERSION/BEGIN/END, unsupported
  version, malformed line), multiple cards? (single only, documented limit).

### W3-F · `working-hours` + `chronic-duration` (ports working_hours and chronic_duration)

`working-hours`:

```rust
pub struct Config; // Clone + Debug + PartialEq
impl Default for Config { /* Mon-Fri 09:00-17:00, no holidays */ }
impl Config {
    pub fn new() -> Config; // same as default
    pub fn workday(self, day: chrono::Weekday, ranges: &[(&str, &str)]) -> Result<Config, WorkingHoursError>; // replaces that day's ranges; "HH:MM" or "HH:MM:SS" (allow "24:00" as end only)
    pub fn remove_workday(self, day: chrono::Weekday) -> Config;
    pub fn holiday(self, date: chrono::NaiveDate) -> Config;
    pub fn annual_holiday(self, month: u32, day: u32) -> Result<Config, WorkingHoursError>;
}
pub struct WorkingHours; // Clone + Debug
impl WorkingHours {
    pub fn new(config: Config) -> WorkingHours;
    pub fn config(&self) -> &Config;
    pub fn is_working_time(&self, at: chrono::NaiveDateTime) -> bool;
    pub fn next_working_time(&self, at: chrono::NaiveDateTime) -> Option<chrono::NaiveDateTime>;
    pub fn working_seconds_between(&self, start: chrono::NaiveDateTime, end: chrono::NaiveDateTime) -> i64; // 0 if end <= start
    pub fn working_minutes_between(&self, start: NaiveDateTime, end: NaiveDateTime) -> i64; // seconds / 60
    pub fn working_hours_between(&self, start: NaiveDateTime, end: NaiveDateTime) -> f64; // seconds / 3600.0
    pub fn add_working_seconds(&self, start: NaiveDateTime, seconds: i64) -> Option<NaiveDateTime>; // negative => subtract
    pub fn subtract_working_seconds(&self, start: NaiveDateTime, seconds: i64) -> Option<NaiveDateTime>; // negative => add
}
pub enum WorkingHoursError { InvalidTime(String), InvalidRange(String), OverlappingRanges(String), InvalidHoliday(String) }
```

- Local wall-clock `NaiveDateTime` math (no timezone/DST; documented limit). A
  day's ranges are half-open `[start, end)`; ranges sorted by start, must not
  overlap (`OverlappingRanges`), start < end; invalid "HH:MM" -> `InvalidTime`
  (hours 0..=24, minutes 0..=59; 24:00 allowed only as end). Holidays (exact
  dates and annual month/day, validated against a leap year e.g. Feb 29
  allowed) remove the whole day. If the config has no working time at all,
  arithmetic returns 0 / None.
- `is_working_time`: day is working, not holiday, and time in any range.
  `next_working_time`: returns `at` if working, otherwise the start of the
  next working range (search forward up to 400 years, return None if none).
- `working_seconds_between`: sum of overlap of `[start, end)` with working
  ranges over days; 0 when end <= start.
- `add_working_seconds(start, n)`: normalize start to `next_working_time(start)`
  (None if none); if n == 0 return normalized; positive n advances through
  working ranges; if n exhausts exactly at a range end, return that end
  instant; negative n delegates to subtract. `subtract_working_seconds(start,
  n)`: if start is outside working time, normalize to the end of the previous
  working range (or start when working; None if no earlier/any working time);
  if n == 0 return normalized; positive n moves backward through working
  ranges (exhausting exactly at a range start returns that start instant);
  negative n delegates to add.
- Tests: default config boundaries (9:00 yes, 17:00 no, weekend no), holiday,
  annual holiday, custom weekdays, multiple ranges with lunch break, working
  seconds/minutes/hours same day and partial, across weekend and holiday,
  reversed -> 0, add across lunch/weekend/holiday, add exact end boundary and
  zero normalization, chained add after boundary, subtract cases and
  normalization, config validation errors, no working days -> None/0.

`chronic-duration`:

```rust
pub enum DurationError { Empty, InvalidNumber(String), UnknownUnit(String), InvalidFormat(String) }
pub fn parse(input: &str) -> Result<f64, DurationError>; // seconds; negative allowed with leading '-'
pub fn format_short(seconds: f64) -> String;   // "1h 30m", "1d 1h 1m 1s", "0s", "-1h 30m"
pub fn format_long(seconds: f64) -> String;    // "1 hour, 30 minutes"; "0 seconds"; "-1 hour, 1 minute"
pub fn format_clock(seconds: i64) -> String;   // "1:30:00", "25:01:01", "0:00:59", "-1:30:00"
```

- Parsing grammar: optional leading `-`; terms separated by whitespace and/or
  commas; `and` allowed as a separator word; each term is `<number>` (integer
  or decimal) optionally followed by whitespace and a unit. Units
  (case-insensitive, singular/plural/abbrev): `s/sec/secs/second/seconds`,
  `m/min/mins/minute/minutes`, `h/hr/hrs/hour/hours`, `d/day/days`,
  `w/wk/wks/week/weeks`, `mo/month/months` (30 days), `y/yr/yrs/year/years`
  (365 days). Combined compact forms (`1h30m`), decimal (`1.5h` = 5400),
  repeated units sum. Colon/clock forms: `H:MM:SS` and `MM:SS` (`1:30:00` =
  5400; `1:30` = 90; `90:00` = 5400 as MM:SS? define: with two parts, first is
  minutes, second seconds; seconds may be 0..=59; with three parts hours,
  minutes 0..=59, seconds 0..=59). Negative sign applies to the whole value.
  Reject empty/whitespace, bare numbers without unit, unknown units, missing
  numbers, trailing garbage, `+`? (accept optional `+` sign too).
- Formatting: units d, h, m, s (no weeks/years in output; days include
  multiples of 24h). `format_short`: components separated by single spaces,
  zero components omitted, integer components with no decimals, seconds show
  up to 3 decimals without trailing zeros when fractional, negative prefix
  `-`, zero -> "0s". `format_long`: comma-space separated, pluralized
  ("1 hour", "2 hours", "1 minute", "31 minutes"), zero -> "0 seconds".
  `format_clock`: hours = total/3600 (can exceed 24), minutes/seconds two
  digits zero-padded; negative prefix `-`; zero -> "0:00:00".
- Tests: every unit singular/plural/abbrev, decimals, combined compact and
  spaced, `and`/commas, negative, colon forms, roundtrip parse(format_long(x))
  for several integer seconds, exact format strings, pluralization, zero,
  fractional seconds, errors.

## Wave 4

### W4-A · `cancan` (ports cancancan)

```rust
#[derive(Clone)]
pub struct Ability; // rules in Arc, cheap clone
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unauthorized { pub action: String, pub subject: String } // Display "not authorized to <action> <subject>"
impl Ability {
    pub fn new() -> Ability;
    pub fn allow(self, action: &str, subject: &str) -> Ability;
    pub fn allow_when<F>(self, action: &str, subject: &str, condition: F) -> Ability
        where F: Fn(&serde_json::Value) -> bool + Send + Sync + 'static;
    pub fn deny(self, action: &str, subject: &str) -> Ability;
    pub fn deny_when<F>(self, action: &str, subject: &str, condition: F) -> Ability
        where F: Fn(&serde_json::Value) -> bool + Send + Sync + 'static;
    pub fn can(&self, action: &str, subject: &str) -> bool; // class-level, guards ignored
    pub fn can_record(&self, action: &str, subject: &str, record: &serde_json::Value) -> bool;
    pub fn authorize(&self, action: &str, subject: &str) -> Result<(), Unauthorized>;
    pub fn authorize_record(&self, action: &str, subject: &str, record: &serde_json::Value) -> Result<(), Unauthorized>;
    pub fn accessible_by<'a>(&self, action: &str, subject: &str, records: &'a [serde_json::Value]) -> Vec<&'a serde_json::Value>;
}
```

- Rule matching: action matches when `rule.action == action` or `rule.action ==
  "manage"`; subject matches when `rule.subject == subject` or `rule.subject ==
  "all"`. Evaluation walks rules in reverse declaration order (last defined
  wins): `can_record` returns the behavior of the first matching rule whose
  condition passes (no condition = passes); `deny_when` whose condition is
  false is skipped so earlier rules can still allow. No matching rule -> false.
- `can`/`authorize` are class-level: they ignore conditions and return the
  behavior (allow/deny) of the last rule matching action+subject.
- `authorize*` returns `Err(Unauthorized { action, subject })` with the
  arguments as given; `accessible_by` keeps records where `can_record` is
  true, preserving order (in-memory filtering only; SQL scope generation is a
  documented limit).
- Tests: basic allow/deny by action and subject, wildcards (`manage`, `all`),
  last-rule-wins deny overriding an earlier allow, conditional allow,
  conditional deny false falling through to earlier allow, conditional deny
  true blocking, class-level can ignoring guards, no-rule -> false, authorize
  error fields/display, accessible_by filtering/order, clone shares rules.

### W4-B · `friendly-id` (ports friendly_id core)

Depends on the `inflector` crate (already contracted in W1-A): use
`inflector::parameterize(text, &separator)` for slug text.

```rust
#[derive(Debug, Clone)]
pub struct Slugger;
impl Slugger {
    pub fn new() -> Slugger; // separator "-", no max length, no reserved words
    pub fn separator(self, separator: &str) -> Slugger; // empty falls back to "-"
    pub fn max_length(self, max: usize) -> Slugger;
    pub fn reserved(self, words: &[&str]) -> Slugger; // adds normalized reserved slugs
    pub fn is_reserved(&self, slug: &str) -> bool;
    pub fn slugify(&self, text: &str) -> String; // normalized slug; "" for empty text
    pub fn unique(&self, text: &str, taken: &[String]) -> String;
}
impl Default for Slugger { fn default() -> Slugger { Slugger::new() } }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FriendlyIdError { UnknownRecord(u64) }
#[derive(Debug, Clone)]
pub struct SlugHistory; // new() with default Slugger; with_slugger(Slugger)
impl SlugHistory {
    pub fn new() -> SlugHistory;
    pub fn with_slugger(slugger: Slugger) -> SlugHistory;
    pub fn create(&mut self, id: u64, text: &str) -> String;
    pub fn change(&mut self, id: u64, text: &str) -> Result<String, FriendlyIdError>;
    pub fn find(&self, slug: &str) -> Option<u64>;
    pub fn current(&self, id: u64) -> Option<&str>;
    pub fn slugger(&self) -> &Slugger;
}
```

- `slugify`: parameterize via inflector with the separator, then truncate to
  `max_length` if set: prefer cutting at a separator boundary (trim trailing
  separator) but hard-cut a single long word to max chars, then trim trailing
  separators again. Returns lowercase ASCII. Empty/whitespace/punctuation-only
  text -> "". Note: `slugify` does not apply reserved words or uniqueness.
- `unique(text, taken)`: base = `slugify(text)`; if base is empty use
  `"record"`. A candidate is unavailable if it equals a reserved word or is in
  `taken` (compare case-insensitively after trimming). If base is available
  return it; else try `"{base}-2"`, `"{base}-3"`, ... (start at 2) until
  available. With `max_length`, shorten the base (by chars) so base+suffix fits
  within the limit, trimming trailing separators; if the limit is too small to
  fit the suffix, use as much of the suffix as fits (e.g. max 1 -> "2") but
  never exceed max_length (max 0 -> "").
- `SlugHistory`: `create(id, text)` generates a unique slug against all current
  and historical slugs (history is never reused) and records `id -> slug` and
  `slug -> id`; returns the slug. `change(id, text)` errors `UnknownRecord` if
  id was never created; if the desired slug equals the record's current slug,
  returns it unchanged (no `-2`); otherwise generates a new unique slug
  excluding the record's own current slug from `taken`, keeps the old slug in
  history (still mapping to the same id), updates current and history, returns
  the new slug. `find` resolves current and historical slugs; `current` returns
  the latest slug.
- Tests: slugify plain/punctuation/underscore/case/unicode (`Café Münster` ->
  `cafe-munster`), custom separator, max_length word boundary and hard cut,
  empty input, reserved words via unique (`new` -> `new-2`, custom reserved),
  collisions `-2`/`-3` skipping taken, max_length fitting suffix, history
  create duplicate -> `-2`, change keeps old slug findable and new slug
  current, change same text unchanged, a new record cannot reuse a historical
  slug, unknown record error, find/current unknown -> None, slugger accessor.

### W4-C · `mail` (ports the core of the mail gem)

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address { pub name: Option<String>, pub address: String }
// Display: "Name <addr>" when name is Some and non-empty, else "addr"
#[derive(Debug, Clone)]
pub struct Headers; // raw unfolded header values, case-insensitive lookup
impl Headers {
    pub fn get(&self, name: &str) -> Option<&str>; // trimmed value
    pub fn all(&self, name: &str) -> Vec<&str>;
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)>;
    pub fn len(&self) -> usize; pub fn is_empty(&self) -> bool;
}
#[derive(Debug, Clone)]
pub struct Part {
    pub headers: Headers, pub content_type: String, pub charset: Option<String>,
    pub content_transfer_encoding: Option<String>, pub content_disposition: Option<String>,
    pub filename: Option<String>, pub content_id: Option<String>,
    pub body: Vec<u8>, // raw body bytes of this leaf/part (before transfer decoding)
}
impl Part {
    pub fn decoded_body(&self) -> Result<Vec<u8>, MailError>; // apply Content-Transfer-Encoding
    pub fn text(&self) -> Option<String>; // decoded_body + charset -> String
}
#[derive(Debug, Clone)]
pub struct Message;
impl Message {
    pub fn parse(raw: &[u8]) -> Result<Message, MailError>;
    pub fn headers(&self) -> &Headers;
    pub fn subject(&self) -> Option<String>; // RFC 2047 decoded
    pub fn from(&self) -> Vec<&Address>; pub fn to(&self) -> Vec<&Address>;
    pub fn cc(&self) -> Vec<&Address>; pub fn bcc(&self) -> Vec<&Address>;
    pub fn reply_to(&self) -> Vec<&Address>;
    pub fn date(&self) -> Option<chrono::DateTime<chrono::Utc>>;
    pub fn message_id(&self) -> Option<&str>;
    pub fn text_body(&self) -> Option<String>; // first non-attachment text/plain leaf
    pub fn html_body(&self) -> Option<String>; // first non-attachment text/html leaf
    pub fn attachments(&self) -> Vec<&Part>; // leaves with disposition attachment or a filename
    pub fn parts(&self) -> &[Part]; // flattened leaf parts in document order
}
pub fn parse_addresses(input: &str) -> Vec<Address>;
pub fn decode_encoded_words(input: &str) -> String;
pub enum MailError { MalformedHeader(String), MalformedMessage(String), MissingBoundary, InvalidMultipart(String), InvalidBase64(String) }
```

Parsing requirements:

- Split headers/body at the first blank line (`\r\n\r\n` or `\n\n`); no blank
  line means no body. Unfold headers (CRLF/LF followed by space/tab becomes a
  space); a header line without `:` is `MalformedHeader`; trim header values.
  Bare LF and CRLF input are both accepted.
- Address lists (`From`, `To`, `Cc`, `Bcc`, `Reply-To`) parse comma-separated
  mailboxes: `addr@example.com`, `Name <addr@example.com>`, quoted display
  names with commas/escapes `"Doe, John" <j@x.com>`, and `(comment)`
  stripping; decode RFC 2047 in display names; ignore empty entries. Groups
  (`Group: a@x, b@x;`) are a documented limit (parse members best-effort or
  skip; document). Use `parse_addresses` for tests.
- RFC 2047 encoded words in `Subject`, display names, filenames: `=?charset?B?...?=`
  and `=?charset?Q?...?=` (case-insensitive charset/encoding); `_` in Q = space;
  adjacent encoded words separated only by whitespace are concatenated without
  the whitespace; decode UTF-8, US-ASCII, ISO-8859-1, Windows-1252; text
  between words is preserved.
- Date: parse RFC 2822 dates with chrono (`DateTime::parse_from_rfc2822`); on
  failure strip a trailing parenthesized comment/zone name and retry; still
  failing -> None (do not fail the message). Convert to UTC. `message_id` = raw
  Message-ID header value trimmed (angle brackets kept).
- Content-Type parsing: `type/subtype; params` with quoted parameter values
  (`charset="utf-8"`, `boundary="==abc=="`, `name="file.bin"`), lowercase
  type/subtype and param keys, backslash unescape inside quotes. Default when
  missing: `text/plain` (charset us-ascii). Content-Disposition params give
  `filename` (fall back to Content-Type `name`); decode RFC 2047 filenames.
- Multipart: recursively parse `multipart/*` using the boundary param in the
  same part; a multipart without boundary -> `MissingBoundary`; split on
  `--boundary` lines honoring CRLF/LF; closing `--boundary--` required else
  `InvalidMultipart`; preamble/epilogue ignored; nested multiparts supported;
  flatten leaf parts into `parts()` in document order. Non-multipart bodies
  produce a single leaf part carrying the top-level headers.
- Transfer decoding: `base64` (strip ASCII whitespace, standard decode; error
  -> `InvalidBase64`); `quoted-printable` (`=XX` to byte, `=\r\n`/`=\n` soft
  break removed, malformed `=` kept literally); `7bit`/`8bit`/`binary`/absent ->
  raw bytes.
- Charset decoding in `Part::text`: utf-8 (lossy), us-ascii, iso-8859-1 /
  latin1, windows-1252 (map 0x80..=0x9F per CP1252); unknown charset -> lossy
  UTF-8. `text_body`/`html_body` select the first non-attachment leaf of that
  content type; `attachments` selects leaves with disposition `attachment` or
  any filename, in order.
- Tests: simple text mail; encoded B and Q subjects (incl. adjacent words and
  Latin-1); folded headers; address variants (quoted comma, comments, multiple,
  encoded display name, Display impl); multipart/alternative text+html;
  multipart/mixed with base64 attachment (content equality, filename quoted and
  RFC 2047, content-id); nested multipart (mixed > alternative > related);
  quoted-printable soft breaks; ISO-8859-1 and Windows-1252 bodies; LF-only
  input; empty body; headers-only; message-id; date valid + invalid -> None;
  errors (header without colon, multipart missing boundary, missing closing
  boundary, invalid base64 via `decoded_body`).

### W4-D · `scientist` + `wisper` (ports scientist and wisper)

`scientist`:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation<T> { pub candidate: String, pub value: T, pub matched: bool }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExperimentResult<T>; // private fields
impl<T> ExperimentResult<T> {
    pub fn name(&self) -> &str;
    pub fn enabled(&self) -> bool;
    pub fn control(&self) -> &T;
    pub fn into_control(self) -> T;
    pub fn observations(&self) -> &[Observation<T>];
    pub fn mismatches(&self) -> Vec<&Observation<T>>;
    pub fn matched(&self) -> bool; // true when disabled or no mismatches
}
pub enum ExperimentError {
    MissingControl(String),
    Mismatch { experiment: String, candidates: Vec<String> }, // names of mismatching candidates
}
pub struct Experiment<T>; // builder consumes self
impl<T: PartialEq + 'static> Experiment<T> {
    pub fn new(name: impl Into<String>) -> Experiment<T>; // default enabled, ignore mismatches, == comparator
    pub fn control<F: FnOnce() -> T + 'static>(self, f: F) -> Experiment<T>;
    pub fn candidate<F: FnOnce() -> T + 'static>(self, name: impl Into<String>, f: F) -> Experiment<T>;
    pub fn compare<F: Fn(&T, &T) -> bool + 'static>(self, f: F) -> Experiment<T>; // overrides ==
    pub fn enabled(self, enabled: bool) -> Experiment<T>;
    pub fn ignore_mismatches(self) -> Experiment<T>;
    pub fn raise_on_mismatch(self) -> Experiment<T>;
    pub fn run(self) -> Result<ExperimentResult<T>, ExperimentError>;
}
```

- `run`: missing control -> `MissingControl(name)`. Run the control first. If
  disabled, do not run candidates; return Ok with enabled=false, no observations,
  matched()=true. Otherwise run every candidate in registration order and
  compare control vs candidate (custom comparator or `==`). All candidates run
  even in raise mode. If raise mode and any mismatch ->
  `Err(Mismatch { experiment, candidates })` (names in order); else Ok(result)
  carrying control, observations (matched flags), mismatches() helper.
- Tests: all match, mismatch, multiple candidates order + mixed results, custom
  comparator (case-insensitive strings), raise mode reports all mismatching
  candidate names and ran them all, ignore mode default, disabled skips
  candidates, missing control, into_control, matched() when disabled/true/false.

`wisper`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SubscriptionId(u64);
#[derive(Default)]
pub struct EventBus; // new()
impl EventBus {
    pub fn new() -> EventBus;
    pub fn subscribe<E: 'static>(&mut self, listener: impl Fn(&E) + Send + Sync + 'static) -> SubscriptionId;
    pub fn unsubscribe(&mut self, id: SubscriptionId) -> bool;
    pub fn publish<E: 'static>(&mut self, event: &E) -> usize; // number of listeners called
    pub fn listener_count<E: 'static>(&self) -> usize;
    pub fn total_listeners(&self) -> usize;
    pub fn clear(&mut self);
}
```

- Typed queues keyed by `TypeId`: listeners for event type E only receive
  `publish::<E>`; call order = registration order; publish returns how many
  listeners were called. Unsubscribe removes the id across its queue and returns
  true only if it existed. `clear` removes everything. No global listeners.
- Tests: subscribe/publish delivery, multiple listeners order log, type
  isolation (two payload types), reference identity of the passed event,
  unsubscribe stops delivery / returns false the second time, listener_count /
  total_listeners across types, publish with no listeners -> 0, clear then
  re-subscribe, Default.

### W4-E · `request-store` (ports request_store; axum feature)

```rust
pub async fn scope<F: std::future::Future>(future: F) -> F::Output; // fresh store for this future; nested scopes shadow; restored after
pub fn set(key: impl Into<String>, value: impl Into<serde_json::Value>) -> bool; // false outside scope
pub fn get(key: &str) -> Option<serde_json::Value>;
pub fn get_str(key: &str) -> Option<String>; // Some only for JSON string values
pub fn remove(key: &str) -> Option<serde_json::Value>;
pub fn contains(key: &str) -> bool;
pub fn clear() -> bool; // true if an active scope was cleared, false outside
pub fn is_active() -> bool;
pub fn snapshot() -> Option<std::collections::BTreeMap<String, serde_json::Value>>;
```

- Built on `tokio::task_local!` with interior mutability (`RefCell` or `Mutex`
  around a `BTreeMap<String, Value>`); never lock across await. Values are
  visible only inside the `scope` future and are dropped when it ends; nested
  `scope` starts empty and restoring the outer store afterwards. Spawned tasks
  do not inherit the store (documented tokio task-local behavior). Outside a
  scope: `set` false, `get`/`get_str`/`remove`/`snapshot` None, `contains`
  false, `clear` false, `is_active` false.
- Axum feature (`#[cfg(feature = "axum")]`):
  `pub async fn middleware(req: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response`,
  used as `Router::layer(axum::middleware::from_fn(request_store::middleware))`.
  Inside a fresh scope: store `"method"` (req.method().as_str()), `"path"`
  (req.uri().path()), and, when the `x-request-id` header exists and is valid
  UTF-8, `"request_id"` (trimmed). Run `next.run(req).await`; if a request_id is
  in the store, set `x-request-id` on the response. Tests: tokio scope
  set/get/remove/contains/clear/snapshot, outside-scope no-ops, concurrent
  scopes isolated (two futures joined), nested scope isolation/restore, axum
  middleware with and without x-request-id, handler reads method/path/request_id
  and response echoes x-request-id.

### W4-F · `accept-language` + `data-uri` (ports http_accept_language and data_uri)

`accept-language`:

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Language { pub tag: String, pub quality: f32 }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AcceptLanguage;
impl AcceptLanguage {
    pub fn parse(header: &str) -> AcceptLanguage;
    pub fn languages(&self) -> &[Language]; // all parsed entries sorted by quality desc, stable
    pub fn preferred_languages(&self) -> Vec<Language>; // q > 0 only
    pub fn user_preferred_languages(&self) -> Vec<String>; // tags of preferred, normalized
    pub fn compatible_language_from(&self, available: &[&str]) -> Option<String>;
}
```

- Parse comma-separated entries `tag;q=0.8`: trim; normalize tag by replacing
  `_` with `-`; tags keep their original letter case; q defaults to 1.0; parse
  q as f32, clamp/accept only 0.0..=1.0 (invalid q -> treat as 0? define: drop
  entry or quality 0; document — use 0.0); ignore empty entries; entries with
  invalid tag chars (not `[A-Za-z0-9-*]` after normalize) are skipped; `*`
  allowed; sort by quality descending with stable sort;
  `user_preferred_languages` excludes q == 0, dedupes case-insensitively
  keeping the first.
- `compatible_language_from`: iterate user's preferred languages in order
  (q > 0). For each, find the best available entry: exact match
  (case-insensitive) first, else a prefix match at a `-` boundary in either
  direction (`en` matches `en-US`; `en-US` matches `en`). Return the available
  entry's original string. `*` matches the first available entry. None if no
  match or no available entries.
- Tests: parsing/order/q values/default q/invalid entries/wildcard; preferred
  excludes q=0; dedupe; compatibility exact, region fallback both directions,
  q order respected, q=0 never matched, wildcard, no match -> None, empty
  header/available, case-insensitive, `_` normalization.

`data-uri`:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataUri; // private fields
pub enum DataUriError { MissingPrefix, MissingComma, InvalidHeader(String), InvalidBase64, InvalidPercentEscape } // thiserror
impl DataUri {
    pub fn parse(input: &str) -> Result<DataUri, DataUriError>;
    pub fn from_bytes(media_type: &str, bytes: &[u8]) -> Result<DataUri, DataUriError>; // base64 encoded form
    pub fn from_text(media_type: &str, text: &str) -> Result<DataUri, DataUriError>; // percent-encoded? define: base64 form for simplicity? Use UTF-8 bytes base64; document
    pub fn media_type(&self) -> &str; // lowercase type/subtype, default "text/plain"
    pub fn charset(&self) -> Option<&str>;
    pub fn parameters(&self) -> &[(String, String)]; // non-charset params in order
    pub fn is_base64(&self) -> bool;
    pub fn data(&self) -> &[u8]; // decoded bytes
    pub fn len(&self) -> usize; pub fn is_empty(&self) -> bool;
    pub fn text(&self) -> Option<String>; // UTF-8 lossy of data
    pub fn to_uri(&self) -> String; // canonical data:<type>[;charset=..][;params];base64,<b64> when is_base64 else percent-encoded
}
```

- Parse `data:[<mediatype>][;param=value...][;base64],<data>`: require `data:`
  prefix (case-insensitive scheme? require exact lowercase `data:` or
  case-insensitive — accept case-insensitive) and a comma; header part is split
  on `;`; first segment is the media type (empty -> `text/plain`; lowercase;
  validate it contains exactly one `/` with non-empty parts else
  `InvalidHeader`); subsequent segments: `base64` (case-insensitive? require
  `;base64` exact lowercase per RFC; accept case-insensitive) or
  `key=value` params (trim; lowercase keys; `charset` separated as `charset()`,
  other params kept in order; duplicate keys last-wins? keep all, document).
  Default charset for text/plain without charset param is `US-ASCII` per RFC
  (expose `charset()` = Some("us-ascii")? define: only explicitly present
  charset returned; document).
- Data part: base64 -> strip ASCII whitespace, standard decode (accept
  unpadded too? standard engine with padding; error -> `InvalidBase64`);
  non-base64 -> percent-decode `%XX` (invalid/truncated ->
  `InvalidPercentEscape`), other bytes kept (UTF-8 input bytes).
- `to_uri`: `data:` + media type + `;charset=...` if set + other params + `;base64`
  if is_base64 + `,` + standard base64 (with padding) or percent-encoded data
  (only bytes outside unreserved/attribute-safe set need encoding? define:
  keep ASCII alphanumerics and `-_.~!$&'()*+,;=:@/` unescaped? Simpler and
  canonical: percent-encode every byte except ASCII alphanumerics and `-_.~`).
  `to_uri` roundtrips through parse to identical DataUri.
- `from_bytes`: media type validated/lowercased, is_base64=true, params from
  media type must be plain `type/subtype` only (no params; `InvalidHeader` if
  `;` present). `from_text`: UTF-8 bytes, is_base64=true (documented choice).
- Tests: plain text parse, base64 parse with whitespace, charset + params,
  percent-encoded UTF-8 (`data:text/plain;charset=utf-8,Hello%20W%C3%B6rld`),
  default media type, missing prefix/comma errors, invalid header, invalid
  base64/percent escape, from_bytes/from_text, len/is_empty/data/text, to_uri
  canonical roundtrip for base64 and percent forms.

## Wave 6 — backlog board (highest-value packages)

Wave 6 starts the backlog. Each card owns disjoint paths and uses only
workspace dependencies already in the lockfile. The gate is the same as earlier
waves: per-crate fmt, clippy and tests, then the combined tree gate.

### W6-A · `pundit` (ports pundit)

```rust
type Record = ...;

pub trait Policy {
    type Record;
    fn can(&self, action: &str, record: &Self::Record) -> bool;
    fn scope<'a>(&self, records: &'a [Self::Record]) -> Vec<&'a Self::Record> {
        records.iter().collect()
    }
}

pub struct Pundit<P: Policy>; // private fields

impl<P: Policy> Pundit<P> {
    pub fn new(policy: P) -> Self;
    pub fn policy(&self) -> &P;
    pub fn policy_mut(&mut self) -> &mut P;
    pub fn into_policy(self) -> P;
    pub fn can(&self, action: &str, record: &P::Record) -> bool;
    pub fn authorize(&mut self, action: &str, record: &P::Record) -> Result<(), PolicyError>;
    pub fn scope<'a>(&mut self, records: &'a [P::Record]) -> Vec<&'a P::Record>;
    pub fn is_authorized(&self) -> bool;
    pub fn is_policy_scoped(&self) -> bool;
    pub fn verify_authorized(&self) -> Result<(), PolicyError>;
    pub fn verify_policy_scoped(&self) -> Result<(), PolicyError>;
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PolicyError {
    #[error("not authorized for `{action}` on {record}")]
    NotAuthorized { action: String, record: String },
    #[error("authorization was not verified")]
    NotVerified,
    #[error("policy scope was not verified")]
    NotScoped,
}
```

- `Pundit` is the Rust shape of a Pundit policy wrapper. `can` delegates to
  `Policy::can` without changing verification state. `authorize` delegates and
  sets `authorized = true` only on success; on failure it returns
  `PolicyError::NotAuthorized { action, record }` where `record` is
  `std::any::type_name::<P::Record>()` and leaves all state unchanged.
  `scope` returns `Policy::scope(records)` and sets `policy_scoped = true` on
  every call, including an empty slice. The default `Policy::scope` returns all
  records in input order; policies override it to filter.
- `verify_authorized` returns `Err(PolicyError::NotVerified)` until a successful
  `authorize`; `verify_policy_scoped` returns `Err(PolicyError::NotScoped)` until
  a `scope` call. State is per `Pundit` value and is not global. `Pundit` is
  `Debug` when `P` is `Debug` (derive where possible; implement manually if
  needed). No panics on any input; empty action strings are legal and passed to
  the policy.
- Tests (20+ assertions): allow and deny actions; exact action matching;
  authorize success sets flag; failed authorize leaves flag false and unchanged
  state; NotAuthorized carries action and record type name; verify before/after
  success; scope default returns all in order; custom scope filters and preserves
  order; scope sets flag even for empty slice; verify_policy_scoped before/after;
  independent verification flags (authorize does not set scope flag and vice
  versa); policy()/policy_mut()/into_policy(); multiple Pundit values have
  independent state; empty action and empty record slice; Display for each
  PolicyError.

### W6-B · `jwt-auth` (ports the jwt / knock gems; optional axum feature)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Algorithm {
    #[serde(rename = "HS256")] HS256,
    #[serde(rename = "HS384")] HS384,
    #[serde(rename = "HS512")] HS512,
}
impl Algorithm {
    pub fn name(self) -> &'static str;
    pub fn from_name(name: &str) -> Option<Self>;
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Header {
    pub alg: Algorithm,
    pub typ: Option<String>,
    pub kid: Option<String>,
}
impl Header {
    pub fn new(alg: Algorithm) -> Self; // typ = Some("JWT")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedToken; // private header + claims
impl DecodedToken {
    pub fn header(&self) -> &Header;
    pub fn claims(&self) -> &serde_json::Value; // always a JSON object
    pub fn claim(&self, name: &str) -> Option<&serde_json::Value>;
    pub fn into_claims(self) -> serde_json::Value;
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum JwtError {
    #[error("invalid key")]
    InvalidKey,
    #[error("invalid token")]
    InvalidToken,
    #[error("invalid algorithm")]
    InvalidAlgorithm,
    #[error("invalid signature")]
    InvalidSignature,
    #[error("invalid claims: {0}")]
    InvalidClaims(String),
    #[error("invalid JSON: {0}")]
    Json(String),
    #[error("missing required claim `{0}`")]
    MissingRequiredClaim(String),
    #[error("token has expired")]
    Expired,
    #[error("token is not valid yet")]
    Immature,
    #[error("invalid issuer")]
    InvalidIssuer,
    #[error("invalid audience")]
    InvalidAudience,
    #[error("token has been revoked")]
    Revoked,
}

#[derive(Debug, Clone)]
pub struct JwtConfig; // private fields
impl JwtConfig {
    pub fn new(secret: impl Into<Vec<u8>>) -> Self; // default HS256, leeway 0
    pub fn with_algorithm(self, algorithm: Algorithm) -> Self;
    pub fn with_leeway(self, seconds: i64) -> Self; // clamp negative to 0
    pub fn with_issuer(self, issuer: impl Into<String>) -> Self;
    pub fn with_audience(self, audience: impl Into<String>) -> Self;
    pub fn require(self, claim: impl Into<String>) -> Self; // append, preserving order
    pub fn secret(&self) -> &[u8];
    pub fn algorithm(&self) -> Algorithm;
    pub fn encode(&self, claims: &serde_json::Value) -> Result<String, JwtError>;
    pub fn encode_with_header(&self, claims: &serde_json::Value, header: &Header) -> Result<String, JwtError>;
    pub fn decode(&self, token: &str) -> Result<DecodedToken, JwtError>; // uses current system time
    pub fn decode_at(&self, token: &str, now: i64) -> Result<DecodedToken, JwtError>;
    pub fn decode_at_with_revocations(&self, token: &str, revocations: &RevocationList, now: i64) -> Result<DecodedToken, JwtError>;
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RevocationList; // private BTreeMap<String, Option<i64>>
impl RevocationList {
    pub fn new() -> Self;
    pub fn revoke(&mut self, jti: impl Into<String>, expires_at: Option<i64>);
    pub fn is_revoked(&self, jti: &str) -> bool;
    pub fn is_revoked_at(&self, jti: &str, now: i64) -> bool;
    pub fn prune(&mut self, now: i64) -> usize;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn clear(&mut self);
}
```

- Compact JWS format: `base64url_unpadded(header) . base64url_unpadded(claims) .
  base64url_unpadded(signature)`. Use URL-safe base64 without padding; reject
  padding, standard alphabet and non-canonical trailing bits (`InvalidToken`).
  Signature is HMAC-SHA256/384/512 over `"<header>.<claims>"` using the
  configured key and algorithm; compare in constant time over the whole MAC.
- `encode`: requires non-empty secret (`InvalidKey`) and an object claims value
  (`InvalidClaims`); uses `Header::new(algorithm)` and compact deterministic JSON
  (claims keys in `serde_json` map order, sorted without `preserve_order`; header
  fields alg, typ when set, kid when set). `encode_with_header`: requires
  `header.alg == self.algorithm` (`InvalidAlgorithm`), secret non-empty and
  object claims. `typ`/`kid` are optional strings; empty strings are allowed and
  preserved. No automatic `iat` is added.
- Decode order: 3 non-empty segments and strict base64url (`InvalidToken`);
  header JSON object with valid `alg`, optional string `typ`/`kid`
  (`InvalidToken` for malformed header/JSON); header alg must equal the
  configured algorithm (`InvalidAlgorithm`); claims segment base64url + JSON
  object (`InvalidToken` / `Json`); signature verify (`InvalidSignature`);
  claim checks in this order: required claims in registration order
  (`MissingRequiredClaim`), `exp`, `nbf`, `iat` must be JSON integers when
  present (`InvalidClaims("exp"|"nbf"|"iat")`), `exp` valid if
  `now <= exp + leeway` else `Expired`, `nbf` valid if `now + leeway >= nbf`
  else `Immature`, `iss` must be a string when present and must equal expected
  issuer when configured (`InvalidClaims("iss")` for wrong type, `InvalidIssuer`
  for mismatch or missing expected issuer), `aud` must be a string or array of
  strings when present; with expected audience, a string equal to it or array
  containing it passes, otherwise `InvalidAudience` (wrong type is
  `InvalidClaims("aud")`); without expected audience any string/array of
  strings passes (empty array allowed). `iat` is type-checked only.
  `decode_at_with_revocations` then checks `jti`: if present it must be a string
  (`InvalidClaims("jti")`), and if revoked at `now` returns `Revoked`; absent
  `jti` is never revoked. A token whose `exp` is invalid/expired fails before
  revocation.
- `RevocationList`: map jti -> optional expiry (Unix seconds). Re-revoking
  replaces the expiry. `is_revoked` is true for any stored entry regardless of
  expiry; `is_revoked_at` is true when stored and (`expires_at` is None or
  `now < expires_at`). `prune(now)` removes entries with `Some(exp) <= now` and
  returns the number removed; `None` entries never prune. `len` counts all
  stored entries; `clear` empties. `Default` equals `new`.
- Axum feature (`#[cfg(feature = "axum")]`):
  `JwtAuth` is `Clone` and holds config + `Arc<RwLock<RevocationList>>` with
  `new(config)`, `config()`, `verify(token, now)`, `decode_token(token)` (current
  time), `revoke(jti, expires_at)`, `is_revoked(jti, now)`,
  `prune_revocations(now)`. `AuthenticatedToken` is `Clone`, wraps
  `DecodedToken`, exposes `header()`, `claims()`, `claim()`, `into_claims()`.
  Implement `axum::extract::FromRequestParts<S>` for `AuthenticatedToken` with
  `Rejection = axum::response::Response`: read `JwtAuth` from request extensions
  and `Authorization: Bearer <token>` (scheme match is ASCII case-insensitive,
  surrounding whitespace trimmed; missing/malformed header or missing extension
  -> 401 with `WWW-Authenticate: Bearer` and body `unauthorized`; invalid token
  -> 401 with same header and body `unauthorized`). On success, insert/return the
  decoded token. Tests use `Router` + `Extension(auth)` + `oneshot` (tower +
  http-body-util dev-deps) with a handler taking `AuthenticatedToken`; check
  200 + claims, missing header 401, malformed header 401, wrong signature 401,
  revoked token 401, case-insensitive `bearer`, and extension missing 401.
- Tests (25+ assertions): HS256/384/512 roundtrip; algorithm names/from_name;
  header encode/decode; kid/typ roundtrip; wrong algorithm error; tampered
  header/claims/signature errors; malformed segments/base64/padding; empty key;
  non-object claims; required claims order; exp/nbf boundary with leeway; wrong
  claim types; issuer/audience passes/fails/wrong types; jti revocation active,
  expiry, prune, re-revoke, clear, permanent None; decode_at deterministic;
  Header default typ; Display for errors.

### W6-C · `validation` (ports dry-validation)

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldError {
    pub path: String,
    pub code: &'static str,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ValidationErrors; // private Vec<FieldError>
impl ValidationErrors {
    pub fn errors(&self) -> &[FieldError];
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn for_path(&self, path: &str) -> Vec<&FieldError>;
    pub fn messages(&self) -> Vec<String>; // "path: message" or "message" for empty path
}
// implements std::error::Error + Display (join messages with "; ")

#[derive(Debug, Clone, Default)]
pub struct Schema; // private fields
impl Schema {
    pub fn object() -> Self;
    pub fn field(mut self, name: impl Into<String>, field: Field) -> Self;
    pub fn deny_unknown_fields(mut self) -> Self;
    pub fn validate(&self, value: &serde_json::Value) -> Result<(), ValidationErrors>;
    pub fn is_valid(&self, value: &serde_json::Value) -> bool;
}

#[derive(Debug, Clone)]
pub struct Field; // private fields
impl Field {
    pub fn string() -> Self;
    pub fn integer() -> Self;
    pub fn number() -> Self;
    pub fn boolean() -> Self;
    pub fn array(item: Field) -> Self;
    pub fn object(schema: Schema) -> Self;
    pub fn any() -> Self;
    pub fn required(mut self) -> Self;   // default is optional
    pub fn optional(mut self) -> Self;
    pub fn nullable(mut self) -> Self;
    pub fn min_len(mut self, min: usize) -> Self; // string chars / array length
    pub fn max_len(mut self, max: usize) -> Self;
    pub fn min(mut self, min: f64) -> Self; // integer / number
    pub fn max(mut self, max: f64) -> Self;
    pub fn one_of(mut self, values: Vec<serde_json::Value>) -> Self;
    pub fn non_blank(mut self) -> Self; // string: at least one non-whitespace char
}
```

- `Schema::object()` is an empty object schema (unknown fields allowed by
  default, fields validated in schema declaration order). `deny_unknown_fields`
  adds one `unknown_field` error per extra key in sorted key order (after known
  fields). Root
  input must be a JSON object; otherwise one error at path `""`, code `"type"`,
  message `"must be an object"`, and validation stops.
- Field order per field: (1) missing -> if `required` add `required` error
  `"is required"`, else skip; (2) present null -> if `nullable` skip all checks,
  else add `type` error; (3) type check -> codes/messages: string
  `"must be a string"`, integer `"must be an integer"` (JSON i64/u64 with
  `as_i64()`; floats rejected), number `"must be a number"`, boolean
  `"must be a boolean"`, array `"must be an array"`, object `"must be an
  object"`, any always passes; stop type-specific checks on mismatch; (4)
  constraints in order: string `min_len` (`"min_length"`, `"must be at least {n}
  characters"`), `max_len` (`"max_length"`, `"must be at most {n} characters"`),
  `non_blank` (`"blank"`, `"must not be blank"`); array `min_len` (`"min_length"`,
  `"must contain at least {n} items"`), `max_len` (`"max_length"`, `"must
  contain at most {n} items"`), then each item with path `"{path}[{index}]"`;
  integer/number `min` (`"min"`, `"must be >= {min}"`), `max` (`"max"`, `"must
  be <= {max}"`); object validates nested schema with path `"{path}.{field}"`
  (or field name at root); `one_of` (`"one_of"`, `"must be one of the allowed
  values"`) runs after the type-specific checks; (5) multiple constraint errors
  may be reported for one value in the order above (e.g. min_len and non_blank).
- String length counts Unicode scalar values (`chars().count()`), not bytes.
  `integer` accepts negative/zero/positive JSON integers; `number` accepts
  integers and floats, rejects NaN/Infinity (JSON cannot encode them). `min`/
  `max` compare as `f64`; messages format the configured number without trailing
  `.0` (`30`, `1.5`), with exact messages covered by tests. `one_of` compares
  JSON values with `==`. For `array(item)`, item fields are validated only for
  elements present; missing required fields inside an element use the nested
  paths above. A nested object missing required field yields path `user.name`.
- `ValidationErrors::messages` prefixes each with `"path: "` when path is
  non-empty; Display joins messages with `"; "`. Collect all errors (do not
  stop after the first field) and preserve detection order. No panics.
- Tests (25+ assertions): required/optional; null nullable/non-nullable; each
  type pass/fail; integer float rejection; string min/max/Unicode/non_blank;
  number/integer min/max boundaries; one_of pass/fail; nested object errors and
  paths; array min/max/items/nested paths; deny unknown fields with multiple
  extras; root non-object; multiple errors order; `messages`, `for_path`,
  Display, `is_valid`; nested object optional missing is skipped; `any()`
  accepts every JSON type, but the null check runs before the type check, so a
  present null still requires `nullable`.

### W6-D · `settings` (ports the config gem)

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings; // private root serde_json::Value (object)

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("settings I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid settings JSON: {0}")]
    Json(String),
    #[error("missing required setting `{0}`")]
    NotFound(String),
    #[error("invalid setting `{key}`: {message}")]
    Type { key: String, message: String },
    #[error("invalid setting key `{0}`")]
    InvalidKey(String),
}

impl Settings {
    pub fn new() -> Self;
    pub fn from_json_str(input: &str) -> Result<Self, SettingsError>;
    pub fn from_json_file(path: impl AsRef<std::path::Path>) -> Result<Self, SettingsError>;
    pub fn from_value(value: serde_json::Value) -> Result<Self, SettingsError>;
    pub fn merge(&mut self, other: &Settings);
    pub fn with_layer(self, other: &Settings) -> Self;
    pub fn apply_env<I, K, V>(&mut self, prefix: &str, vars: I) -> &mut Self
    where I: IntoIterator<Item = (K, V)>, K: AsRef<str>, V: AsRef<str>;
    pub fn apply_process_env(&mut self, prefix: &str) -> &mut Self;
    pub fn get(&self, key: &str) -> Option<&serde_json::Value>;
    pub fn get_typed<T: serde::de::DeserializeOwned>(&self, key: &str) -> Result<Option<T>, SettingsError>;
    pub fn require<T: serde::de::DeserializeOwned>(&self, key: &str) -> Result<T, SettingsError>;
    pub fn set(&mut self, key: &str, value: serde_json::Value) -> Result<(), SettingsError>;
    pub fn as_value(&self) -> &serde_json::Value;
    pub fn into_value(self) -> serde_json::Value;
}
```

- Root is always a JSON object. `new`/`Default` = `{}`. `from_json_str`
  parses with `serde_json`; syntax error -> `Json(error.to_string())`; non-object
  root -> `InvalidKey("root must be an object".into())`. `from_json_file` reads
  with `std::fs::read_to_string` (I/O error -> `Io`) then parses as above.
  `from_value` enforces object root with the same `InvalidKey`. No panics.
- Dot paths: `get`, `get_typed`, `require` and `set` use `"."` separators;
  an empty key or any empty segment (e.g. `""`, `"a..b"`, `".a"`, `"a."`) is
  invalid for `set` (`InvalidKey(key)`); for `get`/`get_typed`/`require` an
  invalid path behaves as missing (`get` None, `get_typed` Ok(None), `require`
  NotFound(key)). `set` creates missing intermediate objects; if an intermediate
  exists and is not an object it is replaced by an object. `get` returns None if
  an intermediate is not an object.
- `merge` deep-merges `other` into `self`: objects recurse key-by-key; arrays and
  scalars replace the value in `self`; keys in `self` but not `other` stay.
  `with_layer` returns `self.merge(&other)`. `as_value`/`into_value` expose the
  root.
- `apply_env`: iterate vars; keep only names starting with `prefix` (case-
  sensitive); strip `prefix`; split the remainder on `"__"`; lowercase each
  segment; skip the variable if any segment is empty (this also skips the bare
  prefix). Parse the value as JSON (`true`, `false`, `null`, numbers, quoted
  strings, arrays, objects); if JSON parsing fails use the raw value as a JSON
  string (so empty value becomes `""` and `hello` becomes `"hello"`). Set the
  nested path (same replacement rules as `set`). Later variables in the
  iterator win, and env values override existing values. `apply_process_env` is
  the same over `std::env::vars()` (do not mutate process env in tests; test
  `apply_env` with explicit iterators). Returns `&mut Self` for chaining.
- `get_typed`: missing -> `Ok(None)`; present -> `serde_json::from_value::<T>`;
  conversion errors -> `Type { key: key.to_owned(), message: e.to_string() }`.
  `require`: missing -> `NotFound(key.to_owned())`, invalid -> same `Type`.
  Deserialization supports primitives, Vec, maps, and derived structs via serde.
- Tests (25+ assertions): JSON object parse, root non-object, syntax error, file
  read + missing file, default empty; get nested/missing/non-object intermediate;
  set creates/replaces intermediates and rejects invalid keys; deep merge nested
  objects/arrays/scalars; with_layer; typed getters for bool/int/string/Vec and
  derived struct, missing Ok(None), type error, require missing/type; env prefix
  stripping, lowercase, single underscore kept, double underscore nesting, JSON
  values, raw string fallback, empty string, skip non-prefix/bare prefix/empty
  segment, later wins, override existing; Display for SettingsError variants.

### W6-E · `paper-trail` (ports paper_trail)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Event { Create, Update, Destroy }
impl Event {
    pub fn as_str(self) -> &'static str; // "create" | "update" | "destroy"
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Change {
    pub before: Option<serde_json::Value>,
    pub after: Option<serde_json::Value>,
}

pub type Changes = std::collections::BTreeMap<String, Change>;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Version {
    pub id: i64,
    pub item_type: String,
    pub item_id: String,
    pub event: Event,
    pub object: serde_json::Value,
    pub changes: Changes,
    pub created_at: chrono::DateTime<chrono::Utc>,
}
impl Version {
    pub fn change(&self, field: &str) -> Option<&Change>;
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewVersion {
    pub item_type: String,
    pub item_id: String,
    pub event: Event,
    pub object: serde_json::Value,
    pub changes: Changes,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TrailError {
    #[error("version {0} was not found")]
    NotFound(i64),
    #[error("store error: {0}")]
    Store(String),
}

pub trait Store {
    fn insert(&mut self, version: NewVersion) -> Result<Version, TrailError>;
    fn get(&self, id: i64) -> Result<Option<Version>, TrailError>;
    fn list(&self, item_type: &str, item_id: &str) -> Result<Vec<Version>, TrailError>; // ascending id
    fn delete(&mut self, id: i64) -> Result<bool, TrailError>;
}

#[derive(Debug, Clone, Default)]
pub struct MemoryStore; // private Vec<Version>, next_id i64
impl MemoryStore {
    pub fn new() -> Self;
    pub fn all(&self) -> &[Version];
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}

pub fn diff(before: &serde_json::Value, after: &serde_json::Value) -> Changes;

#[derive(Debug, Clone)]
pub struct Tracker<S: Store>; // private store + item_type
impl<S: Store> Tracker<S> {
    pub fn new(store: S, item_type: impl Into<String>) -> Self;
    pub fn store(&self) -> &S;
    pub fn store_mut(&mut self) -> &mut S;
    pub fn into_store(self) -> S;
    pub fn create(&mut self, item_id: &str, after: serde_json::Value) -> Result<Version, TrailError>;
    pub fn create_at(&mut self, item_id: &str, after: serde_json::Value, at: chrono::DateTime<chrono::Utc>) -> Result<Version, TrailError>;
    pub fn update(&mut self, item_id: &str, before: &serde_json::Value, after: serde_json::Value) -> Result<Version, TrailError>;
    pub fn update_at(&mut self, item_id: &str, before: &serde_json::Value, after: serde_json::Value, at: chrono::DateTime<chrono::Utc>) -> Result<Version, TrailError>;
    pub fn destroy(&mut self, item_id: &str, before: serde_json::Value) -> Result<Version, TrailError>;
    pub fn destroy_at(&mut self, item_id: &str, before: serde_json::Value, at: chrono::DateTime<chrono::Utc>) -> Result<Version, TrailError>;
    pub fn versions(&self, item_id: &str) -> Result<Vec<Version>, TrailError>;
    pub fn version(&self, id: i64) -> Result<Option<Version>, TrailError>;
    pub fn restore(&self, id: i64) -> Result<serde_json::Value, TrailError>;
}
```

- `diff(before, after)`: if both are objects, compare top-level keys in sorted
  `BTreeMap` order; a key only in `after` is `Change { before: None, after:
  Some(v) }`; only in `before` is `Change { before: Some(v), after: None }`;
  present in both and different is `Change { before: Some(old), after:
  Some(new) }`; equal keys are omitted. If either value is not an object: equal
  values -> empty; otherwise a single entry under key `"$"` with `before:
  Some(before.clone()), after: Some(after.clone())`. This gives deterministic
  diffs for scalar records too.
- `create_at`: event Create, object = `after`; for an object `after`, changes
  has each top-level key as `Change { before: None, after: Some(value) }` in
  sorted key order; for a non-object `after`, one `"$"` entry `{before: None,
  after: Some(after)}`.
  `update_at`: object = `after`, changes = `diff(before, after)` (may be empty
  for equal values; still saves a version). `destroy_at`: object = `before`,
  changes = each top-level object key has `before: Some(value), after: None` in
  sorted order; non-object -> `"$"` `{before: Some(before), after: None}`.
  `create`/`update`/`destroy` use `chrono::Utc::now()` and call the `_at`
  variants. Empty `item_id` and `item_type` values are accepted (no validation in
  the gem) and stored verbatim; no trimming.
- `restore(id)`: returns `version.object.clone()`; missing id ->
  `TrailError::NotFound(id)`. `versions(item_id)` delegates to store.list with
  the tracker's `item_type`, filtered by exact `item_id`; `version(id)` delegates
  to store.get. `Tracker` is `Debug` when `S: Debug`.
- `MemoryStore`: `insert` assigns ids starting at 1, increments even after
  deletes, stores versions in insertion order, `get` returns clone, `list`
  returns matching versions in ascending id order, `delete` removes and returns
  true only when it existed. `Default`/`new` empty; `all` returns insertion
  order; `len`/`is_empty` count all items. Custom stores can return
  `TrailError::Store`. No panics.
- Tests (25+ assertions): diff add/remove/change/equal/nested top-level/non-object
  both ways; create object and scalar; update with changes and no-op; destroy
  object and scalar; restore create/update/destroy and missing id; version
  history order and item isolation; version.change; timestamps via `_at`;
  MemoryStore ids after delete, get/list/delete/len/all/default; custom store
  error propagation; serde JSON roundtrip of Version/Event; Event::as_str;
  Display for TrailError; empty item_id allowed.

### W6-F · `strong-password` + `timecop` (ports strong_password and timecop)

`strong-password`:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordPolicy {
    pub min_length: usize,                // default 12
    pub max_length: usize,                // default 128
    pub require_lowercase: bool,          // default true
    pub require_uppercase: bool,          // default true
    pub require_number: bool,             // default true
    pub require_symbol: bool,             // default false
    pub reject_common: bool,              // default true
    pub max_consecutive_repeats: usize,   // default 3; 0 disables the check
    pub reject_sequences: bool,           // default true
    pub min_unique_chars: usize,          // default 6
}
impl Default for PasswordPolicy { ... }
impl PasswordPolicy {
    pub fn new() -> Self;
    pub fn min_length(mut self, n: usize) -> Self;
    pub fn max_length(mut self, n: usize) -> Self;
    pub fn require_lowercase(mut self, yes: bool) -> Self;
    pub fn require_uppercase(mut self, yes: bool) -> Self;
    pub fn require_number(mut self, yes: bool) -> Self;
    pub fn require_symbol(mut self, yes: bool) -> Self;
    pub fn reject_common(mut self, yes: bool) -> Self;
    pub fn max_consecutive_repeats(mut self, n: usize) -> Self;
    pub fn reject_sequences(mut self, yes: bool) -> Self;
    pub fn min_unique_chars(mut self, n: usize) -> Self;
    pub fn validate(&self, password: &str) -> Result<PasswordScore, PasswordErrors>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PasswordScore(u8); // 0..=4
impl PasswordScore {
    pub fn value(self) -> u8;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PasswordError {
    TooShort { min: usize, actual: usize },
    TooLong { max: usize, actual: usize },
    MissingLowercase,
    MissingUppercase,
    MissingNumber,
    MissingSymbol,
    CommonPassword,
    TooFewUniqueChars { min: usize, actual: usize },
    ConsecutiveRepeat { max: usize },
    SequentialRun,
}
// implements Display and std::error::Error

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordErrors; // private Vec<PasswordError>
impl PasswordErrors {
    pub fn errors(&self) -> &[PasswordError];
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn contains(&self, error: &PasswordError) -> bool;
}
// implements Display (join error messages with "; ") and std::error::Error
```

- `validate` collects every failed check in this order: length (`TooShort`
  then `TooLong`), missing classes in order lowercase/uppercase/number/symbol,
  common password, unique chars, consecutive repeat, sequential run. Length and
  unique chars count Unicode scalar values (`chars()`); character classes:
  lowercase `a-z`, uppercase `A-Z`, ASCII digits `0-9`, symbol = any character
  that is not ASCII alphanumeric, so non-ASCII letters count as symbols. If any
  error exists return `Err(PasswordErrors)`;
  otherwise `Ok(PasswordScore)`.
- Common check: lowercase the password (Unicode-aware `to_lowercase`) and compare
  exactly against a built-in list of at least 40 common passwords in
  `src/common.rs` (include `password`, `password123`, `123456`, `123456789`,
  `qwerty`, `letmein`, `admin`, `welcome`, `iloveyou`, `monkey`, `dragon`,
  `master`, `sunshine`, `princess`, `football`, `baseball`, `abc123`,
  `trustno1`, `passw0rd`, `p@ssw0rd`, `qwerty123`, `1q2w3e4r`, `111111`,
  `123123`, `654321`, `superman`, `batman`, `whatever`, `freedom`, `hello`,
  `charlie`, `donald`, `loveme`, `flower`, `login`, `starwars`, `zaq1zaq1`,
  `mustang`, `shadow`). No substring matching; exact normalized match only.
- Unique chars: if `chars().count()` distinct < `min_unique_chars` -> error.
  Consecutive repeat: if `max_consecutive_repeats > 0`, a run of the same char
  (case-sensitive) longer than the max -> error. Sequential run: detect a run of
  at least 4 consecutive ASCII lowercase letters, uppercase letters or ASCII
  digits in ascending or descending order (letters compared case-insensitively;
  e.g. `abcd`, `DCBA`, `1234`, `9876`; step exactly +1 or -1 within the same
  class); if any exists -> error. A run of 3 is allowed. Disabling checks via
  policy flags/builder skips them (max_consecutive_repeats(0) disables repeat
  check; min_unique_chars(0) disables unique check; empty common list cannot be
  disabled except reject_common(false)).
- Score (only on success): compute class count `c` (lower, upper, digit, symbol)
  and length `n`: `4` if `n >= 16 && c >= 3`; else `3` if `n >= 12 && c >= 3`;
  else `2` if `n >= 10`; else `1` if `n >= 8`; else `0`. `PasswordScore`
  implements `Display` as the digit (e.g. `"3"`).
- Tests (30+ assertions): default policy; valid strong password; each missing
  class; require_symbol on/off; unicode length; min/max boundaries; common
  password exact + case-insensitive + substring accepted; unique chars boundary;
  repeat boundary 3 allowed/4 rejected, 0 disables; sequences ascending/
  descending/letters/digits, 3 allowed, mixed class not flagged, reject_sequences
  off; multiple errors exact order; builder setters; score boundaries and class
  counts; errors()/len/is_empty/contains; Display for errors and PasswordErrors;
  PasswordErrors implements Error.

`timecop`:

```rust
pub trait Clock: Send + Sync {
    fn now(&self) -> chrono::DateTime<chrono::Utc>;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;
impl Clock for SystemClock { ... }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedClock; // private DateTime<Utc>
impl FixedClock {
    pub fn new(now: chrono::DateTime<chrono::Utc>) -> Self;
    pub fn set(&mut self, now: chrono::DateTime<chrono::Utc>);
    pub fn advance(&mut self, by: chrono::Duration);
    pub fn now(&self) -> chrono::DateTime<chrono::Utc>;
}
impl Clock for FixedClock { ... }

pub fn now() -> chrono::DateTime<chrono::Utc>;
pub fn freeze<T>(at: chrono::DateTime<chrono::Utc>, f: impl FnOnce() -> T) -> T;
pub fn travel<T>(by: chrono::Duration, f: impl FnOnce() -> T) -> T;
pub fn is_frozen() -> bool;
```

- Global override is thread-local only: `freeze` pushes a frozen instant on a
  thread-local stack and restores it on return, including when `f` panics (use a
  guard whose `Drop` pops; no `unsafe`). `travel` pushes an offset mode whose
  `now()` is `Utc::now() + by`, saturating at the chrono range with no panic (the
  system clock, not the previous mode). Nested
  calls: the innermost mode wins; after the inner closure returns, the outer
  mode is active again. `is_frozen` is true when any override (frozen or travel)
  is active on the current thread. Other threads are unaffected. `freeze` and
  `travel` return the closure result. No panics from crate code; `now()` outside
  overrides equals `SystemClock.now()` (within real-time tolerance).
- `FixedClock` is an injectable clock: `new` stores the instant, `set` replaces
  it, `advance` adds the duration (negative durations allowed), `now` returns a
  copy, `Clock::now` delegates. `SystemClock` is `Default` and reads `Utc::now()`.
- Tests (20+ assertions): freeze inside closure equals fixed; after closure real
  time resumes; return value preserved; travel moves forward/back within
  tolerance; nested freeze/freeze, freeze/travel, travel/freeze restore outer;
  panic inside freeze still restores (catch_unwind); is_frozen inside/outside;
  FixedClock set/advance/negative/Clock trait; SystemClock sanity; threads
  isolated (spawn thread sees real time while main is frozen); now() outside
  freeze is near Utc::now(); Clone/Default; zero duration travel. Use fixed UTC
  timestamps such as `2024-01-02T03:04:05Z` and ranges of a few seconds for
  real-time assertions.

## Wave 7 — backlog next: entities, HTML truncation, roles, wizards

Each Wave 7 crate is a small, zero-dependency, framework-agnostic library with
`#![forbid(unsafe_code)]`, typed errors where input can fail, no panics on user
input, and a README with install, quick start, API, behaviour, divergences and
limits, tests and MIT license.

### W7-A · html-entities

```rust
pub fn lookup(name: &str) -> Option<char>;
pub fn decode(input: &str) -> String;
pub fn decode_attribute(input: &str) -> String;
pub fn encode(input: &str) -> String;
pub fn encode_non_ascii(input: &str) -> String;
```

- Named entities are case-sensitive, end with `;`, and come from a curated
  table of over 100 common Latin, punctuation, currency, math, arrow and Greek
  names (including both `amp` and `AMP`). Unknown names and names without `;`
  stay unchanged.
- Numeric entities use decimal `&#...;` or hex `&#x...;`/`&#X...;`; the final
  `;` is optional. No digits leaves the input unchanged; overflow above `u32`
  leaves the input unchanged. Code point 0, surrogates and values above
  `0x10FFFF` decode to U+FFFD. Values `0x80..=0x9F` map to their HTML5
  Windows-1252 characters (`0x80` -> `€`, `146` -> `’`, `0x99` -> `™`), with
  undefined entries kept as control characters.
- Decoding is one pass left to right: `&amp;lt;` becomes `&lt;`, not `<`.
  `decode_attribute` is an alias with the same behaviour.
- `encode` escapes exactly `&`, `<`, `>`, `"`, `'` to `&amp;`, `&lt;`, `&gt;`,
  `&quot;`, `&#39;` and preserves everything else. `encode_non_ascii` also
  writes every non-ASCII scalar as `&#xHEX;` with uppercase hex.
- Tests cover named/unknown/case behaviour, decimal and hex numerics, optional
  semicolons, Windows-1252 and invalid code points, malformed input, single
  pass decoding, encode round trips, `lookup` and `encode_non_ascii`.

### W7-B · truncate-html

```rust
pub struct TruncateOptions { /* private */ }
impl TruncateOptions {
    pub fn new(max_chars: usize) -> Self;
    pub fn ellipsis(self, ellipsis: impl Into<String>) -> Self;
    pub fn word_boundary(self, enabled: bool) -> Self;
    pub fn max_chars(&self) -> usize;
    pub fn ellipsis_text(&self) -> &str;
    pub fn uses_word_boundary(&self) -> bool;
}
pub fn truncate_html(input: &str, max_chars: usize, ellipsis: &str) -> String;
pub fn truncate_html_words(input: &str, max_chars: usize, ellipsis: &str) -> String;
pub fn truncate_with(input: &str, options: &TruncateOptions) -> String;
```

- Count visible text units: every non-tag character outside comments and
  script/style blocks counts once; a recognized entity (`&name;`, `&#...;`,
  `&#x...;`) counts once and is copied whole; tags, attributes, comments,
  declarations and doctypes count zero.
- If the total visible unit count is `<= max_chars`, return the input
  unchanged (including comments). Otherwise cut after `max_chars` units, append
  the escaped ellipsis (escape `&`, `<`, `>`), and close all open non-void tags
  in reverse order. Void elements are `area base br col embed hr img input link
  meta param source track wbr`; self-closing tags are not closed. `max_chars =
  0` returns only the escaped ellipsis with no tags.
- Tokenizer scans quoted tag attributes so `>` inside quotes does not end a
  tag; malformed/unterminated tags are treated as text units. A closing tag
  closes its matching open tag and any unclosed tags above it; stray closing
  tags are copied without changing the stack. Comments and complete script/style
  blocks are removed when truncation happens; unclosed script/style consumes
  the rest as skipped.
- Word-boundary mode: if the cut is between two non-whitespace units, back up
  to the last whitespace in the kept units (excluding that whitespace). After
  any backup, trim trailing whitespace units from the kept text. If no
  whitespace exists, keep the hard cut. Punctuation is non-whitespace.
- Tests cover short unchanged input, quoted attributes, nested/sibling tags,
  void/self-closing tags, entities, Unicode scalars, word boundaries, zero
  limit, escaped ellipsis, comments, script/style blocks, doctypes, malformed
  tags, stray closing tags and options getters.

### W7-C · rolify

```rust
pub struct Resource { pub class: String, pub id: String }
impl Resource { pub fn new(class: impl AsRef<str>, id: impl AsRef<str>) -> Result<Self, RoleError>; }
pub enum RoleError { EmptySubject, InvalidSubject(String), EmptyRole, InvalidRole(String), EmptyResource, InvalidResource(String) }
pub struct RoleStore { /* private */ }
impl RoleStore {
    pub fn new() -> Self;
    pub fn grant(&mut self, subject: &str, role: &str) -> Result<bool, RoleError>;
    pub fn grant_on(&mut self, subject: &str, role: &str, resource: &Resource) -> Result<bool, RoleError>;
    pub fn revoke(&mut self, subject: &str, role: &str) -> Result<bool, RoleError>;
    pub fn revoke_on(&mut self, subject: &str, role: &str, resource: &Resource) -> Result<bool, RoleError>;
    pub fn revoke_all(&mut self, subject: &str) -> Result<usize, RoleError>;
    pub fn clear(&mut self);
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn roles(&self, subject: &str) -> Vec<String>;
    pub fn scoped_roles(&self, subject: &str, resource: &Resource) -> Vec<String>;
    pub fn all_roles(&self, subject: &str) -> Vec<String>;
    pub fn has_role(&self, subject: &str, role: &str) -> bool;
    pub fn has_role_on(&self, subject: &str, role: &str, resource: &Resource) -> bool;
    pub fn has_role_anywhere(&self, subject: &str, role: &str) -> bool;
    pub fn subjects_with_role(&self, role: &str) -> Vec<String>;
    pub fn subjects_with_role_on(&self, role: &str, resource: &Resource) -> Vec<String>;
    pub fn resources_for(&self, subject: &str, role: &str) -> Vec<Resource>;
    pub fn resources_with_role(&self, role: &str) -> Vec<Resource>;
}
```

- `Resource::new` trims class and id; either empty gives `EmptyResource`; class
  > 200 chars or id > 300 chars gives `InvalidResource`. Class is case-sensitive.
- Subjects are trimmed; empty gives `EmptySubject`, over 200 chars gives
  `InvalidSubject`. Roles are trimmed and ASCII-lowercased; allowed characters
  are ASCII letters, digits, `_` and `-`, max 100 bytes; empty gives `EmptyRole`
  and bad characters give `InvalidRole`. `"Admin"` and `" admin "` are the same
  role `admin`.
- `grant`/`grant_on` return `Ok(true)` only when a new assignment is inserted;
  duplicate grants return `Ok(false)`. `revoke`/`revoke_on` return `Ok(true)`
  only when an assignment is removed. `revoke_all` returns the count removed.
- Global (`resource: None`) and scoped assignments are separate. `has_role`
  checks global only; `has_role_on` checks exact resource only; `has_role_anywhere`
  checks global or any scoped assignment. A global role does not appear in
  `resources_for`.
- All returned role/subject/resource lists are sorted and deduplicated. Query
  methods never return errors: invalid or unknown subjects/roles give `false`
  or an empty list.
- Tests cover resource validation/trimming, normalization and idempotency,
  invalid inputs, global vs scoped separation, revokes/counts, sorted queries
  and invalid lookup arguments.

### W7-D · wizard

```rust
pub enum WizardError { EmptySteps, EmptyStep, DuplicateStep(String), UnknownStep(String), AtFirstStep, AtLastStep, NotAtLastStep, AlreadyFinished }
pub struct Wizard { /* private */ }
impl Wizard {
    pub fn new<S: AsRef<str>>(steps: &[S]) -> Result<Self, WizardError>;
    pub fn steps(&self) -> &[String];
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn current_index(&self) -> usize;
    pub fn current(&self) -> &str;
    pub fn position(&self) -> (usize, usize);
    pub fn step_index(&self, step: &str) -> Option<usize>;
    pub fn is_first(&self) -> bool;
    pub fn is_last(&self) -> bool;
    pub fn is_finished(&self) -> bool;
    pub fn visited(&self) -> Vec<&str>;
    pub fn next_step(&self) -> Option<&str>;
    pub fn previous_step(&self) -> Option<&str>;
    pub fn next(&mut self) -> Result<&str, WizardError>;
    pub fn previous(&mut self) -> Result<&str, WizardError>;
    pub fn go_to(&mut self, step: &str) -> Result<&str, WizardError>;
    pub fn finish(&mut self) -> Result<(), WizardError>;
    pub fn restart(&mut self);
}
```

- Construction rejects empty list (`EmptySteps`), blank name (`EmptyStep`) and
  duplicate after trimming (`DuplicateStep`). Names are stored trimmed; step 0
  is current and initially visited. `position()` is one-based `(index+1, len)`;
  `is_empty()` is always false.
- `next`/`previous` move one step and return the new current name; at the ends
  they return `AtLastStep`/`AtFirstStep`. `next_step`/`previous_step` peek
  without mutation. `go_to` trims the argument, accepts any known step
  (including the current one), returns `UnknownStep` otherwise, and records
  first visits without duplicates in `visited`.
- `finish` succeeds only at the last step (`NotAtLastStep` otherwise) and sets
  `is_finished`. After finishing, `next`, `previous`, `go_to` and `finish`
  return `AlreadyFinished`; `restart` resets to step 0, clears `finished` and
  resets `visited` to `[first]`. `WizardError` implements `Display` and
  `std::error::Error`.
- Tests cover validation, navigation and peeking, jumps and visit history,
  finish gating, restart, and single-step wizards.


## Full testing and polish pass clarifications (2026-12-16)

The full testing and polish pass reviewed all 61 Rails workspace crates,
including the 20 top-20 crates outside the wave contracts above. Public API
signatures are unchanged. These clarifications pin behaviour that earlier
sections left open or described less strictly:

- `money::Money::parse` and `parse_with_currency` use checked arithmetic while
  rounding extra fractional digits. Amounts that overflow `i64` minor units
  return `MoneyError::InvalidAmount` instead of panicking.
- `fugit::Duration::parse` rejects totals that are not finite (for example a
  huge segment that overflows to infinity) with `FugitError::InvalidDuration`.
- `marcel` strips a UTF-8 BOM and leading whitespace before XML/SVG sniffing,
  so `<?xml` and `<svg` with a BOM still classify as `application/xml` and
  `image/svg+xml`.
- `secure-headers::PermissionsPolicy::feature` removes `;`, `,`, `=`, `(`,
  `)` and control characters from allow-list tokens so a token cannot inject
  extra policy directives; CSP directive names receive the same sanitising.
- `icalendar` single-line serialisation replaces every control character with
  a space. `vcard` sanitisation replaces every control character and CRLF with
  a space, and repeated `TYPE` params are preserved in order.
- `friendly-id::SlugHistory::create` for an existing id replaces its current
  slug while keeping old slugs resolvable through `SlugHistory::find`.
- `mail` Content-Type parsing falls back to `text/plain` for invalid media
  types (extra `/`, empty parts, or control characters) while valid parameters
  still parse.
- `request-store` axum middleware writes `x-request-id` only when the stored
  JSON value for `request_id` is a string and a valid HTTP header value.
  Non-string, invalid, removed, or absent values leave the response header
  alone.
- `data-uri::DataUri::parse` rejects misplaced base64 padding and excess `=`
  characters with `DataUriError::InvalidBase64`; valid padded and unpadded
  inputs follow strict trailing-padding checks.
- `settings::apply_process_env` skips non-Unicode environment entries instead
  of panicking. An empty prefix processes every Unicode variable.
- `paper-trail::MemoryStore` increments version ids with checked arithmetic and
  returns `TrailError::Store("version id overflow")` rather than wrapping or
  reusing an id.
- `wizard::Wizard` records the destination step in `visited` when moving with
  `next`, `previous`, or `go_to`; `previous` after a jump records skipped
  steps once in first-visit order.

<!-- APPEND-END -->
