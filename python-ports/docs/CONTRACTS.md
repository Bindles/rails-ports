# Crate contracts

This file is the seam between cards. A card implements the public API below
for the crates it owns. Names and signatures here are required unless marked
"optional"; extra helpers are welcome. Read `AGENTS.md` for the hard rules
(owned paths only, frozen `Cargo.toml`, no `unsafe`, no panics on input, tests
and docs required).

Common to every crate:

- Crate root starts with `#![forbid(unsafe_code)]` and crate-level `//!` docs
  that describe the ported package, show one runnable doctest, and list limits.
- Public errors implement `std::error::Error + Display` (use `thiserror`)
  unless the contract says otherwise. No panics on user input.
- `README.md` in the crate: title, one-line purpose, `**Ports:** <package>`,
  install/path note, quick-start Rust example, API table, behaviour notes and
  divergences, limits, tests command and license line (MIT).
- Tests: at least 20 focused assertions per crate (more where the contract
  lists many behaviours), asserting exact values. No network at test time.
- Dependencies are already in each `Cargo.toml`; do not edit manifests or the
  lockfile. If the listed dependencies are not enough, report a blocker with
  the missing API instead of editing the manifest.
- A port is "shaped like" the Python package: same concepts and defaults where
  practical, idiomatic Rust API (snake_case, `Result` instead of exceptions).
  Record every divergence in the README.

---

## Wave 1 — text, ids, signing, one-time passwords

### W1-A · `slugify` (ports python-slugify)

```rust
pub struct Slugify { /* private; Default = defaults below */ }
impl Slugify {
    pub fn new() -> Slugify;
    pub fn separator(self, separator: &str) -> Slugify;          // default "-"
    pub fn replacement(self, old: &str, new: &str) -> Slugify;    // applied before transliteration
    pub fn allow_unicode(self, allow: bool) -> Slugify;           // default false
    pub fn lowercase(self, lowercase: bool) -> Slugify;           // default true
    pub fn max_length(self, max_length: usize) -> Slugify;        // default 0 = unlimited
    pub fn word_boundary(self, word_boundary: bool) -> Slugify;   // default true
    pub fn save_order(self, save_order: bool) -> Slugify;         // default false
    pub fn stopwords(self, words: &[&str]) -> Slugify;            // default none
    pub fn slugify(&self, text: &str) -> String;
}
pub fn slugify(text: &str) -> String; // Slugify::new().slugify(text)
```

- Pipeline: trim; split on whitespace to drop stopword tokens (case-insensitive
  whole tokens, before replacements); apply replacements in order; transliterate
  to ASCII with `deunicode` unless `allow_unicode`; lowercase when enabled
  (ASCII lowercase for `allow_unicode`, Unicode `to_lowercase` otherwise); keep
  only Unicode alphanumeric characters (ASCII alphanumerics when not
  `allow_unicode`); every run of removed characters becomes one separator;
  trim leading/trailing separators. Empty input or empty result gives `""`.
- `max_length` truncation happens after slugging over the words separated by
  the separator. `word_boundary(false)` hard-cuts to at most `max_length`
  chars and trims trailing separator. With `word_boundary(true)` keep whole
  words that fit in `max_length` characters (separator included): with
  `save_order(true)` greedily keep words left to right; with
  `save_order(false)` keep the longest words that fit (ties prefer the later
  word, so `"one two three"` at 9 gives `"two-three"`), then restore original
  word order. If no word fits and there is at least one word, hard-cut the first
  word to `max_length`.
- Examples: `slugify("Hello, World!") == "hello-world"`,
  `slugify("Café Münster") == "cafe-munster"`,
  `Slugify::new().allow_unicode(true).slugify("Café Münster") == "café-münster"`,
  `Slugify::new().replacement("&", "and").slugify("Salt & Pepper") == "salt-and-pepper"`,
  `Slugify::new().stopwords(&["the", "a"]).slugify("The Cat") == "cat"`,
  `Slugify::new().separator("_").slugify("Hello World") == "hello_world"`,
  `Slugify::new().max_length(9).slugify("one two three") == "two-three"`,
  `Slugify::new().max_length(9).save_order(true).slugify("one two three") == "one-two"`,
  `Slugify::new().max_length(4).slugify("Hello World") == "hell"`.
- Tests for each option, empty/punctuation-only input, emoji, non-ASCII,
  replacement chains, stopwords, truncation edge cases, builder chaining.

### W1-B · `inflect` (ports inflection)

Free functions in the crate root (no global state, no mutable registry):

```rust
pub fn pluralize(word: &str) -> String;
pub fn singularize(word: &str) -> String;
pub fn camelize(word: &str, uppercase_first_letter: bool) -> String;
pub fn underscore(word: &str) -> String;
pub fn dasherize(word: &str) -> String;
pub fn humanize(word: &str) -> String;
pub fn titleize(word: &str) -> String;
pub fn tableize(class_name: &str) -> String;
pub fn classify(table_name: &str) -> String;
pub fn ordinalize(input: &str) -> String;
pub fn parameterize(input: &str, separator: &str) -> String;
```

