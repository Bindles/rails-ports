use dry_types::{
    filled, max_integer, max_length, min_integer, min_length, to_bool, to_float, to_integer,
    TypeError,
};

#[test]
fn integer_coercion_handles_bounds_and_invalid_spellings() {
    assert_eq!(to_integer(&i64::MIN.to_string()), Ok(i64::MIN));
    assert_eq!(to_integer(&i64::MAX.to_string()), Ok(i64::MAX));
    assert_eq!(
        to_integer("9223372036854775808"),
        Err(TypeError::NotAnInteger)
    );
    assert_eq!(
        to_integer("-9223372036854775809"),
        Err(TypeError::NotAnInteger)
    );
    assert_eq!(to_integer("0x10"), Err(TypeError::NotAnInteger));
    assert_eq!(to_integer("1_000"), Err(TypeError::NotAnInteger));
    assert_eq!(to_integer("- 1"), Err(TypeError::NotAnInteger));
    assert_eq!(to_integer("+"), Err(TypeError::NotAnInteger));
    assert_eq!(to_integer("-0"), Ok(0));
}

#[test]
fn float_coercion_rejects_non_finite_values_and_bad_forms() {
    assert_eq!(to_float("1e309"), Err(TypeError::NotFinite));
    assert_eq!(to_float("-1e309"), Err(TypeError::NotFinite));
    assert_eq!(to_float("Infinity"), Err(TypeError::NotFinite));
    assert_eq!(to_float("-inf"), Err(TypeError::NotFinite));
    assert_eq!(to_float("nan"), Err(TypeError::NotFinite));
    assert_eq!(to_float("1_000"), Err(TypeError::NotAFloat));
    assert_eq!(to_float("1.2.3"), Err(TypeError::NotAFloat));
    assert_eq!(to_float("   "), Err(TypeError::Blank));
    assert_eq!(to_float(".5"), Ok(0.5));
    assert_eq!(to_float("-0.0"), Ok(-0.0));
}

#[test]
fn float_zero_preserves_negative_sign() {
    let negative = to_float(" -0.0 ").unwrap();
    assert!(negative.is_sign_negative());
    let positive = to_float("0.0").unwrap();
    assert!(positive.is_sign_positive());
}

#[test]
fn boolean_coercion_trims_and_rejects_partial_words() {
    for word in [" true ", "\tTRUE\n", " Yes ", "ON", "1", "t", "T"] {
        assert_eq!(to_bool(word), Ok(true), "failed for {word:?}");
    }
    for word in [" false ", "\nFALSE", " No", "off ", "0", "f", "F"] {
        assert_eq!(to_bool(word), Ok(false), "failed for {word:?}");
    }
    for word in ["yess", "tru", "enable", "2", "0.0", "t\u{00e9}"] {
        assert_eq!(
            to_bool(word),
            Err(TypeError::NotABoolean),
            "accepted {word:?}"
        );
    }
}

#[test]
fn filled_checks_unicode_whitespace_and_preserves_input() {
    assert_eq!(filled("  hi  "), Ok("  hi  "));
    assert_eq!(filled("\u{00a0}"), Err(TypeError::Blank));
    assert_eq!(filled("\t\n\r"), Err(TypeError::Blank));
    assert_eq!(filled("\u{2003}x"), Ok("\u{2003}x"));
}

#[test]
fn length_constraints_count_unicode_scalar_values() {
    let text = "a\u{00e9}\u{1f600}";
    assert_eq!(min_length(text, 3), Ok(text));
    assert_eq!(min_length(text, 4), Err(TypeError::TooShort(4)));
    assert_eq!(max_length(text, 3), Ok(text));
    assert_eq!(max_length(text, 2), Err(TypeError::TooLong(2)));
    assert_eq!(max_length("", 0), Ok(""));
    assert_eq!(min_length("", 0), Ok(""));
    // Byte length is 7 here, character count is 3.
    assert_eq!(text.len(), 7);
}

#[test]
fn combining_marks_count_as_separate_scalar_values() {
    let combined = "e\u{0301}";
    assert_eq!(min_length(combined, 2), Ok(combined));
    assert_eq!(max_length(combined, 1), Err(TypeError::TooLong(1)));
}

#[test]
fn integer_bounds_accept_the_boundary_values() {
    assert_eq!(min_integer(i64::MIN, i64::MIN), Ok(i64::MIN));
    assert_eq!(
        min_integer(i64::MIN, i64::MIN + 1),
        Err(TypeError::TooSmall(i64::MIN + 1))
    );
    assert_eq!(max_integer(i64::MAX, i64::MAX), Ok(i64::MAX));
    assert_eq!(
        max_integer(i64::MAX, i64::MAX - 1),
        Err(TypeError::TooLarge(i64::MAX - 1))
    );
    assert_eq!(min_integer(-5, -5), Ok(-5));
    assert_eq!(max_integer(-5, -5), Ok(-5));
    assert_eq!(max_length("abc", usize::MAX), Ok("abc"));
    assert_eq!(min_length("abc", 0), Ok("abc"));
}

#[test]
fn all_error_messages_are_clear_and_stable() {
    assert_eq!(TypeError::Blank.to_string(), "value is blank");
    assert_eq!(
        TypeError::NotAnInteger.to_string(),
        "value is not an integer"
    );
    assert_eq!(TypeError::NotAFloat.to_string(), "value is not a float");
    assert_eq!(TypeError::NotABoolean.to_string(), "value is not a boolean");
    assert_eq!(TypeError::NotFinite.to_string(), "float is not finite");
    assert_eq!(
        TypeError::TooShort(2).to_string(),
        "value is shorter than 2"
    );
    assert_eq!(TypeError::TooLong(2).to_string(), "value is longer than 2");
    assert_eq!(
        TypeError::TooSmall(-1).to_string(),
        "value is smaller than -1"
    );
    assert_eq!(TypeError::TooLarge(1).to_string(), "value is larger than 1");
}

#[test]
fn type_error_is_a_standard_error() {
    fn assert_error<T: std::error::Error + Send + Sync + 'static>() {}
    assert_error::<TypeError>();
}

#[test]
fn coercions_and_constraints_can_be_composed() {
    let value = filled(" 21 ")
        .and_then(to_integer)
        .and_then(|number| min_integer(number, 18))
        .and_then(|number| max_integer(number, 65))
        .unwrap();
    assert_eq!(value, 21);
    let rejected = filled("  ")
        .and_then(to_integer)
        .and_then(|number| max_integer(number, 65));
    assert_eq!(rejected, Err(TypeError::Blank));
}
