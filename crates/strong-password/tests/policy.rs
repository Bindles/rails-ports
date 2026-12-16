use std::collections::HashSet;

use strong_password::{PasswordError, PasswordErrors, PasswordPolicy, COMMON_PASSWORDS};

const VALID: &str = "Correct-Horse-9-Battery";

fn permissive() -> PasswordPolicy {
    PasswordPolicy::new()
        .min_length(1)
        .max_length(256)
        .require_lowercase(false)
        .require_uppercase(false)
        .require_number(false)
        .require_symbol(false)
        .reject_common(false)
        .max_consecutive_repeats(0)
        .reject_sequences(false)
        .min_unique_chars(0)
}

#[test]
fn defaults_and_new_match() {
    let policy = PasswordPolicy::new();
    assert_eq!(policy, PasswordPolicy::default());
    assert_eq!(policy.min_length, 12);
    assert_eq!(policy.max_length, 128);
    assert!(policy.require_lowercase);
    assert!(policy.require_uppercase);
    assert!(policy.require_number);
    assert!(!policy.require_symbol);
    assert!(policy.reject_common);
    assert_eq!(policy.max_consecutive_repeats, 3);
    assert!(policy.reject_sequences);
    assert_eq!(policy.min_unique_chars, 6);
}

#[test]
fn valid_password_passes_with_top_score() {
    let score = PasswordPolicy::new().validate(VALID).unwrap();
    assert_eq!(score.value(), 4);
    assert_eq!(score.to_string(), "4");
}

#[test]
fn each_missing_class_is_reported() {
    let policy = PasswordPolicy::new();
    let errors = policy.validate("CORRECT-HORSE-9-BATTERY").unwrap_err();
    assert_eq!(errors.errors(), &[PasswordError::MissingLowercase]);

    let errors = policy.validate("correct-horse-9-battery").unwrap_err();
    assert_eq!(errors.errors(), &[PasswordError::MissingUppercase]);

    let errors = policy.validate("Correct-Horse-Battery").unwrap_err();
    assert_eq!(errors.errors(), &[PasswordError::MissingNumber]);

    let errors = policy
        .clone()
        .require_symbol(true)
        .validate("CorrectHorse9Battery")
        .unwrap_err();
    assert_eq!(errors.errors(), &[PasswordError::MissingSymbol]);
}

#[test]
fn symbol_is_optional_by_default_and_non_ascii_counts_as_symbol() {
    let policy = PasswordPolicy::new();
    assert!(policy.validate("CorrectHorse9Battery").is_ok());
    assert_eq!(
        policy
            .clone()
            .require_symbol(true)
            .validate("CorrectHorse9Battery")
            .unwrap_err()
            .errors(),
        &[PasswordError::MissingSymbol]
    );

    let symbol_policy = permissive()
        .min_length(8)
        .require_symbol(true)
        .validate("éééééééé")
        .unwrap();
    assert_eq!(symbol_policy.value(), 1);
}

#[test]
fn length_boundaries_and_unicode_scalars() {
    let policy = permissive()
        .min_length(8)
        .max_length(10)
        .min_unique_chars(0);
    assert_eq!(
        policy.validate("abcdefg").unwrap_err().errors(),
        &[PasswordError::TooShort { min: 8, actual: 7 }]
    );
    assert!(policy.validate("abcdefgh").is_ok());
    assert!(policy.validate("abcdefghij").is_ok());
    assert_eq!(
        policy.validate("abcdefghijk").unwrap_err().errors(),
        &[PasswordError::TooLong {
            max: 10,
            actual: 11
        }]
    );

    // Eight Unicode scalar values, sixteen UTF-8 bytes.
    let unicode = "éééééééé";
    assert_eq!(unicode.chars().count(), 8);
    assert_eq!(unicode.len(), 16);
    assert_eq!(policy.validate(unicode).unwrap().value(), 1);
}

#[test]
fn common_passwords_are_exact_after_lowercasing() {
    let policy = PasswordPolicy::new();
    let errors = policy.validate("Password").unwrap_err();
    assert!(errors.contains(&PasswordError::TooShort { min: 12, actual: 8 }));
    assert!(errors.contains(&PasswordError::MissingNumber));
    assert!(errors.contains(&PasswordError::CommonPassword));

    let errors = policy.validate("pAsSwOrD").unwrap_err();
    assert!(errors.contains(&PasswordError::CommonPassword));

    // Substring is not a match.
    assert!(policy.validate("MyPassword!2024").is_ok());

    let errors = policy
        .reject_common(false)
        .validate("password")
        .unwrap_err();
    assert!(!errors.contains(&PasswordError::CommonPassword));
}