Required behaviour (the Python `inflection` package's English rules):

- `pluralize`: `person`/`people`, `man`/`men`, `child`/`children`,
  `sex`/`sexes`, `move`/`moves`, `zombie`/`zombies`, `mouse`/`mice`,
  `louse`/`lice`, `ox`/`oxen`, `quiz`/`quizzes`, consonant+y -> `ies`,
  `s/x/z/ch/sh` -> `es`; uncountables (`equipment`, `information`, `rice`,
  `money`, `species`, `series`, `fish`, `sheep`, `jeans`, `police`, `news`,
  `data`? add `data` as uncountable only if you document it) stay unchanged;
  already-plural words that match rules stay stable (`people` -> `people`,
  `cats` -> `cats`? define: irregular plurals listed above are recognized and
  returned unchanged; regular words ending in `s` are not doubled).
  Case of the first character is preserved (`Person` -> `People`).
- `singularize`: inverse rules and irregulars (`people` -> `person`,
  `children` -> `child`, `mice` -> `mouse`, `lice` -> `louse`, `oxen` -> `ox`,
  `quizzes` -> `quiz`, `matrices` -> `matrix`, `indices` -> `index`,
  `statuses` -> `status`, `databases` -> `database`, `analyses` -> `analysis`,
  `categories` -> `category`, `cats` -> `cat`); uncountables unchanged.
  Preserve first-character case.
- `camelize("active_record", true) == "ActiveRecord"`; with `false` the first
  letter is lowercase (`"activeRecord"`); `"active_record/errors"` maps `/` to
  `::` (`"ActiveRecord::Errors"`); spaces in input become `_` handling per
  Python inflection (split on `_` and spaces? Python replaces spaces with `_`
  first: document and test `camelize("active record", true) == "ActiveRecord"`).
- `underscore("ActiveRecord::Errors") == "active_record/errors"`,
  `underscore("HTMLTidy") == "html_tidy"`, `underscore("SSLError") == "ssl_error"`.
- `dasherize("puni_puni") == "puni-puni"`.
- `humanize("employee_salary") == "Employee salary"`,
  `humanize("author_id") == "Author"`, `humanize("_id") == "Id"`; strips
  surrounding underscores and a trailing `_id`, capitalizes the first letter.
- `titleize("man from the boondocks") == "Man From The Boondocks"`,
  `titleize("x-men: the last stand") == "X Men: The Last Stand"`,
  `titleize("raiders_of_the_lost_ark") == "Raiders Of The Lost Ark"`;
  replaces `_` and `-` with spaces and removes `:`? Pin: `-` and `_` become
  spaces; `:` stays as given after the word (`X Men: ...`).
- `tableize("RawScaledScorer") == "raw_scaled_scorers"`,
  `tableize("egg_and_ham") == "egg_and_hams"`,
  `tableize("fancyCategory") == "fancy_categories"`.
- `classify("egg_and_hams") == "EggAndHam"`, `classify("posts") == "Post"`,
  `classify("admin/posts") == "Admin::Post"`.
- `ordinalize("1") == "1st"`, `"2" -> "2nd"`, `"3" -> "3rd"`,
  `"4" -> "4th"`, `"11" -> "11th"`, `"12" -> "12th"`, `"13" -> "13th"`,
  `"21" -> "21st"`, `"100" -> "100th"`, `"102" -> "102nd"`,
  `"1001" -> "1001st"`, `"abc" -> "abc"`, `"abc1" -> "abc1st"` (ordinalize
  suffixes the input: find trailing run of ASCII digits, append suffix; no
  digits returns the input unchanged).
- `parameterize("Donald E. Knuth", "-") == "donald-e-knuth"`,
  `parameterize("Café Münster", "_") == "cafe_munster"` (transliterate with
  `deunicode`, lowercase, runs of non-alphanumerics -> separator, trim
  separators; empty separator joins).
- Tests must cover every example and irregular/uncountable round trips.

### W1-C · `humanize` (ports python-humanize)

```rust
pub fn intcomma(value: i64) -> String;
pub fn intword(value: i64) -> String;
pub fn ordinal(value: i64) -> String;
pub fn apnumber(value: i64) -> String;
pub fn naturalsize(value: f64, binary: bool) -> String;
pub fn naturaldelta(seconds: f64) -> String;
pub fn naturaltime(seconds: f64) -> String;
```

Pinned behaviour (simplified, deterministic subset of python-humanize):

- `intcomma`: thousands groups with `,`; `1234567 -> "1,234,567"`,
  `-1234 -> "-1,234"`, `0 -> "0"`.
- `intword`: `< 1000` -> `intcomma(value)`; then scale with `1.0` one-decimal
  formatting and names `thousand`, `million`, `billion`, `trillion`,
  `quadrillion`, `quintillion` (1e3..1e18): `1000 -> "1.0 thousand"`,
  `1234567 -> "1.2 million"`, `1000000000 -> "1.0 billion"`,
  `-2500000 -> "-2.5 million"`, `100 -> "100"`. Round half away from zero to
  one decimal (1_250_000 -> "1.3 million").
- `ordinal`: `1 -> "1st"`, `2 -> "2nd"`, `3 -> "3rd"`, `4 -> "4th"`,
  `11 -> "11th"`, `21 -> "21st"`, `111 -> "111th"`, `-1 -> "-1st"`.
- `apnumber`: `0..=9` -> `zero`..`nine` words; everything else -> decimal
  string; negatives unchanged (`-1`).
- `naturalsize(value, binary)`: units `B`, `kB`, `MB`, `GB`, `TB`, `PB`, `EB`,
  `ZB`, `YB` (base 1000) or `B`, `KiB`, `MiB`, `GiB`, `TiB`, `PiB`, `EiB`,
  `ZiB`, `YiB` (base 1024). `|value| < base`: integer format `"{n} Bytes"` for
  `n != 1` and `"1 Byte"` for `1` (no decimals); otherwise one decimal place
  (`1000 -> "1.0 kB"`, `1024 -> "1.0 kB"`, binary `1024 -> "1.0 KiB"`,
  `1500 -> "1.5 kB"`, `1500 binary -> "1.5 KiB"`, `0 -> "0 Bytes"`).
  Negative values keep a leading `-`.
- `naturaldelta(seconds)`: sign ignored (absolute seconds, rounded to nearest
  whole second, half away from zero). Rules: `< 1` -> `"0 seconds"`;
  1 -> `"a second"`, 2..=59 -> `"N seconds"`; `< 120` -> `"a minute"`;
  `< 3600` -> rounded minutes `"N minutes"` (1 minute -> `"a minute"` at 60);
  `< 7200` -> `"an hour"`; `< 86400` -> `"N hours"` (1 -> `"an hour"` only at
  exactly 3600..5399? keep simple: 3600..=7199 is `"an hour"`, then hours);
  `< 172800` -> `"a day"`; `< 30 days` (2,592,000 s) -> `"N days"`;
  `< 60 days` -> `"a month"`; `< 365 days` (31,536,000 s) -> `"N months"` using
  30-day months; `< 730 days` -> `"a year"`; else `"N years"` using 365-day
  years (round half away from zero at each division). Singular forms (`a
  second`, `a minute`, `an hour`, `a day`, `a month`, `a year`) are used when
  the rounded count is 1.
- `naturaltime(seconds)`: delta with sign; `|seconds| < 1` -> `"now"`? define
  `< 1` -> `"now"`; future -> `"in " + naturaldelta`; past -> `naturaldelta +
  " ago"`. Examples: `naturaltime(3600) == "in an hour"`,
  `naturaltime(-7200) == "2 hours ago"`, `naturaltime(0.4) == "now"`,
  `naturaltime(-120) == "2 minutes ago"`, `naturaltime(60) == "in a minute"`.
- Document the rounding rules and limits in the README; tests cover each
  boundary named above.

### W1-D · `nanoid` + `shortuuid` (ports nanoid and shortuuid)

`nanoid`:

```rust
pub const DEFAULT_ALPHABET: &str =
    "_-0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"; // 64 chars
pub const DEFAULT_SIZE: usize = 21;
pub enum NanoidError { EmptyAlphabet, NotEnoughRandomBytes }
pub fn nanoid() -> String; // DEFAULT_SIZE chars from DEFAULT_ALPHABET
pub fn nanoid_with_size(size: usize) -> String;
pub fn nanoid_custom(alphabet: &str, size: usize) -> Result<String, NanoidError>;
pub fn format_custom(alphabet: &str, size: usize, random_bytes: &[u8])
    -> Result<String, NanoidError>;
```

- `format_custom` is the deterministic core: if alphabet is empty return
  `EmptyAlphabet`. Compute `mask = (1 << (usize::BITS - (len - 1).leading_zeros())) - 1`
  (i.e. one less than the next power of two >= alphabet length). Walk
  `random_bytes`, take `index = byte & mask`, skip when `index >= alphabet
  len`, else append the `index`-th alphabet character (Unicode chars indexed by
  character position). Stop at `size` chars; if bytes run out first return
  `NotEnoughRandomBytes`. `size == 0` returns `Ok("")`.
- `nanoid_custom` draws bytes from `getrandom`, calls `format_custom`, and
  keeps drawing in a loop until enough valid indices are collected (never
  return `NotEnoughRandomBytes` from a valid OS RNG). `nanoid_with_size(size)`
  uses `DEFAULT_ALPHABET`; `nanoid()` is `nanoid_with_size(DEFAULT_SIZE)`.
- Tests: length, alphabet membership, `format_custom` exact outputs for
  several byte sequences (including rejection skips and insufficient bytes),
  custom unicode alphabet, empty alphabet error, size 0, uniqueness of two
  generated ids (statistically), `DEFAULT_ALPHABET` has 64 chars.

`shortuuid`:

```rust
pub const DEFAULT_ALPHABET: &str =
    "23456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"; // 57 chars
pub enum ShortUuidError { InvalidAlphabet(String), InvalidUuid, InvalidCharacter(char) }
pub struct ShortUuid { /* private */ }
impl ShortUuid {
    pub fn new() -> ShortUuid;                       // DEFAULT_ALPHABET
    pub fn with_alphabet(alphabet: &str) -> Result<ShortUuid, ShortUuidError>;
    pub fn encode(&self, uuid: &str) -> Result<String, ShortUuidError>;
    pub fn decode(&self, short: &str) -> Result<String, ShortUuidError>;
    pub fn uuid(&self) -> Result<String, ShortUuidError>; // random v4, encoded
    pub fn alphabet(&self) -> &str;
}
```

- Alphabet validation: 1..=57 unique characters, no duplicates; errors carry a
  reason. `DEFAULT_ALPHABET` is 57 chars and has 22-char encodings for 128-bit
  UUIDs.
- `encode` accepts a canonical hyphenated UUID (36 hex/hyphen chars) or 32
  plain hex chars; parse as `u128` big-endian. Encode as big-endian base-N
  digits (most significant first, digit 0 = `alphabet[0]`); leading zero
  digits are omitted except the value 0 encodes as one `alphabet[0]`. For the
  default alphabet, a full 128-bit value yields 22 characters.
- `decode` parses base-N digits left to right (`n = n * base + digit`), rejects
  characters not in the alphabet with `InvalidCharacter`, checks the value
  fits exactly 128 bits (`InvalidUuid`), and returns lowercase hyphenated
  `8-4-4-4-12` UUID. Leading `alphabet[0]` padding is accepted.
- `uuid()` generates 16 random bytes with `getrandom`, sets version 4 (byte 6
  high nibble 4) and RFC 4122 variant (byte 8 top bits `10`), returns `encode`.
- Tests: exact encode/decode vectors you compute for
  `"12345678-1234-5678-1234-567812345678"` and
  `"ffffffff-ffff-ffff-ffff-ffffffffffff"`, all-zero UUID, both input UUID
  forms, round trips, custom alphabet, duplicate/long alphabet errors, bad
  character/padding errors, generated uuid decodes and is version 4.

### W1-E · `itsdangerous` (ports itsdangerous)

```rust
pub enum Algorithm { Sha1, Sha256, Sha512 } // Sha1 default
pub enum ItsdangerousError {
    InvalidValue(String),      // value contains separator / invalid input
    BadSignature,              // signature missing or does not match
    Expired { age: i64, max_age: i64 },
    BadPayload(String),        // JSON / base64 / UTF-8 decode failure
}
pub struct Signer { /* private */ }
impl Signer {
    pub fn new(secret_key: &[u8], salt: &[u8]) -> Signer;             // SHA-1
    pub fn with_digest(secret_key: &[u8], salt: &[u8], digest: Algorithm) -> Signer;
    pub fn derive_key(&self) -> Vec<u8>;
    pub fn signature(&self, value: &[u8]) -> String;
    pub fn sign(&self, value: &[u8]) -> Result<String, ItsdangerousError>;
    pub fn unsign(&self, signed: &str) -> Result<Vec<u8>, ItsdangerousError>;
}
pub struct TimestampSigner { /* private; same constructors */ }
impl TimestampSigner {
    pub fn new(secret_key: &[u8], salt: &[u8]) -> TimestampSigner;
    pub fn sign_at(&self, value: &[u8], timestamp: i64) -> Result<String, ItsdangerousError>;
    pub fn unsign_at(&self, signed: &str, now: i64, max_age: Option<i64>)
        -> Result<Vec<u8>, ItsdangerousError>;
    pub fn timestamp_of(&self, signed: &str) -> Result<i64, ItsdangerousError>;
}
pub struct URLSafeSerializer { /* private */ }
impl URLSafeSerializer {
    pub fn new(secret_key: &[u8], salt: &[u8]) -> URLSafeSerializer;
    pub fn dumps(&self, value: &serde_json::Value) -> Result<String, ItsdangerousError>;
    pub fn loads(&self, signed: &str) -> Result<serde_json::Value, ItsdangerousError>;
}
pub struct URLSafeTimedSerializer { /* private */ }
impl URLSafeTimedSerializer {
    pub fn new(secret_key: &[u8], salt: &[u8]) -> URLSafeTimedSerializer;
    pub fn dumps(&self, value: &serde_json::Value) -> Result<String, ItsdangerousError>;
    pub fn dumps_at(&self, value: &serde_json::Value, timestamp: i64)
        -> Result<String, ItsdangerousError>;
    pub fn loads(&self, signed: &str, now: i64, max_age: Option<i64>)
        -> Result<serde_json::Value, ItsdangerousError>;
}
```

Pinned algorithm (the itsdangerous shape; document any divergence in README):

- Key derivation (`django-concat`): `derived = digest(salt || b"signer" || secret_key)`
  using the configured digest (SHA-1/SHA-256/SHA-512).
- Signature: URL-safe base64 without padding of `HMAC(digest, derived_key,
  value)`. Verify in constant time; any missing/extra/mismatched signature is
  `BadSignature`.
- `Signer::sign`: separator is `.`. Reject values containing `.` with
  `InvalidValue`. Output is `<value as UTF-8>.<signature>` (value bytes must
  be valid UTF-8; non-UTF-8 -> `InvalidValue`). `unsign` splits at the last `.`,
  verifies, returns the value bytes; missing `.` -> `BadSignature`.
- `TimestampSigner`: timestamp encoding is 8-byte big-endian `i64`/`u64`
  (reject negative timestamps with `InvalidValue`) as URL-safe base64 without
  padding. Signed payload is `<value>.<timestamp_b64>`, signed by the base
  signer: final string `<value>.<timestamp_b64>.<signature>` where signature is
  over `value + "." + timestamp_b64` (the value must not contain `.`).
  `unsign_at` verifies signature, parses timestamp, and if `max_age` is
  `Some(max)` and `age = now - timestamp > max` returns `Expired { age, max_age }`
  (negative age is allowed / clock skew, not expired). `timestamp_of` verifies
  and returns the timestamp.
- `URLSafeSerializer`: `dumps` = compact JSON (`serde_json::to_string`) signed
  with `Signer::new(secret_key, salt)`; `loads` unsigns then parses JSON
  (`BadPayload` on failure).
- `URLSafeTimedSerializer`: same JSON payload signed with `TimestampSigner`
  (the JSON text is the value, so it must not contain `.`; JSON produced by
  `serde_json::to_string` normally has no `.` unless numbers/strings contain
  it — if it does, return `InvalidValue` and document the limit; better:
  base64url-encode the JSON without padding before signing, and decode on
  load; pin THIS behaviour for the timed serializer so arbitrary JSON works).
  `dumps_at` embeds the given timestamp; `loads` checks `max_age`.
- Tests: derivation and signature exact for a fixed key/salt/value (compute
  from the formula, assert fixed strings), sign/unsign round trip, tampered
  value/signature fail, wrong key/salt fail, separator in value error,
  timestamp signing/expiry boundary (`age == max_age` is valid, `age ==
  max_age + 1` is `Expired`), future timestamp allowed, JSON round trips
  (numbers, unicode, nested), bad payload errors, base64 has no `=` padding.

### W1-F · `pyotp` (ports PyOTP)

```rust
pub enum Algorithm { Sha1, Sha256, Sha512 } // Sha1 default
pub enum PyotpError {
    InvalidBase32(String), InvalidDigits(u32), InvalidPeriod(u64), InvalidLength,
    Random(String),
}
pub struct Totp { /* private */ }
impl Totp {
    pub fn new(secret_base32: &str) -> Result<Totp, PyotpError>; // 6 digits, 30 s, SHA1
    pub fn builder(secret_base32: &str) -> TotpBuilder;
    pub fn digits(&self) -> u32;
    pub fn interval(&self) -> u64;
    pub fn algorithm(&self) -> Algorithm;
    pub fn secret(&self) -> &str; // normalized uppercase base32 without padding
    pub fn at(&self, unix_seconds: u64) -> String;
    pub fn verify(&self, code: &str, unix_seconds: u64) -> bool;
    pub fn provisioning_uri(&self, name: &str, issuer: Option<&str>) -> String;
}
pub struct TotpBuilder; // .digits(u32), .interval(u64), .algorithm(Algorithm), .build() -> Result<Totp, PyotpError>
pub struct Hotp { /* private */ }
impl Hotp {
    pub fn new(secret_base32: &str) -> Result<Hotp, PyotpError>;
    pub fn builder(secret_base32: &str) -> HotpBuilder;
    pub fn digits(&self) -> u32;
    pub fn algorithm(&self) -> Algorithm;
    pub fn secret(&self) -> &str;
    pub fn at(&self, counter: u64) -> String;
    pub fn verify(&self, code: &str, counter: u64) -> bool;
}
pub struct HotpBuilder; // .digits(u32), .algorithm(Algorithm), .build() -> Result<Hotp, PyotpError>
pub fn random_base32(length: usize) -> Result<String, PyotpError>;
```

- Base32 (RFC 4648, alphabet `A-Z2-7`): secret input is trimmed, spaces and
  `=` padding removed, uppercased; decode rejects other characters with
  `InvalidBase32`. Empty decoded secret is `InvalidBase32`. `secret()` returns
  uppercase base32 without padding.
- RFC 4226 / 6238 HMAC dynamic truncation; digits must be 6..=10 (default 6);
  interval >= 1 (default 30); `at` zero-pads the code to `digits`; `verify`
  trims surrounding whitespace, requires exactly `digits` ASCII digits, and
  compares in constant time (no drift window in `verify`; callers loop).
- RFC vectors must be tested: RFC 4226 secret `12345678901234567890`
  (base32 `GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ`) counters 0..=9 →
  `755224 287082 359152 969429 338314 254676 287922 162583 399871 520489`;
  RFC 6238 SHA-1/SHA-256/SHA-512 8-digit vectors at 59, 1111111109, 1111111111,
  1234567890, 2000000000, 20000000000.
- `provisioning_uri(name, issuer)`: `otpauth://totp/<label>?<query>`. Label is
  `"{issuer}:{name}"` when issuer is `Some` and non-empty, else `name`.
  Percent-encode label and query values with the unreserved set
  `A-Za-z0-9-_.~` (everything else `%XX`, spaces `%20`, UTF-8 bytes).
  Query parameters in this exact order: `secret` (normalized base32, NOT
  percent-encoded beyond being base32), then `issuer` (only when provided and
  non-empty), then `algorithm` (`SHA1`/`SHA256`/`SHA512`, omit when SHA1),
  then `digits` (omit when 6), then `period` (omit when 30).
- `random_base32(length)`: `length == 0` or `length > 1024` -> `InvalidLength`;
  else return `length` base32 characters derived from random bytes (alphabet
  `A-Z2-7` only, no padding). Use `getrandom`; map OS failure to
  `PyotpError::Random(String)`.
- Tests: RFC vectors, base32 decode/encode behaviour, builder validation errors,
  verify edge cases (spaces, wrong length, non-digits), provisioning URI with
  and without issuer, custom digits/period/algorithm, URI escaping, random
  length/alphabet.

---

## Wave 2 — dates, cron, ISO 8601, caches, retries, flows

### W2-A · `dateutil` (ports python-dateutil core)

Three modules re-exported at the crate root (`relativedelta`, `parser`,
`rrule`).

`relativedelta`:

```rust
pub struct Relativedelta { /* public fields or builders */ }
impl Relativedelta {
    pub fn new() -> Relativedelta;
    pub fn years(self, n: i32) -> Self; pub fn months(self, n: i32) -> Self;
    pub fn weeks(self, n: i32) -> Self; pub fn days(self, n: i32) -> Self;
    pub fn hours(self, n: i32) -> Self; pub fn minutes(self, n: i32) -> Self;
    pub fn seconds(self, n: i32) -> Self;
    pub fn weekday(self, ord: i8, day: chrono::Weekday) -> Self; // e.g. +1 MO = next Monday incl. today
    pub fn apply(&self, dt: chrono::NaiveDateTime) -> Option<chrono::NaiveDateTime>;
    pub fn apply_date(&self, d: chrono::NaiveDate) -> Option<chrono::NaiveDate>;
}
```

- `apply`/`apply_date` follow python-dateutil: add months/years first with
  clamping to the end of the target month, and if the input date was the last
  day of its month keep the result on the last day of the target month
  (example: 2024-01-31 + 1 month = 2024-02-29; 2023-01-31 + 1 month =
  2023-02-28; 2024-02-29 + 1 year = 2025-02-28; 2024-01-31 + 1 month + 1 day =
  2024-03-01). Then add weeks/days, then apply `weekday` (next weekday
  including the current day when `ord == 1`; ord 2 is the following week,
  ord -1 is the previous occurrence strictly before or on? pin: ord > 0 moves
  forward to the ord-th occurrence counting today as 1; ord < 0 moves
  backward counting today as -1; ord 0 is ignored), then add time fields
  hours/minutes/seconds. Return `None` only on chrono overflow.
- Tests for month ends, leap years, negative deltas, weekday rules, time
  additions, sequential month bumps with last-day preservation, zero delta.

`parser`:

```rust
pub enum DateutilError { Empty, Invalid(String) }
pub fn parse(input: &str) -> Result<chrono::DateTime<chrono::FixedOffset>, DateutilError>;
```

- Accepts ISO 8601 (`2024-01-31`, `2024-01-31T09:30:00`, fractional seconds,
  `Z` / `+02:00` / `-0500`, `2024-01-31 09:30:00`), slash dates
  `YYYY/MM/DD`, RFC 2822-style `Wed, 15 Dec 2026 09:30:00 +0000` (optional
  weekday, optional time, named zone abbreviations UTC/GMT only, other names
  rejected), and month-name forms `15 Dec 2026`, `Dec 15, 2026`,
  `15 December 2026 21:15`, `December 15, 2026 9:30 PM`. Time-only input is
  rejected (`Invalid`); missing timezone defaults to UTC (`+00:00`); date-only
  defaults to 00:00:00. Case-insensitive month/weekday names, surrounding
  whitespace trimmed, empty -> `Empty`. Ambiguous slash `MM/DD/YYYY` is not
  supported (document the limit).
- Tests: every accepted shape, each offset form, AM/PM, leap day, invalid
  strings and empty input with exact error variants.

`rrule`:

```rust
pub enum Frequency { Yearly, Monthly, Weekly, Daily, Hourly, Minutely, Secondly }
pub enum RRuleError { Invalid(String), Unsupported(String) }
pub struct RRule { /* private */ }
impl RRule {
    pub fn new(dtstart: NaiveDateTime) -> RRule;
    pub fn frequency(self, freq: Frequency) -> Self;
    pub fn interval(self, n: u32) -> Self;                 // >= 1
    pub fn count(self, n: u32) -> Self;
    pub fn until(self, dt: NaiveDateTime) -> Self;
    pub fn byweekday(self, day: chrono::Weekday) -> Self;  // repeatable
    pub fn byweekday_ord(self, ord: i8, day: chrono::Weekday) -> Self; // e.g. 2TU, -1FR
    pub fn bymonthday(self, day: i32) -> Self;             // 1..=31 or -31..=-1
    pub fn byyearday(self, day: i32) -> Self;              // 1..=366 or negative
    pub fn bymonth(self, month: u32) -> Self;              // 1..=12
    pub fn byhour(self, h: u32) -> Self;
    pub fn byminute(self, m: u32) -> Self;
    pub fn bysecond(self, s: u32) -> Self;
    pub fn bysetpos(self, pos: i32) -> Self;
    pub fn wkst(self, day: chrono::Weekday) -> Self;       // default Monday
    pub fn exdate(self, dt: NaiveDateTime) -> Self;
    pub fn dtstart(&self) -> NaiveDateTime;
    pub fn parse(line: &str, dtstart: NaiveDateTime) -> Result<RRule, RRuleError>;
    pub fn to_string(&self) -> String; // RRULE:FREQ=...;INTERVAL=...;...
    pub fn occurrences(&self, limit: usize) -> Vec<NaiveDateTime>; // from dtstart inclusive
    pub fn between(&self, after: NaiveDateTime, before: NaiveDateTime) -> Vec<NaiveDateTime>; // inclusive
}
```

- RFC 5545 recurrence semantics: parse keys `FREQ` (required), `INTERVAL`,
  `COUNT`, `UNTIL` (`YYYYMMDD` or `YYYYMMDDTHHMMSSZ`), `BYDAY` (plain or
  signed ordinal, e.g. `2TU`, `+2TU`, `-1FR`), `BYMONTHDAY`, `BYYEARDAY`,
  `BYMONTH`, `BYHOUR`, `BYMINUTE`, `BYSECOND`, `BYSETPOS`, `WKST`; tolerate an
  optional leading `RRULE:` and lowercase input; reject unknown keys,
  duplicates, `FREQ` missing and invalid values with `Invalid`/`Unsupported`
  (document `BYWEEKNO` as unsupported).
- Expansion: start from `dtstart`; periods follow `FREQ`/`INTERVAL` anchored at
  dtstart (weekly periods anchored at the week containing dtstart starting on
  `WKST`); candidate days/times inside each period are filtered/expanded by
  the BY* rules (defaults: `BYHOUR/BYMINUTE/BYSECOND` from dtstart for date
  frequencies; `BYMONTHDAY` from dtstart day for monthly; `BYMONTH` from
  dtstart month for yearly; `BYDAY` from dtstart weekday for weekly).
  `BYSETPOS` selects positions within the sorted candidate set of a period
  (1-based, negative from end). Combine all candidates, sort, dedupe; drop
  values `< dtstart`; stop after `count` occurrences (count counts occurrences
  from dtstart inclusive), stop after `until` (inclusive), remove `exdate`
  matches. `occurrences(limit)` returns the first `limit` from dtstart;
  `between(after, before)` returns all in `[after, before]` inclusive.
  Guard implausible searches (limit periods scanned to 400 years / a bounded
  candidate budget; return collected results without looping forever).
- Serializer: canonical uppercase order `RRULE:FREQ;INTERVAL;COUNT;UNTIL;WKST;
  BYMONTH;BYMONTHDAY;BYYEARDAY;BYDAY;BYHOUR;BYMINUTE;BYSECOND;BYSETPOS`, omit
  defaults (`INTERVAL=1`, no `WKST=MO`), ordinals as `+2TU`/`-1FR`, `BYDAY`
  plain `MO,TU`, until formats preserved as input (date-only `YYYYMMDD` when
  stored from parse, else `YYYYMMDDTHHMMSSZ`; `until(dt)` serializes
  `YYYYMMDDTHHMMSSZ`).
- Tests: every FREQ, interval, count, until, weekly MO/WE/FR, monthly 31st
  skip, monthly `-1` last day, monthly 2nd Tuesday and last Friday, yearly
  Feb 29 leap years, BYMONTH + BYMONTHDAY, BYYEARDAY, BYHOUR/BYMINUTE
  expansion, BYSETPOS, WKST, exdate, parse/serialize round trip, invalid and
  unsupported lines.

### W2-B · `croniter` (ports croniter)

```rust
pub enum CroniterError { InvalidExpression(String), OutOfRange(String) }
pub struct Croniter { /* private */ }
impl Croniter {
    pub fn new(expr: &str, start: chrono::NaiveDateTime) -> Result<Croniter, CroniterError>;
    pub fn is_valid(expr: &str) -> bool;
    pub fn get_next(&mut self) -> Option<chrono::NaiveDateTime>; // strictly after cursor, moves cursor
    pub fn get_prev(&mut self) -> Option<chrono::NaiveDateTime>; // strictly before cursor, moves cursor
    pub fn next_times(&self, n: usize) -> Vec<chrono::NaiveDateTime>; // n next from cursor, cursor unchanged
    pub fn matches(&self, at: chrono::NaiveDateTime) -> bool;
}
```

- Field order follows croniter: 5 fields `minute hour day-of-month month
  day-of-week`, 6 fields add `second` LAST, 7 fields add `year` LAST. Values:
  sec 0-59, min 0-59, hour 0-23, dom 1-31, month 1-12 or JAN-DEC, dow 0-7 or
  SUN-SAT (0 and 7 are Sunday), year 1970-2099. Syntax per field: `*`, lists
  `a,b`, ranges `a-b` (wrap-around allowed when start > end, e.g.
  `FRI-MON`), steps `*/n`, `a-b/n`, `a/n`; `?` as `*` in day fields; names
  case-insensitive. Day-of-month `L` = last day of month. Day-of-week `nL` =
  last weekday n of month (`5L` last Friday) and `n#k` = k-th weekday n
  (`5#3` third Friday, `0#1` first Sunday); `k` 1..=5.
- Macros: `@yearly`/`@annually` (`0 0 1 1 *`), `@monthly` (`0 0 1 * *`),
  `@weekly` (`0 0 * * 0`), `@daily`/`@midnight` (`0 0 * * *`), `@hourly`
  (`0 * * * *`); `@reboot` is `InvalidExpression`. Empty fields, wrong field
  count, out-of-range values and bad steps are errors.
- Matching: second/minute/hour/month/year must match; day matches with Vixie
  cron OR semantics (if both dom and dow are restricted, a date matches when
  either matches; when one is unrestricted only the other constrains).
- `new` validates the expression and sets the cursor to `start`; a job
  matches `start` row if `matches(start)`. `get_next` returns the earliest
  matching instant strictly greater than the cursor (5-field expressions have
  second 0) and moves the cursor there. `get_prev` returns the latest matching
  instant strictly less than the cursor and moves the cursor there. Search
  jumps by dates, not seconds; give up after 400 years (return `None`).
- Tests: every field kind, all macros, seconds-last ordering (e.g.
  `* * * * * 30` fires at second 30), names, lists/ranges/steps, wrap range,
  day OR semantics, `L`, `nL`, `n#k`, `matches`, next/prev strictly,
  day/month/year boundaries, leap day `0 0 29 2 *`, `@hourly` from 10:30:15
  -> 11:00:00, impossible date -> None, malformed strings with errors.

### W2-C · `isodate` (ports isodate)

```rust
pub enum IsodateError { ParserError(String), ISO8601Error(String) }
pub struct IsoDuration {
    pub negative: bool, pub years: i64, pub months: i64, pub weeks: i64,
    pub days: i64, pub hours: i64, pub minutes: i64, pub seconds: f64,
}
impl IsoDuration {
    pub fn new() -> Self;
    pub fn is_zero(&self) -> bool;
    pub fn to_chrono_duration(&self) -> Option<chrono::Duration>; // year=365d, month=30d
}
pub struct Interval {
    pub start: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub end: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub duration: Option<IsoDuration>,
}
pub fn parse_date(s: &str) -> Result<chrono::NaiveDate, IsodateError>;
pub fn date_isoformat(date: &chrono::NaiveDate) -> String;
pub fn parse_time(s: &str) -> Result<chrono::NaiveTime, IsodateError>;
pub fn time_isoformat(time: &chrono::NaiveTime) -> String;
pub fn parse_datetime(s: &str) -> Result<chrono::DateTime<chrono::FixedOffset>, IsodateError>;
pub fn datetime_isoformat(dt: &chrono::DateTime<chrono::FixedOffset>) -> String;
pub fn parse_duration(s: &str) -> Result<IsoDuration, IsodateError>;
pub fn duration_isoformat(d: &IsoDuration) -> String;
pub fn parse_interval(s: &str) -> Result<Interval, IsodateError>;
pub fn interval_isoformat(i: &Interval) -> String;
```

- Dates: `YYYY-MM-DD` and basic `YYYYMMDD` (calendar dates only; reject
  others). `date_isoformat` emits `YYYY-MM-DD`.
- Times: `HH:MM:SS[.ffffff]`, `HH:MM` (seconds 0), `HH`, and basic `HHMMSS`
  (optional fraction); reject 24:00 and leap seconds. `time_isoformat` emits
  `HH:MM:SS` plus `.ffffff` when fractional (trim trailing zeros to 3/6
  digits? pin: trim trailing zeros, omit field when zero).
- Datetimes: date + `T` (or single space? reject space; ISO only) + time +
  optional `Z`/`z` or `±HH:MM`/`±HHMM` offset; without offset defaults to UTC
  `+00:00`. `datetime_isoformat` emits `YYYY-MM-DDTHH:MM:SS[.ffffff]+HH:MM`
  (UTC as `+00:00`; document divergence from Python's `Z`? pin `+00:00`).
- Durations: optional leading `-` (sets `negative`), `P` then any of
  `nY nW nD` and optional `T` then `nH nM nS` (at least one component; `P`
  alone and empty `PT` are errors). Components unsigned integers except the
  final component may have a decimal fraction (dot or comma, e.g. `PT1.5S`,
  `P0.5D`? allow fraction only on the smallest/last component and convert to
  seconds? Simpler: integers for Y/M/W/D/H/M, seconds may be decimal f64;
  reject fractional other components with `ParserError`). `duration_isoformat`
  emits canonical compact form with fields present (omit zero fields), `P0D`
  for zero, leading `-` when negative, seconds formatted without trailing
  zeros (`PT0.5S`, `PT1S`).
- Intervals: `start/end`, `start/duration` (`P...` after `/`), `duration/end`
  (`P...` before `/`); a leading `/` or trailing `/` (open interval) is
  rejected as `ParserError`. `parse_interval` resolves the missing value:
  - start + end -> both present, duration `None` (if end < start, still keep
    it? reject with `ISO8601Error`? Python accepts inverted? pin: keep as is).
  - start + duration -> end = start + duration (add years/months by calendar
    on the local naive datetime preserving offset, then weeks/days and time;
    clamp day to month end; if result overflows -> `ISO8601Error`).
  - duration + end -> start = end - duration (inverse calendar arithmetic).
  - all three values or none -> `ParserError` (reject extra components).
  `interval_isoformat` emits `start/end` when no duration, else
  `start/duration` or `duration/end`; open ends are not produced.
- Tests for each format, offsets, basic formats, fractional seconds/durations,
  negative durations, every interval shape, invalid strings/errors, round
  trips.

### W2-D · `cachetools` + `filelock` (ports cachetools and filelock)

`cachetools` (generic, no dependencies):

```rust
pub struct FifoCache<K, V>; pub struct LruCache<K, V>; pub struct LfuCache<K, V>;
pub struct MruCache<K, V>; pub struct RrCache<K, V>; pub struct TtlCache<K, V>;
```

- Every cache exposes the same inherent API (bounds `K: Eq + Hash + Clone`,
  `V`; `Debug` optional):
  `new(maxsize: usize)` (`0` = unbounded), `maxsize()`, `len()`, `is_empty()`,
  `contains(&K) -> bool`, `get(&mut self, &K) -> Option<&V>`,
  `peek(&self, &K) -> Option<&V>`, `insert(&mut self, K, V) -> Option<V>`
  (returns the previous value for the same key; eviction drops entries),
  `remove(&mut self, &K) -> Option<V>`, `clear()`, `keys(&self) -> Vec<K>`.
  Inserting an existing key updates the value in place (and counts as a use
  for LRU/LFU/MRU; FIFO keeps its original insertion position).
- Policies: `FifoCache` evicts the oldest inserted; `LruCache` evicts the least
  recently used/inserted; `MruCache` evicts the most recently used/inserted;
  `LfuCache` tracks use counts (get/insert) and evicts the lowest count,
  breaking ties by least recently used; `RrCache::new(maxsize)` picks a
  pseudo-random victim using an internal xorshift seeded from a fixed default;
  add `RrCache::with_seed(maxsize, seed: u64)` for deterministic tests (document
  the LCG/xorshift and test exact victim order for a fixed seed).
- `TtlCache`: `new(maxsize, ttl: std::time::Duration)`; in addition to the
  common API it has `insert_at(&mut self, key, value, now: Instant) -> Option<V>`,
  `get_at(&mut self, key, now: Instant) -> Option<&V>`, `peek_at(&self, key,
  now: Instant) -> Option<&V>`, `contains_at(&self, key, now: Instant) -> bool`,
  `remove_expired(&mut self, now: Instant) -> usize`. An entry expires when
  `now.saturating_duration_since(insert_time) >= ttl` (exactly ttl is expired).
  Expired entries are removed lazily on lookup; when an insert overflows, first
  drop all expired entries at that time, then evict the oldest inserted. The
  plain `insert`/`get`/`peek`/`contains` delegate with `Instant::now()`.
- Tests for each policy's eviction order and update semantics, maxsize 0,
  `keys()` order, TTL expiry boundary, lazy cleanup, eviction of expired first,
  TTL capacity 0 unbounded.

`filelock` (uses `std::fs::File::try_lock` / `lock` / `unlock`, stable since
Rust 1.89; no `unsafe`):

```rust
pub enum FileLockError {
    Timeout { path: std::path::PathBuf, timeout: std::time::Duration },
    Io { path: std::path::PathBuf, source: std::io::Error },
}
pub struct FileLock { /* private */ }
impl FileLock {
    pub fn new(path: impl Into<std::path::PathBuf>) -> FileLock;
    pub fn timeout(self, timeout: Option<std::time::Duration>) -> FileLock; // default None = wait
    pub fn poll_interval(self, interval: std::time::Duration) -> FileLock; // default 50ms; clamp to >= 1ms
    pub fn acquire(&mut self) -> Result<(), FileLockError>; // uses configured timeout
    pub fn acquire_timeout(&mut self, timeout: Option<std::time::Duration>) -> Result<(), FileLockError>;
    pub fn release(&mut self) -> Result<(), FileLockError>; // Ok when not locked
    pub fn is_locked(&self) -> bool;
}
impl Drop for FileLock { /* release best effort */ }
```

- `acquire`: create parent directories if missing (failed creation is `Io`);
  open/create the lock file read+write; if already locked by this handle return
  `Ok(())` (re-entrant); otherwise take an exclusive advisory lock. With
  `timeout == None`, block with `File::lock()`; with `Some(d)`, poll
  `try_lock()` with `poll_interval` sleeps until `d` elapses, then return
  `Timeout`. Keep the open `File` while locked; `is_locked` is true only when
  the handle holds the lock (not whether another process holds it).
- `release`: unlock and drop the handle; subsequent `acquire` works. `Drop`
  unlocks. Two `FileLock` values for the same path in the same process conflict
  (second waits/times out); different paths are independent.
- Tests (use a unique directory under `std::env::temp_dir()`; clean it up):
  acquire/release/re-acquire, `is_locked`, second lock times out with `Timeout`
  and the path in the error, lock works after the holder drops, re-entrant
  acquire, nested parent directory creation, independent paths, `release` when
  unlocked is `Ok`, `poll_interval` minimum clamp.

### W2-E · `tenacity` + `schedule` (ports tenacity and schedule)

`tenacity` (no dependencies):

```rust
pub enum Stop { AfterAttempts(u32), AfterDelay(std::time::Duration), Never }
pub enum Wait {
    None,
    Fixed(std::time::Duration),
    Exponential { initial: std::time::Duration, multiplier: f64, max: std::time::Duration },
}
pub struct RetryConfig { /* private; constructors + builders */ }
impl RetryConfig {
    pub fn new() -> RetryConfig; // Stop::Never, Wait::None
    pub fn stop(self, stop: Stop) -> Self;
    pub fn wait(self, wait: Wait) -> Self;
}
pub struct AttemptError<E> { pub error: E, pub attempts: u32 }
pub enum RetryOutcome<T, E> { Success { value: T, attempts: u32 }, Failure(AttemptError<E>) }
pub fn retry<T, E, F, P>(config: &RetryConfig, mut action: F, is_retryable: P) -> RetryOutcome<T, E>
where F: FnMut(u32) -> Result<T, E>, P: Fn(&Result<T, E>) -> bool;
pub fn retry_with_sleep<T, E, F, P, S>(config: &RetryConfig, mut action: F,
    is_retryable: P, mut sleep: S) -> RetryOutcome<T, E>
where F: FnMut(u32) -> Result<T, E>, P: Fn(&Result<T, E>) -> bool,
      S: FnMut(std::time::Duration);
pub fn wait_duration(wait: &Wait, attempt: u32, previous: std::time::Duration) -> std::time::Duration;
```

- Semantics: attempt numbering starts at 1. Loop: call `action(attempt)`. If
  `!is_retryable(&result)` stop and return the result (`Success` for `Ok`,
  `Failure { error, attempts }` for `Err`). If retryable, check stop:
  `AfterAttempts(n)` stops when `attempt >= n` (so `n == 1` means one attempt);
  `AfterDelay(limit)` stops when total planned wait (`previous`) is `>= limit`
  (i.e. a wait that would push elapsed time past the limit is not taken);
  `Never` never stops. Otherwise compute the wait via `wait_duration`,
  passing the previous wait duration as `previous` (zero before the first
  retry; the total planned wait is only used by `AfterDelay`), add it to the
  total planned wait, call sleep and continue. With `initial = 100ms`,
  `multiplier = 2`, `max = 1s` the planned waits are 100, 200, 400, 800,
  1000, 1000 ms. If the loop would retry
  forever with `Stop::Never` and `Wait::None`, that is the caller's choice;
  no internal cap.
- `wait_duration`: `None` -> 0; `Fixed(d)` -> d; `Exponential { initial,
  multiplier, max }`: `previous == 0` -> `initial` (capped at max), else
  `min(max, Duration::from_secs_f64(previous.as_secs_f64() * multiplier))`.
  `attempt` is accepted for future use and does not change these rules.
  Random jitter is not provided (document as a limit).
- `retry` uses `std::thread::sleep`; `retry_with_sleep` is the testable core
  (tests record sleep calls and assert no real waiting).
- Tests: first-try success, retries on error until success with fixed wait,
  non-retryable error stops immediately, stop after attempts, stop after
  delay, exponential schedule with cap and multiplier, retry on Ok result
  predicate (retry_if_result style), attempts count in Failure, never-sleep on
  final failure, wait_duration table.

`schedule` (chrono):

```rust
pub type JobId = u64;
pub struct JobInfo { pub id: JobId, pub interval: u32, pub unit: TimeUnit,
    pub at_time: Option<chrono::NaiveTime>, pub tag: Option<String>,
    pub last_run: Option<chrono::DateTime<chrono::Utc>>,
    pub next_run: chrono::DateTime<chrono::Utc> }
pub enum TimeUnit { Seconds, Minutes, Hours, Days, Weeks }
pub enum ScheduleError { InvalidInterval, InvalidAtTime(String), UnknownJob(JobId) }
pub struct Scheduler { /* private */ }
impl Scheduler {
    pub fn new() -> Scheduler; // clock = Utc::now
    pub fn with_clock(clock: impl Fn() -> chrono::DateTime<chrono::Utc> + Send + Sync + 'static) -> Scheduler;
    pub fn every(&mut self, interval: u32) -> JobBuilder<'_>; // 0 -> InvalidInterval at do_run/at
    pub fn run_pending(&mut self) -> Vec<JobId>;          // uses clock
    pub fn run_pending_at(&mut self, now: chrono::DateTime<chrono::Utc>) -> Vec<JobId>;
    pub fn next_run(&self) -> Option<chrono::DateTime<chrono::Utc>>;
    pub fn cancel(&mut self, id: JobId) -> Result<(), ScheduleError>;
    pub fn cancel_tag(&mut self, tag: &str) -> usize;
    pub fn clear(&mut self);
    pub fn jobs(&self) -> Vec<JobInfo>;
    pub fn idle_seconds(&self) -> Option<f64>;
}
pub struct JobBuilder<'a>; // .seconds(), .minutes(), .hours(), .days(), .weeks(),
  // .at("HH:MM") -> Result<JobBuilder, ScheduleError>, .tag(&str),
  // .do_run(f: impl FnMut(&JobInfo) + 'static) -> Result<JobId, ScheduleError>
```

- Units and alignment (Python `schedule` shape): interval 1..=u32::MAX; 0 is
  `InvalidInterval`. For minutes/hours, intervals run on the unit boundary:
  the next run is the earliest boundary strictly after the reference time that
  is a multiple of the interval counted from midnight (for minutes/hours) —
  pin simpler rules and test them:
  - Seconds/Minutes/Hours: `next = reference + interval * unit`; if the job
    has `at_time` and the unit is Days or Weeks only (see below); on
    `run_pending_at(now)`, if `now >= next_run` the job runs once and
    reschedules `next_run` by repeatedly adding `interval * unit` until it is
    strictly greater than `now` (so missed runs collapse into one execution).
  - Days: without `at_time`, `next = reference + interval days`; with
    `at("HH:MM")`, `next` is the first datetime at that UTC time strictly after
    the reference whose day offset from the reference date is a multiple of
    the interval (offset 0 allowed if the time is still in the future; for
    weeks count whole 7-day periods from the reference date, same weekday as
    the reference date). Weeks: `7 * interval` days, same alignment rule.
    Days with `at_time` therefore fire daily regardless of what time the job
    was created; seconds/minutes/hours jobs align to the creation clock.
  - Creation uses `scheduler.clock()` as the reference; on run, rescheduling
    uses the `now` passed to `run_pending_at` as reference for further runs?
    Pin: next_run is always computed by advancing from the previous next_run
    (for fixed intervals) or from `now` (for at_time calendar jobs) until it
    is strictly greater than `now`. Tests use fixed clocks/`run_pending_at`.
- `run_pending_at(now)`: run due jobs (`next_run <= now`) in id order, call
  their closures with a `JobInfo` snapshot (with updated `last_run = Some(now)`
  and new `next_run`), update state, return ids that ran. `run_pending()` is
  the same with the clock. Job closures are `FnMut` and may not borrow the
  scheduler (for example capture an `Arc<AtomicUsize>` counter); tests record
  runs this way. `next_run()` is the earliest pending job's next run.
- `cancel` returns `UnknownJob` for missing ids; `cancel_tag` removes matching
  jobs and returns the count; `clear` removes all; `jobs` sorted by id;
  `idle_seconds` = earliest next_run minus clock (seconds as f64, `None` when no
  jobs; negative clamped to 0? pin: raw difference, may be negative if clock
  moved past next_run? pin to `0.0` when <= 0).
- Tests: every unit, interval accumulation, at("HH:MM") days/weeks alignment
  and validation (`at` rejects 24:00, `9:00` accepted? pin: `HH:MM` with 0..=23
  hours and 0..=59 minutes, one- or two-digit hour accepted), invalid
  interval/tag/time errors, multiple jobs order, closures run, missed runs
  collapse, cancel/cancel_tag/clear, next_run/idle_seconds, fixed clock.

### W2-F · `transitions` + `more-itertools` (ports python-transitions and more-itertools)

`transitions`:

```rust
pub trait StateMachineModel {
    fn get_state(&self) -> &str;
    fn set_state(&mut self, state: &str);
}
#[derive(Debug, Clone, PartialEq)]
pub struct StateRecord { pub state: String, pub extra: std::collections::BTreeMap<String, serde_json::Value> }
impl StateRecord { pub fn new(initial: &str) -> StateRecord; }
impl StateMachineModel for StateRecord { /* state field */ }
pub type EventData = serde_json::Value;
pub enum MachineBuildError { EmptyState(String), EmptyTrigger(String), MissingTransitionState { trigger: String, state: String }, OrderedMismatch(String) }
pub enum TriggerError { UnknownTrigger(String), InvalidState(String) }
pub struct Machine<M: StateMachineModel> { /* private */ }
impl<M: StateMachineModel> Machine<M> {
    pub fn builder() -> MachineBuilder<M>;
}
```

Contract for `transitions` (use this exact builder shape):

```rust
pub struct MachineBuilder<M: StateMachineModel> { /* private */ }
impl<M: StateMachineModel> MachineBuilder<M> {
    pub fn new() -> Self;
    pub fn state(self, name: &str) -> Self;
    pub fn transition(self, trigger: &str, source: &str, dest: &str) -> Self;
    pub fn condition<F>(self, trigger: &str, f: F) -> Self
        where F: Fn(&M, &EventData) -> bool + Send + Sync + 'static;
    pub fn unless<F>(self, trigger: &str, f: F) -> Self
        where F: Fn(&M, &EventData) -> bool + Send + Sync + 'static;
    pub fn before<F>(self, trigger: &str, f: F) -> Self
        where F: Fn(&mut M, &EventData) -> bool + Send + Sync + 'static;
    pub fn after<F>(self, trigger: &str, f: F) -> Self
        where F: Fn(&M, &EventData) + Send + Sync + 'static;
    pub fn on_enter<F>(self, state: &str, f: F) -> Self
        where F: Fn(&M, &EventData) + Send + Sync + 'static;
    pub fn on_exit<F>(self, state: &str, f: F) -> Self
        where F: Fn(&M, &EventData) + Send + Sync + 'static;
    pub fn prepare<F>(self, trigger: &str, f: F) -> Self
        where F: Fn(&mut M, &EventData) + Send + Sync + 'static;
    pub fn build(self) -> Result<Machine<M>, MachineBuildError>;
}
impl<M: StateMachineModel> Machine<M> {
    pub fn states(&self) -> Vec<&str>;
    pub fn triggers(&self) -> Vec<&str>;
    pub fn get_triggers(&self, model: &M) -> Vec<&str>; // triggers with a transition from model's state
    pub fn trigger(&self, trigger: &str, model: &mut M, data: &EventData) -> Result<bool, TriggerError>;
}
```

- Builder methods may be called repeatedly; `transition(trigger, source, dest)`
  registers `source` and `dest` as states if not yet registered and records a
  transition for `(trigger, source) -> dest` (last declaration wins for the
  same trigger+source pair; `get_triggers` returns triggers in first-seen
  order with a transition from the current state). `condition`, `unless`,
  `before`, `after`, `prepare` apply to all transitions of that trigger
  (multiple calls accumulate in order); `on_enter`/`on_exit` apply per state
  (accumulate). `build()` validates: at least one state, non-empty state and
  trigger names, every trigger has at least one transition, and rejects
  callbacks for unknown trigger/state with `MissingTransitionState` (name
  carries trigger/state). On `build`, states keep registration order, triggers
  keep first-seen order.
- `trigger`: if trigger unknown -> `UnknownTrigger`; if the model's current
  state is not a registered state -> `InvalidState`; if no transition for
  `(trigger, current_state)` -> return `Ok(false)` (nothing happens). Evaluate
  in this order: `prepare` callbacks (mutate model; can run every attempt),
  conditions (all must return true), unless callbacks (none may return true),
  `before` callbacks (all must return true; false aborts). If rejected return
  `Ok(false)` with NO state change and NO exit/enter/after callbacks. On
  success: `on_exit(current)` callbacks, `set_state(dest)`, `on_enter(dest)`
  callbacks, `after` callbacks, return `Ok(true)`. Callback order within each
  group is registration order. The state passed to callbacks is the model's
  state at that moment (exit sees old state, enter/after see new state).
- `get_triggers` order: first-seen trigger order, only triggers with a
  transition whose source equals the model's current state. `triggers()`
  returns all triggers in first-seen order; `states()` all states in
  registration order.
- Tests with `StateRecord` and a custom model; a callback-order log in
  `extra` (`serde_json::json!`); conditions/unless/prepare/before abort paths;
  ordered transitions via multiple `.transition` calls; unknown
  trigger/invalid state; last declaration wins; build validation errors;
  multiple transitions; get_triggers before/after.

`more-itertools` (free generic functions, no dependencies):

```rust
pub fn chunked<T: Clone>(items: &[T], size: usize) -> Vec<Vec<T>>;       // size 0 -> []
pub fn windowed<T: Clone>(items: &[T], n: usize) -> Vec<Vec<T>>;          // n 0 -> []
pub fn pairwise<T: Clone>(items: &[T]) -> Vec<(T, T)>;
pub fn first_true<T, F>(items: &[T], predicate: F, default: Option<T>) -> Option<T>
    where F: Fn(&T) -> bool;
pub fn unique_everseen<T: Eq + std::hash::Hash + Clone>(items: &[T]) -> Vec<T>;
pub fn unique_justseen<T: Eq + Clone>(items: &[T]) -> Vec<T>;
pub fn partition<T: Clone, F>(items: &[T], predicate: F) -> (Vec<T>, Vec<T>) where F: Fn(&T) -> bool;
pub fn roundrobin<T: Clone>(lists: &[Vec<T>]) -> Vec<T>;                  // cycles until all exhausted
pub fn flatten<T: Clone>(lists: &[Vec<T>]) -> Vec<T>;
pub fn grouper<T: Clone>(items: &[T], n: usize, fill: T) -> Vec<Vec<T>>;  // n 0 -> []
pub fn sliding_sum<T>(items: &[T], n: usize) -> Vec<T> where T: Clone + std::ops::Add<Output = T> + Default; // optional
pub fn take<T: Clone>(items: &[T], n: usize) -> Vec<T>;
pub fn drop_n<T: Clone>(items: &[T], n: usize) -> Vec<T>;
```

- Pin the semantics: `chunked` last chunk may be shorter; `windowed` returns
  overlapping windows of length `n` (empty when `items.len() < n`); `pairwise`
  consecutive pairs; `first_true` returns the first matching item (cloned) or
  `default`; `unique_everseen` keeps first occurrences in order;
  `unique_justseen` removes consecutive duplicates only; `partition` returns
  `(matching, non_matching)` preserving order; `roundrobin` takes one item
  from each list in turn, skipping exhausted lists (supports different
  lengths); `flatten` concatenates; `grouper` pads the last group with `fill`
  and panics? no: `n == 0` returns `[]`; `take`/`drop_n` clamp to length.
- Tests for each function with empty/single/multi inputs, order, duplicates,
  unequal lengths, `n == 0`, and type variety (`i32`, `&str`, `String`).

---

## Wave 3 — HTML, Markdown, tables, feeds, JSON Schema, config

### W3-A · `bleach` (ports bleach)

```rust
pub struct Cleaner { /* private */ }
impl Cleaner {
    pub fn new() -> Cleaner; // defaults below
    pub fn tags(self, tags: &[&str]) -> Cleaner;              // replace allowed tag set
    pub fn add_tags(self, tags: &[&str]) -> Cleaner;           // add allowed tags
    pub fn attributes(self, tag: &str, attrs: &[&str]) -> Cleaner; // replace attrs for tag
    pub fn add_attributes(self, tag: &str, attrs: &[&str]) -> Cleaner;
    pub fn protocols(self, protocols: &[&str]) -> Cleaner;    // default http, https, mailto
    pub fn strip(self, strip: bool) -> Cleaner;               // default false
    pub fn strip_comments(self, strip: bool) -> Cleaner;      // default true
    pub fn clean(&self, html: &str) -> String;
}
pub fn clean(html: &str) -> String; // Cleaner::new().clean(html)
```

- Defaults: allowed tags `a, abbr, acronym, b, blockquote, code, em, i, li,
  ol, strong, ul`; allowed attributes `a: [href, title]`; protocols `http,
  https, mailto`; `strip = false` (disallowed tags are escaped as text);
  `strip_comments = true` (comments removed; when false comments are escaped
  as text). Void HTML tags (`br, hr, img, input, meta, link`) are recognized
  for closing-tag handling.
- Tokenizer: scan HTML tolerantly. Text is copied, with raw `<`, `>`, `&` in
  text handled safely: existing entities (`&amp; &lt; &gt; &quot; &#39;`
  numeric decimal/hex) are preserved; a bare `&` becomes `&amp;`; bare `<`
  starts a tag only when followed by a letter, `/`, `!`, or `?` (otherwise it
  is escaped `&lt;`). Tags: `<tag attr="v" attr2='v' attr3=v flag>`; closing
  `</tag>`, self-closing `/>`; comments `<!-- ... -->`; doctypes `<!...>`;
  processing instructions `<?...?>`. Malformed/unterminated constructs are
  treated as text and escaped.
- Tag names lowercased for matching; allowed tags are emitted lowercase with
  their allowed attributes only (attribute names lowercased). Attribute
  values are entity-decoded for protocol checks, then re-escaped on output
  (`&`, `"`, `<`, `>`); attributes are always emitted double-quoted. URL
  attributes (`href`, `src`, `action`, `cite`, `poster`, `formaction`,
  `background`, `longdesc`, `usemap`, `data`) are kept only when the decoded
  value, after trimming leading/embedded ASCII whitespace and lowercasing the
  scheme before `:`, has either no scheme (relative, `#`, `?`, `/`) or a
  scheme in `protocols`. A disallowed scheme drops the attribute. Events
  (`on*`) and `style` are never allowed unless explicitly listed in attributes
  for that tag (and still protocol filtering applies to URL attributes).
- Disallowed tags: when `strip == true`, remove the tag markers and keep the
  content escaped normally EXCEPT raw script/style/iframe/object/embed content,
  which is removed up to the matching closing tag (case-insensitive) even
  when the tag is allowed? (if `script` is in the allowed tags list, emit it as
  allowed). When `strip == false`, escape the tag markers (`&lt;` and `&gt;`)
  and keep attributes as text; for disallowed `script`/`style`, also escape
  their raw content (no tag execution possible). Allowed closing tags are
  emitted only when the last open allowed tag matches (or generally emit
  `</tag>` for allowed tags); unmatched disallowed closing tags are removed or
  escaped with the tag.
- `escape(text)` helper not required. Tests: each default tag, attributes on
  `a`, `javascript:`/`data:`/`vbscript:` href removed, `mailto:`/`https:`
  kept, relative href kept, case-insensitive tags/handlers, unquoted/single
  quoted attrs, entity in attribute, comments removed and escaped, script and
  style content removed (strip and escape modes), disallowed tags strip vs
  escape, bare `<`/`&` escaping/entity preservation, unclosed tag, custom
  tags/attributes/protocols/strip settings, output never contains `<script`.

### W3-B · `markupsafe` + `markdown` (ports MarkupSafe and Python-Markdown)

`markupsafe` (no dependencies):

```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Markup(String);
impl Markup {
    pub fn new(trusted: &str) -> Markup;             // raw trusted HTML, no escaping (Markup(...))
    pub fn escape(value: &str) -> Markup;            // escape & < > " '
    pub fn escape_silent(value: Option<&str>) -> Markup; // None -> empty Markup
    pub fn as_str(&self) -> &str;
    pub fn push_str(&mut self, value: &str);         // escape then append
    pub fn push_markup(&mut self, value: &Markup);   // append trusted HTML raw
    pub fn join(items: &[Markup], sep: &Markup) -> Markup;
    pub fn len(&self) -> usize; pub fn is_empty(&self) -> bool;
}
pub fn escape(value: &str) -> Markup; // '&' -> "&amp;", '<' -> "&lt;", '>' -> "&gt;", '"' -> "&#34;", '\'' -> "&#39;"
impl std::fmt::Display for Markup; impl From<&str> for Markup? (not required)
```

- Escaping order must not double-escape: replace `&` first, then `<`, `>`,
  `"`, `'` exactly as above (`&#34;` / `&#39;` decimal numeric entities, the
  MarkupSafe form). `escape` of already escaped text double-escapes (document
  that Markup values must be used to avoid double escaping). `Markup` values
  are trusted HTML; all appends through `push_str` escape. Tests every
  character, combined strings, `escape_silent(None)`, join, push behaviors,
  Display/as_str/len, unicode.

`markdown` (depends on path `markupsafe`; import it for escaping):

```rust
pub struct Markdown { /* private */ }
impl Markdown {
    pub fn new() -> Markdown;                  // tables off
    pub fn tables(self, enabled: bool) -> Markdown;
    pub fn render(&self, input: &str) -> String;
}
pub fn to_html(input: &str) -> String; // Markdown::new().render(input)
```

- Block syntax (in this precedence): fenced code blocks (```` ```lang ```` or
  `~~~`; content escaped, `</code></pre>` preceded by newline, optional
  `class="language-LANG"` when an info string is present), ATX headings
  `#`..`######` (closing `#`s stripped), blockquotes `> ` (recursively render
  inner blocks, wrapping in `<blockquote>\n...\n</blockquote>`), unordered
  lists `- ` / `* ` / `+ ` and ordered lists `1. ` (li items with inline
  rendering; loose/tight handling: pin each list as
  `<ul>\n<li>...</li>\n</ul>`), horizontal rules (`---`, `***`, `___` on a
  line alone), pipe tables when `tables(true)` (header row, delimiter row of
  `---`/`:---`/`---:`/`:---:` setting left/center/right alignment, body rows;
  output `<table>\n<thead>\n<tr>\n<th>..</th>\n</tr>\n</thead>\n<tbody>...`);
  indented code blocks (4 spaces) -> `<pre><code>...\n</code></pre>`; raw HTML
  blocks (line starting with `<` + tag/comment) passed through unchanged; all
  other consecutive non-blank lines form a paragraph `<p>...</p>` (blank line
  separation; single newline inside a paragraph becomes `\n` or `<br>` only
  for two trailing spaces — pin: two trailing spaces become `<br>\n`, other
  newlines a space? Python-Markdown keeps newline as `\n` in output; pin:
  single newline kept as `\n`, line with two trailing spaces becomes `<br>\n`).
- Inline syntax: backslash escapes for punctuation characters; inline code
  with arbitrary backtick runs (content HTML-escaped, no inline parsing);
  images `![alt](src "title")`; links `[text](url "title")` (title optional,
  emitted as ` title="..."`; URLs are attribute-escaped, not scheme-filtered);
  autolinks `<https://...>` and `<mailto:...>`? optional; strong `**`/`__`,
  emphasis `*`/`_` (word-boundary rule for `_` inside words per CommonMark?
  pin: `_` does not emphasize inside words, `*` does), strikethrough not
  supported by default (document limit). Text is HTML-escaped with `& < >`;
  quotes in text are not escaped. Inline nesting: code first, then images,
  links, strong, emphasis; preserve output exactness with pinned tests.
- Pinned exact outputs for tests (add more as needed): `# Hello` →
  `<h1>Hello</h1>`; `Hello **world** and *you*` →
  `<p>Hello <strong>world</strong> and <em>you</em></p>`; fenced code with
  language `rust` → `<pre><code class="language-rust">fn main() {}\n</code></pre>`;
  `- a\n- b` → `<ul>\n<li>a</li>\n<li>b</li>\n</ul>`; blockquote; link with
  title; escaping `<` in paragraph; table with alignment classes?
  pin table cells `<th align="right">` for right-aligned columns or `style`?
  Use `align="left|center|right"` attributes on `<th>`/`<td>` only when the
  delimiter specifies alignment (omit attribute for default). Document limits
  (no reference links, no footnotes, no nested lists, no raw HTML sanitizer —
  raw HTML passes through; pair with `bleach`).
- Tests: each block and inline construct, combinations, escaping, whitespace,
  tables on/off, empty input -> `""`, nested emphasis, link/image titles,
  raw HTML passthrough, fenced code escaping, CRLF input normalized.

### W3-C · `tabulate` (ports tabulate)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableFormat { Plain, Simple, Github, Grid, Pipe, Html }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment { Left, Right, Center }
pub enum TabulateError { ColumnCountMismatch { row: usize, expected: usize, got: usize }, InvalidFormat(String) }
pub struct Table { /* private */ }
impl Table {
    pub fn new(rows: &[Vec<String>]) -> Table;
    pub fn headers(self, headers: &[&str]) -> Table;
    pub fn format(self, format: TableFormat) -> Table; // default Plain? default Simple? pin default Github? default Plain (no borders) -> use Github-like? pin default Plain
    pub fn align(self, align: Alignment) -> Table;      // override column alignment for all columns
    pub fn align_columns(self, aligns: &[Alignment]) -> Table; // per column, shorter list leaves rest auto
    pub fn tabulate(&self) -> Result<String, TabulateError>;
}
pub fn tabulate(rows: &[Vec<String>], headers: Option<&[&str]>) -> Result<String, TabulateError>;
```

- Input model: rows are cells as strings; optional headers; every row must
  have the same number of cells as headers (if headers present) or as the
  first row; mismatch is `ColumnCountMismatch` with 1-based row number
  (`row` = 1 for the first data row) and expected/got; empty rows with no
  headers yield `""`. Default alignment: per column, if every non-empty cell
  in that column (and the header if present) parses as a number (`i64`/`f64`,
  optional leading `-`/`+`, no spaces) -> `Right`, otherwise `Left`. Column
  width = max display width in chars (Unicode chars, simple `.chars().count()`,
  documented limit) of headers and cells. Padding: cells padded with spaces to
  the column width; padded header uses the same alignment as its column.
- Pinned exact outputs for `headers = ["Name", "Age"]`,
  `rows = [["Alice", "30"], ["Bob", "7"]]` (Age column is numeric -> Right,
  Name column -> Left; widths: Name column = 5, Age column = 3), no trailing
  newline. Cells are padded to the column width according to alignment, so
  the Name column cells are `"Name "`, `"Alice"`, `"Bob  "`; the Age column
  cells are `"Age"`, `" 30"`, `"  7"`. Columns in text formats are joined by
  two spaces.
  - `Plain`: header line, then data lines; no separator line and no borders.
    Lines: `"Name   Age"`, `"Alice   30"`, `"Bob      7"`.
  - `Simple`: header line, a dash separator line (width 5 and width 3 joined
    by two spaces), then data lines: `"Name   Age"`, `"-----  ---"`,
    `"Alice   30"`, `"Bob      7"`.
  - `Github`: every row line is `"| " + padded cells joined by " | " + " |"`.
    Header `"| Name  | Age |"`, separator `"| ----- | --- |"`, rows
    `"| Alice |  30 |"` and `"| Bob   |   7 |"`.
  - `Grid`: a border is `"+"` + each column's `width + 2` dashes joined by
    `"+"` + `"+"` (for the sample: `"+-------+-----+"`). Output a border,
    the header row, a border, then each data row followed by a border (a full
    grid: header, border, `"| Alice |  30 |"`, border, `"| Bob   |   7 |"`,
    border; without headers: border, row, border, row, border).
  - `Pipe`: like `Github` for header and data rows, but the separator cells
    carry alignment markers and are exactly `width` characters: Left
    `":" + "-"*(width-1)` (`":----"` for 5), Right `"-"*(width-1) + ":"`
    (`"--:"` for 3), Center `":" + "-"*(width-2) + ":"` when width >= 2
    (for width 1 a single `":"`). Separator cells use the column alignment
    (explicit or detected). Sample: `"| Name  | Age |"`,
    `"| :---- | --: |"`, `"| Alice |  30 |"`, `"| Bob   |   7 |"`.
  - `Html`: `<table>\n<thead>\n<tr>\n<th align="left">Name</th>\n<th align="right">Age</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td align="left">Alice</td>\n<td align="right">30</td>\n</tr>\n<tr>\n<td align="left">Bob</td>\n<td align="right">7</td>\n</tr>\n</tbody>\n</table>`.
    Every `th`/`td` carries `align="left|right|center"`; cell text is
    HTML-escaped (`& < > "`); emit `<thead>` only when headers are present
    and non-empty, and `<tbody>` only when there is at least one data row.
- Multiple tables: no trailers; every format joins lines with `\n` (no trailing
  newline). `Simple`/`Plain`/`Github`/`Grid`/`Pipe` separator width follows
  column widths. `Grid` with no headers: top border, rows separated by borders,
  bottom border. `Github`/`Pipe`/`Grid` without headers: no separator line;
  `Pipe` separator only with headers. `Html` handles headers optional.
- Tests: pinned outputs for every format with the sample above, per-column
  alignment overrides (center), no headers, empty rows, mismatch errors,
  HTML escaping, numeric detection edge cases (leading +/-, floats, empty
  cells), unicode widths, explicit align_columns shorter list.

### W3-D · `feedparser` (ports feedparser)

```rust
pub enum FeedType { Rss2, Atom10 }
pub enum FeedError { MalformedXml(String), NotAFeed, Unsupported(String) }
#[derive(Debug, Clone, PartialEq)]
pub struct Enclosure { pub url: String, pub mime_type: Option<String>, pub length: Option<u64> }
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Entry {
    pub title: Option<String>, pub link: Option<String>, pub summary: Option<String>,
    pub content: Option<String>, pub id: Option<String>,
    pub published: Option<chrono::DateTime<chrono::Utc>>,
    pub updated: Option<chrono::DateTime<chrono::Utc>>,
    pub authors: Vec<String>, pub categories: Vec<String>, pub enclosures: Vec<Enclosure>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Feed {
    pub feed_type: FeedType, pub title: Option<String>, pub link: Option<String>,
    pub description: Option<String>, pub language: Option<String>,
    pub updated: Option<chrono::DateTime<chrono::Utc>>,
    pub published: Option<chrono::DateTime<chrono::Utc>>,
    pub authors: Vec<String>, pub categories: Vec<String>, pub entries: Vec<Entry>,
}
pub fn parse(xml: &str) -> Result<Feed, FeedError>;
```

- XML tokenizer (UTF-8 input, no DTD/entity expansion beyond the five XML
  entities and numeric character references `&#N;`/`&#xH;`; CDATA sections
  read as text; comments and processing instructions skipped; attributes with
  double or single quotes; element names with optional namespace prefixes
  matched by their local name after `:` lowercased? keep XML names
  case-sensitive for known lowercase feed elements; namespace prefixes
  stripped for matching). Well-formedness: mismatched/unclosed tags ->
  `MalformedXml`; unknown XML that is neither an RSS `<rss>` document nor an
  Atom `<feed>` -> `NotAFeed`.
- RSS 2.0: root `<rss version="2.0"><channel>` (accept `<rdf:RDF>`? no ->
  `Unsupported`). Channel fields: `<title>`, `<link>`, `<description>`,
  `<language>`, `<pubDate>`, `<lastBuildDate>` (→ `updated`), `<managingEditor>`
  or `<author>`? (authors: `<managingEditor>` text as one author if present),
  `<category>` (repeatable), `<item>` entries: `<title>`, `<link>`,
  `<description>` (→ `summary`), `<content:encoded>` (→ `content`, local name
  `encoded`), `<guid>` (→ `id`; `<guid isPermaLink="false">` still id),
  `<pubDate>` (→ `published`; also `updated` if no other date), `<dc:creator>`
  (local name `creator` → authors entry), `<author>` (→ authors), `<category>`,
  `<enclosure url="..." type="..." length="..."/>` (length parse u64 if valid).
  HTML inside `<description>`/`<content:encoded>` (CDATA or escaped) is kept
  as text (entity-decoded) unchanged, e.g. `<![CDATA[<p>Hi</p>]]>` → `<p>Hi</p>`.
- Atom 1.0: root `<feed>` (with or without `xmlns`): `<title>`, `<subtitle>`
  or `<tagline>` (→ description), `<id>`, `<updated>`, `<link href="..."
  rel="alternate|self|...">` (feed link = first `rel="alternate"` or
  `rel` absent, else first link; entries same, entry link = alternate/first;
  ignore self/enclosure links for `link`), `<author><name>..</name></author>`
  (authors = name text; also accept `<author>` with direct text), `<category
  term="...">` (→ categories). Entries `<entry>`: `<title>`, `<link>`,
  `<summary>` (→ summary), `<content>` (→ content; text/CDATA or escaped
  HTML; ignore `src`-only content), `<id>` (→ id), `<published>` (→
  published), `<updated>` (→ updated; if published missing, published stays
  None; document), `<author><name>`, `<category term>`, `<link rel="enclosure"
  href="..." type="..." length="...">` (→ enclosures).
- Text extraction: leaf text is entity-decoded and trimmed of surrounding
  ASCII whitespace; inner XML markup that is not CDATA/escaped text: for
  Atom `<title type="html">`/`<summary type="html">`/`<content type="html">`
  the raw inner markup is preserved as text (serialize child elements back to
  text with attributes and closing tags? simpler: collect raw character data
  including markup? Pin: for elements containing child elements, flatten their
  text content; tests use CDATA or escaped HTML for markup). Keep this simple
  and document limits.
- Dates: RSS `pubDate`/`lastBuildDate` RFC 2822 (weekday optional, comments?
  no, named zones GMT/UT/EST/EDT/CST/CDT/MST/MDT/PST/PDT and numeric ±HHMM);
  Atom RFC 3339 (`Z` or ±HH:MM, fractional seconds). Unparseable dates become
  `None` (never fail the feed); naive dates without zone are `None`.
- Tests: full RSS2 and Atom1 documents with all fields and multiple entries,
  CDATA and entity decoding, numeric character refs, namespaces (`atom:`,
  `dc:`, `content:`), single-quoted attributes, self-closing enclosure,
  dates with offsets and invalid dates → None, missing optional fields,
  malformed XML (unclosed/mismatched tags) errors, non-feed XML -> NotAFeed,
  unsupported root (rdf) -> Unsupported, empty feed with no entries,
  whitespace trimming.

### W3-E · `jsonschema` (ports jsonschema)

```rust
pub enum SchemaError { InvalidSchema(String), UnknownRef(String), RecursionLimit }
pub enum ValidationError? // name it ValidationFailure to avoid clash with thiserror::Error derives
pub struct ValidationFailure { pub path: String, pub message: String }
impl std::fmt::Display for ValidationFailure; // "<path>: <message>"
pub struct Schema { /* private */ }
impl Schema {
    pub fn compile(schema: &serde_json::Value) -> Result<Schema, SchemaError>;
    pub fn validate(&self, instance: &serde_json::Value) -> Result<(), ValidationFailure>;
}
pub fn validate(schema: &serde_json::Value, instance: &serde_json::Value)
    -> Result<(), ValidationFailure>;
```

- `compile` validates the schema itself: schema must be an object or boolean;
  unknown `$ref` -> `UnknownRef`; malformed keyword values (for example
  `required` not an array of strings, `type` not a string/array of known type
  names, `pattern` invalid regex, numeric bounds not numbers, `properties` not
  an object, `items` not schema/array, `allOf`/`anyOf`/`oneOf` not arrays) ->
  `InvalidSchema`. Local references only: `#/$defs/...` and
  `#/definitions/...` (JSON Pointer into the root schema, `~0`/`~1` unescape);
  remote refs -> `UnknownRef` (document limit). Resolve refs eagerly into a
  schema registry; detect reference cycles and allow them at validation time
  with a depth limit of 128 nested `$ref` evaluations (`RecursionLimit`
  returned as a `SchemaError::RecursionLimit` from `compile`? validation can't
  return SchemaError; pin: cycles are allowed at compile time, validation
  tracks recursion depth and treats exceeding 64 as "not matching"? Better:
  `validate` returns `Result<(), ValidationFailure>`; cyclic refs that recurse
  beyond depth 64 produce a `ValidationFailure { path, message: "recursion
  limit exceeded" }`; compile only rejects refs that cannot be resolved).
- Validation keywords (draft 7/2020-12 subset): `type` (`null`, `boolean`,
  `object`, `array`, `number`, `string`, `integer`; integer means a JSON number
  with zero fractional part, e.g. `1.0` counts as integer), `enum`, `const`,
  `required`, `properties`, `additionalProperties` (bool or schema; applies to
  keys not in `properties` and not matching `patternProperties`),
  `patternProperties` (regex on keys), `propertyNames`? optional skip,
  `minProperties`, `maxProperties`, `dependentRequired`? optional,
  `items` (schema or tuple array), `prefixItems` (2020-12 tuple),
  `additionalItems` (draft 7 bool/schema; applies with tuple `items`),
  `minItems`, `maxItems`, `uniqueItems`, `contains`? optional,
  `minLength`/`maxLength` (Unicode scalar count), `pattern` (unanchored regex
  search), `minimum`, `maximum`, `exclusiveMinimum`, `exclusiveMaximum`
  (numbers; draft 2020-12 numeric form; draft 7 boolean form also accept? pin:
  numeric only, reject boolean with `InvalidSchema`), `multipleOf` (number >
  0; floating tolerance: use remainder with 1e-9 epsilon or exact f64 modulo
  check |rem| < 1e-9 * multiple), `allOf`, `anyOf`, `oneOf`, `not`,
  `if`/`then`/`else` (if schema matches, validate then; else validate else;
  absent then/else pass), `format` (annotation only, ignored), `title`,
  `description`, `default`, `$schema`, `$id`, `$comment`, `$defs`,
  `definitions`, `$ref` (siblings of `$ref` are ignored in draft 7; document
  that siblings are ignored).
- Error reporting: return the first failure found in deterministic order
  matching the order keywords are listed/processed: object keywords in order
  `type`, `const`, `enum`, `$ref`/allOf/anyOf/oneOf/not/if-then-else,
  `required`, properties/patternProperties/additionalProperties,
  min/maxProperties; array keywords `type`, `const`, `enum`, `minItems`,
  `maxItems`, `uniqueItems`, items/prefixItems/additionalItems/contains;
  string: `type`, `const`, `enum`, `minLength`, `maxLength`, `pattern`;
  number: `type`, `const`, `enum`, `multipleOf`, minimum/maximum/exclusive;
  boolean/null: `type`. (A type mismatch stops further checks for that
  instance.) `path` is `$` for the root, then `.key` for identifier-like keys
  and `['key']`? pin JSONPath-like: root `$`; object member append `.key`
  when key matches `[A-Za-z_][A-Za-z0-9_]*`, else `['escaped']` (single quotes
  escaped as `\'`); array element append `[N]`. Messages are short
  human-readable strings (pin exact messages for the main keywords, e.g.
  `"expected type string"`, `"missing required property 'name'"`,
  `"'x' is not one of [..]"`? tests should assert `path` exactly and message
  contains the keyword's key detail; contract requires exact paths and
  non-empty descriptive messages, and pins `"is not of type \"<type>\""`-style
  minimal format? Use clear messages you document in README).
- Boolean schemas: `true` accepts everything, `false` rejects with message
  `"schema is false"` at the current path.
- Tests: each keyword pass/fail, nested object/array paths, every type name
  and integer 1.0, enum/const deep equality, required/extra properties,
  patternProperties + additionalProperties interaction, tuple items and
  prefixItems, uniqueItems deep equality, contains if implemented, allOf /
  anyOf / oneOf counts, not, if/then/else, local $ref to $defs and definitions
  with escaped pointer tokens (`~0`/`~1`), unknown ref error, invalid schema
  errors, regex pattern invalid error, depth limit, boolean schemas, format
  ignored.

### W3-F · `dotenv` + `configparser` (ports python-dotenv and stdlib configparser)

`dotenv`:

```rust
pub enum DotenvError { MalformedLine { line: usize, message: String }, Interpolation(String), Io(std::io::Error) }
pub fn parse_str(input: &str) -> Result<std::collections::BTreeMap<String, String>, DotenvError>;
pub fn parse_str_with_env(input: &str, env: &std::collections::BTreeMap<String, String>)
    -> Result<std::collections::BTreeMap<String, String>, DotenvError>;
pub fn load_dotenv(path: impl AsRef<std::path::Path>)
    -> Result<std::collections::BTreeMap<String, String>, DotenvError>;
```

- Grammar (python-dotenv shape): lines separated by `\n` or `\r\n`; blank
  lines and lines whose first non-space char is `#` are ignored; optional
  leading `export ` (followed by whitespace); `KEY=VALUE` where KEY is trimmed
  and must match `[A-Za-z_][A-Za-z0-9_.-]*` (error otherwise); whitespace
  around `=` is trimmed; value forms: unquoted (trimmed, `#` starts an inline
  comment when preceded by whitespace, `\#` escapes), single-quoted
  (literal, no escapes/interpolation, may span lines, trailing `#` comment
  after closing quote allowed), double-quoted (supports `\n`, `\t`, `\r`,
  `\\`, `\"`, `\$` escapes, may span lines, interpolation enabled). Unquoted
  values also support interpolation and escapes? pin: unquoted supports
  interpolation and `\#`, other backslashes literal. Unterminated quoted value
  at EOF -> `MalformedLine { line: <opening line> }`. A line without `=` (and
  not blank/comment/export malformed) -> `MalformedLine`.
- Interpolation (enabled by default): `${NAME}` and `$NAME` (name
  `[A-Za-z_][A-Za-z0-9_]*`) inside unquoted and double-quoted values; look up
  earlier definitions first, then `env` (`parse_str` has empty env); missing
  variable expands to empty string; `\$` escapes; single-quoted values are
  never interpolated. Interpolation recursion: values are substituted once
  using already-resolved earlier values (no cyclic lookup). `${NAME:-default}`
  not supported (document limit).
- Duplicate keys: last definition wins in the map; interpolation of a later
  value sees the latest earlier definition. Empty input -> empty map. A key
  with no `=` is an error. `load_dotenv` reads the file as UTF-8
  (`Io` error on read failure; invalid UTF-8 -> `MalformedLine`? pin:
  `Io(std::io::Error::new(InvalidData, ...))` or add variant `Utf8`; use
  `Io` with `std::io::ErrorKind::InvalidData`), then parses with empty env.
- Tests: simple pairs, comments inline and whole-line, blank/CRLF, `export`,
  single/double quotes, escapes, multiline quoted values, interpolation with
  `${}`/`$`/`\$`, env precedence, single-quoted no interpolation, missing
  variable empty, malformed lines with line numbers, bad key, unterminated
  quote, duplicate keys, load_dotenv from a temp file (cleanup).

`configparser`:

```rust
pub enum ConfigParserError {
    Parse(String), DuplicateSection(String), DuplicateOption { section: String, option: String },
    NoSection(String), NoOption { section: String, option: String },
    Interpolation { section: String, option: String, message: String },
    InvalidValue { option: String, value: String, expected: &'static str },
}
pub struct ConfigParser { /* private */ }
impl ConfigParser {
    pub fn new() -> ConfigParser;
    pub fn read_str(&mut self, input: &str) -> Result<(), ConfigParserError>;
    pub fn sections(&self) -> Vec<String>;
    pub fn has_section(&self, section: &str) -> bool;
    pub fn options(&self, section: &str) -> Result<Vec<String>, ConfigParserError>; // includes inherited DEFAULT options, sorted
    pub fn has_option(&self, section: &str, option: &str) -> Result<bool, ConfigParserError>;
    pub fn get_raw(&self, section: &str, option: &str) -> Result<Option<String>, ConfigParserError>;
    pub fn get(&self, section: &str, option: &str) -> Result<Option<String>, ConfigParserError>;
    pub fn get_int(&self, section: &str, option: &str) -> Result<Option<i64>, ConfigParserError>;
    pub fn get_float(&self, section: &str, option: &str) -> Result<Option<f64>, ConfigParserError>;
    pub fn get_bool(&self, section: &str, option: &str) -> Result<Option<bool>, ConfigParserError>;
    pub fn set(&mut self, section: &str, option: &str, value: &str) -> Result<(), ConfigParserError>;
    pub fn add_section(&mut self, section: &str) -> Result<(), ConfigParserError>;
    pub fn remove_section(&mut self, section: &str) -> bool;
    pub fn remove_option(&mut self, section: &str, option: &str) -> Result<bool, ConfigParserError>;
    pub fn write_string(&self) -> String;
}
```

- INI shape: `[section]` headers (whitespace trimmed; empty section name ->
  `Parse`); option lines `key = value` or `key: value` (first `=` or `:` not
  inside the key splits; key trimmed and lowercased); comments start with `#`
  or `;` at the beginning of a line (after optional whitespace); blank lines
  ignored; indented continuation lines append to the previous option's value
  joined with `\n` (after stripping the leading indentation and the first
  line's value trimmed right; continuation value trimmed? pin: strip leading
  indentation and trailing whitespace, join with `\n`). No option before any
  section -> `Parse`. Default section name `DEFAULT` is case-sensitive for
  the section header? Python default `default_section='DEFAULT'`; pin exact
  `DEFAULT`. Duplicate section header -> `DuplicateSection`; duplicate option
  in the same section -> `DuplicateOption` (strict mode always). Section
  names preserve case; lookups are case-sensitive for section names. Option
  values: strip surrounding whitespace; if the value starts and ends with the
  same quote character (`'` or `"`) and length >= 2, strip the quotes
  (Python BasicInterpolation behavior for quoted? configparser does not strip
  quotes by default; pin: do NOT strip quotes; document limit). `set` creates
  the option in an existing section (error `NoSection` if missing);
  `add_section` errors `DuplicateSection` if it exists; `remove_section`
  returns whether it existed (removing DEFAULT? pin: DEFAULT cannot be
  removed -> return false? better error? keep false); `remove_option` ->
  `NoSection` if section missing, else bool.
- Inheritance: DEFAULT options (from the `[DEFAULT]` section, lowercased keys)
  are visible in every section through `get*`, `options`, `has_option` unless
  overridden by the section. `sections()` excludes `DEFAULT`. `options()`
  excludes DEFAULT-only? Pin: returns the section's own options plus inherited
  DEFAULT option names, sorted. `get_raw` returns the inherited raw value when
  not overridden; unknown section -> `NoSection`; unknown option -> `Ok(None)`
  (not an error) for `get*` and `has_option` returns `Ok(false)`.
- Interpolation (BasicInterpolation): applies in `get` (not `get_raw`) to the
  value after inheritance: `%%` -> `%`; `%(option)s` looks up `option` in the
  same section (including DEFAULT and previously overridden values),
  recursively (with cycle detection -> `Interpolation` error, depth limit 10);
  missing option -> `Interpolation` error; malformed `%` (not `%%` or
  `%(...)s`) -> `Interpolation` error. `set` stores the raw value.
- Typed getters: `get_int` trims and parses `i64` else `InvalidValue` with
  `expected: "integer"`; `get_float` parses `f64` (finite or infinite? accept
  standard f64 syntax, reject NaN/inf? pin: Rust `f64::from_str`, reject
  non-finite with InvalidValue) else `expected: "float"`; `get_bool` accepts
  (case-insensitive) `1/yes/true/on` -> true and `0/no/false/off` -> false,
  else `InvalidValue` with `expected: "boolean"`.
- `write_string`: emits `[DEFAULT]` first only if it has options, then other
  sections in sorted order; options sorted lowercased; `key = value` lines;
  multi-line values (containing `\n`) keep continuation lines indented by one
  space; sections separated by one blank line; output ends with a newline
  when non-empty, empty string when no sections. Round-trip `read_str` of
  `write_string` preserves sections/options/values (interpolation sequences
  written raw).
- Tests: parsing sections/options/separators/comments/continuations/CRLF,
  strict duplicate errors, PARSE errors, DEFAULT inheritance and override,
  interpolation success/escape/missing/cycle, typed getters success/errors,
  no-section/no-option behaviour, set/add/remove, write_string exact and round
  trip.

---

## Wave 4 — passwords, tokens, JWT, routing, HTTP, JSON operations

### W4-A · `passlib` (ports passlib's pbkdf2 handlers)

```rust
pub const DEFAULT_ROUNDS: u32 = 29_000;
pub enum PasslibError {
    MalformedHash(String), InvalidRounds(u32), InvalidSalt, Random(String),
}
pub fn pbkdf2_sha256::hash_password(password: &str) -> Result<String, PasslibError>;
pub fn pbkdf2_sha256::hash_password_with_rounds(password: &str, rounds: u32) -> Result<String, PasslibError>;
pub fn pbkdf2_sha256::hash_password_with_salt(password: &str, rounds: u32, salt: &[u8]) -> Result<String, PasslibError>;
pub fn pbkdf2_sha256::verify_password(password: &str, hash: &str) -> Result<bool, PasslibError>;
pub fn pbkdf2_sha256::verify_and_update(password: &str, hash: &str)
    -> Result<(bool, Option<String>), PasslibError>;
pub fn pbkdf2_sha512::hash_password(password: &str) -> Result<String, PasslibError>;
pub fn pbkdf2_sha512::hash_password_with_rounds(password: &str, rounds: u32) -> Result<String, PasslibError>;
pub fn pbkdf2_sha512::hash_password_with_salt(password: &str, rounds: u32, salt: &[u8]) -> Result<String, PasslibError>;
pub fn pbkdf2_sha512::verify_password(password: &str, hash: &str) -> Result<bool, PasslibError>;
pub fn pbkdf2_sha512::verify_and_update(password: &str, hash: &str)
    -> Result<(bool, Option<String>), PasslibError>;
pub fn identify(hash: &str) -> Option<&'static str>; // "pbkdf2_sha256" | "pbkdf2_sha512"
pub fn needs_update(hash: &str) -> Result<bool, PasslibError>;
```

- Format (passlib pbkdf2): `$pbkdf2-sha256$<rounds>$<salt_ab64>$<checksum_ab64>`
  (and `$pbkdf2-sha512$...`). `rounds` decimal, 1000..=99_999_999 (outside ->
  `InvalidRounds`; malformed -> `MalformedHash`). Salt: 16 random bytes by
  default (use `getrandom`; OS failure -> `Random`), `with_salt` rejects salts
  shorter than 4 bytes or longer than 64 with `InvalidSalt`. Checksum is 32
  bytes for SHA-256, 64 bytes for SHA-512. Both salt and checksum use passlib
  "adapted base64" (`ab64`): standard base64 alphabet with `+` replaced by `.`
  and `=` padding removed on encode; on decode translate `.` back to `+`, add
  padding, and reject any other non-alphabet character. Salt length limits:
  4..=64 bytes.
- PBKDF2: standard PBKDF2-HMAC-SHA256/SHA512 (RFC 8018): `rounds` iterations,
  derive `dklen` = 32 (sha256) / 64 (sha512) bytes with `hmac` + `sha2`.
  Password is used as UTF-8 bytes (no normalization; document limit); empty
  password allowed.
- `hash_password` uses `DEFAULT_ROUNDS` and 16 random salt bytes;
  `hash_password_with_rounds` validates rounds and uses random salt;
  `hash_password_with_salt` validates rounds and salt (deterministic — used
  for format/vector tests). Output has no `=` padding anywhere.
- `verify_password`: parse hash (malformed -> `MalformedHash`), recompute
  PBKDF2 with the stored salt/rounds and compare checksums in constant time;
  wrong password -> `Ok(false)`. `verify_and_update`: if valid and
  `rounds < DEFAULT_ROUNDS`, returns `Ok((true, Some(new_hash)))` (same algorithm,
  fresh salt, `DEFAULT_ROUNDS`); if valid and rounds >= default -> `Ok((true,
  None))`; invalid password -> `Ok((false, None))` (do not rehash).
  `needs_update`: parse hash, Ok(true) when rounds < DEFAULT_ROUNDS.
- `identify`: hash starts with `$pbkdf2-sha256$` -> Some("pbkdf2_sha256"),
  `$pbkdf2-sha512$` -> Some("pbkdf2_sha512"), else None.
- Tests: deterministic `with_salt` outputs for fixed password/salt/rounds
  (assert full `$pbkdf2-sha256$1000$...` and sha512 strings; derive them with
  the pinned algorithm), default hashing format and random salt (two hashes
  differ, both verify), wrong password false, tampered checksum/salt/rounds
  false or error, malformed hashes (missing parts, bad base64 char, wrong
  checksum length, bad rounds), rounds bounds, salt bounds, identify,
  needs_update, verify_and_update with rounds 1000 -> Some(new) that
  verifies and has DEFAULT_ROUNDS, no `=` in output, constant-time compare
  tested indirectly, unicode/empty password.

### W4-B · `fernet` (ports cryptography.fernet — the Fernet spec)

```rust
pub enum FernetError {
    InvalidKey(String), InvalidToken, InvalidTtl, Expired,
    Encryption(String), Random(String),
}
pub struct Fernet { /* private */ }
impl Fernet {
    pub fn generate_key() -> Result<String, FernetError>; // 32 random bytes, url-safe base64 with padding
    pub fn new(key: &str) -> Result<Fernet, FernetError>;
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<String, FernetError>;
    pub fn encrypt_at(&self, plaintext: &[u8], timestamp: u64) -> Result<String, FernetError>;
    pub fn decrypt(&self, token: &str) -> Result<Vec<u8>, FernetError>;
    pub fn decrypt_at(&self, token: &str, ttl: Option<i64>, now: u64) -> Result<Vec<u8>, FernetError>;
    pub fn extract_timestamp(&self, token: &str) -> Result<u64, FernetError>;
}
pub fn decrypt_any_key(keys: &[Fernet], token: &str) -> Result<Vec<u8>, FernetError>; // optional multi-key helper
```

- Key: URL-safe base64 (with `=` padding accepted; also accept missing padding
  for convenience? pin: require valid base64, 32 decoded bytes else
  `InvalidKey`). Split: first 16 bytes = HMAC-SHA256 signing key, last 16
  bytes = AES-128-CBC encryption key.
- Token (Fernet spec): raw bytes =
  `0x80` (version) || `timestamp` (8-byte big-endian u64) || `iv` (16 random
  bytes from `getrandom`) || `ciphertext` || `hmac` (32 bytes), where
  `ciphertext` = AES-128-CBC with PKCS#7 padding of the plaintext using the
  encryption key and IV, and `hmac = HMAC-SHA256(signing_key, version ||
  timestamp || iv || ciphertext)`. Token string is URL-safe base64 WITHOUT
  padding (standard Fernet token encoding; note cryptography's Fernet uses
  base64url no padding? Python's `Fernet.encrypt` returns urlsafe_b64encode
  WITH padding! Pin: decode accepts both padded and unpadded; encode emits
  WITH standard `=` padding like Python cryptography. Document.)
- `encrypt_at` uses the given timestamp (seconds) and a fresh random IV;
  `encrypt` uses current Unix time (`SystemTime::now`). `decrypt_at`:
  base64-decode (`InvalidToken` on bad base64/chars), require length >= 57
  (1+8+16+16? min: version+ts+iv+mac = 57 plus ciphertext >= 16 bytes with
  padding → raw length at least 73), check version byte == 0x80
  (`InvalidToken`), verify HMAC in constant time BEFORE decrypting
  (`InvalidToken`), decrypt AES-CBC, validate/remove PKCS#7 padding
  (`InvalidToken` on bad padding), then TTL: if `ttl == Some(m)` and
  `now.saturating_sub(timestamp) > m as u64` -> `Expired`; if ttl is negative
  -> `InvalidTtl`? Python raises `InvalidToken` for negative ttl; pin:
  `ttl < 0` -> `InvalidTtl`; clock skew (timestamp > now) is allowed.
  `decrypt` = `decrypt_at(token, None, now)`.
- `extract_timestamp`: decode base64 (no MAC verification required? Python
  `_get_timestamp` parses without verifying? pin: verify HMAC and version first
  so tampered tokens -> `InvalidToken`, return timestamp).
- Use `aes::Aes128` with `cbc::Encryptor`/`Decryptor` and `block_padding::Pkcs7`
  (from the `cbc` re-exports: `cbc::cipher::block_padding::Pkcs7`,
  `KeyIvInit`, `BlockEncryptMut`/`BlockDecryptMut`); no `unsafe`; all errors
  mapped cleanly (no panics on short/garbage tokens).
- Tests: round trip arbitrary byte lengths (0, 1, 15, 16, 17, 1000 bytes) and
  binary data, token structure after base64 decode (version 0x80, timestamp
  matches `encrypt_at`, iv 16 bytes, hmac 32 bytes, length), `encrypt_at` with
  fixed key/timestamp verifies via `decrypt_at`, tampered any byte ->
  `InvalidToken`, wrong key -> `InvalidToken`, truncated/garbage/empty token
  -> `InvalidToken`, wrong version -> `InvalidToken`, TTL: `age == ttl` valid,
  `age == ttl + 1` -> `Expired`, negative ttl -> `InvalidTtl`, future timestamp
  allowed, `extract_timestamp` matches and rejects tampered, `generate_key`
  decodes to 32 bytes and `new` accepts it, padded and unpadded base64 accepted,
  key with wrong length/bad base64 -> `InvalidKey`.

### W4-C · `jwt` (ports PyJWT, HMAC algorithms)

```rust
pub enum Algorithm { HS256, HS384, HS512 }
pub enum JwtError {
    InvalidToken, InvalidSignature, ExpiredSignature, ImmatureSignature,
    InvalidAlgorithm, InvalidKey, InvalidClaim(String), InvalidAudience,
    InvalidIssuer, MissingRequiredClaim(String), Json(String),
}
#[derive(Debug, Clone, PartialEq)]
pub struct Header { pub alg: Algorithm, pub typ: Option<String>, pub kid: Option<String>,
    pub extra: std::collections::BTreeMap<String, serde_json::Value> }
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedToken { pub header: Header, pub claims: serde_json::Value }
#[derive(Debug, Clone)]
pub struct Validation { pub leeway: u64, pub verify_exp: bool, pub verify_nbf: bool,
    pub audience: Option<String>, pub issuer: Option<String>, pub required_claims: Vec<String> }
// Validation::new() sets verify_exp = true, verify_nbf = true, leeway = 0, other fields None/empty.
impl Validation {
    pub fn new() -> Validation; // verify_exp=true, verify_nbf=true, leeway=0
    pub fn leeway(self, secs: u64) -> Self;
    pub fn audience(self, aud: &str) -> Self;
    pub fn issuer(self, iss: &str) -> Self;
    pub fn require(self, claim: &str) -> Self;
    pub fn without_exp(self) -> Self; // verify_exp = false
}
pub fn encode(claims: &serde_json::Value, key: &[u8], algorithm: Algorithm) -> Result<String, JwtError>;
pub fn encode_with_header(claims: &serde_json::Value, key: &[u8], header: &Header) -> Result<String, JwtError>;
pub fn decode(token: &str, key: &[u8], algorithms: &[Algorithm]) -> Result<DecodedToken, JwtError>;
pub fn decode_with_validation(token: &str, key: &[u8], algorithms: &[Algorithm], validation: &Validation)
    -> Result<DecodedToken, JwtError>;
```

- JWS compact: `base64url(header_json) . base64url(claims_json) . base64url(sig)`
  with base64url no padding (`-` `_`); signature =
  HMAC-SHA256/384/512(key, `header_b64 + "." + claims_b64`). Header JSON must
  be `{"alg":"HS256","typ":"JWT", ...}`: `encode` emits `{"alg":"HS256","typ":"JWT"}`
  (exact key order alg then typ); `encode_with_header` uses the given header's alg,
  includes `typ` and `kid` when `Some`, and serializes extra fields in
  `BTreeMap` order; alg string names `HS256`/`HS384`/`HS512`. Claims must be a
  JSON object (`encode` rejects non-object claims? accept any JSON value but
  validation requires object; pin: `encode` accepts any `Value`, `decode`
  requires claims object? PyJWT requires dict payload: reject non-object in
  `encode` with `Json`/`InvalidClaim`; pin encode requires object).
- `decode_with_validation`: split exactly 3 parts (else `InvalidToken`),
  base64url-decode each without padding (reject `=`? accept only unpadded per
  JWS; invalid -> `InvalidToken`), parse header JSON; alg must be in
  `algorithms` AND match the HMAC algorithm used (else `InvalidAlgorithm`;
  `"none"` or unknown -> `InvalidAlgorithm`); header must have string alg;
  compute expected signature and compare in constant time -> mismatch
  `InvalidSignature`; parse claims JSON object (else `InvalidToken`/`Json`);
  validate claims in order:
  1. required claims (`required_claims` each must exist, else
     `MissingRequiredClaim(name)`);
  2. `exp`: if present must be a JSON integer number (not bool/string) else
     `InvalidClaim("exp")`; if `verify_exp` and `now > exp + leeway` ->
     `ExpiredSignature` (exp == now + leeway is valid; equality with leeway
     allowed);
  3. `nbf`: if present must be integer number else `InvalidClaim("nbf")`; if
     `verify_nbf` and `now + leeway < nbf` -> `ImmatureSignature`;
  4. `iat`: if present must be integer number else `InvalidClaim("iat")`
     (no freshness check);
  5. `aud`: if `validation.audience` is `Some(expected)`: claim must be a
     string equal to expected, or an array of strings containing expected;
     missing or mismatch -> `InvalidAudience`. If no expected audience, aud
     only needs to be a string or array of strings if present
     (`InvalidClaim("aud")` otherwise).
  6. `iss`: if `validation.issuer` is `Some(expected)`: claim must be a string
     equal to expected (`InvalidIssuer` otherwise); if no expected issuer and
     present, must be a string (`InvalidClaim("iss")`).
  7. `sub`/`jti`: if present must be strings (`InvalidClaim("sub")` etc.).
  `now` uses current Unix time (`SystemTime::now`); deterministic tests use
  `decode_with_validation`? To make expiry tests deterministic without a now
  parameter, add `pub fn decode_at(token, key, algorithms, validation, now: u64)
  -> Result<DecodedToken, JwtError>` and `decode_with_validation` delegates
  with current time. Pin this extra function.
- `decode` = `decode_with_validation(token, key, algorithms, &Validation::new())`.
- Tests: encode/decode roundtrip for HS256/HS384/HS512, exact token segment
  count and no `=` in output, header JSON exact, tampered payload/signature,
  wrong key, alg mismatch/not allowed/none, malformed token parts/base64/JSON,
  empty key allowed? (pin: empty key is `InvalidKey`? PyJWT allows empty key?
  reject empty key with `InvalidKey` in encode and decode), deterministic
  expiry/leeway/nbf with `decode_at`, required claims, aud string/array match
  and mismatch, iss, iat type errors, non-object claims error, extra header
  fields preserved, kid emitted.

### W4-D · `werkzeug` (ports werkzeug routing)

```rust
pub enum RoutingError { InvalidRule(String), DuplicateEndpoint(String), UnknownEndpoint(String), MissingArgument(String), InvalidValue { name: String, value: String } }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule { /* private */ }
impl Rule {
    pub fn new(rule: &str) -> Result<Rule, RoutingError>;
    pub fn endpoint(self, endpoint: &str) -> Rule;
    pub fn methods(self, methods: &[&str]) -> Rule; // uppercase; default ["GET"]
    pub fn strict_slashes(self, strict: bool) -> Rule; // default true
    pub fn endpoint_name(&self) -> &str; // defaults to the rule string if not set
    pub fn rule(&self) -> &str;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchOutcome {
    Matched { endpoint: String, arguments: std::collections::BTreeMap<String, String> },
    Redirect { location: String },
    MethodNotAllowed { allowed: Vec<String> },
    NotFound,
}
pub struct Map { /* private */ }
impl Map {
    pub fn new() -> Map;
    pub fn add(&mut self, rule: Rule) -> Result<(), RoutingError>; // DuplicateEndpoint if same endpoint registered twice
    pub fn match_request(&self, method: &str, path: &str) -> MatchOutcome;
    pub fn build(&self, endpoint: &str, values: &std::collections::BTreeMap<String, String>) -> Result<String, RoutingError>;
    pub fn rules(&self) -> Vec<&Rule>;
}
```

- Rule syntax: `/static/path/<name>` segments; segments are either literal
  text (URL-decoded matching? pin: path is percent-decoded per segment before
  matching, `+` is literal plus in paths) or a converter variable
  `<name>` (default string), `<string:name>`, `<int:name>`, `<float:name>`,
  `<path:name>`, `<uuid:name>`, `<any(a,b,c):name>`. Variable name
  `[A-Za-z_][A-Za-z0-9_]*`, unique per rule; malformed rule (no leading `/`,
  empty segment except trailing slash, duplicate variable, unknown
  converter, bad `<any>` with empty/fewer than 1 items, unbalanced `<`) ->
  `InvalidRule`. `<string>` matches one non-empty segment without `/`;
  `<path>` matches the rest of the path including `/` (may be empty? pin:
  matches one or more characters, can include `/`); `<int>` matches
  optional `-`/`+`? pin `-?\d+` and parses i64 (value returned as the
  normalized decimal string: leading `+` stripped, leading zeros stripped by
  i64 parsing, `-0` -> `0`); `<float>` matches `-?\d+(\.\d+)?` and returns
  the normalized `f64` display (`1.50` -> `1.5`; reject NaN/inf); `<uuid>`
  matches canonical 8-4-4-4-12 hex (case-insensitive) and returns lowercase
  hyphenated; `<any(a,b)>` matches exactly one of the literal strings and
  returns it. Trailing slash handling: strict rule `/a/` matches only `/a/`;
  `/a` matches `/a` and redirects `/a/` to `/a` (or vice versa: a request
  with the opposite trailing-slash form of a matching rule yields
  `Redirect { location }` with the canonical path plus the original query
  string? `match_request` receives only path; pin: location is the canonical
  path without query). `strict_slashes(false)`: both forms match directly with
  no redirect.
- Matching precedence: rules are tried in registration order? Werkzeug
  weights static over dynamic; pin deterministic rule: compute a weight for
  each rule (static segments count 2? simpler: for each request consider all
  rules that match path+method; choose the matching rule with the highest
  specificity = number of literal segments first, then converter specificity
  `<any>` > `<uuid>` > `<int>` > `<float>` > `<string>` > `<path>`, then
  earliest registration; for path matching but wrong method: if no rule
  matches path+method but some path-matches exist, return `MethodNotAllowed
  { allowed }` (sorted unique methods across path-matching rules, always
  including the rule methods uppercased; include automatic `HEAD` when `GET`
  is allowed; `OPTIONS` is not auto-added); else NotFound. Trailing-slash
  canonical redirect is only considered when no other rule matches, and
  returns `Redirect` if exactly/none? pin: if some rule matches only after
  adding/removing a trailing slash, return Redirect to the highest-specificity
  such rule's canonical path (`location` = canonical path with the matched
  variable values interpolated? static path form: rule text with variables
  filled from path match; since slash only differs, canonical path is just the
  request path with the slash toggled when the rule is static; for dynamic
  rules build from arguments using `build` formatting). Methods: rule methods
  default `["GET"]`, automatically add `"HEAD"` when `"GET"` is present
  (unless HEAD already explicitly excluded? pin: add HEAD). Method matching is
  case-sensitive uppercase (normalize request method to uppercase before
  matching).
- `build(endpoint, values)`: format the rule path substituting variables
  (percent-encode values with unreserved `A-Za-z0-9-_.~` kept; existing `%XX`
  sequences in values? encode `%` as `%25`), validate converters (`<int>`
  value parses i64, `<float>` parses finite f64, `<uuid>` canonical format
  and lowercase output, `<any>` value must be one of the allowed items,
  `<string>` non-empty without `/`); missing value -> `MissingArgument`,
  invalid -> `InvalidValue`, unknown endpoint -> `UnknownEndpoint`; unknown
  extra values are ignored? PyJWT? Werkzeug build ignores extras? pin: error
  `InvalidRule`? Use `UnknownEndpoint` only for endpoint, extra values are
  ignored (document). Static rules with no variables build to the exact rule
  path. `strict_slashes` doesn't change build output.
- Tests: static and every converter match, method handling (405 allowed list
  and HEAD), priority static > dynamic and converter specificity, registration
  order tie, strict slash redirects both directions and strict_slashes(false),
  percent-decoding in paths, build for each converter and escaping, build
  errors, duplicate endpoint error, invalid rule errors, `<path>` tail,
  `<any>`, matching `+` literal, no match 404.

### W4-E · `requests` (ports requests core)

```rust
pub enum RequestError {
    InvalidUrl(String), InvalidHeader(String),
    Transport(String), TooManyRedirects { url: String },
    Decode(String), MissingSchema, InvalidSchema(String),
}
#[derive(Debug, Clone, PartialEq)]
pub struct PreparedRequest { pub method: String, pub url: String,
    pub headers: Vec<(String, String)>, pub body: Vec<u8> }
impl PreparedRequest {
    pub fn header(&self, name: &str) -> Option<&str>; // case-insensitive, first match
    pub fn set_header(&mut self, name: &str, value: &str);
}
#[derive(Debug, Clone, PartialEq)]
pub struct Response { pub status: u16, pub headers: Vec<(String, String)>,
    pub body: Vec<u8>, pub url: String }
impl Response {
    pub fn header(&self, name: &str) -> Option<&str>;
    pub fn text(&self) -> String; // UTF-8 lossy
    pub fn json<T: serde::de::DeserializeOwned>(&self) -> Result<T, RequestError>;
    pub fn is_success(&self) -> bool; // 200..300
}
pub trait Transport {
    fn send(&self, request: &PreparedRequest) -> Result<Response, RequestError>;
}
pub struct MockTransport { /* private */ }
impl MockTransport {
    pub fn new() -> MockTransport;
    pub fn push(&mut self, response: Response); // queued responses in order
    pub fn with_handler(handler: impl Fn(&PreparedRequest) -> Result<Response, RequestError> + Send + Sync + 'static) -> MockTransport;
    pub fn requests(&self) -> Vec<PreparedRequest>; // recorded requests
}
pub struct Request { /* private */ }
impl Request {
    pub fn new(method: &str, url: &str) -> Result<Request, RequestError>;
    pub fn param(self, key: &str, value: &str) -> Request;
    pub fn params(self, pairs: &[(&str, &str)]) -> Request;
    pub fn header(self, name: &str, value: &str) -> Request;
    pub fn bearer_auth(self, token: &str) -> Request;
    pub fn basic_auth(self, username: &str, password: Option<&str>) -> Request;
    pub fn body(self, body: impl Into<Vec<u8>>) -> Request;
    pub fn json_body(self, value: &serde_json::Value) -> Request; // JSON bytes + Content-Type application/json
    pub fn prepare(self) -> Result<PreparedRequest, RequestError>;
}
pub struct Session { /* private */ }
impl Session {
    pub fn new() -> Session; // no transport installed: send returns Transport error? pin: Session::with_transport
    pub fn with_transport(transport: impl Transport + 'static) -> Session;
    pub fn header(self, name: &str, value: &str) -> Session;
    pub fn bearer_auth(self, token: &str) -> Session;
    pub fn basic_auth(self, username: &str, password: Option<&str>) -> Session;
    pub fn max_redirects(self, max: usize) -> Session; // default 10
    pub fn get(&mut self, url: &str, params: &[(&str, &str)]) -> Result<Response, RequestError>;
    pub fn post(&mut self, url: &str, body: impl Into<Vec<u8>>) -> Result<Response, RequestError>;
    pub fn request(&mut self, method: &str, url: &str, params: &[(&str, &str)], body: Option<Vec<u8>>) -> Result<Response, RequestError>;
    pub fn send(&mut self, prepared: PreparedRequest) -> Result<Response, RequestError>; // follows redirects
}
```

- URL parsing (do it by hand or with a small helper; `http` crate is available
  for header names/values if useful but the public structs use strings):
  scheme `http` or `https` (case-insensitive, normalized lowercase); missing
  scheme -> `MissingSchema`; other scheme -> `InvalidSchema`; host required
  (non-empty, no spaces; IPv6 `[::1]` accepted); optional port; path defaults
  `/`; existing query string; fragment preserved in url string but not sent?
  pin: keep fragment in `PreparedRequest.url`, percent-encode as given.
  Query params from `Request::param`/`Session::get` are appended with
  `form_urlencoded` (existing `?` -> `&`; existing query kept before new
  params); a parameter value already present is not replaced, both appear.
- Headers: validate names/values (no CR/LF/NUL; invalid -> `InvalidHeader`);
  names case-insensitive when looked up; setting an existing header replaces
  its value (preserving position), `Session` default headers apply to every
  request and per-request headers override them; `bearer_auth` sets
  `Authorization: Bearer <token>`; `basic_auth` sets `Authorization: Basic
  base64(user:pass)` (password None -> `user:`); `json_body` sets
  `Content-Type: application/json` unless already set and serializes compact
  JSON.
- `MockTransport`: `push` queues responses (popping from the front; empty
  queue -> `Transport("no queued response")`); `with_handler` answers via
  closure; records every request it receives in order (`requests()`). Clone?
  Session owns it; tests inspect recorded requests via shared `Arc<Mutex>`?
  For ergonomics implement `MockTransport` recording internally and add
  `Session::with_mock`? Simpler: tests use `Arc<Mutex<Vec<PreparedRequest>>>`
  captured in the handler closure via `MockTransport::with_handler`; keep
  `push` for simple queues. `Transport` trait implemented by `MockTransport`
  (also generic impl? no blanket impl). Session holds `Box<dyn Transport>`.
- `Session::send(prepared)`: apply session default headers? Pin: default
  headers/auth are applied when building requests through `Session::get/post/
  request` (those build a `PreparedRequest` via `Request` and merge defaults);
  `Session::send` sends the prepared request as is and handles redirects.
  Redirects: response status 301/302/303/307/308 with `Location` header ->
  resolve relative location against current URL (absolute, scheme-relative
  `//host/path`, root-relative `/path`, relative `path` against current
  directory, query-only `?a=b`); 303 (and 301/302 when method is POST) change
  method to GET and drop body and `Content-Type`; 307/308 keep method/body;
  remove `Authorization` on redirect to a different host (scheme+host+port);
  limit `max_redirects` (default 10): exceeding it -> `TooManyRedirects { url:
  <last url> }`; `push`/handler must provide each hop's response. Final
  response `url` is the last request URL. Transport errors pass through.
- `Response::json` parses with serde_json and maps errors to `Decode`;
  `is_success` 200..=299; `text` lossy UTF-8.
- Tests: URL parsing variants and errors, query param encoding/appending,
  headers replace/case-insensitive/invalid, auth headers (basic exact base64
  values, bearer), bearer/json_body, prepare output, GET via queued
  MockTransport and recorded request, JSON response decoding, text/is_success/
  header, redirects: 302 POST -> GET drops body/content-type, 307 keeps POST
  and body, relative/root/query Location resolution, redirect chain final
  url, too many redirects, cross-host Authorization stripped and same-host
  kept, transport error propagation, session default headers and overrides,
  empty mock queue error.

### W4-F · `deepdiff` + `glom` (ports deepdiff and glom)

`deepdiff`:

```rust
pub enum DiffKind { Added(serde_json::Value), Removed(serde_json::Value), Changed { old: serde_json::Value, new: serde_json::Value } }
#[derive(Debug, Clone, PartialEq)]
pub struct Diff { pub path: String, pub kind: DiffKind }
impl std::fmt::Display for Diff; // "root['a'][0]: 'x' => 'y'" style; pin exact format below
pub fn diff(old: &serde_json::Value, new: &serde_json::Value) -> Vec<Diff>;
pub enum PatchError { InvalidPath(String), PathNotFound(String), TypeMismatch { path: String, message: String } }
pub fn patch(value: &serde_json::Value, diffs: &[Diff]) -> Result<serde_json::Value, PatchError>;
```

- Paths: `root` for the value itself; object member `['key']` (single quotes
  inside the key escaped as `\'`, backslash as `\\`); array element `[N]`.
  Examples: `root['a']['b']`, `root['items'][2]`, `root['it\'s']`.
- `diff`: recursive comparison:
  - Objects: compare keys; for every key present only in `new` -> `Added(new
    value)` at `root...['key']`; only in `old` -> `Removed(old value)`; in
    both with equal values -> no diff; different values -> recurse (if both
    are objects/arrays) or `Changed { old, new }`. Order: keys sorted
    lexicographically (BTreeMap-style by UTF-8 bytes) union; for each key in
    sorted order emit its diffs (added before removed? added and removed are
    distinct keys so sorted key order decides; Changed only at leaves).
  - Arrays: compare indices 0..min(len): recurse for each pair; if
    `new.len() > old.len()` emit `Added(new[i])` for each extra index i in
    ascending order; if `old.len() > new.len()` emit `Removed(old[i])` for each
    extra index i in DESCENDING order (highest index first) so that applying
    the removals in order with `patch` works against the OLD array indices.
  - Scalars/type mismatch: values equal -> none; else `Changed { old, new }`
    at `root` or current path. Numbers compare by JSON equality (`1` vs `1.0`
    are different values in serde_json? `Value::Number(1)` != `Number(1.0)` —
    pin: compare `serde_json::Value` equality directly; document that 1 and
    1.0 differ).
  - `Display` of Diff: `"{path}: {old_json} => {new_json}"` for Changed,
    `"{path}: added {new_json}"` for Added, `"{path}: removed {old_json}"` for
    Removed, using compact JSON serialization of values. Tests assert exact.
- `patch(value, diffs)`: apply diffs in order to a clone. Path parsing: `root`
  then repeated `['...']` (with `\'`/`\\` escapes, no other escapes) or `[N]`
  (non-negative integer, no leading `+`/spaces); anything else -> `InvalidPath`.
  `Added`: parent must exist (object key insert; array index must be `<=
  len`, index == len appends, `> len` -> `PathNotFound` or `TypeMismatch`?
  pin `PathNotFound` for out-of-range array index); `Removed`: object key
  must exist (else `PathNotFound`), array index must be in range; `Changed`:
  target must exist (`PathNotFound`), replaces the value at that path. Parent
  traversal through missing key/out-of-range index -> `PathNotFound`; wrong
  container type for segment -> `TypeMismatch`. Removals on arrays shift
  later indices, so `diff` emits tail removals from the highest index down;
  applying diffs in order (`root[3]`, then `root[2]`) removes the intended
  elements and `patch(old, diff(old, new)) == new` holds.
  Root-level Changed replaces the whole value; Added/Removed at root ->
  `InvalidPath`? pin: `InvalidPath("cannot add or remove root")` (or
  TypeMismatch? use InvalidPath).
- Tests: equal values, scalar changed, object added/removed/changed
  (ordering exact), nested objects, arrays changed/grow/shrink/type change,
  number 1 vs 1.0, path escaping (`it's`, backslash), Display exact,
  diff->patch roundtrip for complex documents, patch of edited diffs, every
  PatchError case, patch with empty diffs returns same value, patch does not
  mutate input.

`glom`:

```rust
pub enum GlomError {
    InvalidSpec(String),
    PathAccess { path: String, segment: String, message: String },
    TypeMismatch(String),
}
pub struct Path { /* private */ }
impl Path {
    pub fn new(spec: &str) -> Result<Path, GlomError>;
    pub fn spec(&self) -> &str;
    pub fn segments(&self) -> &[String];
    pub fn get<'a>(&self, target: &'a serde_json::Value) -> Result<&'a serde_json::Value, GlomError>;
    pub fn get_with_default(&self, target: &serde_json::Value, default: serde_json::Value) -> serde_json::Value;
    pub fn set(&self, target: &serde_json::Value, value: serde_json::Value) -> Result<serde_json::Value, GlomError>;
    pub fn delete(&self, target: &serde_json::Value) -> Result<serde_json::Value, GlomError>;
}
pub fn get<'a>(target: &'a serde_json::Value, spec: &str) -> Result<&'a serde_json::Value, GlomError>;
```

- Spec: empty string or whitespace-only -> `InvalidSpec`; dot-separated
  segments (`a.b.c`, `users.0.name`); each segment non-empty after trimming?
  pin: segments are used verbatim (no trimming); empty segment (leading dot,
  trailing dot, `..`) -> `InvalidSpec`; segments cannot contain `[`/`]`? allow
  any non-empty string without `.` or `[`/`]` -> else `InvalidSpec`. Numbers
  are just segment strings; when traversing an array a segment that parses as
  a non-negative usize (`0`, `1`, ...) indexes; a segment that does not parse
  (or has a sign/leading zeros? pin: `0` is ok, `01` parses as 1 via usize
  parse — allow) -> `PathAccess` error with message; on an object the segment
  is looked up as a literal key (including numeric strings).
- `get`: start at target; each segment: object -> key lookup; array -> parse
  usize and index; anything else -> `PathAccess`. Missing key/index ->
  `PathAccess { path: spec, segment, message: "missing key" / "index out of
  range" / "expected object or array" }`. `get` on empty spec invalid so
  every Path has >= 1 segment.
- `get_with_default`: returns cloned value on success, otherwise `default`.
- `set`: clones target; walks segments creating missing intermediate objects
  (`Object::new`) when the current container is an object; for arrays, numeric
  segment existing index descends, index == len appends? pin: array segments
  must be existing indices except the final segment where `index == len`
  appends; final segment: on object inserts/replaces key; on array replaces
  existing index or appends when index == len; intermediate missing key on
  object creates `{}` (unless next segment is numeric? always object; if next
  container is needed for an array index it stays object until an array is
  met — pin intermediate missing objects created as objects; to create arrays
  the existing structure must already have the array); intermediate primitive
  -> `TypeMismatch`; array index out of range -> `PathAccess`; returns new
  value, input untouched. Root target primitive with segments -> `TypeMismatch`.
- `delete`: clones target, traverses all but last segment (missing ->
  `PathAccess`), removes the last key from object (missing key -> `PathAccess`)
  or removes the index from an array (`Vec::remove`, shifting later items);
  returns resulting value; cannot delete root (spec always has segment).
- Tests: nested objects/arrays, numeric keys on objects vs arrays, missing
  keys/indices/type errors with path and segment fields, invalid specs, get
  with default, set update/insert/create intermediate/append array/replace
  index/errors/no mutation, delete key/index/missing/intermediate/errors,
  roundtrips, unicode keys.

---

## Wave 5 — integration (integrator)

`examples/axum-pystack` composes the web-facing crates (slugify,
itsdangerous, passlib, jwt, pyotp, bleach, markdown, humanize, feedparser,
tabulate) in a tested Axum app. Owned by the integrator after wave 4.

---

## Wave 6 — localization, number words, title casing, hyphenation

Dependencies frozen for this wave: `babel` uses `chrono` and `thiserror`;
`num2words` and `pyphen` use `thiserror`; `titlecase` uses `regex`.
All four crates use `#![forbid(unsafe_code)]`, no panics on user input, and
the standard README and test rules above. Pinned Unicode characters below
are part of the API contract; do not replace NBSP (`\u{00a0}`), narrow
no-break space (`\u{202f}`), or ordinal characters with ASCII lookalikes.

### W6-A · `babel` (ports Babel number and date formatting)

```rust
pub enum Locale { EnUs, DeDe, FrFr, EsEs, JaJp }
impl Locale {
    pub fn parse(tag: &str) -> Result<Locale, BabelError>;
    pub fn tag(&self) -> &'static str; // "en_US", "de_DE", "fr_FR", "es_ES", "ja_JP"
}
pub enum Format { Short, Medium, Long, Full }
pub enum BabelError {
    UnsupportedLocale(String),
    UnknownCurrency(String),
    InvalidNumber(String),
    InvalidPattern(String),
}
pub fn get_decimal_symbol(locale: Locale) -> &'static str;
pub fn get_group_symbol(locale: Locale) -> &'static str;
pub fn get_currency_symbol(currency: &str, locale: Locale) -> Result<&'static str, BabelError>;
pub fn format_decimal(value: f64, locale: Locale) -> String;
pub fn format_decimal_with_grouping(value: f64, locale: Locale, group_separator: bool) -> String;
pub fn format_percent(value: f64, locale: Locale) -> String;
pub fn format_scientific(value: f64, locale: Locale) -> String;
pub fn format_currency(value: f64, currency: &str, locale: Locale) -> Result<String, BabelError>;
pub fn parse_decimal(text: &str, locale: Locale, strict: bool) -> Result<f64, BabelError>;
pub fn format_date(date: chrono::NaiveDate, format: Format, locale: Locale) -> String;
pub fn format_date_pattern(date: chrono::NaiveDate, pattern: &str, locale: Locale) -> Result<String, BabelError>;
pub fn format_time(time: chrono::NaiveTime, format: Format, locale: Locale) -> String;
pub fn format_datetime(datetime: chrono::NaiveDateTime, format: Format, locale: Locale) -> String;
pub fn format_datetime_pattern(datetime: chrono::NaiveDateTime, pattern: &str, locale: Locale) -> Result<String, BabelError>;
```

`Locale::parse`: trim whitespace, replace `-` with `_`, compare ASCII
case-insensitively. `en`/`en_US` map to `EnUs`, `de`/`de_DE` to `DeDe`,
`fr`/`fr_FR` to `FrFr`, `es`/`es_ES` to `EsEs`, `ja`/`ja_JP` to `JaJp`.
Any other tag returns `BabelError::UnsupportedLocale(input.to_string())`.
`tag()` returns the canonical underscore tag shown above.

Symbols and layouts:

| Locale | decimal | group | percent | currency layout |
|---|---|---|---|---|
| `EnUs` | `.` | `,` | `NUM%` | `SYM+NUM` |
| `DeDe` | `,` | `.` | `NUM\u{00a0}%` | `NUM\u{00a0}+SYM` |
| `FrFr` | `,` | `\u{202f}` | `NUM\u{00a0}%` | `NUM\u{00a0}+SYM` |
| `EsEs` | `,` | `.` | `NUM\u{00a0}%` | `NUM\u{00a0}+SYM` |
| `JaJp` | `.` | `,` | `NUM%` | `SYM+NUM` |

Currency codes are trimmed and matched ASCII case-insensitively; supported
codes are `USD`, `EUR`, `GBP`, `JPY`; anything else returns
`BabelError::UnknownCurrency`. `USD`, `EUR`, `GBP` use 2 fraction digits;
`JPY` uses 0. Symbols by locale:

| Locale | USD | EUR | GBP | JPY |
|---|---|---|---|---|
| `EnUs` | `$` | `€` | `£` | `¥` |
| `DeDe` | `$` | `€` | `£` | `¥` |
| `FrFr` | `$US` | `€` | `£GB` | `¥` |
| `EsEs` | `US$` | `€` | `£` | `¥` |
| `JaJp` | `$` | `€` | `£` | `¥` |

Number rules:

- Only finite f64 inputs are defined for the numeric formatters. `NaN`
  returns `"NaN"`; positive infinity returns `"inf"`; negative infinity
  returns `"-inf"`. Negative zero formats without a minus sign (`"0"`).
- `format_decimal` rounds half-even to at most 3 fraction digits, strips
  trailing fraction zeros and the fraction separator when the fraction is
  empty, and groups the integer part (grouping is on unless
  `group_separator` is false; then `format_decimal_with_grouping` never emits
  group separators). Values round from their decimal shortest representation
  so `1.2345 -> "1.234"` and `1.2346 -> "1.235"`.
- `format_percent` multiplies by 100, rounds half-even to 0 fraction digits,
  uses grouping, and applies the percent layout above.
- `format_scientific` emits one significant digit (round half-even) in the
  form `[-]dE[-]n` with no exponent padding and no plus sign, e.g. `10000 ->
  "1E4"`, `1234.5 -> "1E3"`, `0.00123 -> "1E-3"`, `0 -> "0E0"`. All five
  locales use `-` and `E`.
- `format_currency` always prints exactly the currency's fraction digits
  (rounded half-even), groups the integer part, and places a negative sign
  before the symbol/amount according to the layout (e.g. `-$1,234.56`,
  `-1.234,56\u{00a0}€`).
- `parse_decimal`: accept optional surrounding whitespace and a leading `+`
  or `-`; strip ASCII spaces, U+00A0, U+202F and locale group separators
  from the integer part (spaces are also accepted as group separators).
  At most one locale decimal separator is allowed; a group separator in the
  fraction is invalid; non-digit characters are invalid; empty input is
  invalid. `strict == true` requires the integer part to be either `0` or a
  first group of 1–3 digits (first digit non-zero) followed by groups of
  exactly 3 digits when a group separator is present, and rejects a
  misplaced or repeated separator. `strict == false` only requires digits
  around separators. Every failure returns
  `BabelError::InvalidNumber(input.to_string())`.

Pinned number examples:

- `format_decimal(1.2345, EnUs) == "1.234"`;
  `format_decimal(1.2346, EnUs) == "1.235"`;
  `format_decimal(-1.2346, EnUs) == "-1.235"`;
  `format_decimal(12345.5, EnUs) == "12,345.5"`;
  `format_decimal(12345.0, EnUs) == "12,345"`.
- `format_decimal(1.2345, DeDe) == "1,234"`;
  `format_decimal(12345, DeDe) == "12.345"`;
  `format_decimal(12345678, DeDe) == "12.345.678"`.
- `format_decimal(12345.5, FrFr) == "12\u{202f}345,5"`;
  `format_decimal(12345.5, EsEs) == "12.345,5"`;
  `format_decimal(12345.5, JaJp) == "12,345.5"`.
- `format_decimal_with_grouping(12345.67, EnUs, false) == "12345.67"`;
  `format_decimal_with_grouping(12345.67, FrFr, false) == "12345,67"`.
- `format_percent(0.34, EnUs) == "34%"`;
  `format_percent(25.1234, EnUs) == "2,512%"`;
  `format_percent(0.34, DeDe) == "34\u{00a0}%"`;
  `format_percent(0.34, FrFr) == "34\u{00a0}%"`;
  `format_percent(0.34, EsEs) == "34\u{00a0}%"`;
  `format_percent(0.34, JaJp) == "34%"`.
- `format_currency(1099.98, "USD", EnUs) == "$1,099.98"`;
  `format_currency(1099.98, "EUR", DeDe) == "1.099,98\u{00a0}€"`;
  `format_currency(1099.98, "USD", EsEs) == "1.099,98\u{00a0}US$"`;
  `format_currency(1099.98, "EUR", FrFr) == "1\u{202f}099,98\u{00a0}€"`;
  `format_currency(1099.98, "JPY", EnUs) == "¥1,100"`;
  `format_currency(-1099.98, "USD", EnUs) == "-$1,099.98"`;
  `format_currency(1.0, "usd", EnUs) == "$1.00"`;
  `format_currency(1.0, "XXX", EnUs)` is `Err(UnknownCurrency("XXX"))`.
- `format_scientific(10000, EnUs) == "1E4"`;
  `format_scientific(1234.5, DeDe) == "1E3"`;
  `format_scientific(-0.00123, EnUs) == "-1E-3"`;
  `format_scientific(0.0, JaJp) == "0E0"`.
- `parse_decimal("1,099.98", EnUs, false) == Ok(1099.98)`;
  `parse_decimal("1.099,98", DeDe, false) == Ok(1099.98)`;
  `parse_decimal("12 345,123", FrFr, false) == Ok(12345.123)`;
  `parse_decimal("1\u{202f}099,98", FrFr, false) == Ok(1099.98)`;
  `parse_decimal("-1.234,50", DeDe, true) == Ok(-1234.5)`;
  `parse_decimal("30,00", DeDe, true) == Ok(30.0)`;
  `parse_decimal("2,109,998", DeDe, false)` is `Err(InvalidNumber(..))`;
  `parse_decimal("30.00", DeDe, true)` is `Err(InvalidNumber(..))`;
  `parse_decimal("12,34.56", EnUs, true)` is `Err(InvalidNumber(..))`;
  `parse_decimal("", EnUs, false)` is `Err(InvalidNumber(..))`.

Date/time data (CLDR-derived, frozen):

| Locale | date short | date medium | date long | date full | time short | time medium+ | datetime combine |
|---|---|---|---|---|---|---|---|
| `EnUs` | `M/d/yy` | `MMM d, y` | `MMMM d, y` | `EEEE, MMMM d, y` | `h:mm\u{202f}a` | `h:mm:ss\u{202f}a` | `{date}, {time}` |
| `DeDe` | `dd.MM.yy` | `dd.MM.y` | `d. MMMM y` | `EEEE, d. MMMM y` | `HH:mm` | `HH:mm:ss` | `{date}, {time}` |
| `FrFr` | `dd/MM/y` | `d MMM y` | `d MMMM y` | `EEEE d MMMM y` | `HH:mm` | `HH:mm:ss` | short `{date} {time}`; others `{date}, {time}` |
| `EsEs` | `d/M/yy` | `d MMM y` | `d 'de' MMMM 'de' y` | `EEEE, d 'de' MMMM 'de' y` | `H:mm` | `H:mm:ss` | `{date}, {time}` |
| `JaJp` | `y/MM/dd` | `y/MM/dd` | `y年M月d日` | `y年M月d日EEEE` | `H:mm` | `H:mm:ss` | `{date} {time}` |

Names (weekday arrays run Monday through Sunday; month arrays January through
December):

- `EnUs` months wide `January February March April May June July August September October November December`; abbr `Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec`; weekdays wide `Monday Tuesday Wednesday Thursday Friday Saturday Sunday`; abbr `Mon Tue Wed Thu Fri Sat Sun`; day periods `AM`, `PM`.
- `DeDe` months wide `Januar Februar März April Mai Juni Juli August September Oktober November Dezember`; abbr `Jan. Feb. März Apr. Mai Juni Juli Aug. Sept. Okt. Nov. Dez.`; weekdays wide `Montag Dienstag Mittwoch Donnerstag Freitag Samstag Sonntag`; abbr `Mo. Di. Mi. Do. Fr. Sa. So.`; day periods `AM`, `PM`.
- `FrFr` months wide `janvier février mars avril mai juin juillet août septembre octobre novembre décembre`; abbr `janv. févr. mars avr. mai juin juil. août sept. oct. nov. déc.`; weekdays wide `lundi mardi mercredi jeudi vendredi samedi dimanche`; abbr `lun. mar. mer. jeu. ven. sam. dim.`; day periods `AM`, `PM`.
- `EsEs` months wide `enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre`; abbr `ene feb mar abr may jun jul ago sept oct nov dic`; weekdays wide `lunes martes miércoles jueves viernes sábado domingo`; abbr `lun mar mié jue vie sáb dom`; day periods `a.\u{202f}m.`, `p.\u{202f}m.`.
- `JaJp` months wide/abbr `1月 2月 3月 4月 5月 6月 7月 8月 9月 10月 11月 12月`; weekdays wide `月曜日 火曜日 水曜日 木曜日 金曜日 土曜日 日曜日`; abbr `月 火 水 木 金 土 日`; day periods `午前`, `午後`.

Pattern rules and examples:

- Supported tokens outside single quotes: `y`/`yy`/`yyyy` (year unpadded /
  2-digit zero-padded / 4-digit zero-padded); `M`/`MM`/`MMM`/`MMMM`
  (month unpadded / 2-digit / abbreviated / wide); `d`/`dd`; `E` through
  `EEE` abbreviated weekday, `EEEE` wide weekday; `H`/`HH` 24-hour;
  `h`/`hh` 12-hour (midnight is 12, 13 is 1); `m`/`mm`; `s`/`ss`; `a`
  locale day period. Doubled numeric tokens are zero-padded to 2 digits;
  `y`/`yyyy` have no padding for `y` and 4-digit padding for `yyyy`.
- Text in single quotes is literal; `''` emits a literal `'` both inside and
  outside quotes. Any other ASCII letter outside quotes, an empty pattern, a
  trailing unmatched quote, or a time token in `format_date_pattern` / a
  date token in a time-only context returns `BabelError::InvalidPattern`.
  `format_datetime_pattern` accepts both date and time tokens.
- Built-in `format_date`, `format_time`, `format_datetime` apply the table
  patterns and never fail. `Long` and `Full` time use the `time medium+`
  pattern (no timezone names).
- Date 2007-04-01 is a Sunday; time 15:30:00:
  - `EnUs`: date short `4/1/07`, medium `Apr 1, 2007`, long `April 1, 2007`, full `Sunday, April 1, 2007`; time short `3:30\u{202f}PM`, medium `3:30:00\u{202f}PM`; datetime medium `Apr 1, 2007, 3:30:00\u{202f}PM`; pattern `EEE, MMM d, ''yy` -> `Sun, Apr 1, '07`.
  - `DeDe`: date short `01.04.07`, medium `01.04.2007`, long `1. April 2007`, full `Sonntag, 1. April 2007`; time short `15:30`; datetime medium `01.04.2007, 15:30:00`.
  - `FrFr`: date short `01/04/2007`, medium `1 avr. 2007`, long `1 avril 2007`, full `dimanche 1 avril 2007`; datetime short `01/04/2007 15:30`, medium `1 avr. 2007, 15:30:00`.
  - `EsEs`: date short `1/4/07`, medium `1 abr 2007`, long `1 de abril de 2007`, full `domingo, 1 de abril de 2007`; short datetime `1/4/07, 15:30`.
  - `JaJp`: date short/medium `2007/04/01`, long `2007年4月1日`, full `2007年4月1日日曜日`; short datetime `2007/04/01 15:30`.
- 2007-04-01 00:05: `format_time(short, EnUs) == "12:05\u{202f}AM"`;
  `format_datetime_pattern(date.and_time(time), "h:mm a", EsEs) == "12:05
  a.\u{202f}m."`; `format_datetime_pattern(..., "h:mm a", EnUs) == "12:05 AM"`
  (the literal space in the pattern stays ASCII). Month/weekday names cover
  every month and weekday in tests, including accented and Japanese names,
  `EEEE` in `DeDe` and `FrFr`, and quoted literals in `EsEs`/`JaJp`.

### W6-B · `num2words` (ports num2words cardinal, ordinal, ordinal_num)

```rust
pub enum Lang { En, Fr, De, Es }
impl Lang {
    pub fn parse(tag: &str) -> Result<Lang, Num2WordsError>;
    pub fn code(&self) -> &'static str; // "en", "fr", "de", "es"
}
pub enum Form { Cardinal, Ordinal, OrdinalNum }
pub enum Num2WordsError {
    UnsupportedLanguage(String),
    OutOfRange(i64),
    InvalidOrdinal(i64),
}
pub struct Num2Words { /* private */ }
impl Num2Words {
    pub fn new(value: i64) -> Self;
    pub fn lang(self, lang: Lang) -> Self;
    pub fn form(self, form: Form) -> Self;
    pub fn to_words(&self) -> Result<String, Num2WordsError>;
}
pub fn num2words(value: i64, lang: Lang, form: Form) -> Result<String, Num2WordsError>;
```

`Num2Words::new` defaults to `Lang::En` and `Form::Cardinal`, so
`Num2Words::new(42).to_words() == Ok("forty-two")`. `Lang::parse` trims,
replaces `-` with `_`, compares ASCII case-insensitively: `en`/`en_US`/
`en_GB` -> `En`, `fr`/`fr_FR` -> `Fr`, `de`/`de_DE` -> `De`, `es`/
`es_ES` -> `Es`; else `UnsupportedLanguage(input.to_string())`. Supported
magnitude is `|value| <= 999_999_999_999`; larger absolute values return
`OutOfRange(value)`. `Ordinal` and `OrdinalNum` accept `0..=999_999_999_999`;
negative values return `InvalidOrdinal(value)`. Cardinal negative values
are allowed and prepend the language's minus word (`minus `, `moins `,
`minus `, `menos `). All outputs are lowercase except the German scale
nouns `Million`/`Milliarde` (and plurals) and the Spanish ordinal numeral
character `º`.

All four cardinals follow the same `splitnum`/`merge` shape as upstream:
recursively split the value by the largest card `<= value`, emit the scaled
card word, then append the recursive remainder; merge adjacent `(word,
number)` pairs left to right with the language merge rule below. Card tables
must include all words needed for the pinned range; scale words are shown
with the largest cards first.

**English** cards: `billion` 10^9, `million` 10^6, `thousand` 10^3,
`hundred` 100, `ninety` 90, `eighty` 80, `seventy` 70, `sixty` 60,
`fifty` 50, `forty` 40, `thirty` 30, `twenty` 20, `nineteen` 19,
`eighteen` 18, `seventeen` 17, `sixteen` 16, `fifteen` 15, `fourteen` 14,
`thirteen` 13, `twelve` 12, `eleven` 11, `ten` 10, `nine` 9, `eight` 8,
`seven` 7, `six` 6, `five` 5, `four` 4, `three` 3, `two` 2, `one` 1,
`zero` 0. Merge (`cnum`/`ctext` left, `nnum`/`ntext` right): if `cnum ==
1` and `nnum < 100` return right; else if `100 > cnum > nnum` return
`"{ctext}-{ntext}"`; else if `cnum >= 100` and `nnum < 100` return
`"{ctext} and {ntext}"`; else if `nnum > cnum` return product text
`"{ctext} {ntext}"`; else return sum text `"{ctext}, {ntext}"`. Ordinal:
take the cardinal text, split the final space-separated token, split that on
`-`, replace its final word by `one->first`, `two->second`, `three->third`,
`five->fifth`, `eight->eighth`, `nine->ninth`, `twelve->twelfth`, otherwise
replace a trailing `y` with `ieth` or append `th`; rejoin with `-` and
spaces. `OrdinalNum`: decimal digits plus the last two characters of the
ordinal word (`0th`, `1st`, `2nd`, `3rd`, `42nd`). Pinned: `0 zero`, `42
forty-two`, `100 one hundred`, `101 one hundred and one`, `1001 one thousand
and one`, `1100 one thousand, one hundred`, `1234 one thousand, two hundred
and thirty-four`, `2024 two thousand and twenty-four`, `10001 ten thousand
and one`, `24120 twenty-four thousand, one hundred and twenty`, `1000000
one million`, `1000001 one million and one`, `1234567 one million, two
hundred and thirty-four thousand, five hundred and sixty-seven`, `-21
minus twenty-one`, `42` ordinal `forty-second` / `42nd`, `100` ordinal `one
hundredth` / `100th`, `101` ordinal `one hundred and first` / `101st`.

**French** cards: `milliard` 10^9, `million` 10^6, `mille` 10^3, `cent`
100, `quatre-vingts` 80, `soixante` 60, `cinquante` 50, `quarante` 40,
`trente` 30, `vingt` 20, `dix-neuf` 19, `dix-huit` 18, `dix-sept` 17,
`seize` 16, `quinze` 15, `quatorze` 14, `treize` 13, `douze` 12, `onze` 11,
`dix` 10, `neuf` 9, `huit` 8, `sept` 7, `six` 6, `cinq` 5, `quatre` 4,
`trois` 3, `deux` 2, `un` 1, `zéro` 0. Merge (`ctext`/`cnum` left,
`ntext`/`nnum` right): if `cnum == 1` and `nnum < 1_000_000` return right
(do not modify); otherwise when `cnum != 1`: if `cnum < 1_000_000` and
`nnum < 1_000_000` and (((`cnum - 80`) `% 100 == 0`) or (`cnum % 100 == 0`
and `cnum < 1000`)) and `ctext` ends with `s`, strip that final `s`; then if
`cnum < 1000` and `nnum != 1000` and `ntext` does not end with `s` and `nnum
% 100 == 0`, append `s` to `ntext`. If `cnum == 1` and `nnum >= 1_000_000`,
set `ctext = "un"` without pluralizing `ntext`. Then if `nnum < cnum` and
`cnum < 100`, return `"{ctext} et {ntext}"` when `nnum % 10 == 1` and `cnum
!= 80`, otherwise `"{ctext}-{ntext}"`; if `nnum > cnum` return product
`"{ctext} {ntext}"`; otherwise return sum `"{ctext} {ntext}"` (e.g. `"deux
cent mille"`). French ordinal: cardinal text; if it ends with `cinq` replace
that suffix with `cinquième`; else if it ends with `neuf` replace with
`neuvième`; else strip one trailing `e` if present and append `ième`.
`OrdinalNum`: `1er` for 1, otherwise `{value}me`. Pinned: `0 zéro`, `21
vingt et un`, `42 quarante-deux`, `71 soixante et onze`, `80
quatre-vingts`, `81 quatre-vingt-un`, `90 quatre-vingt-dix`, `100 cent`,
`101 cent un`, `200 deux cents`, `201 deux cent un`, `1000 mille`, `1001
mille un`, `200000 deux cent mille`, `1000000 un million`, `2000000 deux
millions`, `1000000000 un milliard`, `-21 moins vingt et un`; ordinals:
`0 zéroième` (`0me`), `1 premier` (`1er`), `5 cinquième`, `9 neuvième`, `21
vingt et unième` (`21me`), `80 quatre-vingtsième`, `100 centième`, `1000
millième`, `1000000 un millionième`.

**German** cards: `Milliarde` 10^9, `Million` 10^6, `tausend` 10^3,
`hundert` 100, `neunzig` 90, `achtzig` 80, `siebzig` 70, `sechzig` 60,
`fünfzig` 50, `vierzig` 40, `dreißig` 30, `zwanzig` 20, `neunzehn` 19,
`achtzehn` 18, `siebzehn` 17, `sechzehn` 16, `fünfzehn` 15, `vierzehn` 14,
`dreizehn` 13, `zwölf` 12, `elf` 11, `zehn` 10, `neun` 9, `acht` 8,
`sieben` 7, `sechs` 6, `fünf` 5, `vier` 4, `drei` 3, `zwei` 2, `eins` 1,
`null` 0. Merge: if `cnum == 1`: for `nnum == 100` or `1000` return
`"ein" + ntext`; if `nnum < 1_000_000` return right; otherwise set `ctext =
"eine"`. If `nnum > cnum`: if `nnum >= 1_000_000`, pluralize `ntext` by
appending `n` when it ends with `e`, else `en`, and append one space to
`ctext`; result is product `ctext + ntext`. Otherwise (`nnum < cnum`): if
`nnum < 10 < cnum < 100`, set `ntext = "ein"` when `nnum == 1`, then swap
so the result is `ntext + "und" + ctext`; else if `cnum >= 1_000_000`
append one space to `ctext`; result is sum `ctext + ntext`. German ordinal:
start with the lowercase cardinal; replace a matching suffix in this order:
`eins->ers`, `drei->drit`, `acht->ach`, `sieben->sieb`, `ig->igs`,
`ert->erts`, `end->ends`, `ion->ions`, `nen->ns`, `rde->rds`, `rden->rds`,
then append `te`; if the result is `eintausendste` or `einhundertste`,
remove the leading `ein`; replace a leading `eine ` before a word ending in
`illionste`/`illiardste` by dropping those five characters (`eine `), and
remove spaces inside compounds ending in `illionste`/`illiardste` (e.g.
`zwei millionste -> zweimillionste`). `OrdinalNum`: `{value}.`. Pinned:
`0 null`, `21 einundzwanzig`, `42 zweiundvierzig`, `100 einhundert`, `101
einhunderteins`, `1000 eintausend`, `1001 eintausendeins`, `1234
eintausendzweihundertvierunddreißig`, `1000000 eine Million`, `1000001
eine Million eins`, `2000000 zwei Millionen`, `1000000000 eine Milliarde`,
`2000000000 zwei Milliarden`, `-21 minus einundzwanzig`; ordinals: `0
nullte` (`0.`), `1 erste` (`1.`), `3 dritte`, `7 siebte`, `8 achte`, `20
zwanzigste`, `101 einhunderterste`, `100 hundertste`, `1000 tausendste`,
`1000000 millionste`.

**Spanish** cards: `millón` 10^6, `mil` 10^3, `cien` 100, `noventa` 90,
`ochenta` 80, `setenta` 70, `sesenta` 60, `cincuenta` 50, `cuarenta` 40,
`treinta` 30, `veintinueve` 29, `veintiocho` 28, `veintisiete` 27,
`veintiséis` 26, `veinticinco` 25, `veinticuatro` 24, `veintitrés` 23,
`veintidós` 22, `veintiuno` 21, `veinte` 20, `diecinueve` 19, `dieciocho`
18, `diecisiete` 17, `dieciséis` 16, `quince` 15, `catorce` 14, `trece` 13,
`doce` 12, `once` 11, `diez` 10, `nueve` 9, `ocho` 8, `siete` 7, `seis` 6,
`cinco` 5, `cuatro` 4, `tres` 3, `dos` 2, `uno` 1, `cero` 0. Merge: if
`cnum == 1` and `nnum < 1_000_000` return right; if `cnum == 1` set `ctext
= "un"`; if `cnum == 100` and `nnum % 1000 != 0` append `to` to `ctext`;
if `nnum < cnum`, return `"{ctext} y {ntext}"` when `cnum < 100`, else
`"{ctext} {ntext}"`; if `nnum % 1_000_000 == 0` and `cnum > 1`, replace
`ntext` by its first `len - 3` chars plus `lones` (`millón -> millones`);
when `nnum == 100`, for 5 set `ctext = "quinien"` and empty `ntext`, for
7 set `ctext = "sete"`, for 9 set `ctext = "nove"` (leaving `ntext =
"cien"` for 7 and 9), then append `t` + `o` + `s` to `ntext` (so `cuatro +
cien -> cuatrocientos`, `quinientos`, `setecientos`, `novecientos`);
otherwise prefix `ntext` with one space; return product `ctext + ntext`. This faithfully keeps upstream `21000 -> veintiuno mil`.
Spanish ordinal: `0 -> ""`; for `1..=10` return stem + `o` from `1
primer, 2 segund, 3 tercer, 4 cuart, 5 quint, 6 sext, 7 séptim, 8 octav, 9
noven, 10 décim`; for `11..=29` take the tens stem with `é` replaced by
`e` + `o` + ordinal(remainder) (`20 vigesimo`, `21 vigesimoprimero`, `18
decimoctavo`); for `30..=100` return tens stem + `o` and, if remainder
nonzero, space + ordinal(remainder) (`30 trigésimo`, `31 trigésimo
primero`, `42 cuadragésimo segundo`, `80 octogésimo`, `100 centésimo`); for
`101..=1000` use the hundreds stem (`100 centésim`, `200 ducentésim`, `300
tricentésim`, `400 cuadrigentésim`, `500 quingentésim`, `600 sexcentésim`,
`700 septigentésim`, `800 octigentésim`, `900 noningentésim`, `1000
milésim`) + `o` plus space + ordinal(remainder) when nonzero; for values
above 1000 pick the largest power of 1000 `dec` not exceeding the value
(with stems `1000 milésim`, `10^6 millonésim`, `10^9 billonésim`), emit
optional cardinal(`value / dec`) (empty when quotient is 1) + stem + `o` +
space + ordinal(remainder), then replace every `oo` with `o` and trim
spaces. `OrdinalNum`: `{value}º` (U+00BA). Pinned cardinals: `0 cero`, `21
veintiuno`, `31 treinta y uno`, `42 cuarenta y dos`, `100 cien`, `101
ciento uno`, `200 doscientos`, `500 quinientos`, `700 setecientos`, `900
novecientos`, `1000 mil`, `1100 mil cien`, `1234 mil doscientos treinta y
cuatro`, `21000 veintiuno mil`, `100000 cien mil`, `101000 ciento uno mil`,
`1000000 un millón`, `2000000 dos millones`, `1000000000 mil millones`,
`1234567 un millón doscientos treinta y cuatro mil quinientos sesenta y
siete`, `-21 menos veintiuno`. Pinned ordinals: `0 ""` (`0º`), `1 primero`
(`1º`), `11 decimoprimero`, `20 vigesimo`, `21 vigesimoprimero`, `30
trigésimo`, `31 trigésimo primero`, `42 cuadragésimo segundo`, `100
centésimo`, `101 centésimo primero`, `1000 milésimo`, `1000000
millonésimo`.

Errors: `Num2Words::new(999_999_999_999 + 1).to_words()` and
`num2words(-1_000_000_000_000, Lang::En, Form::Cardinal)` are
`OutOfRange(value)`; `num2words(-1, Lang::En, Form::Ordinal)` and
`Form::OrdinalNum` are `InvalidOrdinal(-1)`; `Lang::parse("xx")` is
`UnsupportedLanguage("xx".into())`; `Lang::parse("FR-fr") == Ok(Fr)`.

### W6-C · `titlecase` (ports Python titlecase 2.4.1 defaults)

```rust
pub const DEFAULT_SMALL_WORDS: &[&str] = &[
    "a", "an", "and", "as", "at", "but", "by", "en", "for", "if", "in",
    "of", "on", "or", "the", "to", "v", "v.", "via", "vs", "vs.",
];
pub struct Titlecase { /* private */ }
impl Titlecase {
    pub fn new() -> Self;
    pub fn small_words(self, words: &[&str]) -> Self;
    pub fn small_first_last(self, enabled: bool) -> Self; // default true
    pub fn preserve_blank_lines(self, enabled: bool) -> Self; // default false
    pub fn normalise_space_characters(self, enabled: bool) -> Self; // default false
    pub fn apply(&self, text: &str) -> String;
    pub fn apply_with<F>(&self, text: &str, callback: F) -> String
    where F: Fn(&str, bool) -> Option<String>;
}
impl Default for Titlecase;
pub fn titlecase(text: &str) -> String;
```

`titlecase(text)` equals `Titlecase::new().apply(text)`. `small_words`
replaces the default list; compare words and list entries ASCII
case-insensitively after trimming a single trailing `.` from both (so `v`
and `v.` in the default list match either form). An empty list disables
small-word handling. `apply_with` passes each raw whitespace-delimited word
token and the line's `all_caps` flag (`line.to_uppercase() == line`, so a
line with no lowercase characters is all caps) to the callback; a returned
`Some(non_empty)` word is used verbatim as an immutable token and skips all
later token casing and first/last edge rules for that token (`Some("")`
falls through); the line-level subphrase pass still runs, as in Python.

