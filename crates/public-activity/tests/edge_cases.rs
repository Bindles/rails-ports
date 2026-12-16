use public_activity::{Activity, Feed};

#[test]
fn empty_feed_has_no_activities_or_ids() {
    let feed = Feed::new();
    assert!(feed.is_empty());
    assert_eq!(feed.len(), 0);
    assert!(feed.all().is_empty());
    assert!(feed.by_owner("ada").is_empty());
    assert!(feed.by_recipient("ada").is_empty());
    assert!(feed.by_trackable("post:1").is_empty());
    assert!(feed.by_key("post.created").is_empty());
    assert!(feed.for_owner_and_trackable("ada", "post:1").is_empty());
}

#[test]
fn record_replaces_preexisting_id_and_assigns_sequence() {
    let mut feed = Feed::new();
    let mut activity = Activity::new("post.created", 10);
    activity.id = Some(99);
    assert_eq!(feed.record(activity), 1);
    assert_eq!(feed.record(Activity::new("post.updated", 20)), 2);
    assert_eq!(feed.all()[0].id, Some(1));
    assert_eq!(feed.all()[1].id, Some(2));
    assert_eq!(feed.len(), 2);
    assert!(!feed.is_empty());
}

#[test]
fn duplicate_parameters_keep_order_and_first_value() {
    let activity = Activity::new("post.created", 0)
        .parameter("tag", "rust")
        .parameter("tag", "rails")
        .parameter("empty", "")
        .parameter("", "blank-key");
    assert_eq!(
        activity.parameters,
        vec![
            ("tag".to_string(), "rust".to_string()),
            ("tag".to_string(), "rails".to_string()),
            ("empty".to_string(), String::new()),
            (String::new(), "blank-key".to_string()),
        ]
    );
    assert_eq!(activity.parameter_value("tag"), Some("rust"));
    assert_eq!(activity.parameter_value("empty"), Some(""));
    assert_eq!(activity.parameter_value(""), Some("blank-key"));
    assert_eq!(activity.parameter_value("missing"), None);
}

#[test]
fn queries_do_not_match_absent_optional_fields() {
    let mut feed = Feed::new();
    feed.record(Activity::new("system.boot", 1));
    assert_eq!(feed.len(), 1);
    assert!(feed.by_owner("").is_empty());
    assert!(feed.by_owner("ada").is_empty());
    assert!(feed.by_recipient("").is_empty());
    assert!(feed.by_trackable("").is_empty());
    assert_eq!(feed.by_key("system.boot").len(), 1);
    assert!(feed.for_owner_and_trackable("", "").is_empty());
}

#[test]
fn filters_preserve_insertion_order_not_time() {
    let mut feed = Feed::new();
    feed.record(
        Activity::new("post.created", 300)
            .owner("ada")
            .trackable("post:1"),
    );
    feed.record(
        Activity::new("post.created", 100)
            .owner("ada")
            .trackable("post:1"),
    );
    feed.record(
        Activity::new("post.created", 200)
            .owner("ada")
            .trackable("post:2"),
    );
    let keys = feed.by_key("post.created");
    assert_eq!(
        keys.iter()
            .map(|activity| activity.created_at)
            .collect::<Vec<_>>(),
        vec![300, 100, 200]
    );
    assert_eq!(feed.by_owner("ada").len(), 3);
    assert_eq!(feed.by_trackable("post:1").len(), 2);
    let pair = feed.for_owner_and_trackable("ada", "post:1");
    assert_eq!(pair.len(), 2);
    assert_eq!(pair[0].created_at, 300);
    assert_eq!(pair[1].created_at, 100);
}

#[test]
fn filters_compare_exact_case_and_whitespace() {
    let mut feed = Feed::new();
    feed.record(
        Activity::new("Post.Created", 1)
            .owner("Ada")
            .recipient(" Grace ")
            .trackable("post:1"),
    );
    assert!(feed.by_owner("ada").is_empty());
    assert!(feed.by_owner("Ada ").is_empty());
    assert_eq!(feed.by_owner("Ada").len(), 1);
    assert_eq!(feed.by_recipient(" Grace ").len(), 1);
    assert!(feed.by_recipient("Grace").is_empty());
    assert!(feed.by_key("post.created").is_empty());
    assert_eq!(feed.by_key("Post.Created").len(), 1);
}

#[test]
fn owner_and_recipient_can_coexist_or_be_absent() {
    let mut feed = Feed::new();
    feed.record(
        Activity::new("comment.created", 1)
            .owner("ada")
            .recipient("grace")
            .parameter("body", "hi"),
    );
    feed.record(Activity::new("system.ping", 2));
    assert_eq!(feed.by_owner("ada").len(), 1);
    assert_eq!(feed.by_recipient("grace").len(), 1);
    assert_eq!(feed.by_recipient("ada").len(), 0);
    assert_eq!(feed.by_owner("grace").len(), 0);
    assert_eq!(feed.all().len(), 2);
    assert!(feed.all()[1].owner.is_none());
    assert!(feed.all()[1].recipient.is_none());
    assert!(feed.all()[1].trackable.is_none());
    assert!(feed.all()[1].parameters.is_empty());
}

#[test]
fn for_owner_and_trackable_requires_both_fields() {
    let mut feed = Feed::new();
    feed.record(Activity::new("a", 1).owner("ada"));
    feed.record(Activity::new("b", 2).trackable("post:1"));
    feed.record(Activity::new("c", 3).owner("ada").trackable("post:1"));
    let matches = feed.for_owner_and_trackable("ada", "post:1");
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].key, "c");
    assert!(feed.for_owner_and_trackable("ada", "post:2").is_empty());
    assert!(feed.for_owner_and_trackable("grace", "post:1").is_empty());
}

#[test]
fn clone_and_equality_are_independent() {
    let mut feed = Feed::new();
    feed.record(Activity::new("post.created", 1).owner("ada"));
    let snapshot = feed.clone();
    assert_eq!(feed, snapshot);
    feed.record(Activity::new("post.updated", 2).owner("ada"));
    assert_ne!(feed, snapshot);
    assert_eq!(snapshot.len(), 1);
    assert_eq!(snapshot.all()[0].key, "post.created");
    assert_eq!(feed.len(), 2);
}

#[test]
fn activity_builder_overwrites_each_optional_field() {
    let activity = Activity::new("post.created", 5)
        .owner("first")
        .owner("second")
        .recipient("reader")
        .recipient("reviewer")
        .trackable("post:1")
        .trackable("post:2");
    assert_eq!(activity.owner.as_deref(), Some("second"));
    assert_eq!(activity.recipient.as_deref(), Some("reviewer"));
    assert_eq!(activity.trackable.as_deref(), Some("post:2"));
    assert_eq!(activity.created_at, 5);
    assert_eq!(activity.id, None);
}

#[test]
fn ids_stay_contiguous_after_queries() {
    let mut feed = Feed::new();
    for index in 0..5 {
        let id = feed.record(Activity::new("tick", index).owner("ada"));
        assert_eq!(id, index + 1);
    }
    let _ = feed.by_owner("ada");
    assert_eq!(feed.record(Activity::new("tick", 99)), 6);
    assert_eq!(
        feed.all()
            .iter()
            .map(|activity| activity.id)
            .collect::<Vec<_>>(),
        vec![Some(1), Some(2), Some(3), Some(4), Some(5), Some(6)]
    );
}
