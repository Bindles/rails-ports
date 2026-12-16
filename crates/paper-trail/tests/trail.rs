use chrono::{DateTime, TimeZone, Utc};
use paper_trail::{
    diff, Change, Event, MemoryStore, NewVersion, Store, Tracker, TrailError, Version,
};
use serde_json::{json, Value};

fn at(second: i64) -> DateTime<Utc> {
    Utc.timestamp_opt(1_704_153_845 + second, 0)
        .single()
        .expect("valid timestamp")
}

#[test]
fn diff_reports_added_removed_and_changed_keys_in_sorted_order() {
    let changes = diff(
        &json!({"title": "Draft", "views": 0, "old": true}),
        &json!({"title": "Live", "views": 0, "new": 1}),
    );
    assert_eq!(changes.len(), 3);
    assert_eq!(
        changes.get("title"),
        Some(&Change {
            before: Some(json!("Draft")),
            after: Some(json!("Live")),
        })
    );
    assert_eq!(
        changes.get("old"),
        Some(&Change {
            before: Some(json!(true)),
            after: None,
        })
    );
    assert_eq!(
        changes.get("new"),
        Some(&Change {
            before: None,
            after: Some(json!(1)),
        })
    );
    assert!(!changes.contains_key("views"));
    let keys: Vec<&str> = changes.keys().map(String::as_str).collect();
    assert_eq!(keys, vec!["new", "old", "title"]);
}

#[test]
fn diff_handles_equal_values_nested_values_and_non_objects() {
    assert!(diff(&json!({"a": 1}), &json!({"a": 1})).is_empty());
    assert!(diff(&json!({}), &json!({})).is_empty());
    assert!(diff(&json!(7), &json!(7)).is_empty());
    assert!(diff(&Value::Null, &Value::Null).is_empty());

    let nested = diff(
        &json!({"meta": {"a": 1, "b": 2}}),
        &json!({"meta": {"a": 1, "b": 3}}),
    );
    assert_eq!(nested.len(), 1);
    assert_eq!(
        nested.get("meta"),
        Some(&Change {
            before: Some(json!({"a": 1, "b": 2})),
            after: Some(json!({"a": 1, "b": 3})),
        })
    );

    let scalar = diff(&json!("old"), &json!("new"));
    assert_eq!(scalar.len(), 1);
    assert_eq!(
        scalar.get("$"),
        Some(&Change {
            before: Some(json!("old")),
            after: Some(json!("new")),
        })
    );

    let mixed = diff(&json!({"a": 1}), &json!([1, 2]));
    assert_eq!(
        mixed.get("$"),
        Some(&Change {
            before: Some(json!({"a": 1})),
            after: Some(json!([1, 2])),
        })
    );

    let cleared = diff(&json!({"a": 1}), &json!({}));
    assert_eq!(
        cleared.get("a"),
        Some(&Change {
            before: Some(json!(1)),
            after: None,
        })
    );
}

#[test]
fn create_object_records_snapshot_changes_and_timestamp() {
    let mut tracker = Tracker::new(MemoryStore::new(), "Post");
    let when = at(0);
    let version = tracker
        .create_at("1", json!({"title": "Draft", "views": 0}), when)
        .expect("create saved");

    assert_eq!(version.id, 1);
    assert_eq!(version.item_type, "Post");
    assert_eq!(version.item_id, "1");
    assert_eq!(version.event, Event::Create);
    assert_eq!(version.object, json!({"title": "Draft", "views": 0}));
    assert_eq!(version.created_at, when);
    assert_eq!(
        version.change("title"),
        Some(&Change {
            before: None,
            after: Some(json!("Draft")),
        })
    );
    assert_eq!(
        version.change("views"),
        Some(&Change {
            before: None,
            after: Some(json!(0)),
        })
    );
    assert_eq!(version.change("missing"), None);
    let keys: Vec<&str> = version.changes.keys().map(String::as_str).collect();
    assert_eq!(keys, vec!["title", "views"]);
}

#[test]
fn create_scalar_uses_dollar_key() {
    let mut tracker = Tracker::new(MemoryStore::new(), "Counter");
    let version = tracker
        .create_at("counter", json!(41), at(1))
        .expect("create saved");
    assert_eq!(version.object, json!(41));
    assert_eq!(version.changes.len(), 1);
    assert_eq!(
        version.change("$"),
        Some(&Change {
            before: None,
            after: Some(json!(41)),
        })
    );
}