Line handling:

- `preserve_blank_lines == false` (default): split on runs of `\r`/`\n`
  (matching `[\r\n]+`), process each piece including empty leading/trailing
  pieces, and join with `\n`.
- `preserve_blank_lines == true`: normalise `\r\n` to `\n`, split on every
  `\n` (keeping empty lines), process each line, and join with `\n`.
- Inside each line split on every single Unicode whitespace character
  (equivalent to Python `split(r'(\s)', line)`), producing word tokens
  (including empty tokens between adjacent whitespace characters) and
  single-character whitespace separators. Preserve exact whitespace when
  `normalise_space_characters == false` by interleaving processed words with
  the original separators; when `normalise_space_characters == true` join
  the processed word tokens with one ASCII space (`" ".join(words)`), which
  converts every separator to a space but does not trim or merge existing
  empty tokens (`"a\t\tb" -> "A  B"`, `"text\twith\ttabs" -> "Text With
  Tabs"`).

Per-token rules in order (unicode-aware, equivalent to Python titlecase):

1. Callback override (above), immutable.
2. `all_caps` line and word matches uppercase initials with periods
   (`(?:[Uppercase]\.|[Uppercase]\.[Uppercase])+`, e.g. `U.S.`, `A.B.`):
   keep unchanged.
3. Apostrophe-second rule for words matching `^[dol]['’]letter+` (case-
   insensitive; e.g. `o'reilly`, `l'grange`, `d'artagnan`): if the first
   character is not one of `aeiouAEIOU`, lowercase it; otherwise uppercase
   it; uppercase the character after the apostrophe and keep the rest
   (`l'grange -> l'Grange`, `o'reilly -> O'Reilly`, `l'Grange -> l'Grange`).
