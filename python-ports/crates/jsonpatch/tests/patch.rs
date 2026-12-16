use jsonpatch::{apply, Operation, Patch, PatchError};
use serde_json::{json, Value};

#[test]
fn add_replace_and_remove_operations() {
    let doc = json!({"name": "Ada", "roles": ["admin"]});
    let patch = Patch::new()
        .add("/city", json!("London"))
        .add("/roles/-", json!("author"))
        .add("/roles/0", json!("owner"))
        .replace("/name", json!("Grace"))
        .remove("/city");
    let result = patch.apply(&doc).unwrap();
    assert_eq!(
        result,
        json!({"name": "Grace", "roles": ["owner", "admin", "author"]})
    );
    assert_eq!(doc, json!({"name": "Ada", "roles": ["admin"]}));
    assert_eq!(patch.len(), 5);
    assert!(!patch.is_empty());
    assert!(Patch::new().is_empty());
}

#[test]
fn json_value_parse_and_apply_helpers_work() {
    let doc = json!({"a": {"b": 1}});
    let raw = json!([
        {"op": "add", "path": "/a/c", "value": [1, 2]},
        {"op": "remove", "path": "/a/b"},
        {"op": "replace", "path": "/a/c/1", "value": 3},
        {"op": "test", "path": "/a/c", "value": [1, 3]}
    ]);
    let patch = Patch::parse(&raw).unwrap();
    assert_eq!(patch.to_value(), raw);
    let result = apply(&doc, &raw).unwrap();
    assert_eq!(result, json!({"a": {"c": [1, 3]}}));
    assert_eq!(doc, json!({"a": {"b": 1}}));
}

#[test]
fn copy_and_move_operations() {
    let doc = json!({"a": {"x": 1}, "list": ["a", "b", "c"]});
    let patch = Patch::new()
        .copy_from("/a", "/b")
        .move_to("/b/x", "/c")
        .move_to("/list/0", "/list/-")
        .add("/b/y", json!(2));
    let result = patch.apply(&doc).unwrap();
    assert_eq!(
        result,
        json!({"a": {"x": 1}, "b": {"y": 2}, "c": 1, "list": ["b", "c", "a"]})
    );
}

#[test]
fn root_add_replace_and_test_operations() {
    let doc = json!({"a": 1});
    assert_eq!(
        Patch::new().add("", json!([1, 2])).apply(&doc).unwrap(),
        json!([1, 2])
    );
    assert_eq!(
        Patch::new().replace("", json!("text")).apply(&doc).unwrap(),
        json!("text")
    );
    assert!(Patch::new().test("", json!({"a": 1})).apply(&doc).is_ok());
    assert!(matches!(
        Patch::new().test("", json!({"a": 2})).apply(&doc),
        Err(PatchError::TestFailed { index: 0, .. })
    ));
    assert!(matches!(
        Patch::new().remove("").apply(&doc),
        Err(PatchError::CannotRemoveRoot { index: 0 })
    ));
}

#[test]
fn add_array_indices_and_bounds() {
    let doc = json!({"a": [1, 2]});
    assert_eq!(
        Patch::new().add("/a/0", json!(0)).apply(&doc).unwrap(),
        json!({"a": [0, 1, 2]})
    );
    assert_eq!(
        Patch::new().add("/a/2", json!(3)).apply(&doc).unwrap(),
        json!({"a": [1, 2, 3]})
    );
    assert_eq!(
        Patch::new().add("/a/-", json!(3)).apply(&doc).unwrap(),
        json!({"a": [1, 2, 3]})
    );
    assert!(Patch::new().add("/a/3", json!(4)).apply(&doc).is_err());
    assert!(Patch::new().add("/a/01", json!(4)).apply(&doc).is_err());
    assert!(Patch::new().add("/a/x", json!(4)).apply(&doc).is_err());
    assert!(Patch::new()
        .add("/missing/x", json!(4))
        .apply(&doc)
        .is_err());
    assert!(Patch::new().replace("/a/-", json!(4)).apply(&doc).is_err());
    assert!(Patch::new().remove("/a/-").apply(&doc).is_err());
}