#[test]
fn common_list_has_at_least_forty_unique_entries() {
    assert!(COMMON_PASSWORDS.len() >= 40);
    let unique: HashSet<&str> = COMMON_PASSWORDS.iter().copied().collect();
    assert_eq!(unique.len(), COMMON_PASSWORDS.len());
    for expected in [
        "password",
        "password123",
        "123456",
        "123456789",
        "qwerty",
        "letmein",
        "admin",
        "welcome",
        "iloveyou",
        "monkey",
        "dragon",
        "master",
        "sunshine",
        "princess",
        "football",
        "baseball",
        "abc123",
        "trustno1",
        "passw0rd",
        "p@ssw0rd",
        "qwerty123",
        "1q2w3e4r",
        "111111",
        "123123",
        "654321",
        "superman",
        "batman",
        "whatever",
        "freedom",
        "hello",
        "charlie",
        "donald",
        "loveme",
        "flower",
        "login",
        "starwars",
        "zaq1zaq1",
        "mustang",
        "shadow",
    ] {
        assert!(COMMON_PASSWORDS.contains(&expected), "missing {expected}");
    }
}

#[test]
fn unique_char_boundary_and_disable() {
    let policy = PasswordPolicy::new()
        .min_length(6)
        .require_lowercase(false)
        .require_uppercase(false)
        .require_number(false)
        .reject_common(false)
        .max_consecutive_repeats(0)
        .reject_sequences(false)
        .min_unique_chars(3);
    let errors = policy.validate("aaaaaab").unwrap_err();
    assert_eq!(
        errors.errors(),
        &[PasswordError::TooFewUniqueChars { min: 3, actual: 2 }]
    );
    assert!(policy.validate("aaabbc").is_ok());

    let disabled = policy.min_unique_chars(0);
    assert!(disabled.validate("aaaaaa").is_ok());
}

#[test]
fn consecutive_repeat_boundary_and_disable() {
    let policy = PasswordPolicy::new()
        .min_length(8)
        .require_lowercase(false)
        .require_uppercase(false)
        .require_number(false)
        .reject_common(false)
        .reject_sequences(false)
        .min_unique_chars(0);
    assert!(policy.validate("aaabcdef").is_ok());
    assert_eq!(
        policy.validate("aaaabcdef").unwrap_err().errors(),
        &[PasswordError::ConsecutiveRepeat { max: 3 }]
    );
    assert!(policy
        .clone()
        .max_consecutive_repeats(0)
        .validate("aaaaaaaa")
        .is_ok());
    assert!(policy.validate("aAaAaAaA").is_ok());
}

#[test]
fn sequence_runs_are_case_insensitive_and_class_bounded() {
    let policy = permissive()
        .min_length(8)
        .max_consecutive_repeats(0)
        .reject_sequences(true)
        .min_unique_chars(0);
    for password in ["xxxxabcd", "xxxxDCBA", "xxxx1234", "xxxx9876", "xxxxaBcD"] {
        assert_eq!(
            policy.validate(password).unwrap_err().errors(),
            &[PasswordError::SequentialRun],
            "expected sequence error for {password}"
        );
    }
    assert!(policy.validate("xxxxabcy").is_ok());
    assert!(policy.validate("xxxxa1b2").is_ok());
    assert!(policy.validate("xxxxxabc").is_ok());
    assert!(policy.reject_sequences(false).validate("xxxxabcd").is_ok());
}

#[test]
fn multiple_errors_follow_contract_order() {
    let policy = PasswordPolicy::new().require_symbol(true);
    let errors = policy.validate("abc").unwrap_err();
    assert_eq!(
        errors.errors(),
        &[
            PasswordError::TooShort { min: 12, actual: 3 },
            PasswordError::MissingUppercase,
            PasswordError::MissingNumber,
            PasswordError::MissingSymbol,
            PasswordError::TooFewUniqueChars { min: 6, actual: 3 },
        ]
    );
    assert_eq!(errors.len(), 5);
    assert!(!errors.is_empty());
    assert!(errors.contains(&PasswordError::MissingSymbol));
    assert!(!errors.contains(&PasswordError::CommonPassword));
    assert_eq!(
        policy.validate("password").unwrap_err().errors(),
        &[
            PasswordError::TooShort { min: 12, actual: 8 },
            PasswordError::MissingUppercase,
            PasswordError::MissingNumber,
            PasswordError::MissingSymbol,
            PasswordError::CommonPassword,
        ]
    );
}