4. `Mc`/`Mac` style: if a word starts with `Mc`, `mc`, or `MC` followed by
   at least 2 more word characters, replace the prefix with `Mc` and
   recursively titlecase the remainder with `small_first_last = true`
   (`mccay -> McCay`).
5. Titles with periods: words matching `^(mrs?|ms|dr)$` case-insensitively
   are normalised to first char uppercase + rest unchanged (`mr -> Mr`,
   `DR -> DR`).
6. Inline period rule: if the word contains a letter-dot-letter pattern
   (`Letter\.Letter`, including domains/URLs), keep unchanged.
7. `UC_ELSEWHERE`: if the line is not all caps and the word contains an
   uppercase letter after at least one letter (e.g. `iTunes`, `iPhone`,
   `AT&T`, `PPPoE`), keep unchanged.
8. Common small word (whole token matches the small list, with optional
   trailing period for default `v`/`vs`): lowercase it.
9. If the word contains `/` and not `//`: split on `/`, recursively apply
   the token rules with `small_first_last = false` to each part, rejoin
   with `/`.
10. If the word contains `-`: split on `-`, recursively apply the token
    rules with `small_first_last = false` to each part, rejoin with `-`.
11. If `all_caps`, lowercase the word. Then if the word is longer than 2
    characters and every character is an ASCII consonant (letters other
    than `a e i o u y`), uppercase it and stop (e.g. `cnn -> CNN`, `tcp ->
    TCP`, but `udp` contains `u` so it capitalizes normally to `Udp`).
    Words of 2 characters or fewer are never treated as consonant acronyms.
