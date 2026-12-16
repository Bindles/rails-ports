use glom::{get, GlomError, Path};
use serde_json::{json, Value};

fn segments_of(spec: &str) -> Vec<String> {
    Path::new(spec)
        .unwrap()
        .segments()
        .iter()
        .map(String::as_str)
        .map(str::to_string)
        .collect()
}

fn path_access(error: GlomError) -> (String, String, String) {
    match error {
        GlomError::PathAccess {
            path,
            segment,
            message,
        } => (path, segment, message),
        other => panic!("expected PathAccess, got {other:?}"),
    }
}

fn type_mismatch(error: GlomError) -> String {
    match error {
        GlomError::TypeMismatch(message) => message,
        other => panic!("expected TypeMismatch, got {other:?}"),
    }
}

fn assert_error_trait<E: std::error::Error + Send + Sync + 'static>() {}

#[test]
fn path_new_parses_segments_and_keeps_the_spec() {
    let path = Path::new("users.0.name").unwrap();
    assert_eq!(path.spec(), "users.0.name");
    assert_eq!(segments_of("users.0.name"), vec!["users", "0", "name"]);
    assert_eq!(segments_of("a"), vec!["a"]);
    assert_eq!(segments_of("a.b.c.d"), vec!["a", "b", "c", "d"]);
    assert_eq!(segments_of("0.1.01"), vec!["0", "1", "01"]);
    assert_eq!(segments_of("ключ.имя"), vec!["ключ", "имя"]);
    assert_eq!(segments_of("😀.x"), vec!["😀", "x"]);
    assert_eq!(segments_of("a b.c"), vec!["a b", "c"]);
    // Segments are verbatim: surrounding spaces are part of the segment.
    assert_eq!(segments_of(" a "), vec![" a "]);
}

#[test]
fn invalid_specs_are_rejected() {
    let bad_specs = [
        "",
        "   ",
        "\t\n ",
        ".",
        "..",
        "a.",
        ".a",
        "a..b",
        "a.b.",
        "users.0[1]",
        "users[0]",
        "a]",
        "a[",
        "[0]",
        "a.[0]",
    ];

    for spec in bad_specs {
        let error = Path::new(spec).unwrap_err();
        match error {
            GlomError::InvalidSpec(message) => {
                assert!(!message.is_empty(), "empty message for spec {spec:?}");
                assert!(
                    message.contains("empty") || message.contains("'['"),
                    "unexpected message {message:?} for spec {spec:?}"
                );
            }
            other => panic!("expected InvalidSpec for {spec:?}, got {other:?}"),
        }
    }
}

#[test]
fn get_reads_nested_objects_and_arrays() {
    let doc = json!({
        "users": [
            {"name": "Ada", "roles": ["admin", "dev"]},
            {"name": "Grace"}
        ],
        "map": {"0": "zero-key", "a": {"b": [10, 20, 30]}},
        "flag": true,
        "nothing": null
    });

    assert_eq!(get(&doc, "users.0.name").unwrap(), &json!("Ada"));
    assert_eq!(get(&doc, "users.0.roles.1").unwrap(), &json!("dev"));
    assert_eq!(get(&doc, "users.1.name").unwrap(), &json!("Grace"));
    // Leading zeroes parse as a decimal index.
    assert_eq!(get(&doc, "users.01.name").unwrap(), &json!("Grace"));
    assert_eq!(get(&doc, "map.0").unwrap(), &json!("zero-key"));
    assert_eq!(get(&doc, "map.a.b.2").unwrap(), &json!(30));
    assert_eq!(get(&doc, "flag").unwrap(), &json!(true));
    assert_eq!(get(&doc, "nothing").unwrap(), &json!(null));
    assert_eq!(get(&doc, "users").unwrap(), &doc["users"]);
    assert_eq!(get(&doc, "map.a.b").unwrap(), &json!([10, 20, 30]));

    let path = Path::new("users.0.roles.0").unwrap();
    assert_eq!(path.get(&doc).unwrap(), &json!("admin"));
    assert!(std::ptr::eq(
        path.get(&doc).unwrap(),
        &doc["users"][0]["roles"][0]
    ));
}