#[test]
fn score_boundaries() {
    let policy = permissive();
    let cases = [
        ("Abc123x", 0u8),
        ("Abc123xy", 1),
        ("Abc123xy!", 1),
        ("aaaaaaaaaa", 2),
        ("Abcdefghijkl", 2),
        ("Abcdefghij12", 3),
        ("Abcdefghijklm12", 3),
        ("Abcdefghijklmnop", 2),
        ("Abcdefghijklmno1", 4),
    ];
    for (password, expected) in cases {
        let score = policy
            .validate(password)
            .unwrap_or_else(|err| panic!("{password}: {err}"));
        assert_eq!(score.value(), expected, "score for {password}");
    }
    let high = policy.validate("Abcdefghijklmno1").unwrap();
    let low = policy.validate("Abc123x").unwrap();
    assert!(high > low);
}

#[test]
fn builder_setters_change_every_field() {
    let policy = PasswordPolicy::new()
        .min_length(4)
        .max_length(20)
        .require_lowercase(false)
        .require_uppercase(false)
        .require_number(false)
        .require_symbol(true)
        .reject_common(false)
        .max_consecutive_repeats(1)
        .reject_sequences(false)
        .min_unique_chars(2);
    assert_eq!(
        policy,
        PasswordPolicy {
            min_length: 4,
            max_length: 20,
            require_lowercase: false,
            require_uppercase: false,
            require_number: false,
            require_symbol: true,
            reject_common: false,
            max_consecutive_repeats: 1,
            reject_sequences: false,
            min_unique_chars: 2,
        }
    );
}

#[test]
fn error_display_and_error_trait() {
    assert_eq!(
        PasswordError::TooShort { min: 12, actual: 3 }.to_string(),
        "password is too short: minimum 12, got 3"
    );
    assert_eq!(
        PasswordError::TooLong {
            max: 10,
            actual: 11
        }
        .to_string(),
        "password is too long: maximum 10, got 11"
    );
    assert_eq!(
        PasswordError::TooFewUniqueChars { min: 6, actual: 2 }.to_string(),
        "password needs at least 6 unique characters, got 2"
    );
    assert_eq!(
        PasswordError::ConsecutiveRepeat { max: 3 }.to_string(),
        "password repeats a character more than 3 times in a row"
    );
    assert_eq!(
        PasswordError::CommonPassword.to_string(),
        "password is too common"
    );
    assert_eq!(
        PasswordError::SequentialRun.to_string(),
        "password contains a sequential run"
    );

    let errors: PasswordErrors = PasswordPolicy::new().validate("password").unwrap_err();
    let text = errors.to_string();
    assert!(text.contains("password is too short"));
    assert!(text.contains("password must contain an uppercase letter"));
    assert!(text.contains("password is too common"));
    let _: &dyn std::error::Error = &errors;
}

#[test]
fn empty_password_reports_every_default_failure_in_order() {
    let errors = PasswordPolicy::new().validate("").unwrap_err();
    assert_eq!(
        errors.errors(),
        &[
            PasswordError::TooShort { min: 12, actual: 0 },
            PasswordError::MissingLowercase,
            PasswordError::MissingUppercase,
            PasswordError::MissingNumber,
            PasswordError::TooFewUniqueChars { min: 6, actual: 0 },
        ]
    );
}

#[test]
fn common_password_entries_are_lowercase_ascii_and_nonempty() {
    for entry in COMMON_PASSWORDS {
        assert!(!entry.is_empty());
        assert_eq!(
            *entry,
            entry.to_ascii_lowercase(),
            "entry is not lowercase: {entry}"
        );
        assert!(entry.is_ascii(), "entry is not ASCII: {entry}");
    }
}

#[test]
fn both_length_errors_can_be_collected_in_order() {
    let policy = permissive().min_length(10).max_length(5);
    let errors = policy.validate("abcdefg").unwrap_err();
    assert_eq!(
        errors.errors(),
        &[
            PasswordError::TooShort { min: 10, actual: 7 },
            PasswordError::TooLong { max: 5, actual: 7 },
        ]
    );
}