12. Otherwise uppercase the first Unicode letter when only punctuation
    (not digits) precedes it; if the word starts with a digit, leave it
    unchanged (`2lmc -> 2lmc`).

After all tokens in a line are processed, if `small_first_last == true`:
for the first non-immutable token capitalize a leading small word after
leading punctuation (including quotes, e.g. `'by -> 'By`); for the last
non-immutable token capitalize a trailing small word (with optional one
punctuation char), so a bare final `of` becomes `Of`. Callback-returned
immutable tokens skip those two first/last edge rules.

Independently of `small_first_last`, the line-level `SUBPHRASE` pass then
runs on the assembled line, matching Python titlecase: after one of `: . ; ?
! - – ‒ — ―` followed by one ASCII space, a lowercase small-word prefix is
capitalized (case-sensitive matching; preserve the rest of the token; ASCII
`.`/`-` are included). Thus `"foo: a bar"` becomes `"Foo: A Bar"` even with
`small_first_last(false)`, `"x: TOKYO"` and `"v. AT&T"` stay unchanged, and
a callback-preserved immutable token is still capitalized when it starts
with a lowercase small-word prefix after a separator (e.g. callback
`"apple"` after `": "` becomes `"X: Apple"`, matching Python).

Pinned outputs (identical to Python titlecase):

