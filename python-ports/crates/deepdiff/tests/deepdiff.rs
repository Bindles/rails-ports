use deepdiff::{diff, patch, Diff, DiffKind, PatchError};
use serde_json::{json, Value};

fn added(path: &str, value: Value) -> Diff {
    Diff {
        path: path.to_string(),
        kind: DiffKind::Added(value),
    }
}

fn removed(path: &str, value: Value) -> Diff {
    Diff {
        path: path.to_string(),
        kind: DiffKind::Removed(value),
    }
}

fn changed(path: &str, old: Value, new: Value) -> Diff {
    Diff {
        path: path.to_string(),
        kind: DiffKind::Changed { old, new },
    }
}

fn displays(diffs: &[Diff]) -> Vec<String> {
    diffs.iter().map(ToString::to_string).collect()
}

fn assert_error_trait<E: std::error::Error + Send + Sync + 'static>() {}

#[test]
fn equal_values_produce_no_diffs() {
    assert!(diff(&json!(null), &json!(null)).is_empty());
    assert!(diff(&json!(true), &json!(true)).is_empty());
    assert!(diff(&json!(1), &json!(1)).is_empty());
    assert!(diff(&json!("text"), &json!("text")).is_empty());
    assert!(diff(&json!({}), &json!({})).is_empty());
    assert!(diff(&json!([]), &json!([])).is_empty());
    assert!(diff(
        &json!({"a": [1, {"b": null}]}),
        &json!({"a": [1, {"b": null}]})
    )
    .is_empty());
}

#[test]
fn scalar_changes_and_display() {
    let diffs = diff(&json!(1), &json!("1"));
    assert_eq!(diffs, vec![changed("root", json!(1), json!("1"))]);
    assert_eq!(diffs[0].to_string(), "root: 1 => \"1\"");

    let diffs = diff(&json!(true), &json!(false));
    assert_eq!(diffs, vec![changed("root", json!(true), json!(false))]);
    assert_eq!(diffs[0].to_string(), "root: true => false");

    let diffs = diff(&json!(null), &json!(0));
    assert_eq!(diffs, vec![changed("root", json!(null), json!(0))]);
    assert_eq!(diffs[0].to_string(), "root: null => 0");
}

#[test]
fn root_container_kind_changes_are_single_changes() {
    let diffs = diff(&json!([1, 2]), &json!({"0": 1}));
    assert_eq!(diffs, vec![changed("root", json!([1, 2]), json!({"0": 1}))]);
    assert_eq!(diffs[0].to_string(), "root: [1,2] => {\"0\":1}");

    let diffs = diff(&json!({"a": 1}), &json!([1]));
    assert_eq!(diffs, vec![changed("root", json!({"a": 1}), json!([1]))]);

    let diffs = diff(&json!([]), &json!({}));
    assert_eq!(diffs, vec![changed("root", json!([]), json!({}))]);
}

#[test]
fn object_diffs_use_sorted_key_order_with_exact_display() {
    let old = json!({"b": 1, "d": 4, "a": 1, "e": {"x": 1}});
    let new = json!({"b": 2, "c": 5, "a": 1, "e": {"x": 1, "y": 2}});
    let diffs = diff(&old, &new);
    assert_eq!(
        diffs,
        vec![
            changed("root['b']", json!(1), json!(2)),
            added("root['c']", json!(5)),
            removed("root['d']", json!(4)),
            added("root['e']['y']", json!(2)),
        ]
    );
    assert_eq!(
        displays(&diffs),
        vec![
            "root['b']: 1 => 2",
            "root['c']: added 5",
            "root['d']: removed 4",
            "root['e']['y']: added 2",
        ]
    );
}