#[test]
fn test_operation_compares_values_and_fails_on_mismatch() {
    let doc = json!({"user": {"id": 1, "tags": ["a", "b"]}, "nil": null});
    let ok = Patch::new()
        .test("/user", json!({"tags": ["a", "b"], "id": 1}))
        .test("/nil", Value::Null)
        .test("/user/tags/0", json!("a"));
    assert!(ok.apply(&doc).is_ok());
    let bad = Patch::new()
        .add("/changed", json!(true))
        .test("/user/tags/1", json!("c"));
    let error = bad.apply(&doc).unwrap_err();
    assert!(matches!(error, PatchError::TestFailed { index: 1, .. }));
    assert_eq!(
        error.to_string(),
        "operation 1: test failed at `/user/tags/1`"
    );
}

#[test]
fn failed_patch_is_atomic_because_input_is_cloned() {
    let doc = json!({"a": 1, "b": 2});
    let patch = Patch::parse(&json!([
        {"op": "replace", "path": "/a", "value": 99},
        {"op": "test", "path": "/b", "value": 3}
    ]))
    .unwrap();
    assert!(patch.apply(&doc).is_err());
    assert_eq!(doc, json!({"a": 1, "b": 2}));
}

#[test]
fn move_and_copy_errors() {
    let doc = json!({"a": {"b": {"c": 1}}, "x": 1});
    assert!(matches!(
        Patch::new().move_to("/a", "/a/b/moved").apply(&doc),
        Err(PatchError::CannotMoveIntoChild { index: 0, .. })
    ));
    assert!(matches!(
        Patch::new().move_to("", "/x").apply(&doc),
        Err(PatchError::CannotMoveIntoChild { index: 0, .. })
    ));
    assert!(Patch::new().move_to("/missing", "/y").apply(&doc).is_err());
    assert!(Patch::new()
        .copy_from("/missing", "/y")
        .apply(&doc)
        .is_err());
    assert!(Patch::new().move_to("/x", "/x").apply(&doc).is_ok());
    assert!(Patch::new()
        .move_to("/x", "/a/b/c/moved")
        .apply(&doc)
        .is_err());
    let copied = Patch::new().copy_from("/a", "/a_copy").apply(&doc).unwrap();
    assert_eq!(copied["a_copy"], json!({"b": {"c": 1}}));
}

#[test]
fn replace_requires_existing_target() {
    let doc = json!({"a": [1, 2], "obj": {"x": 1}});
    assert!(Patch::new()
        .replace("/missing", json!(1))
        .apply(&doc)
        .is_err());
    assert!(Patch::new()
        .replace("/obj/y", json!(1))
        .apply(&doc)
        .is_err());
    assert!(Patch::new().replace("/a/2", json!(3)).apply(&doc).is_err());
    assert_eq!(
        Patch::new().replace("/a/1", json!(3)).apply(&doc).unwrap(),
        json!({"a": [1, 3], "obj": {"x": 1}})
    );
}

#[test]
fn pointer_escaping_and_invalid_pointers() {
    let doc = json!({"a/b": {"m~n": 1}, "": 2, "arr": [10, 20]});
    let patch = Patch::new()
        .replace("/a~1b/m~0n", json!(5))
        .replace("/", json!(9))
        .test("/arr/0", json!(10));
    assert_eq!(
        patch.apply(&doc).unwrap(),
        json!({"a/b": {"m~n": 5}, "": 9, "arr": [10, 20]})
    );
    assert!(matches!(
        Patch::new().test("/a~2b", json!(1)).apply(&doc),
        Err(PatchError::Pointer { index: 0, .. })
    ));
    assert!(matches!(
        Patch::new().test("no-slash", json!(1)).apply(&doc),
        Err(PatchError::Pointer { index: 0, .. })
    ));
    assert!(matches!(
        Patch::new().test("/arr/01", json!(10)).apply(&doc),
        Err(PatchError::Pointer { index: 0, .. })
    ));
}