- `"Q&A with steve jobs: 'that's what happens in technology'"` ->
  `"Q&A With Steve Jobs: 'That's What Happens in Technology'"`
- `"a title and/or string"` -> `"A Title and/or String"`
- `"a-b end-to-end two-not-three/three-by-four/five-and"` ->
  `"A-B End-to-End Two-Not-Three/Three-by-Four/Five-And"`
- `"Starting Sub-Phrase With a Small Word: a Trick, Perhaps?"` ->
  `"Starting Sub-Phrase With a Small Word: A Trick, Perhaps?"`
- `"Sub-Phrase With a Small Word in Quotes: 'a Trick, Perhaps?'"` ->
  `"Sub-Phrase With a Small Word in Quotes: 'A Trick, Perhaps?'"`
- `"'by the Way, small word at the start but within quotes.'"` ->
  `"'By the Way, Small Word at the Start but Within Quotes.'"`
- `"Words with all consonants like cnn are acronyms"` ->
  `"Words With All Consonants Like CNN Are Acronyms"`
- `"iTunes should be unmolested"` -> `"iTunes Should Be Unmolested"`
- `"O'Reilly should be untouched"` -> `"O'Reilly Should Be Untouched"`
- `"my name is o'reilly"` -> `"My Name Is O'Reilly"`
- `"l'grange l'grange l'Grange l'Grange"` -> `"l'Grange l'Grange l'Grange
  l'Grange"`
