use impressionist::Tracker;

#[test]
fn counts_total_unique_and_per_user() {
    let mut tracker = Tracker::new();
    tracker.record("post:1", Some("ada"), Some("127.0.0.1"), None, 100);
    tracker.record("post:1", Some("ada"), Some("127.0.0.1"), None, 200);
    tracker.record("post:1", Some("grace"), Some("10.0.0.1"), None, 300);
    tracker.record("post:2", Some("ada"), Some("127.0.0.1"), None, 400);
    assert_eq!(tracker.count("post:1"), 3);
    assert_eq!(tracker.count("post:2"), 1);
    assert_eq!(tracker.count("missing"), 0);
    assert_eq!(tracker.unique_count("post:1"), 2);
    assert_eq!(tracker.unique_count("post:2"), 1);
    assert_eq!(tracker.count_by_user("post:1", "ada"), 2);
    assert_eq!(tracker.count_by_user("post:1", "grace"), 1);
    assert_eq!(tracker.count_by_user("post:1", "nobody"), 0);
}

#[test]
fn unique_uses_ip_then_request_hash_then_each_view() {
    let mut tracker = Tracker::new();
    tracker.record("post:1", None, Some("1.1.1.1"), None, 1);
    tracker.record("post:1", None, Some("1.1.1.1"), None, 2);
    tracker.record("post:1", None, None, Some("req-a"), 3);
    tracker.record("post:1", None, None, Some("req-a"), 4);
    tracker.record("post:1", None, None, None, 5);
    tracker.record("post:1", None, None, None, 6);
    assert_eq!(tracker.count("post:1"), 6);
    assert_eq!(tracker.unique_count("post:1"), 4);
}

#[test]
fn sees_users_and_ips_and_resets_one_record() {
    let mut tracker = Tracker::new();
    tracker.record("post:1", Some("ada"), Some("1.1.1.1"), None, 1);
    tracker.record("post:2", None, Some("2.2.2.2"), None, 2);
    assert!(tracker.has_seen("post:1", Some("ada"), None));
    assert!(!tracker.has_seen("post:1", Some("grace"), None));
    assert!(tracker.has_seen("post:1", None, Some("1.1.1.1")));
    assert!(tracker.has_seen("post:2", None, Some("2.2.2.2")));
    assert!(!tracker.has_seen("post:1", None, None));
    assert_eq!(tracker.impressions("post:1").len(), 1);
    assert_eq!(tracker.impressions("post:1")[0].created_at, 1);
    assert_eq!(tracker.reset("post:1"), 1);
    assert_eq!(tracker.count("post:1"), 0);
    assert_eq!(tracker.count("post:2"), 1);
    assert_eq!(tracker.reset("post:1"), 0);
}