#[test]
fn get_reports_missing_object_keys() {
    let doc = json!({"a": {"b": 1}});

    let (path, segment, message) = path_access(get(&doc, "missing").unwrap_err());
    assert_eq!(path, "missing");
    assert_eq!(segment, "missing");
    assert_eq!(message, "missing key");

    let (path, segment, message) = path_access(get(&doc, "a.x").unwrap_err());
    assert_eq!(path, "a.x");
    assert_eq!(segment, "x");
    assert_eq!(message, "missing key");

    let (path, segment, message) = path_access(get(&doc, "missing.deep.key").unwrap_err());
    assert_eq!(path, "missing.deep.key");
    assert_eq!(segment, "missing");
    assert_eq!(message, "missing key");
}

#[test]
fn get_reports_array_index_errors() {
    let doc = json!({"items": [{"id": 1}, {"id": 2}]});

    let (path, segment, message) = path_access(get(&doc, "items.5").unwrap_err());
    assert_eq!(path, "items.5");
    assert_eq!(segment, "5");
    assert_eq!(message, "index out of range");

    let (path, segment, message) = path_access(get(&doc, "items.x").unwrap_err());
    assert_eq!(path, "items.x");
    assert_eq!(segment, "x");
    assert_eq!(message, "invalid array index");

    let (_, segment, message) = path_access(get(&doc, "items.-1").unwrap_err());
    assert_eq!(segment, "-1");
    assert_eq!(message, "invalid array index");

    let (_, segment, message) = path_access(get(&doc, "items.+1").unwrap_err());
    assert_eq!(segment, "+1");
    assert_eq!(message, "invalid array index");

    let (_, segment, message) = path_access(get(&doc, "items.1x").unwrap_err());
    assert_eq!(segment, "1x");
    assert_eq!(message, "invalid array index");

    let (_, segment, message) =
        path_access(get(&doc, "items.999999999999999999999999999999999999999999").unwrap_err());
    assert_eq!(segment, "999999999999999999999999999999999999999999");
    assert_eq!(message, "invalid array index");

    // A non-numeric segment on a root array is an index error, not a key error.
    let (path, segment, message) = path_access(get(&json!([1, 2]), "name").unwrap_err());
    assert_eq!(path, "name");
    assert_eq!(segment, "name");
    assert_eq!(message, "invalid array index");
}

#[test]
fn get_reports_primitive_traversal_errors() {
    let doc = json!({"a": 5, "s": "text", "n": null, "b": false});

    for (spec, segment) in [("a.b", "b"), ("s.x", "x"), ("n.x", "x"), ("b.x", "x")] {
        let (path, got_segment, message) = path_access(get(&doc, spec).unwrap_err());
        assert_eq!(path, spec);
        assert_eq!(got_segment, segment);
        assert_eq!(message, "expected object or array");
    }

    // Failing after successfully reading an element.
    let doc = json!({"items": [{"id": 1}]});
    let (path, segment, message) = path_access(get(&doc, "items.0.id.0").unwrap_err());
    assert_eq!(path, "items.0.id.0");
    assert_eq!(segment, "0");
    assert_eq!(message, "expected object or array");

    // Scalar root.
    let (path, segment, message) = path_access(get(&json!(42), "a").unwrap_err());
    assert_eq!(path, "a");
    assert_eq!(segment, "a");
    assert_eq!(message, "expected object or array");
}

#[test]
fn get_with_default_returns_found_values_or_the_default() {
    let doc = json!({"a": {"b": [1, 2]}, "zero": 0, "nothing": null});

    let found = Path::new("a.b").unwrap();
    assert_eq!(
        found.get_with_default(&doc, json!("fallback")),
        json!([1, 2])
    );

    let zero = Path::new("zero").unwrap();
    assert_eq!(zero.get_with_default(&doc, json!(99)), json!(0));

    let nothing = Path::new("nothing").unwrap();
    assert_eq!(
        nothing.get_with_default(&doc, json!("fallback")),
        json!(null)
    );

    let missing = Path::new("a.c").unwrap();
    assert_eq!(
        missing.get_with_default(&doc, json!({"d": 1})),
        json!({"d": 1})
    );

    let out_of_range = Path::new("a.b.9").unwrap();
    assert_eq!(
        out_of_range.get_with_default(&doc, json!("nope")),
        json!("nope")
    );

    let primitive = Path::new("zero.x").unwrap();
    assert_eq!(primitive.get_with_default(&doc, json!(false)), json!(false));
}