- `"mac mc MAC MC machine"` -> `"Mac Mc MAC MC Machine"`
- `"this v. that"` -> `"This v. That"`; `"this vs. that"` -> `"This vs.
  That"`
- `"this is just an example.com"` -> `"This Is Just an example.com"`;
  `"this is http://foo.com"` -> `"This Is http://foo.com"`
- `"this is a TEST"` -> `"This Is a TEST"`; `"THIS IS A TEST"` ->
  `"This Is a Test"`
- `"Mr mr Mrs Ms Mss Dr dr , Mr. and Mrs. Person"` ->
  `"Mr Mr Mrs Ms MSS Dr Dr , Mr. And Mrs. Person"`
- `"sending UDP packets over PPPoE works great"` -> `"Sending UDP Packets
  Over PPPoE Works Great"`
- `"EL NIÑO A ARRIVÉ HIER"` -> `"El Niño a Arrivé Hier"`
- Subphrase/case: `"x: TOKYO"` -> `"X: TOKYO"`; `"v. AT&T"` -> `"V.
  AT&T"`; `"x: AT&T"` -> `"X: AT&T"`;
  `Titlecase::new().small_first_last(false).apply("foo: a bar")` -> `"Foo:
  A Bar"`; a callback returning `Some("apple")` for `apple` on `"x:
  apple"` -> `"X: Apple"`; a callback returning `Some("of")` for `of` on
  `"x: of"` -> `"X: Of"`.
