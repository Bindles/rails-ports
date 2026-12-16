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
    assert_eq!(
        value.to_json(),
        r#"{"id":1,"name":"new"}"#
    );
    assert_eq!(Value::Null.get("id"), None);
}