#[test]
fn parse_errors_report_index_and_reason() {
    assert_eq!(Patch::parse(&json!({})), Err(PatchError::NotArray));
    assert!(matches!(
        Patch::parse(&json!([42])),
        Err(PatchError::InvalidOperation { index: 0, .. })
    ));
    assert!(matches!(
        Patch::parse(&json!([{"path": "/a"}])),
        Err(PatchError::InvalidOperation { index: 0, .. })
    ));
    assert!(matches!(
        Patch::parse(&json!([{"op": "add", "value": 1}])),
        Err(PatchError::InvalidOperation { index: 0, .. })
    ));
    assert!(matches!(
        Patch::parse(&json!([{"op": "add", "path": "/a"}])),
        Err(PatchError::InvalidOperation { index: 0, .. })
    ));
    assert!(matches!(
        Patch::parse(&json!([{"op": "move", "path": "/a"}])),
        Err(PatchError::InvalidOperation { index: 0, .. })
    ));
    assert!(matches!(
        Patch::parse(&json!([{"op": "copy", "from": "/a"}])),
        Err(PatchError::InvalidOperation { index: 0, .. })
    ));
    assert!(matches!(
        Patch::parse(&json!([{"op": "frobnicate", "path": "/a"}])),
        Err(PatchError::InvalidOperation { index: 0, .. })
    ));
    let error = Patch::parse(&json!([{"op": "frobnicate", "path": "/a"}])).unwrap_err();
    assert!(error.to_string().contains("frobnicate"));
}

#[test]
fn typed_operation_round_trip_preserves_order_and_values() {
    let patch = Patch {
        operations: vec![
            Operation::Add {
                path: "/a".into(),
                value: json!(1),
            },
            Operation::Remove { path: "/b".into() },
            Operation::Replace {
                path: "/c".into(),
                value: Value::Null,
            },
            Operation::Move {
                from: "/a".into(),
                path: "/d".into(),
            },
            Operation::Copy {
                from: "/d".into(),
                path: "/e".into(),
            },
            Operation::Test {
                path: "/e".into(),
                value: json!(1),
            },
        ],
    };
    let value = patch.to_value();
    assert_eq!(Patch::parse(&value).unwrap(), patch);
    let result = patch.apply(&json!({"b": 2, "c": 3})).unwrap();
    assert_eq!(result, json!({"c": null, "d": 1, "e": 1}));
}

#[test]
fn move_inside_array_uses_post_removal_index() {
    let doc = json!({"list": ["a", "b", "c"]});
    let forward = Patch::new().move_to("/list/0", "/list/2");
    assert_eq!(
        forward.apply(&doc).unwrap(),
        json!({"list": ["b", "c", "a"]})
    );
    let backward = Patch::new().move_to("/list/2", "/list/0");
    assert_eq!(
        backward.apply(&doc).unwrap(),
        json!({"list": ["c", "a", "b"]})
    );
    // Moving an element to the end with a numeric index after removal.
    let to_end = Patch::new().move_to("/list/1", "/list/2");
    assert_eq!(
        to_end.apply(&doc).unwrap(),
        json!({"list": ["a", "c", "b"]})
    );
}

#[test]
fn extra_members_and_null_values_round_trip() {
    let doc = json!({"a": 1});
    let raw = json!([
        {"op": "add", "path": "/nil", "value": null, "comment": "ignored"},
        {"op": "replace", "path": "/a", "value": 2, "extra": [1, 2]}
    ]);
    let parsed = Patch::parse(&raw).unwrap();
    assert_eq!(
        parsed.to_value(),
        json!([
            {"op": "add", "path": "/nil", "value": null},
            {"op": "replace", "path": "/a", "value": 2}
        ])
    );
    assert_eq!(parsed.apply(&doc).unwrap(), json!({"a": 2, "nil": null}));
    assert_eq!(doc, json!({"a": 1}));

    // Copying the root into a child captures the original value.
    let copied = Patch::new().copy_from("", "/snapshot").apply(&doc).unwrap();
    assert_eq!(copied, json!({"a": 1, "snapshot": {"a": 1}}));
}