#[test]
fn nested_object_paths() {
    let old = json!({"user": {"name": "Ada", "age": 36}, "tags": ["a"]});
    let new = json!({"user": {"name": "Ada", "role": "admin"}, "tags": ["a"]});
    let diffs = diff(&old, &new);
    assert_eq!(
        diffs,
        vec![
            removed("root['user']['age']", json!(36)),
            added("root['user']['role']", json!("admin")),
        ]
    );
    assert_eq!(
        displays(&diffs),
        vec![
            "root['user']['age']: removed 36",
            "root['user']['role']: added \"admin\"",
        ]
    );
}

#[test]
fn added_and_removed_values_display_as_compact_json() {
    let diff_added = added("root['x']", json!({"k": [1, true, null], "s": "hi"}));
    assert_eq!(
        diff_added.to_string(),
        "root['x']: added {\"k\":[1,true,null],\"s\":\"hi\"}"
    );
    let diff_removed = removed("root['items'][2]", json!({"a": 1.5}));
    assert_eq!(
        diff_removed.to_string(),
        "root['items'][2]: removed {\"a\":1.5}"
    );
}

#[test]
fn arrays_grow_with_changes_then_tail_additions() {
    let diffs = diff(&json!([1, 2]), &json!([1, 5, 6]));
    assert_eq!(
        diffs,
        vec![
            changed("root[1]", json!(2), json!(5)),
            added("root[2]", json!(6)),
        ]
    );
    assert_eq!(
        displays(&diffs),
        vec!["root[1]: 2 => 5", "root[2]: added 6"]
    );

    let diffs = diff(&json!([]), &json!([{"a": 1}, {"b": 2}]));
    assert_eq!(
        diffs,
        vec![
            added("root[0]", json!({"a": 1})),
            added("root[1]", json!({"b": 2})),
        ]
    );
}

#[test]
fn arrays_shrink_with_removals_from_highest_old_index() {
    let diffs = diff(&json!([1, 2, 3, 4]), &json!([1, 9]));
    assert_eq!(
        diffs,
        vec![
            changed("root[1]", json!(2), json!(9)),
            removed("root[3]", json!(4)),
            removed("root[2]", json!(3)),
        ]
    );
    assert_eq!(
        displays(&diffs),
        vec![
            "root[1]: 2 => 9",
            "root[3]: removed 4",
            "root[2]: removed 3",
        ]
    );
}

#[test]
fn numbers_compare_by_json_value_equality() {
    let diffs = diff(&json!(1), &json!(1.0));
    assert_eq!(diffs, vec![changed("root", json!(1), json!(1.0))]);
    assert_eq!(diffs[0].to_string(), "root: 1 => 1.0");

    let diffs = diff(&json!({"n": 2}), &json!({"n": 2.0}));
    assert_eq!(diffs, vec![changed("root['n']", json!(2), json!(2.0))]);

    assert!(diff(&json!(1.5), &json!(1.5)).is_empty());
    assert!(diff(&json!(0), &json!(-0)).is_empty());
}

#[test]
fn keys_with_quotes_backslashes_and_special_characters_are_escaped() {
    let old = json!({
        "it's": 1,
        "back\\slash": 1,
        "a.b": 1,
        "": 1,
        "br[ack]et": 1,
    });
    let new = json!({
        "it's": 2,
        "back\\slash": 2,
        "a.b": 2,
        "": 2,
        "br[ack]et": 2,
    });
    let diffs = diff(&old, &new);
    assert_eq!(
        diffs,
        vec![
            changed("root['']", json!(1), json!(2)),
            changed("root['a.b']", json!(1), json!(2)),
            changed("root['back\\\\slash']", json!(1), json!(2)),
            changed("root['br[ack]et']", json!(1), json!(2)),
            changed("root['it\\'s']", json!(1), json!(2)),
        ]
    );
    assert_eq!(patch(&old, &diffs).unwrap(), new);
}

