use jbuilder::{Jbuilder, Value};

#[test]
fn builds_nested_json_objects_and_arrays() {
    let author = Jbuilder::new().int("id", 2).str("name", "Grace");
    let json = Jbuilder::new()
        .int("id", 1)
        .str("title", "Ports")
        .bool("published", true)
        .null("deleted_at")
        .object("author", author)
        .array(
            "tags",
            vec![
                Value::Str("rust".to_string()),
                Value::Int(4),
                Value::Array(vec![Value::Bool(false)]),
            ],
        )
        .render();
    assert_eq!(
        json,
        r#"{"id":1,"title":"Ports","published":true,"deleted_at":null,"author":{"id":2,"name":"Grace"},"tags":["rust",4,[false]]}"#
    );
}

#[test]
fn escapes_strings_and_keys() {
    let json = Jbuilder::new()
        .str("quote", "a\"b")
        .str("slash", "c\\d")
        .str("lines", "e\nf\r\tg")
        .str("ctrl", "\u{1}")
        .str("key\n", "v")
        .render();
    assert_eq!(
        json,
        r#"{"quote":"a\"b","slash":"c\\d","lines":"e\nf\r\tg","ctrl":"\u0001","key\n":"v"}"#
    );
}

#[test]
fn overwrites_in_place_and_reads_values() {
    let value = Jbuilder::new()
        .int("id", 1)
        .str("name", "old")
        .str("name", "new")
        .build();
    assert_eq!(value.get("id"), Some(&Value::Int(1)));
    assert_eq!(value.get("name"), Some(&Value::Str("new".to_string())));
    assert_eq!(value.get("missing"), None);
    assert_eq!(value.to_json(), r#"{"id":1,"name":"new"}"#);
    assert_eq!(Value::Null.get("id"), None);
}

#[test]
fn renders_every_scalar_and_empty_container() {
    assert_eq!(Value::Null.to_json(), "null");
    assert_eq!(Value::Bool(true).to_json(), "true");
    assert_eq!(Value::Bool(false).to_json(), "false");
    assert_eq!(Value::Int(0).to_json(), "0");
    assert_eq!(Value::Int(-42).to_json(), "-42");
    assert_eq!(Value::Int(i64::MIN).to_json(), "-9223372036854775808");
    assert_eq!(Value::Int(i64::MAX).to_json(), "9223372036854775807");
    assert_eq!(Value::Str(String::new()).to_json(), r#""""#);
    assert_eq!(Value::Array(Vec::new()).to_json(), "[]");
    assert_eq!(Value::Object(Vec::new()).to_json(), "{}");
    assert_eq!(Jbuilder::new().render(), "{}");
}

#[test]
fn escapes_all_short_control_characters_and_keeps_unicode() {
    let json = Jbuilder::new()
        .str("nul", "a\0b")
        .str("ctrl", "\u{1f}")
        .str("slash", "a/b")
        .str("unicode", "caf\u{e9} \u{1f600} \u{2028}")
        .render();
    assert_eq!(
        json,
        "{\"nul\":\"a\\u0000b\",\"ctrl\":\"\\u001f\",\"slash\":\"a/b\",\"unicode\":\"caf\u{e9} \u{1f600} \u{2028}\"}"
    );
}

#[test]
fn builder_can_be_rendered_repeatedly_without_consuming_it() {
    let builder = Jbuilder::new().int("id", 1).str("name", "Ada");
    assert_eq!(builder.render(), builder.render());
    assert_eq!(builder.clone().build().to_json(), builder.render());
    assert_eq!(builder.build().get("id"), Some(&Value::Int(1)));
}

#[test]
fn set_overwrites_in_place_and_keeps_other_positions() {
    let mut builder = Jbuilder::new();
    builder.set("a", Value::Int(1));
    builder.set("b", Value::Int(2));
    builder.set("a", Value::Str("replaced".to_string()));
    builder.set("c", Value::Null);
    assert_eq!(builder.render(), r#"{"a":"replaced","b":2,"c":null}"#);
}

#[test]
fn duplicate_pairs_in_value_object_are_kept_and_get_returns_first() {
    let value = Value::Object(vec![
        ("id".to_string(), Value::Int(1)),
        ("id".to_string(), Value::Int(2)),
    ]);
    assert_eq!(value.to_json(), r#"{"id":1,"id":2}"#);
    assert_eq!(value.get("id"), Some(&Value::Int(1)));
}

#[test]
fn get_only_reads_object_keys_and_supports_nested_lookup() {
    let value = Jbuilder::new()
        .object("author", Jbuilder::new().str("name", "Grace"))
        .array("items", vec![Value::Int(1)])
        .str("name", "top")
        .build();
    assert_eq!(value.get("name"), Some(&Value::Str("top".to_string())));
    let author = value.get("author").unwrap();
    assert_eq!(author.get("name"), Some(&Value::Str("Grace".to_string())));
    assert_eq!(value.get("items").unwrap().get("0"), None);
    assert_eq!(Value::Array(vec![Value::Int(1)]).get("0"), None);
    assert_eq!(Value::Str("name".to_string()).get("name"), None);
}

#[test]
fn convenience_builders_cover_every_value_kind_and_accept_owned_strings() {
    let nested = Jbuilder::new().bool("ok", true).null("note");
    let json = Jbuilder::new()
        .str("owned", String::from("value"))
        .int("n", -7)
        .bool("flag", false)
        .null("none")
        .array(
            "list",
            vec![
                Value::Null,
                Value::Bool(true),
                Value::Str("x".to_string()),
                Value::Array(vec![Value::Int(1)]),
            ],
        )
        .object("nested", nested)
        .render();
    assert_eq!(
        json,
        r#"{"owned":"value","n":-7,"flag":false,"none":null,"list":[null,true,"x",[1]],"nested":{"ok":true,"note":null}}"#
    );
}

#[test]
fn object_builder_replaces_previous_nested_object_in_place() {
    let json = Jbuilder::new()
        .str("kind", "post")
        .object("meta", Jbuilder::new().int("v", 1))
        .object("meta", Jbuilder::new().int("v", 2).str("tag", "a\"b"))
        .render();
    assert_eq!(json, r#"{"kind":"post","meta":{"v":2,"tag":"a\"b"}}"#);
}

#[test]
fn keys_with_quotes_backslashes_and_unicode_are_escaped() {
    let json = Jbuilder::new()
        .int("a\"b", 1)
        .int("c\\d", 2)
        .int("caf\u{e9}", 3)
        .render();
    assert_eq!(json, "{\"a\\\"b\":1,\"c\\\\d\":2,\"caf\u{e9}\":3}");
}

#[test]
fn empty_values_and_nested_arrays_render_valid_json() {
    let value = Jbuilder::new()
        .array("empty", Vec::new())
        .object("empty_object", Jbuilder::new())
        .str("empty_string", "")
        .array(
            "matrix",
            vec![Value::Array(vec![Value::Array(vec![Value::Int(1)])])],
        )
        .build();
    let json = value.to_json();
    assert_eq!(
        json,
        r#"{"empty":[],"empty_object":{},"empty_string":"","matrix":[[[1]]]}"#
    );
}
