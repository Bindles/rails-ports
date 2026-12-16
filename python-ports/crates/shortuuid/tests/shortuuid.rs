use shortuuid::{ShortUuid, ShortUuidError, DEFAULT_ALPHABET};

const SAMPLE: &str = "12345678-1234-5678-1234-567812345678";
const SAMPLE_SHORT: &str = "5FdNqEYASQvT6ZhBtUuVoV";
const MAX: &str = "ffffffff-ffff-ffff-ffff-ffffffffffff";
const MAX_SHORT: &str = "oZEq7ovRbLq6UnGMPwc8B5";
const ZERO: &str = "00000000-0000-0000-0000-000000000000";

fn assert_error_trait<E: std::error::Error + Send + Sync + 'static>() {}

#[test]
fn default_alphabet_constant() {
    assert_eq!(
        DEFAULT_ALPHABET,
        "23456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
    );
    let chars: Vec<char> = DEFAULT_ALPHABET.chars().collect();
    assert_eq!(chars.len(), 57);
    let mut unique = chars.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), 57);
    for ambiguous in ['0', 'O', 'I', 'l'] {
        assert!(!DEFAULT_ALPHABET.contains(ambiguous), "found {ambiguous}");
    }
    assert_eq!(ShortUuid::new().alphabet(), DEFAULT_ALPHABET);
    assert_eq!(ShortUuid::default().alphabet(), DEFAULT_ALPHABET);
}

#[test]
fn encode_known_vectors() {
    let su = ShortUuid::new();
    assert_eq!(su.encode(SAMPLE).unwrap(), SAMPLE_SHORT);
    assert_eq!(su.encode(MAX).unwrap(), MAX_SHORT);
    assert_eq!(su.encode(ZERO).unwrap(), "2");
    assert_eq!(
        su.encode("00000000-0000-0000-0000-000000000001").unwrap(),
        "3"
    );
    assert_eq!(
        su.encode("00000000-0000-0000-0000-000000000002").unwrap(),
        "4"
    );
    assert_eq!(SAMPLE_SHORT.len(), 22);
    assert_eq!(MAX_SHORT.len(), 22);
    assert!(SAMPLE_SHORT.chars().all(|c| DEFAULT_ALPHABET.contains(c)));
    assert!(MAX_SHORT.chars().all(|c| DEFAULT_ALPHABET.contains(c)));
}

#[test]
fn encode_accepts_plain_and_uppercase_hex() {
    let su = ShortUuid::new();
    assert_eq!(
        su.encode("12345678123456781234567812345678").unwrap(),
        SAMPLE_SHORT
    );
    assert_eq!(
        su.encode("DEADBEEF-DEAD-BEEF-DEAD-BEEFDEADBEEF").unwrap(),
        su.encode("deadbeef-dead-beef-dead-beefdeadbeef").unwrap()
    );
    assert_eq!(
        su.encode("FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF").unwrap(),
        MAX_SHORT
    );
    assert_eq!(
        su.encode("ffffffffffffffffffffffffffffffff").unwrap(),
        MAX_SHORT
    );
}

#[test]
fn decode_known_vectors() {
    let su = ShortUuid::new();
    assert_eq!(su.decode(SAMPLE_SHORT).unwrap(), SAMPLE);
    assert_eq!(su.decode(MAX_SHORT).unwrap(), MAX);
    assert_eq!(su.decode("2").unwrap(), ZERO);
    assert_eq!(
        su.decode("3").unwrap(),
        "00000000-0000-0000-0000-000000000001"
    );
    assert_eq!(
        su.decode("4").unwrap(),
        "00000000-0000-0000-0000-000000000002"
    );
}

#[test]
fn decode_accepts_zero_padding() {
    let su = ShortUuid::new();
    assert_eq!(su.decode("22").unwrap(), ZERO);
    assert_eq!(su.decode("222").unwrap(), ZERO);
    assert_eq!(su.decode(&format!("2{SAMPLE_SHORT}")).unwrap(), SAMPLE);
    assert_eq!(su.decode(&format!("22{MAX_SHORT}")).unwrap(), MAX);
}

#[test]
fn round_trips() {
    let su = ShortUuid::new();
    let uuids = [
        ZERO,
        "00000000-0000-0000-0000-000000000001",
        "00000000-0000-0000-0000-000000000002",
        SAMPLE,
        "00000000-0000-0000-0000-00000000ffff",
        "deadbeef-dead-beef-dead-beefdeadbeef",
        "80000000-0000-0000-0000-000000000000",
        "7fffffff-ffff-ffff-ffff-ffffffffffff",
        MAX,
    ];
    for uuid in uuids {
        let short = su.encode(uuid).unwrap();
        assert_eq!(su.decode(&short).unwrap(), uuid, "short={short}");
    }
}

