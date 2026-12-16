use public_activity::{Activity, Feed};

#[test]
fn records_activities_with_ids_and_parameters() {
    let mut feed = Feed::new();
    let first = feed.record(
        Activity::new("post.created", 1_000)
            .owner("ada")
            .trackable("post:1")
            .parameter("title", "Hello")
            .parameter("title", "Again"),
    );
    let second = feed.record(Activity::new("comment.created", 2_000).owner("grace"));
    assert_eq!(first, 1);
    assert_eq!(second, 2);
    assert_eq!(feed.all().len(), 2);
    assert_eq!(feed.all()[0].id, Some(1));
    assert_eq!(feed.all()[1].id, Some(2));
    assert_eq!(feed.all()[0].created_at, 1_000);
    assert_eq!(feed.all()[0].parameter_value("title"), Some("Hello"));
    assert_eq!(feed.all()[0].parameter_value("missing"), None);
}

#[test]
fn filters_by_owner_recipient_trackable_and_key() {
    let mut feed = Feed::new();
    feed.record(
        Activity::new("post.created", 1)
            .owner("ada")
            .trackable("post:1"),
    );
    feed.record(
        Activity::new("post.liked", 2)
            .owner("grace")
            .recipient("ada")
            .trackable("post:1"),
    );
    feed.record(
        Activity::new("post.created", 3)
            .owner("ada")
            .trackable("post:2"),
    );
    assert_eq!(feed.all().len(), 3);
    assert_eq!(feed.by_owner("ada").len(), 2);
    assert_eq!(feed.by_owner("ada")[1].trackable.as_deref(), Some("post:2"));
    assert_eq!(feed.by_recipient("ada").len(), 1);
    assert_eq!(feed.by_recipient("ada")[0].key, "post.liked");
    assert_eq!(feed.by_trackable("post:1").len(), 2);
    assert_eq!(feed.by_key("post.created").len(), 2);
    assert_eq!(feed.for_owner_and_trackable("ada", "post:1").len(), 1);
    assert_eq!(feed.for_owner_and_trackable("grace", "post:1").len(), 1);
    assert!(feed.by_owner("nobody").is_empty());
    assert!(feed.by_key("missing").is_empty());
}
