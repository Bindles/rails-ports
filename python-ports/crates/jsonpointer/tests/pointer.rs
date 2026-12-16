use jsonpointer::{build, escape, exists, parse, remove, resolve, set, unescape, PointerError};
use serde_json::json;

fn rfc_doc() -> serde_json::Value {
    json!({
        "foo": ["bar", "baz"],
        "": 0,
        "a/b": 1,
        "c%d": 2,
        "e^f": 3,
        "g|h": 4,
        "i\\j": 5,
        "k\"l": 6,
        " ": 7,
        "m~n": 8,
        "café": {"日本": true}
    })
}

#[test]
fn rfc6901_resolution_examples() {
    let doc = rfc_doc();
    assert_eq!(resolve(&doc, "").unwrap(), &doc);
    assert_eq!(resolve(&doc, "/foo").unwrap(), &json!(["bar", "baz"]));
    assert_eq!(resolve(&doc, "/foo/0").unwrap(), &json!("bar"));
    assert_eq!(resolve(&doc, "/").unwrap(), &json!(0));
    assert_eq!(resolve(&doc, "/a~1b").unwrap(), &json!(1));
    assert_eq!(resolve(&doc, "/c%d").unwrap(), &json!(2));
    assert_eq!(resolve(&doc, "/e^f").unwrap(), &json!(3));
    assert_eq!(resolve(&doc, "/g|h").unwrap(), &json!(4));
    assert_eq!(resolve(&doc, "/i\\j").unwrap(), &json!(5));
    assert_eq!(resolve(&doc, "/k\"l").unwrap(), &json!(6));
    assert_eq!(resolve(&doc, "/ ").unwrap(), &json!(7));
    assert_eq!(resolve(&doc, "/m~0n").unwrap(), &json!(8));
    assert_eq!(resolve(&doc, "/café/日本").unwrap(), &json!(true));
}

#[test]
fn parse_and_unescape_tokens() {
    assert_eq!(parse(""), Ok(Vec::<String>::new()));
    assert_eq!(parse("/a~1b"), Ok(vec!["a/b".to_string()]));
    assert_eq!(parse("/m~0n"), Ok(vec!["m~n".to_string()]));
    assert_eq!(parse("/"), Ok(vec![String::new()]));
    assert_eq!(parse("//"), Ok(vec![String::new(), String::new()]));
    assert_eq!(parse("/a//b"), Ok(vec!["a".into(), "".into(), "b".into()]));
    assert_eq!(parse("/~01"), Ok(vec!["~1".to_string()]));
    assert_eq!(parse("/~10"), Ok(vec!["/0".to_string()]));
    assert_eq!(
        parse("foo"),
        Err(PointerError::InvalidPointer("foo".into()))
    );
    assert_eq!(
        parse("#/foo"),
        Err(PointerError::InvalidPointer("#/foo".into()))
    );
    assert_eq!(
        parse("/a~2b"),
        Err(PointerError::InvalidEscape("a~2b".into()))
    );
    assert_eq!(parse("/~"), Err(PointerError::InvalidEscape("~".into())));
    assert_eq!(unescape("a~0b~1c").unwrap(), "a~b/c");
    assert_eq!(escape("a/b~c"), "a~1b~0c");
    assert_eq!(build(&["a/b", "m~n", ""]), "/a~1b/m~0n/");
    assert_eq!(build::<&str>(&[]), "");
    let tokens = vec!["a/b".to_string(), "m~n".to_string(), "".to_string()];
    assert_eq!(parse(&build(&tokens)).unwrap(), tokens);
}

#[test]
fn resolve_errors_are_typed() {
    let doc = rfc_doc();
    assert_eq!(
        resolve(&doc, "foo"),
        Err(PointerError::InvalidPointer("foo".into()))
    );
    assert_eq!(
        resolve(&doc, "/missing"),
        Err(PointerError::NotFound("/missing".into()))
    );
    assert_eq!(
        resolve(&doc, "/foo/bar"),
        Err(PointerError::NotIndex("/foo/bar".into()))
    );
    assert_eq!(
        resolve(&doc, "/foo/01"),
        Err(PointerError::NotIndex("/foo/01".into()))
    );
    assert_eq!(
        resolve(&doc, "/foo/-"),
        Err(PointerError::NotIndex("/foo/-".into()))
    );
    assert_eq!(
        resolve(&doc, "/foo/2"),
        Err(PointerError::IndexOutOfBounds("/foo/2".into()))
    );
    assert_eq!(
        resolve(&doc, "/foo/999999999999999999999999999999999999999"),
        Err(PointerError::NotIndex(
            "/foo/999999999999999999999999999999999999999".into()
        ))
    );
    assert_eq!(
        resolve(&doc, "/c%d/x"),
        Err(PointerError::NotContainer("/c%d/x".into()))
    );
    assert!(exists(&doc, "/foo/1"));
    assert!(!exists(&doc, "/foo/9"));
    assert!(!exists(&doc, "bad"));
    assert!(!exists(&doc, "/missing"));
}