#[test]
fn free_get_parses_the_spec_and_propagates_errors() {
    let doc = json!({"a": [1, 2, 3]});
    assert_eq!(get(&doc, "a.1").unwrap(), &json!(2));
    assert_eq!(get(&doc, "a").unwrap(), &json!([1, 2, 3]));

    assert!(matches!(get(&doc, "a..b"), Err(GlomError::InvalidSpec(_))));
    let (path, segment, message) = path_access(get(&doc, "a.7").unwrap_err());
    assert_eq!(path, "a.7");
    assert_eq!(segment, "7");
    assert_eq!(message, "index out of range");

    let path = Path::new("a.2").unwrap();
    assert_eq!(get(&doc, "a.2").unwrap(), path.get(&doc).unwrap());
}

#[test]
fn set_updates_existing_keys_without_mutating_the_target() {
    let doc = json!({"a": {"b": 1, "keep": true}, "top": [1, 2]});
    let updated = Path::new("a.b").unwrap().set(&doc, json!(2)).unwrap();

    assert_eq!(updated, json!({"a": {"b": 2, "keep": true}, "top": [1, 2]}));
    assert_eq!(doc, json!({"a": {"b": 1, "keep": true}, "top": [1, 2]}));

    let replaced = Path::new("top")
        .unwrap()
        .set(&doc, json!("now a string"))
        .unwrap();
    assert_eq!(replaced["top"], json!("now a string"));
    assert_eq!(doc["top"], json!([1, 2]));
}

#[test]
fn set_inserts_new_keys_and_creates_missing_intermediate_objects() {
    let doc = json!({"a": {"b": 1}});

    let updated = Path::new("a.c").unwrap().set(&doc, json!([1])).unwrap();
    assert_eq!(updated, json!({"a": {"b": 1, "c": [1]}}));

    let updated = Path::new("new.deep.key")
        .unwrap()
        .set(&doc, json!(true))
        .unwrap();
    assert_eq!(
        updated,
        json!({"a": {"b": 1}, "new": {"deep": {"key": true}}})
    );

    let updated = Path::new("x").unwrap().set(&json!({}), json!(5)).unwrap();
    assert_eq!(updated, json!({"x": 5}));

    // Existing empty objects are reused, not replaced.
    let updated = Path::new("a.b.c")
        .unwrap()
        .set(&json!({"a": {"b": {}}}), json!(1))
        .unwrap();
    assert_eq!(updated, json!({"a": {"b": {"c": 1}}}));
}

#[test]
fn set_treats_numeric_segments_on_objects_as_literal_keys() {
    let updated = Path::new("a.0")
        .unwrap()
        .set(&json!({}), json!("zero"))
        .unwrap();
    assert_eq!(updated, json!({"a": {"0": "zero"}}));

    let updated = Path::new("a.0.x")
        .unwrap()
        .set(&json!({}), json!(1))
        .unwrap();
    assert_eq!(updated, json!({"a": {"0": {"x": 1}}}));

    let updated = Path::new("0.1")
        .unwrap()
        .set(&json!({"0": {"1": "old"}}), json!("new"))
        .unwrap();
    assert_eq!(updated, json!({"0": {"1": "new"}}));

    let updated = Path::new("0")
        .unwrap()
        .set(&json!({"0": 1}), json!(2))
        .unwrap();
    assert_eq!(updated, json!({"0": 2}));
}