#[test]
fn update_records_only_changed_fields_and_saves_noop_updates() {
    let mut tracker = Tracker::new(MemoryStore::new(), "Post");
    let before = json!({"title": "Draft", "views": 0});
    let after = json!({"title": "Live", "views": 0});
    let version = tracker
        .update_at("1", &before, after.clone(), at(2))
        .expect("update saved");
    assert_eq!(version.id, 1);
    assert_eq!(version.event, Event::Update);
    assert_eq!(version.item_type, "Post");
    assert_eq!(version.item_id, "1");
    assert_eq!(version.object, after);
    assert_eq!(version.created_at, at(2));
    assert_eq!(version.changes.len(), 1);
    assert_eq!(
        version.change("title"),
        Some(&Change {
            before: Some(json!("Draft")),
            after: Some(json!("Live")),
        })
    );
    assert_eq!(version.change("views"), None);

    let noop = tracker
        .update_at(
            "1",
            &json!({"title": "Live"}),
            json!({"title": "Live"}),
            at(3),
        )
        .expect("noop update saved");
    assert_eq!(noop.id, 2);
    assert!(noop.changes.is_empty());
    assert_eq!(noop.object, json!({"title": "Live"}));
    assert_eq!(noop.created_at, at(3));
}

#[test]
fn update_between_scalar_and_object_uses_dollar_key() {
    let mut tracker = Tracker::new(MemoryStore::new(), "Value");
    let version = tracker
        .update_at("x", &json!(1), json!({"a": 2}), at(4))
        .expect("update saved");
    assert_eq!(
        version.change("$"),
        Some(&Change {
            before: Some(json!(1)),
            after: Some(json!({"a": 2})),
        })
    );
    assert_eq!(version.changes.len(), 1);
}

#[test]
fn destroy_records_before_snapshot_and_removed_fields() {
    let mut tracker = Tracker::new(MemoryStore::new(), "Post");
    let before = json!({"title": "Live", "views": 3});
    let version = tracker
        .destroy_at("1", before.clone(), at(5))
        .expect("destroy saved");
    assert_eq!(version.id, 1);
    assert_eq!(version.event, Event::Destroy);
    assert_eq!(version.object, before);
    assert_eq!(version.created_at, at(5));
    let keys: Vec<&str> = version.changes.keys().map(String::as_str).collect();
    assert_eq!(keys, vec!["title", "views"]);
    assert_eq!(
        version.change("title"),
        Some(&Change {
            before: Some(json!("Live")),
            after: None,
        })
    );
    assert_eq!(
        version.change("views"),
        Some(&Change {
            before: Some(json!(3)),
            after: None,
        })
    );

    let scalar = tracker
        .destroy_at("2", json!("gone"), at(6))
        .expect("scalar destroy saved");
    assert_eq!(scalar.id, 2);
    assert_eq!(
        scalar.change("$"),
        Some(&Change {
            before: Some(json!("gone")),
            after: None,
        })
    );
}

#[test]
fn restore_returns_version_snapshot_and_missing_ids_error() {
    let mut tracker = Tracker::new(MemoryStore::new(), "Post");
    let created = tracker
        .create_at("1", json!({"title": "Draft"}), at(0))
        .expect("create saved");
    let updated = tracker
        .update_at(
            "1",
            &json!({"title": "Draft"}),
            json!({"title": "Live"}),
            at(1),
        )
        .expect("update saved");
    let destroyed = tracker
        .destroy_at("1", json!({"title": "Live"}), at(2))
        .expect("destroy saved");

    assert_eq!(
        tracker.restore(created.id).expect("restore"),
        json!({"title": "Draft"})
    );
    assert_eq!(
        tracker.restore(updated.id).expect("restore"),
        json!({"title": "Live"})
    );
    assert_eq!(
        tracker.restore(destroyed.id).expect("restore"),
        json!({"title": "Live"})
    );
    assert_eq!(tracker.restore(999), Err(TrailError::NotFound(999)));
    assert_eq!(tracker.version(999), Ok(None));
    assert_eq!(
        tracker.version(updated.id).expect("get works"),
        Some(updated)
    );
}