#[test]
fn decode_rejects_characters_outside_alphabet() {
    let su = ShortUuid::new();
    // '0', 'O', 'I' and 'l' are deliberately not in the default alphabet.
    assert_eq!(
        su.decode("5FdNqEYASQvT6ZhBtUuVo0"),
        Err(ShortUuidError::InvalidCharacter('0'))
    );
    assert_eq!(su.decode("I"), Err(ShortUuidError::InvalidCharacter('I')));
    assert_eq!(su.decode("O"), Err(ShortUuidError::InvalidCharacter('O')));
    assert_eq!(su.decode("l"), Err(ShortUuidError::InvalidCharacter('l')));
    assert_eq!(
        su.decode("ab cd"),
        Err(ShortUuidError::InvalidCharacter(' '))
    );
    assert_eq!(su.decode("é"), Err(ShortUuidError::InvalidCharacter('é')));
    assert_eq!(su.decode("-"), Err(ShortUuidError::InvalidCharacter('-')));
    // The error names the offending character.
    let message = ShortUuidError::InvalidCharacter('0').to_string();
    assert!(message.contains('0'));
}

#[test]
fn decode_rejects_overflow_and_empty_input() {
    let su = ShortUuid::new();
    // 57^22 - 1 does not fit in 128 bits.
    let too_big = "z".repeat(22);
    assert_eq!(su.decode(&too_big), Err(ShortUuidError::InvalidUuid));
    let much_too_big = "z".repeat(40);
    assert_eq!(su.decode(&much_too_big), Err(ShortUuidError::InvalidUuid));
    // Some 22-character values do fit (the maximum UUID does).
    assert_eq!(su.decode(MAX_SHORT).unwrap(), MAX);
    assert_eq!(su.decode(""), Err(ShortUuidError::InvalidUuid));
}

#[test]
fn encode_rejects_invalid_uuids() {
    let su = ShortUuid::new();
    assert_eq!(su.encode(""), Err(ShortUuidError::InvalidUuid));
    assert_eq!(su.encode("not-a-uuid"), Err(ShortUuidError::InvalidUuid));
    assert_eq!(
        su.encode("123456781-234-5678-1234-567812345678"),
        Err(ShortUuidError::InvalidUuid)
    );
    assert_eq!(
        su.encode("1234567-81234-5678-1234-567812345678"),
        Err(ShortUuidError::InvalidUuid)
    );
    assert_eq!(
        su.encode("12345678-1234-5678-1234-56781234567"),
        Err(ShortUuidError::InvalidUuid)
    );
    assert_eq!(
        su.encode("12345678-1234-5678-1234-5678123456789"),
        Err(ShortUuidError::InvalidUuid)
    );
    assert_eq!(
        su.encode("g2345678-1234-5678-1234-567812345678"),
        Err(ShortUuidError::InvalidUuid)
    );
    assert_eq!(
        su.encode("1234567812345678123456781234567g"),
        Err(ShortUuidError::InvalidUuid)
    );
    assert_eq!(
        su.encode("1234567812345678123456781234567"),
        Err(ShortUuidError::InvalidUuid)
    );
    assert_eq!(
        su.encode("zzzzzzzz-zzzz-zzzz-zzzz-zzzzzzzzzzzz"),
        Err(ShortUuidError::InvalidUuid)
    );
    assert_eq!(
        su.encode("12345678_1234_5678_1234_567812345678"),
        Err(ShortUuidError::InvalidUuid)
    );
}

#[test]
fn custom_hex_alphabet() {
    let su = ShortUuid::with_alphabet("0123456789abcdef").unwrap();
    assert_eq!(su.alphabet(), "0123456789abcdef");
    assert_eq!(
        su.encode(SAMPLE).unwrap(),
        "12345678123456781234567812345678"
    );
    assert_eq!(su.encode(MAX).unwrap(), "ffffffffffffffffffffffffffffffff");
    assert_eq!(su.encode(ZERO).unwrap(), "0");
    assert_eq!(
        su.decode("12345678123456781234567812345678").unwrap(),
        SAMPLE
    );
    assert_eq!(su.decode("ffffffffffffffffffffffffffffffff").unwrap(), MAX);
    assert_eq!(su.decode("0").unwrap(), ZERO);
    assert_eq!(
        su.decode("100000000000000000000000000000000"),
        Err(ShortUuidError::InvalidUuid)
    );
    assert_eq!(su.decode("g"), Err(ShortUuidError::InvalidCharacter('g')));
    for uuid in [ZERO, SAMPLE, MAX, "01234567-89ab-cdef-0123-456789abcdef"] {
        let short = su.encode(uuid).unwrap();
        assert_eq!(su.decode(&short).unwrap(), uuid);
    }
}