#[test]
fn set_replaces_array_elements_and_appends_at_length() {
    let doc = json!({"items": ["a", "b"]});

    let updated = Path::new("items.1").unwrap().set(&doc, json!("B")).unwrap();
    assert_eq!(updated, json!({"items": ["a", "B"]}));

    let updated = Path::new("items.2").unwrap().set(&doc, json!("c")).unwrap();
    assert_eq!(updated, json!({"items": ["a", "b", "c"]}));
    assert_eq!(doc, json!({"items": ["a", "b"]}));

    let updated = Path::new("empty.0")
        .unwrap()
        .set(&json!({"empty": []}), json!("first"))
        .unwrap();
    assert_eq!(updated, json!({"empty": ["first"]}));

    // Append/replace inside an existing array element.
    let updated = Path::new("users.0.name")
        .unwrap()
        .set(&json!({"users": [{"id": 1}]}), json!("Ada"))
        .unwrap();
    assert_eq!(updated, json!({"users": [{"id": 1, "name": "Ada"}]}));

    let updated = Path::new("matrix.0.2")
        .unwrap()
        .set(&json!({"matrix": [[1, 2]]}), json!(3))
        .unwrap();
    assert_eq!(updated, json!({"matrix": [[1, 2, 3]]}));
}

#[test]
fn set_reports_array_index_errors() {
    // Intermediate index equal to the array length is out of range.
    let error = Path::new("items.2.name")
        .unwrap()
        .set(&json!({"items": [{}, {}]}), json!(1))
        .unwrap_err();
    let (path, segment, message) = path_access(error);
    assert_eq!(path, "items.2.name");
    assert_eq!(segment, "2");
    assert_eq!(message, "index out of range");

    // Intermediate index past the end.
    let error = Path::new("items.5.name")
        .unwrap()
        .set(&json!({"items": []}), json!(1))
        .unwrap_err();
    let (path, segment, message) = path_access(error);
    assert_eq!(path, "items.5.name");
    assert_eq!(segment, "5");
    assert_eq!(message, "index out of range");

    // Final index past the end.
    let error = Path::new("items.3")
        .unwrap()
        .set(&json!({"items": [1, 2]}), json!(3))
        .unwrap_err();
    let (path, segment, message) = path_access(error);
    assert_eq!(path, "items.3");
    assert_eq!(segment, "3");
    assert_eq!(message, "index out of range");

    // Final non-numeric segment on an array.
    let error = Path::new("items.name")
        .unwrap()
        .set(&json!({"items": []}), json!(1))
        .unwrap_err();
    let (path, segment, message) = path_access(error);
    assert_eq!(path, "items.name");
    assert_eq!(segment, "name");
    assert_eq!(message, "invalid array index");

    // Non-numeric intermediate segment on an array.
    let error = Path::new("items.name.x")
        .unwrap()
        .set(&json!({"items": [{}]}), json!(1))
        .unwrap_err();
    let (path, segment, message) = path_access(error);
    assert_eq!(path, "items.name.x");
    assert_eq!(segment, "name");
    assert_eq!(message, "invalid array index");

    // Signed and spaced numbers are not array indices.
    for segment in ["+0", "-0", " 0", "0 "] {
        let spec = format!("items.{segment}");
        let error = Path::new(&spec)
            .unwrap()
            .set(&json!({"items": [1]}), json!(2))
            .unwrap_err();
        let (path, got_segment, message) = path_access(error);
        assert_eq!(path, spec);
        assert_eq!(got_segment, segment);
        assert_eq!(message, "invalid array index");
    }
}