#[test]
fn versions_are_ordered_isolated_by_item_and_type_and_accept_empty_id() {
    let mut tracker = Tracker::new(MemoryStore::new(), "Post");
    let first = tracker
        .create_at("1", json!({"n": 1}), at(0))
        .expect("create");
    let other = tracker
        .create_at("2", json!({"n": 2}), at(1))
        .expect("create");
    let second = tracker
        .update_at("1", &json!({"n": 1}), json!({"n": 10}), at(2))
        .expect("update");
    let third = tracker
        .destroy_at("1", json!({"n": 10}), at(3))
        .expect("destroy");
    let empty = tracker
        .create_at("", json!({"n": 0}), at(4))
        .expect("empty id accepted");

    let item_one = tracker.versions("1").expect("list");
    assert_eq!(item_one.len(), 3);
    assert_eq!(
        item_one
            .iter()
            .map(|version| version.id)
            .collect::<Vec<_>>(),
        vec![first.id, second.id, third.id]
    );
    assert_eq!(item_one[0].event, Event::Create);
    assert_eq!(item_one[1].event, Event::Update);
    assert_eq!(item_one[2].event, Event::Destroy);
    let item_two = tracker.versions("2").expect("list");
    assert_eq!(item_two.len(), 1);
    assert_eq!(item_two[0].id, other.id);
    assert_eq!(item_two[0].item_id, "2");
    assert!(tracker.versions("missing").expect("list").is_empty());
    let empty_versions = tracker.versions("").expect("list");
    assert_eq!(empty_versions.len(), 1);
    assert_eq!(empty_versions[0].id, empty.id);
    assert_eq!(empty_versions[0].item_id, "");

    let store = tracker.into_store();
    let mut comments = Tracker::new(store, "Comment");
    comments
        .create_at("1", json!({"body": "hi"}), at(5))
        .expect("comment saved");
    let mut posts = Tracker::new(comments.into_store(), "Post");
    assert_eq!(posts.versions("1").expect("list").len(), 3);
    posts.store_mut().delete(first.id).expect("delete works");
    assert_eq!(posts.versions("1").expect("list").len(), 2);
    assert!(posts.store().len() >= 3);
}