#[test]
fn custom_upper_alphabet() {
    let su = ShortUuid::with_alphabet("ABCDEFGHIJKLMNOPQRSTUVWXYZ").unwrap();
    assert_eq!(su.encode(SAMPLE).unwrap(), "DYFDZKQSHYWPIOIHRUGTILCKWDC");
    assert_eq!(su.encode(MAX).unwrap(), "CDHEFOMRSRXETMSVHTOMCUNGJKBV");
    assert_eq!(su.decode("DYFDZKQSHYWPIOIHRUGTILCKWDC").unwrap(), SAMPLE);
    assert_eq!(su.decode("CDHEFOMRSRXETMSVHTOMCUNGJKBV").unwrap(), MAX);
    // Lowercase letters are not in this alphabet.
    assert_eq!(
        su.decode("dyfd"),
        Err(ShortUuidError::InvalidCharacter('d'))
    );
    // Leading zero digits decode to the zero UUID, which encodes minimally.
    let uuid = su.decode("AAAA").unwrap();
    assert_eq!(uuid, ZERO);
    assert_eq!(su.encode(&uuid).unwrap(), "A");
}

#[test]
fn binary_alphabet() {
    let su = ShortUuid::with_alphabet("01").unwrap();
    assert_eq!(
        su.encode("00000000-0000-0000-0000-000000000002").unwrap(),
        "10"
    );
    assert_eq!(
        su.encode("00000000-0000-0000-0000-0000000000ff").unwrap(),
        "11111111"
    );
    assert_eq!(su.encode(ZERO).unwrap(), "0");
    assert_eq!(su.decode("0").unwrap(), ZERO);
    assert_eq!(
        su.decode("10").unwrap(),
        "00000000-0000-0000-0000-000000000002"
    );
    assert_eq!(
        su.decode("11111111").unwrap(),
        "00000000-0000-0000-0000-0000000000ff"
    );
    assert_eq!(su.decode("2"), Err(ShortUuidError::InvalidCharacter('2')));
    // 129 bits overflow.
    let too_long = format!("1{}", "0".repeat(128));
    assert_eq!(su.decode(&too_long), Err(ShortUuidError::InvalidUuid));
    // 128 bits fit.
    let max_bits = "1".repeat(128);
    assert_eq!(su.decode(&max_bits).unwrap(), MAX);
}

#[test]
fn single_character_alphabet() {
    let su = ShortUuid::with_alphabet("x").unwrap();
    assert_eq!(su.encode(SAMPLE).unwrap(), "x");
    assert_eq!(su.encode(ZERO).unwrap(), "x");
    assert_eq!(su.encode(MAX).unwrap(), "x");
    assert_eq!(su.decode("x").unwrap(), ZERO);
    assert_eq!(su.decode("xxx").unwrap(), ZERO);
    assert_eq!(su.decode("y"), Err(ShortUuidError::InvalidCharacter('y')));
    assert_eq!(su.decode(""), Err(ShortUuidError::InvalidUuid));
}

#[test]
fn alphabet_validation_errors() {
    assert!(matches!(
        ShortUuid::with_alphabet(""),
        Err(ShortUuidError::InvalidAlphabet(message)) if message.contains("empty")
    ));
    let too_long: String = ('a'..='z')
        .chain('A'..='Z')
        .chain('0'..='9')
        .take(58)
        .collect();
    assert_eq!(too_long.chars().count(), 58);
    assert!(matches!(
        ShortUuid::with_alphabet(&too_long),
        Err(ShortUuidError::InvalidAlphabet(message)) if message.contains("57")
    ));
    assert!(matches!(
        ShortUuid::with_alphabet("aab"),
        Err(ShortUuidError::InvalidAlphabet(message)) if message.contains('a')
    ));
    assert!(matches!(
        ShortUuid::with_alphabet("αβγα"),
        Err(ShortUuidError::InvalidAlphabet(message)) if message.contains('α')
    ));
    assert!(matches!(
        ShortUuid::with_alphabet(&format!("{}a", DEFAULT_ALPHABET)),
        Err(ShortUuidError::InvalidAlphabet(_))
    ));
}

