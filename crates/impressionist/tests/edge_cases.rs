use impressionist::Tracker;

#[test]
fn identity_namespaces_do_not_collide() {
    let mut tracker = Tracker::new();
    tracker.record("post:1", Some("1.1.1.1"), None, None, 1);
    tracker.record("post:1", None, Some("1.1.1.1"), None, 2);
    tracker.record("post:1", None, None, Some("1.1.1.1"), 3);
    assert_eq!(tracker.count("post:1"), 3);
    assert_eq!(tracker.unique_count("post:1"), 3);
}

#[test]
fn same_text_in_different_identity_kinds_counts_separately() {
    let mut tracker = Tracker::new();
    tracker.record("post:1", Some("abc"), Some("abc"), Some("abc"), 1);
    tracker.record("post:1", None, Some("abc"), Some("abc"), 2);
    tracker.record("post:1", None, None, Some("abc"), 3);
    assert_eq!(tracker.unique_count("post:1"), 3);
}

#[test]
fn identity_precedence_is_per_view() {
    let mut tracker = Tracker::new();
    tracker.record("post:1", Some("ada"), Some("10.0.0.1"), Some("req-a"), 1);
    tracker.record("post:1", Some("ada"), Some("10.0.0.2"), Some("req-b"), 2);
    assert_eq!(tracker.unique_count("post:1"), 1);
    tracker.record("post:1", Some("grace"), Some("10.0.0.1"), None, 3);
    assert_eq!(tracker.unique_count("post:1"), 2);
    tracker.record("post:1", None, Some("10.0.0.1"), None, 4);
    assert_eq!(tracker.unique_count("post:1"), 3);
}

#[test]
fn anonymous_views_are_each_unique_next_to_identities() {
    let mut tracker = Tracker::new();
    tracker.record("post:1", Some("ada"), None, None, 1);
    tracker.record("post:1", None, None, None, 2);
    tracker.record("post:1", None, None, None, 3);
    tracker.record("post:1", Some("ada"), None, None, 4);
    assert_eq!(tracker.count("post:1"), 4);
    assert_eq!(tracker.unique_count("post:1"), 3);
}

#[test]
fn has_seen_user_takes_precedence_over_ip() {
    let mut tracker = Tracker::new();
    tracker.record("post:1", Some("ada"), Some("1.1.1.1"), None, 1);
    assert!(tracker.has_seen("post:1", Some("ada"), Some("9.9.9.9")));
    assert!(!tracker.has_seen("post:1", Some("grace"), Some("1.1.1.1")));
    assert!(!tracker.has_seen("post:1", Some("ADA"), None));
    assert!(tracker.has_seen("post:1", None, Some("1.1.1.1")));
}

#[test]
fn has_seen_handles_empty_strings_and_unknown_records() {
    let mut tracker = Tracker::new();
    tracker.record("post:1", Some(""), Some(""), None, 1);
    assert!(tracker.has_seen("post:1", Some(""), None));
    assert!(tracker.has_seen("post:1", None, Some("")));
    assert!(!tracker.has_seen("post:1", None, None));
    assert!(!tracker.has_seen("post:2", Some(""), None));
    assert!(!tracker.has_seen("post:2", None, Some("")));
}

#[test]
fn queries_are_scoped_to_exact_impressionable() {
    let mut tracker = Tracker::new();
    tracker.record("post:1", Some("ada"), None, None, 1);
    tracker.record("Post:1", Some("ada"), None, None, 2);
    tracker.record("post:10", Some("ada"), Some("1.1.1.1"), None, 3);
    assert_eq!(tracker.count("post:1"), 1);
    assert_eq!(tracker.count("Post:1"), 1);
    assert_eq!(tracker.unique_count("post:1"), 1);
    assert_eq!(tracker.count_by_user("post:10", "ada"), 1);
    assert_eq!(tracker.count_by_user("post:1", "Ada"), 0);
    assert!(tracker.has_seen("post:10", None, Some("1.1.1.1")));
    assert!(!tracker.has_seen("post:1", None, Some("1.1.1.1")));
    assert_eq!(tracker.impressions("post:1").len(), 1);
}

#[test]
fn reset_removes_only_matching_record_and_preserves_others() {
    let mut tracker = Tracker::new();
    tracker.record("post:1", Some("ada"), None, None, 1);
    tracker.record("post:2", Some("grace"), None, None, 2);
    tracker.record("post:1", Some("grace"), None, None, 3);
    tracker.record("post:3", Some("ada"), None, None, 4);
    assert_eq!(tracker.reset("post:1"), 2);
    assert_eq!(tracker.count("post:1"), 0);
    assert_eq!(tracker.unique_count("post:1"), 0);
    assert_eq!(tracker.count_by_user("post:1", "ada"), 0);
    assert!(!tracker.has_seen("post:1", Some("ada"), None));
    assert_eq!(tracker.count("post:2"), 1);
    assert_eq!(tracker.count("post:3"), 1);
    assert_eq!(tracker.impressions("post:2")[0].created_at, 2);
    assert_eq!(tracker.reset("post:1"), 0);
    assert_eq!(tracker.reset("missing"), 0);
}

#[test]
fn impressions_return_fields_in_insertion_order() {
    let mut tracker = Tracker::new();
    tracker.record("post:1", Some("ada"), Some("1.1.1.1"), Some("req-a"), 100);
    tracker.record("post:1", None, None, Some("req-b"), 100);
    let impressions = tracker.impressions("post:1");
    assert_eq!(impressions.len(), 2);
    assert_eq!(impressions[0].impressionable, "post:1");
    assert_eq!(impressions[0].user.as_deref(), Some("ada"));
    assert_eq!(impressions[0].ip.as_deref(), Some("1.1.1.1"));
    assert_eq!(impressions[0].request_hash.as_deref(), Some("req-a"));
    assert_eq!(impressions[0].created_at, 100);
    assert_eq!(impressions[1].user, None);
    assert_eq!(impressions[1].ip, None);
    assert_eq!(impressions[1].request_hash.as_deref(), Some("req-b"));
    assert_eq!(impressions[1].created_at, 100);
}

#[test]
fn empty_record_key_is_supported() {
    let mut tracker = Tracker::new();
    tracker.record("", Some("ada"), None, None, 1);
    tracker.record("", Some("ada"), None, None, 2);
    assert_eq!(tracker.count(""), 2);
    assert_eq!(tracker.unique_count(""), 1);
    assert_eq!(tracker.count_by_user("", "ada"), 2);
    assert!(tracker.has_seen("", Some("ada"), None));
    assert_eq!(tracker.impressions("").len(), 2);
    assert_eq!(tracker.reset(""), 2);
}

#[test]
fn clone_and_equality_are_independent() {
    let mut original = Tracker::new();
    original.record("post:1", Some("ada"), None, None, 1);
    let snapshot = original.clone();
    assert_eq!(original, snapshot);
    original.record("post:1", Some("ada"), None, None, 2);
    assert_ne!(original, snapshot);
    assert_eq!(snapshot.count("post:1"), 1);
    assert_eq!(original.count("post:1"), 2);
}