#[test]
fn memory_store_assigns_ids_filters_and_deletes() {
    let mut store = MemoryStore::new();
    assert!(store.is_empty());
    assert_eq!(store.len(), 0);
    assert!(store.all().is_empty());

    let draft = |item_id: &str, when| NewVersion {
        item_type: "Post".to_owned(),
        item_id: item_id.to_owned(),
        event: Event::Create,
        object: json!({"id": item_id}),
        changes: Default::default(),
        created_at: when,
    };
    let one = store.insert(draft("a", at(0))).expect("insert");
    let two = store.insert(draft("b", at(1))).expect("insert");
    let three = store.insert(draft("a", at(2))).expect("insert");
    assert_eq!(one.id, 1);
    assert_eq!(two.id, 2);
    assert_eq!(three.id, 3);
    assert_eq!(store.len(), 3);
    assert!(!store.is_empty());
    assert_eq!(
        store.all().iter().map(|v| v.id).collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
    assert_eq!(store.get(2).expect("get"), Some(two));
    assert_eq!(store.get(99).expect("get"), None);

    let listed = store.list("Post", "a").expect("list");
    assert_eq!(listed.iter().map(|v| v.id).collect::<Vec<_>>(), vec![1, 3]);
    assert!(store.list("Comment", "a").expect("list").is_empty());

    assert!(store.delete(2).expect("delete"));
    assert!(!store.delete(2).expect("delete"));
    assert_eq!(store.len(), 2);
    assert_eq!(store.get(2).expect("get"), None);
    let four = store.insert(draft("c", at(3))).expect("insert");
    assert_eq!(four.id, 4);
    assert_eq!(store.len(), 3);
    assert_eq!(MemoryStore::default().len(), 0);
    assert!(MemoryStore::default().is_empty());
}

#[test]
fn custom_store_errors_propagate_from_every_tracker_method() {
    struct FailingStore;

    impl Store for FailingStore {
        fn insert(&mut self, _version: NewVersion) -> Result<Version, TrailError> {
            Err(TrailError::Store("insert failed".to_owned()))
        }

        fn get(&self, _id: i64) -> Result<Option<Version>, TrailError> {
            Err(TrailError::Store("get failed".to_owned()))
        }

        fn list(&self, _item_type: &str, _item_id: &str) -> Result<Vec<Version>, TrailError> {
            Err(TrailError::Store("list failed".to_owned()))
        }

        fn delete(&mut self, _id: i64) -> Result<bool, TrailError> {
            Err(TrailError::Store("delete failed".to_owned()))
        }
    }

    let mut tracker = Tracker::new(FailingStore, "Post");
    assert_eq!(
        tracker.create_at("1", json!({}), at(0)),
        Err(TrailError::Store("insert failed".to_owned()))
    );
    assert_eq!(
        tracker.update_at("1", &json!({}), json!({"a": 1}), at(0)),
        Err(TrailError::Store("insert failed".to_owned()))
    );
    assert_eq!(
        tracker.destroy_at("1", json!({}), at(0)),
        Err(TrailError::Store("insert failed".to_owned()))
    );
    assert_eq!(
        tracker.versions("1"),
        Err(TrailError::Store("list failed".to_owned()))
    );
    assert_eq!(
        tracker.version(1),
        Err(TrailError::Store("get failed".to_owned()))
    );
    assert_eq!(
        tracker.restore(1),
        Err(TrailError::Store("get failed".to_owned()))
    );
    assert_eq!(
        tracker.store_mut().delete(1),
        Err(TrailError::Store("delete failed".to_owned()))
    );
}

#[test]
fn serde_roundtrips_versions_events_and_changes() {
    let mut tracker = Tracker::new(MemoryStore::new(), "Post");
    let version = tracker
        .create_at("1", json!({"title": "Draft", "published": false}), at(10))
        .expect("create saved");
    let encoded = serde_json::to_string(&version).expect("serialize version");
    let decoded: Version = serde_json::from_str(&encoded).expect("deserialize version");
    assert_eq!(decoded, version);
    assert_eq!(
        serde_json::to_string(&Event::Create).expect("event"),
        "\"create\""
    );
    assert_eq!(
        serde_json::to_string(&Event::Update).expect("event"),
        "\"update\""
    );
    assert_eq!(
        serde_json::to_string(&Event::Destroy).expect("event"),
        "\"destroy\""
    );
    let parsed: Event = serde_json::from_str("\"update\"").expect("parse event");
    assert_eq!(parsed, Event::Update);
    let change: Change = serde_json::from_str(r#"{"before":1,"after":2}"#).expect("parse change");
    assert_eq!(
        change,
        Change {
            before: Some(json!(1)),
            after: Some(json!(2)),
        }
    );
    let change_json = serde_json::to_string(&change).expect("serialize change");
    assert_eq!(change_json, r#"{"before":1,"after":2}"#);
}

#[test]
fn event_names_and_error_display_are_stable() {
    assert_eq!(Event::Create.as_str(), "create");
    assert_eq!(Event::Update.as_str(), "update");
    assert_eq!(Event::Destroy.as_str(), "destroy");
    assert_eq!(
        TrailError::NotFound(7).to_string(),
        "version 7 was not found"
    );
    assert_eq!(
        TrailError::Store("disk full".to_owned()).to_string(),
        "store error: disk full"
    );
}

#[test]
fn current_time_methods_record_recent_utc_timestamps() {
    let before = Utc::now();
    let mut tracker = Tracker::new(MemoryStore::new(), "Post");
    let created = tracker.create("1", json!({"n": 1})).expect("create");
    let updated = tracker
        .update("1", &json!({"n": 1}), json!({"n": 2}))
        .expect("update");
    let destroyed = tracker.destroy("1", json!({"n": 2})).expect("destroy");
    let after = Utc::now();
    assert!(created.created_at >= before && created.created_at <= after);
    assert!(updated.created_at >= before && updated.created_at <= after);
    assert!(destroyed.created_at >= before && destroyed.created_at <= after);
    assert_eq!(created.event, Event::Create);
    assert_eq!(updated.event, Event::Update);
    assert_eq!(destroyed.event, Event::Destroy);
    assert_eq!(updated.changes.len(), 1);
    assert_eq!(destroyed.changes.len(), 1);
}

#[test]
fn tracker_helpers_and_item_type_are_stored_verbatim() {
    let mut tracker = Tracker::new(MemoryStore::new(), "Admin::Post");
    let version = tracker
        .create_at(" id with spaces ", json!({"n": 1}), at(0))
        .expect("create");
    assert_eq!(version.item_type, "Admin::Post");
    assert_eq!(version.item_id, " id with spaces ");
    assert_eq!(tracker.store().len(), 1);
    assert_eq!(tracker.versions(" id with spaces ").expect("list").len(), 1);
    let debug = format!("{:?}", tracker);
    assert!(debug.contains("Admin::Post"));
    let cloned = tracker.clone();
    assert_eq!(cloned.store().len(), 1);
    let store = tracker.into_store();
    assert_eq!(store.len(), 1);
}

#[test]
fn version_lookup_and_store_mut_helpers() {
    let mut tracker = Tracker::new(MemoryStore::default(), "Post");
    assert!(tracker.store().is_empty());
    let created = tracker
        .create_at("1", json!({"title": "Draft"}), at(12))
        .expect("create");
    assert_eq!(
        tracker.version(created.id).expect("lookup"),
        Some(created.clone())
    );
    assert_eq!(tracker.version(999).expect("lookup"), None);
    assert_eq!(tracker.restore(999), Err(TrailError::NotFound(999)));

    let deleted = paper_trail::Store::delete(tracker.store_mut(), created.id).expect("delete");
    assert!(deleted);
    assert!(tracker.store().is_empty());
    assert_eq!(tracker.version(created.id).expect("lookup"), None);
    assert_eq!(tracker.versions("1").expect("list"), Vec::new());
}