#[test]
fn set_reports_type_mismatches() {
    // Primitive root.
    let message = type_mismatch(
        Path::new("a")
            .unwrap()
            .set(&json!(5), json!(1))
            .unwrap_err(),
    );
    assert!(message.contains('a'), "{message}");
    assert!(message.contains("segment \"a\""), "{message}");
    assert!(message.contains("found number"), "{message}");

    for (root, expected) in [
        (json!("text"), "found string"),
        (json!(null), "found null"),
        (json!(false), "found boolean"),
    ] {
        let message = type_mismatch(Path::new("a").unwrap().set(&root, json!(1)).unwrap_err());
        assert!(message.contains(expected), "{message}");
    }

    // An array root with a non-numeric final segment is an index error.
    let (path, segment, message) = path_access(
        Path::new("a")
            .unwrap()
            .set(&json!([1]), json!(1))
            .unwrap_err(),
    );
    assert_eq!(path, "a");
    assert_eq!(segment, "a");
    assert_eq!(message, "invalid array index");

    // Existing null intermediate is a primitive, not a missing key.
    let message = type_mismatch(
        Path::new("a.b")
            .unwrap()
            .set(&json!({"a": null}), json!(1))
            .unwrap_err(),
    );
    assert!(message.contains("a.b"), "{message}");
    assert!(message.contains("segment \"b\""), "{message}");
    assert!(message.contains("found null"), "{message}");

    // Primitive intermediate.
    let message = type_mismatch(
        Path::new("a.b.c")
            .unwrap()
            .set(&json!({"a": {"b": "text"}}), json!(1))
            .unwrap_err(),
    );
    assert!(message.contains("segment \"c\""), "{message}");
    assert!(message.contains("found string"), "{message}");

    // Final segment meeting a number after traversing an array.
    let message = type_mismatch(
        Path::new("a.0.x")
            .unwrap()
            .set(&json!({"a": [1]}), json!(1))
            .unwrap_err(),
    );
    assert!(message.contains("a.0.x"), "{message}");
    assert!(message.contains("segment \"x\""), "{message}");
    assert!(message.contains("found number"), "{message}");
}

#[test]
fn delete_removes_object_keys() {
    let doc = json!({"a": 1, "b": {"c": 2, "d": 3}});

    let deleted = Path::new("a").unwrap().delete(&doc).unwrap();
    assert_eq!(deleted, json!({"b": {"c": 2, "d": 3}}));

    let deleted = Path::new("b.c").unwrap().delete(&doc).unwrap();
    assert_eq!(deleted, json!({"a": 1, "b": {"d": 3}}));

    // Target is not changed.
    assert_eq!(doc, json!({"a": 1, "b": {"c": 2, "d": 3}}));

    // Numeric keys on objects delete the literal key.
    let deleted = Path::new("0")
        .unwrap()
        .delete(&json!({"0": "x", "1": "y"}))
        .unwrap();
    assert_eq!(deleted, json!({"1": "y"}));
}

#[test]
fn delete_removes_array_items_and_shifts_later_elements() {
    let doc = json!({"items": ["a", "b", "c"]});

    let deleted = Path::new("items.1").unwrap().delete(&doc).unwrap();
    assert_eq!(deleted, json!({"items": ["a", "c"]}));

    let deleted = Path::new("items.0").unwrap().delete(&doc).unwrap();
    assert_eq!(deleted, json!({"items": ["b", "c"]}));

    let deleted = Path::new("items.2").unwrap().delete(&doc).unwrap();
    assert_eq!(deleted, json!({"items": ["a", "b"]}));

    assert_eq!(doc, json!({"items": ["a", "b", "c"]}));

    let nested = json!({"m": [[1, 2, 3], [4]]});
    let deleted = Path::new("m.0.1").unwrap().delete(&nested).unwrap();
    assert_eq!(deleted, json!({"m": [[1, 3], [4]]}));

    let deleted = Path::new("m.0").unwrap().delete(&nested).unwrap();
    assert_eq!(deleted, json!({"m": [[4]]}));
}