#[test]
fn diff_then_patch_round_trip_for_complex_documents() {
    let old = json!({
        "name": "python-ports",
        "meta": {
            "stars": 10,
            "tags": ["rust", "python"],
            "owner": {"name": "Ada", "active": true}
        },
        "items": [
            {"id": 1, "vals": [1, 2, 3, 4]},
            {"id": 2},
            {"id": 3}
        ],
        "it's": {"a\\b": [1, 2, 3]},
        "drop": null
    });
    let new = json!({
        "name": "python-ports",
        "meta": {
            "stars": 12,
            "tags": ["rust", "python", "axum", "tokio"],
            "owner": {"name": "Grace", "active": true},
            "license": "MIT"
        },
        "items": [
            {"id": 1, "vals": [1, 20]},
            {"id": 2, "extra": [true, false]},
            {"id": 3}
        ],
        "it's": {"a\\b": [1]},
        "added": {"nested": [null]}
    });

    let diffs = diff(&old, &new);
    assert!(!diffs.is_empty());
    assert_eq!(patch(&old, &diffs).unwrap(), new);
    // The diffs themselves and the source document are untouched.
    assert_eq!(old["meta"]["stars"], json!(10));
    assert_eq!(diffs, diff(&old, &new));
}

#[test]
fn diff_then_patch_round_trip_for_assorted_pairs() {
    let pairs = [
        (json!(null), json!(1)),
        (json!(true), json!(false)),
        (json!("x"), json!("y")),
        (json!({"a": [1, 2, 3, 4, 5]}), json!({"a": []})),
        (json!({"a": []}), json!({"a": [1, 2]})),
        (json!([{"a": 1}, {"b": 2}, {"c": 3}]), json!([{"a": 1}])),
        (json!({"0": "zero"}), json!({"0": "ZERO", "1": [1]})),
        (json!({"a": {"b": {"c": 1}}}), json!({"a": {"b": {}}})),
        (json!({"a": {"b": 1}}), json!({"a": {"b": {"c": 2}}})),
        (
            json!([[], [1], [[2]]]),
            json!([[], [1, 2], [[2], [3]], [4]]),
        ),
        (
            json!({"users": [{"id": 1, "name": "a"}, {"id": 2, "name": "b"}]}),
            json!({"users": [{"id": 1, "name": "A"}]}),
        ),
    ];

    for (old, new) in pairs {
        let diffs = diff(&old, &new);
        assert_eq!(patch(&old, &diffs).unwrap(), new, "old={old} new={new}");
    }
}

#[test]
fn patch_changed_root_replaces_the_whole_value() {
    let diffs = vec![changed("root", json!(1), json!({"a": [2]}))];
    assert_eq!(patch(&json!(1), &diffs).unwrap(), json!({"a": [2]}));

    let diffs = vec![changed("root", json!({"a": 1}), json!(null))];
    assert_eq!(patch(&json!({"a": 1}), &diffs).unwrap(), json!(null));
}

#[test]
fn patch_root_add_and_remove_are_invalid() {
    let error = patch(&json!({"a": 1}), &[added("root", json!(2))]).unwrap_err();
    assert_eq!(
        error,
        PatchError::InvalidPath("cannot add or remove root".into())
    );
    let error = patch(&json!({"a": 1}), &[removed("root", json!({"a": 1}))]).unwrap_err();
    assert_eq!(
        error,
        PatchError::InvalidPath("cannot add or remove root".into())
    );
}

#[test]
fn patch_adds_removes_and_changes_object_keys() {
    let value = json!({"a": 1, "b": {"c": 2}});
    let result = patch(
        &value,
        &[
            added("root['new']", json!(2)),
            removed("root['a']", json!(1)),
            changed("root['b']['c']", json!(2), json!(9)),
            added("root['b']['d']", json!([1, 2])),
        ],
    )
    .unwrap();
    assert_eq!(result, json!({"new": 2, "b": {"c": 9, "d": [1, 2]}}));
    assert_eq!(value, json!({"a": 1, "b": {"c": 2}}));
}

#[test]
fn patch_added_replaces_an_existing_key() {
    let result = patch(&json!({"a": 1}), &[added("root['a']", json!(5))]).unwrap();
    assert_eq!(result, json!({"a": 5}));
}