#[test]
fn alphabet_of_maximum_length_works() {
    // 57 unique characters in reverse order: a full-size custom alphabet.
    let reversed: String = DEFAULT_ALPHABET.chars().rev().collect();
    assert_eq!(reversed.chars().count(), 57);
    let su = ShortUuid::with_alphabet(&reversed).unwrap();
    assert_eq!(su.alphabet(), reversed);
    for uuid in [ZERO, SAMPLE, MAX] {
        let short = su.encode(uuid).unwrap();
        assert!(short.chars().all(|c| reversed.contains(c)));
        assert_eq!(su.decode(&short).unwrap(), uuid);
    }
    // The first character of the reversed alphabet is the digit zero; encode
    // of zero is one digit and the maximum value is 22 characters.
    assert_eq!(su.encode(ZERO).unwrap(), "z");
    assert_eq!(su.encode(MAX).unwrap().chars().count(), 22);
    // Different alphabets give different encodings for the same UUID.
    let default_short = ShortUuid::new().encode(SAMPLE).unwrap();
    assert_ne!(su.encode(SAMPLE).unwrap(), default_short);
}

#[test]
fn unicode_alphabet_round_trips_and_rejects_outside_characters() {
    let alphabet = "αβγδεζηθικλμνξοπρστυφχψω";
    let su = ShortUuid::with_alphabet(alphabet).unwrap();
    assert_eq!(su.alphabet(), alphabet);
    for uuid in [ZERO, SAMPLE, MAX] {
        let short = su.encode(uuid).unwrap();
        assert!(short.chars().all(|ch| alphabet.contains(ch)));
        assert_eq!(su.decode(&short).unwrap(), uuid);
    }
    assert_eq!(su.decode("A"), Err(ShortUuidError::InvalidCharacter('A')));
    assert_eq!(
        ShortUuid::with_alphabet("αα").unwrap_err(),
        ShortUuidError::InvalidAlphabet("alphabet contains duplicate character 'α'".to_owned())
    );
}

#[test]
fn generated_uuid_is_version_4_and_round_trips() {
    let su = ShortUuid::new();
    let mut generated = Vec::new();
    for _ in 0..8 {
        let short = su.uuid().unwrap();
        // Encoding is minimal (no padding), so a v4 UUID with zero high digits
        // can be shorter than 22 characters.
        assert!(!short.is_empty() && short.chars().count() <= 22);
        assert!(short.chars().all(|c| DEFAULT_ALPHABET.contains(c)));
        let uuid = su.decode(&short).unwrap();
        assert_eq!(uuid.len(), 36);
        let bytes = uuid.as_bytes();
        assert_eq!(bytes[8], b'-');
        assert_eq!(bytes[13], b'-');
        assert_eq!(bytes[18], b'-');
        assert_eq!(bytes[23], b'-');
        assert_eq!(bytes[14], b'4', "version nibble in {uuid}");
        assert!(
            matches!(bytes[19], b'8' | b'9' | b'a' | b'b'),
            "variant nibble in {uuid}"
        );
        generated.push(short);
    }
    generated.sort();
    let before = generated.len();
    generated.dedup();
    assert_eq!(generated.len(), before, "generated ids collided");
    assert!(su.decode(&generated[0]).is_ok());
}

#[test]
fn generated_uuid_with_custom_alphabet_round_trips() {
    let su = ShortUuid::with_alphabet("0123456789abcdef").unwrap();
    let short = su.uuid().unwrap();
    assert!(!short.is_empty() && short.len() <= 32);
    assert!(short.chars().all(|c| c.is_ascii_hexdigit()));
    let uuid = su.decode(&short).unwrap();
    assert_eq!(uuid.as_bytes()[14], b'4');
    assert_eq!(su.encode(&uuid).unwrap(), short);
}

#[test]
fn errors_display_and_trait() {
    assert_error_trait::<ShortUuidError>();
    assert_eq!(
        ShortUuidError::InvalidUuid.to_string(),
        "invalid UUID value"
    );
    assert_eq!(
        ShortUuidError::InvalidCharacter('0').to_string(),
        "invalid character '0' in short UUID"
    );
    assert_eq!(
        ShortUuidError::InvalidAlphabet("alphabet is empty".to_owned()).to_string(),
        "invalid alphabet: alphabet is empty"
    );
    assert_ne!(
        ShortUuidError::InvalidUuid,
        ShortUuidError::InvalidCharacter('x')
    );
}