#[test]
fn delete_reports_access_and_type_errors() {
    let doc = json!({"a": {"b": 1}, "items": [1, 2], "n": 5});

    let (path, segment, message) = path_access(Path::new("a.x").unwrap().delete(&doc).unwrap_err());
    assert_eq!(path, "a.x");
    assert_eq!(segment, "x");
    assert_eq!(message, "missing key");

    let (path, segment, message) = path_access(Path::new("x").unwrap().delete(&doc).unwrap_err());
    assert_eq!(path, "x");
    assert_eq!(segment, "x");
    assert_eq!(message, "missing key");

    let (path, segment, message) =
        path_access(Path::new("a.x.y").unwrap().delete(&doc).unwrap_err());
    assert_eq!(path, "a.x.y");
    assert_eq!(segment, "x");
    assert_eq!(message, "missing key");

    let (path, segment, message) =
        path_access(Path::new("items.5").unwrap().delete(&doc).unwrap_err());
    assert_eq!(path, "items.5");
    assert_eq!(segment, "5");
    assert_eq!(message, "index out of range");

    let (path, segment, message) =
        path_access(Path::new("items.x").unwrap().delete(&doc).unwrap_err());
    assert_eq!(path, "items.x");
    assert_eq!(segment, "x");
    assert_eq!(message, "invalid array index");

    let (_, segment, message) =
        path_access(Path::new("items.2.0").unwrap().delete(&doc).unwrap_err());
    assert_eq!(segment, "2");
    assert_eq!(message, "index out of range");

    // Final segment meets a primitive.
    let message = type_mismatch(Path::new("n.b").unwrap().delete(&doc).unwrap_err());
    assert!(message.contains("n.b"), "{message}");
    assert!(message.contains("segment \"b\""), "{message}");
    assert!(message.contains("found number"), "{message}");

    // Intermediate primitive.
    let message = type_mismatch(
        Path::new("n.b.c")
            .unwrap()
            .delete(&json!({"n": 5}))
            .unwrap_err(),
    );
    assert!(message.contains("segment \"b\""), "{message}");
    assert!(message.contains("found number"), "{message}");

    // Primitive root.
    let message = type_mismatch(Path::new("a").unwrap().delete(&json!("root")).unwrap_err());
    assert!(message.contains("segment \"a\""), "{message}");
    assert!(message.contains("found string"), "{message}");
}

#[test]
fn set_get_delete_round_trips() {
    let doc = json!({"a": {"b": [1, 2]}});
    let path = Path::new("a.b.2").unwrap();

    let updated = path.set(&doc, json!(3)).unwrap();
    assert_eq!(updated, json!({"a": {"b": [1, 2, 3]}}));
    assert_eq!(path.get(&updated).unwrap(), &json!(3));
    assert_eq!(path.delete(&updated).unwrap(), doc);

    let new_key = Path::new("a.new").unwrap();
    let with_key = new_key.set(&doc, json!({"deep": true})).unwrap();
    assert_eq!(new_key.get(&with_key).unwrap(), &json!({"deep": true}));
    assert_eq!(new_key.delete(&with_key).unwrap(), doc);

    let replaced = Path::new("a").unwrap().set(&doc, json!(42)).unwrap();
    assert_eq!(replaced, json!({"a": 42}));
    assert_eq!(
        Path::new("a").unwrap().delete(&replaced).unwrap(),
        json!({})
    );
    assert!(matches!(
        get(&replaced, "a.b"),
        Err(GlomError::PathAccess { .. })
    ));
}

#[test]
fn unicode_and_whitespace_segments_work() {
    let doc = json!({"ключ": {"имя": "значение"}, "a b": {" ": 1}, "😀": [{"x": 5}]});

    assert_eq!(get(&doc, "ключ.имя").unwrap(), &json!("значение"));
    assert_eq!(get(&doc, "a b. ").unwrap(), &json!(1));
    assert_eq!(get(&doc, "😀.0.x").unwrap(), &json!(5));

    let updated = Path::new("ключ.новый")
        .unwrap()
        .set(&doc, json!(true))
        .unwrap();
    assert_eq!(get(&updated, "ключ.новый").unwrap(), &json!(true));

    let deleted = Path::new("ключ.имя").unwrap().delete(&doc).unwrap();
    assert_eq!(
        deleted,
        json!({"ключ": {}, "a b": {" ": 1}, "😀": [{"x": 5}]})
    );

    let updated = Path::new("😀.0.y").unwrap().set(&doc, json!("ok")).unwrap();
    assert_eq!(get(&updated, "😀.0.y").unwrap(), &json!("ok"));
}