- `"nothing to be afraid of?"` -> `"Nothing to Be Afraid Of?"`;
  `"\"Nothing to be Afraid of?\""` -> `"\"Nothing to Be Afraid Of?\""`
- Blank lines: input `"Line number one\n\nand Line three\n"` default ->
  `"Line Number One\nAnd Line Three\n"`; with `preserve_blank_lines(true)`
  -> `"Line Number One\n\nAnd Line Three\n"`. With `preserve_blank_lines(true)`,
  `"\n\nLeading blank\n\n\nMulti-blank\n\n\n\n\nTrailing Blank\n\n"`
  preserves every line break; default collapses runs and keeps the leading
  and trailing empty piece.
- `normalise_space_characters(true)`: `"text\twith\ttabs"` -> `"Text With
  Tabs"`; `"a  b"` -> `"A  B"`; `"a\t\tb"` -> `"A  B"`;
  `"Text\u{00a0}With\u{00a0}Nonbreaking\u{00a0}Spaces"` -> `"Text With
  Nonbreaking Spaces"`; with false, tabs and NBSP stay untouched.
- Custom small words: `Titlecase::new().small_words(&["foo"]).apply("a foo
  bar")` -> `"A foo Bar"`. Default list `small_first_last(false)` on `"a
  title of the book"` -> `"a Title of the Book"` (edge small words stay
  lowercase).
- Callback: `titlecase("a simple tcp and udp wrapper")` -> `"A Simple TCP
  and Udp Wrapper"`; with a callback returning `Some("UDP".into())` for
  `udp` (case-insensitive) and `None` otherwise -> `"A Simple TCP and UDP
  Wrapper"`. Callback returning `Some("mIxEd".into())` for a token keeps it
  `"mIxEd"` even at line start/end.
- An empty string returns `""`; a single blank line (`"\n"`) returns
  `"\n"`; `"a\n"` returns `"A\n"`; `"a"` returns `"A"`; `"of"` returns
  `"Of"`.

Tests must cover all pinned outputs above, every option, callback, custom
small words, punctuation/quote edges, SUBPHRASE case-sensitivity and
independence from `small_first_last`, blank-line modes, normalise-spaces,
Unicode, and idempotence of already-title-cased input where pinned.

### W6-D · `pyphen` (ports the Liang pattern engine and `HyphDict` parser)

```rust
pub enum PyphenError {
    UnsupportedLanguage(String),
    InvalidDictionary(String),
}
pub struct Hyphenator { /* private */ }
impl Hyphenator {
    pub fn english_us() -> Hyphenator;
    pub fn for_language(lang: &str) -> Result<Hyphenator, PyphenError>;
    pub fn from_dic(dic: &str) -> Result<Hyphenator, PyphenError>;
    pub fn left(self, left: usize) -> Self;
    pub fn right(self, right: usize) -> Self;
    pub fn left_min(&self) -> usize;
    pub fn right_min(&self) -> usize;
    pub fn positions(&self, word: &str) -> Vec<usize>;
    pub fn inserted(&self, word: &str, hyphen: &str) -> String;
    pub fn iterate(&self, word: &str) -> Vec<(String, String)>;
    pub fn wrap(&self, word: &str, width: usize, hyphen: &str) -> Option<(String, String)>;
}
pub fn language_fallback(lang: &str) -> Option<&'static str>;
```

`Hyphenator::english_us()` uses a curated built-in word-position list for
English (US), not the full LibreOffice dictionary. It has `left_min() ==
2`, `right_min() == 2`, matches input case-insensitively, returns positions
in character units (Unicode scalar indices between characters, `0 < p <
word.chars().count()`), and keeps the original word text/case in `inserted`,
`iterate` and `wrap`. `for_language` trims, replaces `-` with `_`, lowercases, and maps `en` or
`en_` followed by one or more ASCII letters, digits or underscores (e.g.
`en`, `en_US`, `en-GB`, `EN_us`, `en_US_POSIX`) to `english_us()`; all other
tags, including malformed English-prefixed tags such as `enigma`, `en_` and
`en-`, return `UnsupportedLanguage(lang.to_string())`. `language_fallback`
returns `Some("en_US")` for those same valid English tags and `None`
otherwise. Built-in
words not in the curated table (short words, unknown words, `project`,
`python`, `rust`, `string`) return `[]` / unchanged input / `None` from
`wrap`.

The curated English list must include at least these exact entries:

```text
absolutely [2,4,8]            applications [2,5,7]        between [2]
beautiful [4,6]               browser [5]                  business [4]
computation [3,5,7]           computer [3,6]               conversation [3,6,8]
development [2,5,7]           dictionary [3,6]             different [3,6]
documentation [3,4,7,9]       example [2,4]                format [3]
formatting [3,6]              function [4]                 generation [3,5,6]
hyphenation [2,6]             implementation [2,5,8,10]    important [2,5]
information [2,5,7]           international [2,5,7,11]     keyboard [3]
language [3]                  localization [2,5,8]         module [3]
number [3]                    package [4]                  programming [3,7]
representation [3,5,8,10]     software [4]                 table [2]
telephone [4]                 testing [4]                  title [2]
together [2,6]                tomorrow [2,5]               transformation [5,8,10]
understand [2,5]              unicode [3]                  version [3]
weather [5]                   wonderful [3,6]              yesterday [3,6]
```

The curated table also includes common additions such as
`internationalization [2,5,7,11,13,16]`, `configuration [3,6,7,9]`,
`database [4]` and `understanding [2,5,10]`; it is still a curated table, not
a full dictionary.

`.left(n)` / `.right(n)` set the minimum number of characters before the
first / after the last allowed break; defaults are 2/2; filtering is `left
<= p <= word_chars - right` (so a too-large minimum yields no positions).
`positions(word)` lowercases the word for matching, pads with `.` on both
sides, slides every substring of the padded word of length up to the longest
pattern key, takes the maximum odd/even weight for each aligned gap from
all matching patterns (offset-adjusted), and returns the sorted ascending
character positions where the resulting weight is odd, filtered by
`left`/`right`. A custom dictionary with no matching pattern returns `[]`.

`from_dic(dic)` parses Hunspell `.dic` text in UTF-8:

- The first line is an encoding/header line and is always skipped (as in
  pyphen). Subsequent lines are trimmed; skip empty lines, lines starting
  with `%` or `#`, and lines starting with `LEFTHYPHENMIN`,
  `RIGHTHYPHENMIN`, `COMPOUNDLEFTHYPHENMIN` or `COMPOUNDRIGHTHYPHENMIN`.
  Header minima are not applied by the parser; defaults stay 2/2 until
  `.left()`/`.right()` are called.
- Decode every `^^hh` where `hh` are two lowercase or uppercase hex digits
  into that Unicode code point before parsing weights. A malformed `^^`
  escape returns `InvalidDictionary(line-numbered message)`.
- A valid pattern line is an alternating sequence of an optional single
  ASCII digit `0`–`9` and exactly one non-digit character (letters, `.`,
  decoded Unicode); it must contain at least one non-digit pattern
  character. Reject other forms, including nonstandard `/...=`
  alternative lines, with `InvalidDictionary`. If a pattern key repeats,
  the later line replaces the earlier one.
- Store each pattern's gap weights after trimming leading and trailing zero
  weights into an offset; skip patterns whose weights are all zero. If no
  usable patterns remain (or input is empty/header only), return
  `InvalidDictionary`.

Engine operation on a word of `n` characters: for every pattern match at
padded index `i`, add its weights to gap array positions `i - 1 +
k` (equivalently align the pattern's characters with the padded word and
place weight digits in the gaps between characters), keeping the maximum
weight at each position. Collect odd weights at character positions `i - 1`
(positions are between characters; position 0 is before the first character
and is filtered by `left >= 1`), then apply `left <= p <= n - right`.
`inserted(word, hyphen)` inserts `hyphen` at every returned position (in
order, preserving original case). `iterate(word)` returns the same split
points in descending position order (longest first): `(word[..p], word[p..])`
using character slicing. `wrap(word, width, hyphen)` lets `h = hyphen
chars count`; if `width <= h` return `None`; otherwise iterate descending
positions and return the first `(left + hyphen, right)` whose `left`
character count is `<= width - h`; if no position fits return `None`.

Pinned built-in examples: `positions("hyphenation") == [2, 6]`,
`inserted("hyphenation", "-") == "hy-phen-ation"`, `iterate("hyphenation") ==
[("hyphen", "ation"), ("hy", "phenation")]` (descending position order);
`wrap("hyphenation", 8, "-") == Some(("hyphen-", "ation"))`;
`wrap("hyphenation", 7, "-") == Some(("hyphen-", "ation"))`;
`wrap("hyphenation", 6, "-") == Some(("hy-", "phenation"))`;
`wrap("hyphenation", 1, "-") == None`; `positions("HyPhenation") == [2, 6]`;
`inserted("HyPhenation", "-") == "Hy-Phen-ation"`; `positions("computer") ==
[3, 6]`; `positions("module") == [3]`; `positions("project") == []`;
`positions("python") == []`; `positions("rust") == []`; `positions("string")
== []`; `left_min() == 2`; `right_min() == 2`;
`.left(3).positions("hyphenation") == [6]`;
`.right(6).positions("hyphenation") == [2]`; `.left(99).positions("x") ==
[]`. Also check a multi-character hyphen: `inserted("hyphenation", "--") ==
"hy--phen--ation"`; `wrap("hyphenation", 8, "--") == Some(("hyphen--",
"ation"))` (width 8 minus 2 hyphen chars leaves 6, and `"hyphen"` is 6
characters); `wrap("hyphenation", 7, "--") == Some(("hy--", "phenation"))`.

Required custom `.dic` parser/engine test:

```text
UTF-8
% comment line
LEFTHYPHENMIN 2
RIGHTHYPHENMIN 2
hy3ph
en3a
```

`Hyphenator::from_dic` on that text gives `positions("hyphenation") == [2,
6]`, `inserted("hyphenation", "-") == "hy-phen-ation"`, and `wrap(...)`
behaves as above. Tests must also cover an encoded `^^hh` character (decode
`^^hh` to the Unicode code point before parsing, e.g. `^^e9` -> `é`, in a
pattern line such as `^^e93x` -> `é3x`), zero-offset trimming, duplicate key
override, ignored comments/header minima, malformed `^^` escape ->
`InvalidDictionary`, `/`/`=` alternative line -> `InvalidDictionary`,
header-only input -> `InvalidDictionary`, and no pattern matches -> empty
positions. In Rust string literals write the two carets literally, e.g.
`"UTF-8\n^^e93x\n"`.

## Wave 7 — encoding, SemVer, JSON Pointer, JSON Patch

Each Wave 7 crate has `#![forbid(unsafe_code)]`, no panics on user input, a
README with install, quick start, API, behaviour, divergences and limits, tests
and MIT license, and at least one runnable doctest.

### W7-A · base58

```rust
pub const BITCOIN_ALPHABET: &str = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
pub enum Base58Error { InvalidAlphabet(String), InvalidCharacter { character: char, index: usize } }
pub fn encode(input: &[u8]) -> String;
pub fn decode(input: &str) -> Result<Vec<u8>, Base58Error>;
pub fn encode_with_alphabet(input: &[u8], alphabet: &str) -> Result<String, Base58Error>;
pub fn decode_with_alphabet(input: &str, alphabet: &str) -> Result<Vec<u8>, Base58Error>;
pub fn is_valid(input: &str) -> bool;
```

- Alphabets have 58 to 94 unique printable ASCII (`!`..`~`) characters, no
  whitespace or non-ASCII; shorter, duplicate or non-printable alphabets return
  `InvalidAlphabet(reason)`. The first character is digit zero.
- Encoding converts the non-zero suffix as a big-endian base-256 integer to
  base 58; each leading zero byte emits one leading zero-digit character. All
  zero bytes emit only zero digits. Empty bytes encode to `""`; empty string
  decodes to `[]`.
- Decoding counts leading zero-digit characters as zero bytes, then converts
  base-58 digits to bytes. Invalid characters (including whitespace and
  non-ASCII) return `InvalidCharacter { character, index }` with zero-based
  character position in the full input.
- Reference vectors: `encode(b"hello world") == "StV1DL6CwTryKyV"`,
  `encode(b"Hello World") == "JxF12TrwUP45BMd"`, `encode(b"abc") == "ZiCa"`,
  `[0,0,1] -> "112"`, `[0,1,2] -> "15T"`; all 256 byte values round-trip and
  custom alphabets round-trip with leading zeros. No checksum/Base58Check.
- Tests cover reference vectors, all bytes, leading zeros, invalid characters
  with positions, custom alphabets, alphabet validation and Unicode input.

### W7-B · semver-lite

```rust
pub enum Identifier { Numeric(u64), Alpha(String) }
pub struct Version { pub major: u64, pub minor: u64, pub patch: u64, pub pre: Vec<Identifier>, pub build: Vec<String> }
pub enum SemverError { Empty, Whitespace, CoreParts, InvalidNumber(String), LeadingZero(String), NumericOverflow(String), EmptySuffix, EmptyIdentifier, InvalidIdentifier(String) }
impl Version {
    pub fn new(major: u64, minor: u64, patch: u64) -> Self;
    pub fn parse(input: &str) -> Result<Self, SemverError>;
    pub fn is_prerelease(&self) -> bool;
    pub fn precedence_cmp(&self, other: &Self) -> std::cmp::Ordering;
    pub fn exact_eq(&self, other: &Self) -> bool;
    pub fn bump_major(&self) -> Self;
    pub fn bump_minor(&self) -> Self;
    pub fn bump_patch(&self) -> Self;
}
// Display, FromStr, PartialEq, Eq, PartialOrd, Ord
```

- Strict SemVer 2.0.0: `major.minor.patch[-pre][+build]`. Reject empty/whitespace,
  surrounding whitespace, wrong core part count, non-digits, leading zeros in
  core numbers and numeric prerelease identifiers, empty prerelease/build
  suffix or dot identifiers, characters outside ASCII alphanumerics and `-`,
  and numbers above `u64::MAX`. Build identifiers allow leading zeros; letters
  and hyphens make an identifier `Alpha` even if it contains digits.
- Precedence compares major/minor/patch numerically; release ranks above
  prerelease; prerelease identifiers compare left to right with numeric <
  alphanumeric, numeric numerically, alphanumeric in ASCII order, shorter list
  lower when prefixes match. Build metadata never affects precedence.
- `PartialEq`/`Eq`/`Ord` compare precedence only (build ignored); `exact_eq`
  compares core, prerelease and build. `to_string` round-trips the canonical
  text. Bumps reset lower parts and suffixes and saturate at `u64::MAX`.
- Tests cover full parse/display, hyphens and build leading zeros, the SemVer
  precedence chain, build-metadata equality rules, every parse error class,
  bumps and saturation, `FromStr` and sorting.

### W7-C · jsonpointer

```rust
pub enum PointerError { InvalidPointer(String), InvalidEscape(String), NotFound(String), NotIndex(String), IndexOutOfBounds(String), NotContainer(String), CannotRemoveRoot }
pub fn parse(pointer: &str) -> Result<Vec<String>, PointerError>;
pub fn escape(token: &str) -> String;
pub fn unescape(token: &str) -> Result<String, PointerError>;
pub fn build<S: AsRef<str>>(tokens: &[S]) -> String;
pub fn resolve<'a>(document: &'a serde_json::Value, pointer: &str) -> Result<&'a serde_json::Value, PointerError>;
pub fn exists(document: &serde_json::Value, pointer: &str) -> bool;
pub fn set(document: &serde_json::Value, pointer: &str, value: serde_json::Value) -> Result<serde_json::Value, PointerError>;
pub fn remove(document: &serde_json::Value, pointer: &str) -> Result<(serde_json::Value, serde_json::Value), PointerError>;
```

- Empty pointer is the root. Non-empty pointer must start with `/`; tokens
  split on `/`, so `/` is one empty token and `//` is two. `~0` -> `~`, `~1`
  -> `/` in a single pass (`~01` -> `~1`); other `~` escapes are
  `InvalidEscape`. `escape` replaces `~` then `/`; `build` emits `/` before
  each escaped token, empty list -> `""`.
- Lookup: exact object keys; arrays require ASCII digits with no leading zero
  except `0`; invalid token -> `NotIndex`, out of range -> `IndexOutOfBounds`,
  missing key -> `NotFound`, scalar traversal -> `NotContainer`. `-` is not
  resolved by `resolve`. `exists` returns false on any error.
- `set` clones: root returns the new value; object inserts/replaces; array
  replaces existing index only, `-` appends; missing intermediates or bad
  indices error. `remove` clones and returns `(new_document, removed)`; objects
  remove keys, arrays remove and shift; root -> `CannotRemoveRoot`; missing or
  bad index errors. Inputs are never mutated.
- Tests cover the RFC 6901 example document, Unicode keys, token parsing and
  escapes, resolve/exists errors, set add/replace/append/root/failures, remove
  object/array/root/failures and immutability.

### W7-D · jsonpatch

```rust
pub enum Operation { Add { path: String, value: Value }, Remove { path: String }, Replace { path: String, value: Value }, Move { from: String, path: String }, Copy { from: String, path: String }, Test { path: String, value: Value } }
pub struct Patch { pub operations: Vec<Operation> }
pub enum PatchError { NotArray, InvalidOperation { index: usize, message: String }, Pointer { index: usize, path: String, message: String }, NotFound { index: usize, path: String }, TestFailed { index: usize, path: String }, CannotRemoveRoot { index: usize }, CannotMoveIntoChild { index: usize, from: String, path: String } }
impl Patch {
    pub fn new() -> Self;
    pub fn parse(value: &Value) -> Result<Self, PatchError>;
    pub fn to_value(&self) -> Value;
    pub fn apply(&self, document: &Value) -> Result<Value, PatchError>;
    pub fn add(self, path: impl Into<String>, value: Value) -> Self;
    pub fn remove(self, path: impl Into<String>) -> Self;
    pub fn replace(self, path: impl Into<String>, value: Value) -> Self;
    pub fn move_to(self, from: impl Into<String>, path: impl Into<String>) -> Self;
    pub fn copy_from(self, from: impl Into<String>, path: impl Into<String>) -> Self;
    pub fn test(self, path: impl Into<String>, value: Value) -> Self;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}
pub fn apply(document: &Value, patch: &Value) -> Result<Value, PatchError>;
```

- Patch JSON must be an array of objects; each has string `op` and string
  `path`; `add`/`replace`/`test` require `value` (any JSON including null);
  `move`/`copy` require string `from`; unknown op/missing/wrong field returns
  `InvalidOperation { index, message }`; extra members are ignored.
- `add`: root replaces; object inserts or replaces; array index `0..=len`
  inserts, `-` appends; missing parents/bad indices error. `remove`: existing
  member/element only, root -> `CannotRemoveRoot`. `replace`: target must exist
  (root allowed). `test`: resolves and compares `Value` equality; mismatch ->
  `TestFailed { index, path }`. `copy`: clones source then adds at path. `move`:
  rejects moving into proper descendant (`CannotMoveIntoChild`), checks source
  exists, equal paths are a no-op, otherwise removes source then adds at path
  evaluated after removal.
- Pointers follow RFC 6901 inside this crate (no sibling crate dependency).
  Operations run on a clone in order; application stops at the first error and
  the caller's document is unchanged. `to_value` emits standard operation
  objects; parse -> to_value -> parse preserves operations and later values
  including null.
- Tests cover each operation, root add/replace/test/remove, array insertion and
  bounds, move/copy errors, pointer escaping and invalid pointers, test failure,
  atomicity, every parse error and typed round trips.

## Full testing and polish pass clarifications (2026-12-16)

The full testing and polish pass reviewed all 39 Python-port crates. Public API
signatures are unchanged. These clarifications pin behaviour that earlier
sections left open or described less strictly:

- `bleach`: numeric character references decode any number of decimal or hex
  digits (not only 8), with over-range values becoming `U+FFFD`. Protocol
  checks run on the fully decoded attribute value, closing the
  `java&#0000000099;cript:` bypass.
- `feedparser`: RFC 2822 years must be exactly 2 or 4 ASCII digits with no
  sign; signed or malformed years leave the parsed date as `None`.
- `dateutil`: `RRule::new` truncates sub-second nanoseconds on `dtstart` so the
  first occurrence is not skipped. The flexible parser accepts comma decimal
  separators in named time forms such as `9:30:00,5 PM`.
- `configparser`: `set` trims option names before lowercasing, matching the
  documented key rules.
- `base58`: custom alphabets must contain 58 to 94 printable ASCII characters;
  longer alphabets return `Base58Error::InvalidAlphabet` with a clear message.
- `humanize`: very large finite year counts above the `u64` range print the
  rounded floating-point year count instead of saturating at `u64::MAX`.
- `isodate`: negative and expanded years format with their full year number
  instead of zero-padding. `datetime_isoformat` writes minute-granularity
  offsets and drops any non-zero offset seconds (`+01:01:01` formats as
  `+01:01`).
- `itsdangerous` and `fernet`: base64url decoding rejects non-canonical trailing
  bits instead of accepting alternate encodings of the same value.
- `glom` and `jsonpointer`: overflowing array indices return an invalid-index
  error instead of wrapping.
- `markdown`: blockquote and inline link/emphasis nesting is capped at 64
  levels to prevent stack overflow on hostile input.
- `requests`: surrounding URL whitespace is trimmed, but internal Unicode
  whitespace and control characters are rejected.
- `jwt`: malformed `typ`/`kid` header values return `InvalidToken` before the
  algorithm allow-list check, matching the documented decode order.
- `slugify`: alphanumeric separators no longer split words during truncation.
- `jsonpatch`: `move` array indices are evaluated after source removal.
- `filelock`: a zero timeout checks once and returns immediately, including
  when the lock is free.
- `jsonschema`: `additionalItems` applies only to a draft-7 tuple `items`.
  It is ignored when `prefixItems` is present (coexistence with tuple `items`
  is rejected as `InvalidSchema`), but its boolean/schema shape is still
  validated. Shape validation errors are pinned by tests.
- `inflect`, `jsonpatch`, `jsonpointer`, `semver-lite`, `shortuuid`, `tabulate`,
  `tenacity`, `titlecase`, `transitions`, `werkzeug`: additional regression
  tests pin separator trimming, escaped keys, builder defaults, saturating
  waits, callback flags, duplicate transition registration, and Unicode/space
  redirect percent-encoding.