#[test]
fn patch_added_on_arrays_inserts_or_appends() {
    let result = patch(&json!([1, 2, 3]), &[added("root[1]", json!(9))]).unwrap();
    assert_eq!(result, json!([1, 9, 2, 3]));

    let result = patch(&json!([1, 2, 3]), &[added("root[3]", json!(4))]).unwrap();
    assert_eq!(result, json!([1, 2, 3, 4]));

    let result = patch(&json!([]), &[added("root[0]", json!(9))]).unwrap();
    assert_eq!(result, json!([9]));

    let result = patch(
        &json!({"a": [1, 2]}),
        &[
            added("root['a'][1]", json!(true)),
            added("root['a'][3]", json!(4)),
        ],
    )
    .unwrap();
    assert_eq!(result, json!({"a": [1, true, 2, 4]}));
}

#[test]
fn patch_added_array_index_past_the_end_is_not_found() {
    let error = patch(&json!([1, 2]), &[added("root[4]", json!(1))]).unwrap_err();
    assert_eq!(error, PatchError::PathNotFound("root[4]".into()));

    let error = patch(&json!({"a": []}), &[added("root['a'][1]", json!(1))]).unwrap_err();
    assert_eq!(error, PatchError::PathNotFound("root['a'][1]".into()));
}

#[test]
fn patch_removed_on_arrays_shifts_later_elements() {
    let result = patch(&json!([10, 20, 30]), &[removed("root[1]", json!(20))]).unwrap();
    assert_eq!(result, json!([10, 30]));

    // In-order tail removals as emitted by diff (highest old index first).
    let result = patch(
        &json!([0, 1, 2, 3]),
        &[removed("root[3]", json!(3)), removed("root[2]", json!(2))],
    )
    .unwrap();
    assert_eq!(result, json!([0, 1]));

    // Sequential removals at the same index remove consecutive elements.
    let result = patch(
        &json!(["a", "b", "c"]),
        &[
            removed("root[0]", json!("a")),
            removed("root[0]", json!("b")),
        ],
    )
    .unwrap();
    assert_eq!(result, json!(["c"]));

    let error = patch(&json!([1]), &[removed("root[1]", json!(2))]).unwrap_err();
    assert_eq!(error, PatchError::PathNotFound("root[1]".into()));
}

#[test]
fn patch_reports_missing_parents_and_targets() {
    let error = patch(
        &json!({"a": 1}),
        &[changed("root['missing']", json!(1), json!(2))],
    )
    .unwrap_err();
    assert_eq!(error, PatchError::PathNotFound("root['missing']".into()));

    let error = patch(&json!({"a": 1}), &[removed("root['missing']", json!(1))]).unwrap_err();
    assert_eq!(error, PatchError::PathNotFound("root['missing']".into()));

    let error = patch(
        &json!({"a": {"b": 1}}),
        &[changed("root['a']['x']['y']", json!(1), json!(2))],
    )
    .unwrap_err();
    assert_eq!(
        error,
        PatchError::PathNotFound("root['a']['x']['y']".into())
    );

    let error = patch(&json!([1]), &[changed("root[5]", json!(1), json!(2))]).unwrap_err();
    assert_eq!(error, PatchError::PathNotFound("root[5]".into()));

    let error = patch(
        &json!({"a": [1, 2]}),
        &[changed("root['a'][5]", json!(1), json!(2))],
    )
    .unwrap_err();
    assert_eq!(error, PatchError::PathNotFound("root['a'][5]".into()));

    let error = patch(&json!({}), &[added("root['a']['b']", json!(1))]).unwrap_err();
    assert_eq!(error, PatchError::PathNotFound("root['a']['b']".into()));
}