#[test]
fn numeric_keys_on_objects_and_indices_on_arrays_do_not_mix() {
    let doc = json!({"0": [10, 20], "arr": [{"0": "x"}], "01": "padded key"});

    assert_eq!(get(&doc, "0.1").unwrap(), &json!(20));
    assert_eq!(get(&doc, "arr.0.0").unwrap(), &json!("x"));
    // On an object, "01" is a literal key, not index 1.
    assert_eq!(get(&doc, "01").unwrap(), &json!("padded key"));

    let updated = Path::new("0.2").unwrap().set(&doc, json!(30)).unwrap();
    assert_eq!(
        updated,
        json!({"0": [10, 20, 30], "arr": [{"0": "x"}], "01": "padded key"})
    );

    let updated = Path::new("arr.0.1").unwrap().set(&doc, json!("y")).unwrap();
    assert_eq!(
        updated,
        json!({"0": [10, 20], "arr": [{"0": "x", "1": "y"}], "01": "padded key"})
    );

    let deleted = Path::new("arr.0.0").unwrap().delete(&doc).unwrap();
    assert_eq!(
        deleted,
        json!({"0": [10, 20], "arr": [{}], "01": "padded key"})
    );
}

#[test]
fn errors_display_and_trait_bounds() {
    assert_error_trait::<GlomError>();

    assert_eq!(
        GlomError::InvalidSpec("x".into()).to_string(),
        "invalid glom spec: x"
    );

    let error = GlomError::PathAccess {
        path: "a.b".into(),
        segment: "b".into(),
        message: "missing key".into(),
    };
    let text = error.to_string();
    assert!(text.contains("a.b"), "{text}");
    assert!(text.contains("\"b\""), "{text}");
    assert!(text.contains("missing key"), "{text}");

    let error = GlomError::TypeMismatch("boom".into());
    assert_eq!(error.to_string(), "type mismatch: boom");

    let path = Path::new("a.b").unwrap();
    assert_eq!(path, Path::new("a.b").unwrap());
    assert_eq!(path.clone(), path);
    assert_ne!(path, Path::new("a.c").unwrap());
    assert_ne!(
        GlomError::InvalidSpec("x".into()),
        GlomError::TypeMismatch("x".into())
    );
}

#[test]
fn set_and_delete_never_change_the_input_on_error() {
    let doc: Value = json!({"a": {"b": 1}, "arr": [1]});

    let before = doc.clone();
    let _ = Path::new("arr.9.x").unwrap().set(&doc, json!(1));
    let _ = Path::new("a.b.c").unwrap().delete(&doc);
    let _ = Path::new("arr.x").unwrap().delete(&doc);
    let _ = Path::new("missing").unwrap().set(&json!(5), json!(1));
    assert_eq!(doc, before);
}

#[test]
fn overflowing_array_index_is_invalid_not_out_of_range() {
    let doc = json!({"items": [1, 2]});
    let huge = "999999999999999999999999999999999999999";
    let spec = format!("items.{huge}");
    let path = Path::new(&spec).unwrap();

    let (error_path, segment, message) = path_access(path.get(&doc).unwrap_err());
    assert_eq!(error_path, spec);
    assert_eq!(segment, huge);
    assert_eq!(message, "invalid array index");

    let (_, segment, message) = path_access(path.set(&doc, json!(3)).unwrap_err());
    assert_eq!(segment, huge);
    assert_eq!(message, "invalid array index");

    let (_, segment, message) = path_access(path.delete(&doc).unwrap_err());
    assert_eq!(segment, huge);
    assert_eq!(message, "invalid array index");

    // An intermediate overflowing segment also reports an invalid index.
    let nested = format!("items.{huge}.value");
    let error = Path::new(&nested).unwrap().set(&doc, json!(3)).unwrap_err();
    let (_, segment, message) = path_access(error);
    assert_eq!(segment, huge);
    assert_eq!(message, "invalid array index");

    // An index that fits in usize but is past the end is out of range.
    let (_, segment, message) = path_access(Path::new("items.99").unwrap().get(&doc).unwrap_err());
    assert_eq!(segment, "99");
    assert_eq!(message, "index out of range");
}