#[test]
fn set_adds_replaces_and_does_not_mutate_input() {
    let doc = json!({"a": {"b": [1, 2]}, "x": null});
    let added = set(&doc, "/a/c", json!(true)).unwrap();
    assert_eq!(added, json!({"a": {"b": [1, 2], "c": true}, "x": null}));
    let replaced = set(&doc, "/a/b/1", json!(9)).unwrap();
    assert_eq!(replaced, json!({"a": {"b": [1, 9]}, "x": null}));
    let replaced_null = set(&doc, "/x", json!("now")).unwrap();
    assert_eq!(replaced_null["x"], json!("now"));
    let appended = set(&doc, "/a/b/-", json!(3)).unwrap();
    assert_eq!(appended, json!({"a": {"b": [1, 2, 3]}, "x": null}));
    let root = set(&doc, "", json!({"new": true})).unwrap();
    assert_eq!(root, json!({"new": true}));
    assert_eq!(doc, json!({"a": {"b": [1, 2]}, "x": null}));
}

#[test]
fn set_errors_on_missing_or_bad_paths() {
    let doc = json!({"a": [1], "s": "text"});
    assert_eq!(
        set(&doc, "/missing/x", json!(1)),
        Err(PointerError::NotFound("/missing/x".into()))
    );
    assert_eq!(
        set(&doc, "/a/1", json!(1)),
        Err(PointerError::IndexOutOfBounds("/a/1".into()))
    );
    assert_eq!(
        set(&doc, "/a/01", json!(1)),
        Err(PointerError::NotIndex("/a/01".into()))
    );
    assert_eq!(
        set(&doc, "/a/x", json!(1)),
        Err(PointerError::NotIndex("/a/x".into()))
    );
    assert_eq!(
        set(&doc, "/s/x", json!(1)),
        Err(PointerError::NotContainer("/s/x".into()))
    );
    assert_eq!(
        set(&doc, "bad", json!(1)),
        Err(PointerError::InvalidPointer("bad".into()))
    );
    assert_eq!(
        set(&doc, "/a~2b", json!(1)),
        Err(PointerError::InvalidEscape("a~2b".into()))
    );
}

#[test]
fn remove_object_and_array_elements() {
    let doc = json!({"a": {"b": 1, "c": [10, 20, 30]}, "keep": true});
    let (updated, removed) = remove(&doc, "/a/b").unwrap();
    assert_eq!(removed, json!(1));
    assert_eq!(updated, json!({"a": {"c": [10, 20, 30]}, "keep": true}));
    let (updated, removed) = remove(&doc, "/a/c/1").unwrap();
    assert_eq!(removed, json!(20));
    assert_eq!(updated, json!({"a": {"b": 1, "c": [10, 30]}, "keep": true}));
    assert_eq!(doc["a"]["b"], json!(1));
}

#[test]
fn remove_errors() {
    let doc = json!({"a": [1], "s": "x"});
    assert_eq!(remove(&doc, ""), Err(PointerError::CannotRemoveRoot));
    assert_eq!(
        remove(&doc, "/missing"),
        Err(PointerError::NotFound("/missing".into()))
    );
    assert_eq!(
        remove(&doc, "/a/5"),
        Err(PointerError::IndexOutOfBounds("/a/5".into()))
    );
    assert_eq!(
        remove(&doc, "/a/-"),
        Err(PointerError::NotFound("/a/-".into()))
    );
    assert_eq!(
        remove(&doc, "/a/x"),
        Err(PointerError::NotIndex("/a/x".into()))
    );
    assert_eq!(
        remove(&doc, "/s/x"),
        Err(PointerError::NotContainer("/s/x".into()))
    );
    assert_eq!(
        remove(&doc, "bad"),
        Err(PointerError::InvalidPointer("bad".into()))
    );
}

#[test]
fn resolve_validates_all_escapes_before_lookup() {
    let doc = json!({"a": {"b": 1}});
    assert_eq!(
        resolve(&doc, "/missing/a~2b"),
        Err(PointerError::InvalidEscape("a~2b".into()))
    );
    assert_eq!(
        resolve(&doc, "/a~2b/missing~3c"),
        Err(PointerError::InvalidEscape("a~2b".into()))
    );
    assert_eq!(
        resolve(&doc, "bad/a~2b"),
        Err(PointerError::InvalidPointer("bad/a~2b".into()))
    );
    assert!(!exists(&doc, "/missing/a~2b"));
}

#[test]
fn error_display_is_human_readable() {
    assert!(PointerError::CannotRemoveRoot.to_string().contains("root"));
    assert!(PointerError::NotFound("/x".into())
        .to_string()
        .contains("/x"));
    assert!(PointerError::InvalidEscape("~2".into())
        .to_string()
        .contains("escape"));
}

#[test]
fn set_and_remove_edge_keys_and_overflowing_indices() {
    let doc = json!({"/": 3, "a/b": 4, "arr": [1]});

    // The empty-key pointer `/` sets key `""`; escaped key tokens work too.
    let added = set(&doc, "/", json!(5)).unwrap();
    assert_eq!(added, json!({"": 5, "/": 3, "a/b": 4, "arr": [1]}));
    let escaped = set(&doc, "/~1", json!(6)).unwrap();
    assert_eq!(escaped, json!({"/": 6, "a/b": 4, "arr": [1]}));

    let (removed_doc, removed) = remove(&doc, "/a~1b").unwrap();
    assert_eq!(removed, json!(4));
    assert_eq!(removed_doc, json!({"/": 3, "arr": [1]}));

    let huge = "9".repeat(40);
    let pointer = format!("/arr/{huge}");
    assert_eq!(
        resolve(&doc, &pointer),
        Err(PointerError::NotIndex(pointer.clone()))
    );
    assert_eq!(
        set(&doc, &pointer, json!(2)),
        Err(PointerError::NotIndex(pointer.clone()))
    );
    assert_eq!(remove(&doc, &pointer), Err(PointerError::NotIndex(pointer)));
}
