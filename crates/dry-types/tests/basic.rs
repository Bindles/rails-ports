use dry_types::{
    filled, max_integer, max_length, min_integer, min_length, to_bool, to_float, to_integer,
    TypeError,
};

#[test]
fn coerces_integers_and_floats() {
    assert_eq!(to_integer(" 42 "), Ok(42));
    assert_eq!(to_integer("-7"), Ok(-7));
    assert_eq!(to_integer("+7"), Ok(7));
    assert_eq!(to_integer(""), Err(TypeError::Blank));
    assert_eq!(to_integer("  "), Err(TypeError::Blank));
    assert_eq!(to_integer("1.5"), Err(TypeError::NotAnInteger));
    assert_eq!(to_integer("abc"), Err(TypeError::NotAnInteger));
    assert_eq!(
        to_integer("999999999999999999999"),
        Err(TypeError::NotAnInteger)
    );
    assert_eq!(to_float(" 3.5 "), Ok(3.5));
    assert_eq!(to_float("1e3"), Ok(1000.0));
    assert_eq!(to_float(""), Err(TypeError::Blank));
    assert_eq!(to_float("nope"), Err(TypeError::NotAFloat));
    assert_eq!(to_float("NaN"), Err(TypeError::NotFinite));
    assert_eq!(to_float("inf"), Err(TypeError::NotFinite));
}

#[test]
fn coerces_booleans_and_filled_strings() {
    for word in ["true", "TRUE", "1", "yes", "On", "t"] {
        assert_eq!(to_bool(word), Ok(true));
    }
    for word in ["false", "FALSE", "0", "no", "Off", "f"] {
        assert_eq!(to_bool(word), Ok(false));
    }
    assert_eq!(to_bool(""), Err(TypeError::Blank));
    assert_eq!(to_bool("maybe"), Err(TypeError::NotABoolean));
    assert_eq!(to_bool("2"), Err(TypeError::NotABoolean));
    assert_eq!(filled(" hi "), Ok(" hi "));
    assert_eq!(filled("   "), Err(TypeError::Blank));
    assert_eq!(filled(""), Err(TypeError::Blank));
}

#[test]
fn enforces_length_and_integer_bounds() {
    assert_eq!(min_length("abc", 3), Ok("abc"));
    assert_eq!(min_length("ab", 3), Err(TypeError::TooShort(3)));
    assert_eq!(min_length("\u{e9}", 2), Err(TypeError::TooShort(2)));
    assert_eq!(max_length("abc", 3), Ok("abc"));
    assert_eq!(max_length("abcd", 3), Err(TypeError::TooLong(3)));
    assert_eq!(min_integer(5, 5), Ok(5));
    assert_eq!(min_integer(4, 5), Err(TypeError::TooSmall(5)));
    assert_eq!(max_integer(5, 5), Ok(5));
    assert_eq!(max_integer(6, 5), Err(TypeError::TooLarge(5)));
    assert_eq!(
        TypeError::TooSmall(5).to_string(),
        "value is smaller than 5"
    );
}