#[test]
fn patch_reports_type_mismatches_with_container_paths() {
    let error = patch(&json!([1, 2]), &[added("root['a']", json!(1))]).unwrap_err();
    match &error {
        PatchError::TypeMismatch { path, message } => {
            assert_eq!(path, "root");
            assert!(message.contains("expected object"), "{message}");
            assert!(message.contains("array"), "{message}");
        }
        other => panic!("unexpected error: {other:?}"),
    }

    let error = patch(&json!({"a": 1}), &[added("root[0]", json!(1))]).unwrap_err();
    match &error {
        PatchError::TypeMismatch { path, message } => {
            assert_eq!(path, "root");
            assert!(message.contains("expected array"), "{message}");
            assert!(message.contains("object"), "{message}");
        }
        other => panic!("unexpected error: {other:?}"),
    }

    let error = patch(&json!(5), &[removed("root['a']", json!(1))]).unwrap_err();
    match &error {
        PatchError::TypeMismatch { path, message } => {
            assert_eq!(path, "root");
            assert!(message.contains("expected object"), "{message}");
        }
        other => panic!("unexpected error: {other:?}"),
    }

    let error = patch(&json!("text"), &[changed("root[0]", json!(1), json!(2))]).unwrap_err();
    match &error {
        PatchError::TypeMismatch { path, message } => {
            assert_eq!(path, "root");
            assert!(message.contains("expected array"), "{message}");
            assert!(message.contains("string"), "{message}");
        }
        other => panic!("unexpected error: {other:?}"),
    }

    // Intermediate key segment meeting an array.
    let error = patch(
        &json!({"a": [1]}),
        &[changed("root['a']['b']", json!(1), json!(2))],
    )
    .unwrap_err();
    match &error {
        PatchError::TypeMismatch { path, message } => {
            assert_eq!(path, "root['a']");
            assert!(message.contains("expected object"), "{message}");
            assert!(message.contains("array"), "{message}");
        }
        other => panic!("unexpected error: {other:?}"),
    }

    // Intermediate index segment meeting an object.
    let error = patch(
        &json!([{"a": 1}]),
        &[changed("root[0][1]", json!(1), json!(2))],
    )
    .unwrap_err();
    match &error {
        PatchError::TypeMismatch { path, message } => {
            assert_eq!(path, "root[0]");
            assert!(message.contains("expected array"), "{message}");
            assert!(message.contains("object"), "{message}");
        }
        other => panic!("unexpected error: {other:?}"),
    }

    // Final index segment meeting an object.
    let error = patch(&json!({"a": {"x": 1}}), &[added("root['a'][0]", json!(1))]).unwrap_err();
    match &error {
        PatchError::TypeMismatch { path, message } => {
            assert_eq!(path, "root['a']");
            assert!(message.contains("expected array"), "{message}");
            assert!(message.contains("object"), "{message}");
        }
        other => panic!("unexpected error: {other:?}"),
    }

    // Intermediate key segment meeting a number.
    let error = patch(&json!(7), &[added("root['k'][0]", json!(1))]).unwrap_err();
    match &error {
        PatchError::TypeMismatch { path, message } => {
            assert_eq!(path, "root");
            assert!(message.contains("number"), "{message}");
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn patch_rejects_malformed_paths() {
    let bad_paths = [
        "",
        "a",
        "Root",
        "rootx",
        "root.",
        "root[]",
        "root[-1]",
        "root[+1]",
        "root[ 1]",
        "root[1",
        "root[1]x",
        "root['a'",
        "root['a'x]",
        "root['a\\n']",
        "root['a\\",
        "root['a]",
        "root[99999999999999999999999999999999999999999]",
        " root",
        "root [0]",
        "root['a'].",
        "root{\"a\":1}",
    ];

    for path in bad_paths {
        let error = patch(&json!({}), &[added(path, json!(1))]).unwrap_err();
        assert_eq!(
            error,
            PatchError::InvalidPath(path.to_string()),
            "path {path:?} should be invalid"
        );
    }
}

#[test]
fn patch_accepts_empty_quote_keys_and_leading_zero_indexes() {
    let result = patch(&json!({"": 1}), &[changed("root['']", json!(1), json!(3))]).unwrap();
    assert_eq!(result, json!({"": 3}));

    // Leading zeros parse like any other non-negative integer.
    let result = patch(&json!([1, 2]), &[changed("root[01]", json!(2), json!(9))]).unwrap();
    assert_eq!(result, json!([1, 9]));

    let result = patch(
        &json!({"it's": 1}),
        &[changed("root['it\\'s']", json!(1), json!(2))],
    )
    .unwrap();
    assert_eq!(result, json!({"it's": 2}));
}

#[test]
fn patch_with_empty_diffs_returns_an_equal_clone_without_mutating_input() {
    let value = json!({"a": [1, 2, 3]});
    let result = patch(&value, &[]).unwrap();
    assert_eq!(result, value);

    let diffs = diff(&value, &json!({"a": [1], "b": 2}));
    let result = patch(&value, &diffs).unwrap();
    assert_eq!(result, json!({"a": [1], "b": 2}));
    assert_eq!(value, json!({"a": [1, 2, 3]}));
}

#[test]
fn patch_applies_edited_diffs_in_order() {
    let old = json!({"count": 1, "old": true});
    let diffs = vec![
        changed("root['count']", json!(1), json!(42)),
        added("root['tags']", json!(["a"])),
        removed("root['old']", json!(true)),
    ];
    let result = patch(&old, &diffs).unwrap();
    assert_eq!(result, json!({"count": 42, "tags": ["a"]}));
    assert_eq!(old, json!({"count": 1, "old": true}));
}

#[test]
fn patch_handles_escaped_keys_directly() {
    let value = json!({"it's": {"a\\b": 1, "q'[]": 1}});
    let diffs = vec![
        changed("root['it\\'s']['a\\\\b']", json!(1), json!(2)),
        changed("root['it\\'s']['q\\'[]']", json!(1), json!(2)),
    ];
    let result = patch(&value, &diffs).unwrap();
    assert_eq!(result, json!({"it's": {"a\\b": 2, "q'[]": 2}}));
}

#[test]
fn unicode_keys_work_in_diff_and_patch() {
    let old = json!({"ключ": {"日本": 1}, "emoji😀": 1});
    let new = json!({"ключ": {"日本": 2}, "emoji😀": 3});
    let diffs = diff(&old, &new);
    let paths: Vec<&str> = diffs.iter().map(|d| d.path.as_str()).collect();
    assert_eq!(paths, vec!["root['emoji😀']", "root['ключ']['日本']"]);
    assert_eq!(patch(&old, &diffs).unwrap(), new);
}

#[test]
fn error_types_display_and_trait_bounds() {
    assert_error_trait::<PatchError>();

    assert_eq!(
        PatchError::InvalidPath("root[".into()).to_string(),
        "invalid patch path: root["
    );
    assert_eq!(
        PatchError::PathNotFound("root['x']".into()).to_string(),
        "path not found: root['x']"
    );
    assert_eq!(
        PatchError::TypeMismatch {
            path: "root['a']".into(),
            message: "expected object, found number".into(),
        }
        .to_string(),
        "type mismatch at root['a']: expected object, found number"
    );

    let diff_value = changed("root", json!(1), json!(2));
    assert_ne!(diff_value, changed("root", json!(1), json!(3)));
    assert_eq!(diff_value.clone(), diff_value);
    assert_ne!(added("root", json!(1)), removed("root", json!(1)));
}

#[test]
fn patch_uses_payload_values_literally() {
    // Added on an object replaces an existing key with the stored new value.
    let diffs = vec![added("root['a']", json!(5))];
    assert_eq!(patch(&json!({"a": 1}), &diffs).unwrap(), json!({"a": 5}));

    // Removed ignores its stored old value.
    let diffs = vec![removed("root['a']", json!("stale"))];
    assert_eq!(patch(&json!({"a": 1}), &diffs).unwrap(), json!({}));

    // Changed replaces with `new` without comparing `old`.
    let diffs = vec![changed("root['a']", json!("stale"), json!(42))];
    assert_eq!(patch(&json!({"a": 1}), &diffs).unwrap(), json!({"a": 42}));
}
