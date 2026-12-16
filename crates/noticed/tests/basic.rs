use noticed::{Channel, NoticeError, Notifier};
use std::collections::HashMap;

#[test]
fn delivers_to_app_and_email_and_tracks_read_state() {
    let mut notifier = Notifier::new();
    let mut params = HashMap::new();
    params.insert("post".to_string(), "1".to_string());
    params.insert("grouping".to_string(), "post:1".to_string());
    let id = notifier
        .notify(
            "ada",
            "post.liked",
            params,
            &[
                Channel::InApp,
                Channel::Email("ada@example.test".to_string()),
            ],
        )
        .unwrap();
    assert_eq!(id, 1);
    let items = notifier.notifications("ada");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].kind, "post.liked");
    assert_eq!(items[0].params.get("post").map(String::as_str), Some("1"));
    assert_eq!(items[0].grouping.as_deref(), Some("post:1"));
    assert_eq!(notifier.unread_count("ada"), 1);
    assert_eq!(notifier.deliveries(id).len(), 2);
    assert_eq!(notifier.emails().len(), 1);
    assert_eq!(notifier.emails()[0].0, "ada@example.test");
    assert_eq!(notifier.emails()[0].1, "post.liked notification for ada");
    assert!(notifier.mark_read(id, 500));
    assert!(!notifier.mark_read(id, 600));
    assert_eq!(notifier.unread_count("ada"), 0);
    assert_eq!(notifier.notifications("ada")[0].read_at, Some(500));
    assert_eq!(notifier.notifications("grace").len(), 0);
    assert_eq!(notifier.unread_count("grace"), 0);
}

#[test]
fn groups_notifications_and_keeps_recipients_apart() {
    let mut notifier = Notifier::new();
    let mut first = HashMap::new();
    first.insert("grouping".to_string(), "post:1".to_string());
    let mut second = HashMap::new();
    second.insert("grouping".to_string(), "post:2".to_string());
    notifier
        .notify("ada", "a", first.clone(), &[Channel::InApp])
        .unwrap();
    notifier
        .notify("ada", "b", first, &[Channel::InApp])
        .unwrap();
    notifier
        .notify("ada", "c", second, &[Channel::InApp])
        .unwrap();
    notifier
        .notify("grace", "a", HashMap::new(), &[Channel::InApp])
        .unwrap();
    assert_eq!(notifier.grouped("ada", "post:1").len(), 2);
    assert_eq!(notifier.grouped("ada", "post:2").len(), 1);
    assert_eq!(notifier.grouped("grace", "post:1").len(), 0);
    assert_eq!(notifier.unread_count("ada"), 3);
    assert_eq!(notifier.notifications("grace").len(), 1);
}

#[test]
fn rejects_bad_input_before_storing_anything() {
    let mut notifier = Notifier::new();
    assert_eq!(
        notifier.notify(" ", "kind", HashMap::new(), &[Channel::InApp]),
        Err(NoticeError::UnknownRecipient)
    );
    assert_eq!(
        notifier.notify("ada", "", HashMap::new(), &[Channel::InApp]),
        Err(NoticeError::EmptyKind)
    );
    assert_eq!(
        notifier.notify("ada", "kind", HashMap::new(), &[]),
        Err(NoticeError::NoChannels)
    );
    assert_eq!(
        notifier.notify(
            "ada",
            "kind",
            HashMap::new(),
            &[Channel::Email("bad".to_string())]
        ),
        Err(NoticeError::InvalidEmail("bad".to_string()))
    );
    assert_eq!(
        notifier.notify(
            "ada",
            "kind",
            HashMap::new(),
            &[Channel::Email("a@".to_string())]
        ),
        Err(NoticeError::InvalidEmail("a@".to_string()))
    );
    assert_eq!(notifier.notifications("ada").len(), 0);
    assert_eq!(notifier.emails().len(), 0);
}
