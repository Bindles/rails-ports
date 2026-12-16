use noticed::{Channel, NoticeError, Notifier};
use std::collections::HashMap;

#[test]
fn accepts_common_email_shapes() {
    let mut notifier = Notifier::new();
    for address in [
        "ada@example.test",
        "ada+alerts@sub.example.test",
        "a_b-c.d@example.co.uk",
    ] {
        let id = notifier
            .notify(
                "ada",
                "welcome",
                HashMap::new(),
                &[Channel::Email(address.to_string())],
            )
            .unwrap();
        assert_eq!(notifier.deliveries(id).len(), 1);
    }
    assert_eq!(notifier.emails().len(), 3);
    assert_eq!(notifier.unread_count("ada"), 3);
}

#[test]
fn rejects_malformed_emails_without_side_effects() {
    let mut notifier = Notifier::new();
    let bad_addresses = [
        "",
        "plain",
        "@example.test",
        "ada@",
        "ada@example",
        "ada@.test",
        "ada@example.",
        "ada@exa..mple.test",
        "ada smith@example.test",
        "ada@exa mple.test",
        "a@b@c.test",
        " ada@example.test",
        "ada@example.test ",
        "\tada@example.test",
        "ada@example.test\n",
    ];
    for address in bad_addresses {
        let result = notifier.notify(
            "ada",
            "kind",
            HashMap::new(),
            &[Channel::InApp, Channel::Email(address.to_string())],
        );
        assert_eq!(result, Err(NoticeError::InvalidEmail(address.to_string())));
        assert_eq!(notifier.notifications("ada").len(), 0);
        assert_eq!(notifier.emails().len(), 0);
        assert_eq!(notifier.deliveries(1).len(), 0);
        assert_eq!(notifier.unread_count("ada"), 0);
    }
    let id = notifier
        .notify(
            "ada",
            "kind",
            HashMap::new(),
            &[Channel::Email("ada@example.test".to_string())],
        )
        .unwrap();
    assert_eq!(id, 1);
}

#[test]
fn whitespace_only_recipient_and_kind_are_rejected_without_side_effects() {
    let mut notifier = Notifier::new();
    for recipient in ["", " ", "\t", "\n \t"] {
        assert_eq!(
            notifier.notify(recipient, "kind", HashMap::new(), &[Channel::InApp]),
            Err(NoticeError::UnknownRecipient)
        );
    }
    for kind in ["", " ", "\t", "\n \t"] {
        assert_eq!(
            notifier.notify("ada", kind, HashMap::new(), &[Channel::InApp]),
            Err(NoticeError::EmptyKind)
        );
    }
    assert_eq!(notifier.notifications("ada").len(), 0);
    assert_eq!(
        notifier
            .notify("ada", "ok", HashMap::new(), &[Channel::InApp])
            .unwrap(),
        1
    );
}

#[test]
fn mark_read_unknown_and_repeated_calls_keep_first_time() {
    let mut notifier = Notifier::new();
    let first = notifier
        .notify("ada", "one", HashMap::new(), &[Channel::InApp])
        .unwrap();
    let second = notifier
        .notify("ada", "two", HashMap::new(), &[Channel::InApp])
        .unwrap();
    let grace = notifier
        .notify("grace", "three", HashMap::new(), &[Channel::InApp])
        .unwrap();
    assert_eq!(first, 1);
    assert_eq!(second, 2);
    assert_eq!(grace, 3);
    assert!(!notifier.mark_read(999, 10));
    assert!(notifier.mark_read(first, 10));
    assert!(!notifier.mark_read(first, 20));
    assert!(notifier.mark_read(grace, 30));
    let ada = notifier.notifications("ada");
    assert_eq!(ada[0].read_at, Some(10));
    assert_eq!(ada[1].read_at, None);
    assert_eq!(notifier.unread_count("ada"), 1);
    assert_eq!(notifier.notifications("grace")[0].read_at, Some(30));
    assert_eq!(notifier.unread_count("grace"), 0);
}

#[test]
fn recipient_matching_is_exact_and_notifications_keep_creation_order() {
    let mut notifier = Notifier::new();
    let mut params = HashMap::new();
    params.insert("grouping".to_string(), "g:1".to_string());
    params.insert("title".to_string(), "Hello".to_string());
    let first = notifier
        .notify("ada", "first", params.clone(), &[Channel::InApp])
        .unwrap();
    let second = notifier
        .notify("ada ", "second", HashMap::new(), &[Channel::InApp])
        .unwrap();
    let third = notifier
        .notify("Ada", "third", HashMap::new(), &[Channel::InApp])
        .unwrap();
    let fourth = notifier
        .notify("ada", "fourth", HashMap::new(), &[Channel::InApp])
        .unwrap();
    assert_eq!((first, second, third, fourth), (1, 2, 3, 4));
    let items = notifier.notifications("ada");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].id, 1);
    assert_eq!(items[1].id, 4);
    assert_eq!(items[0].grouping.as_deref(), Some("g:1"));
    assert_eq!(
        items[0].params.get("title").map(String::as_str),
        Some("Hello")
    );
    assert_eq!(notifier.notifications("ada ")[0].id, 2);
    assert_eq!(notifier.notifications("Ada")[0].id, 3);
    assert_eq!(notifier.notifications("unknown").len(), 0);
}

#[test]
fn deliveries_and_emails_record_each_channel_in_order() {
    let mut notifier = Notifier::new();
    let id = notifier
        .notify(
            "ada",
            "post.liked",
            HashMap::new(),
            &[
                Channel::InApp,
                Channel::Email("ada@example.test".to_string()),
                Channel::Email("ops@example.test".to_string()),
                Channel::InApp,
            ],
        )
        .unwrap();
    let deliveries = notifier.deliveries(id);
    assert_eq!(deliveries.len(), 4);
    assert_eq!(deliveries[0], &Channel::InApp);
    assert_eq!(
        deliveries[1],
        &Channel::Email("ada@example.test".to_string())
    );
    assert_eq!(
        deliveries[2],
        &Channel::Email("ops@example.test".to_string())
    );
    assert_eq!(deliveries[3], &Channel::InApp);
    assert_eq!(notifier.emails().len(), 2);
    assert_eq!(notifier.emails()[0].0, "ada@example.test");
    assert_eq!(notifier.emails()[1].0, "ops@example.test");
    assert!(notifier.deliveries(999).is_empty());
    assert_eq!(notifier.deliveries(id).len(), 4);
}

#[test]
fn grouped_returns_empty_for_missing_grouping_or_unknown_recipient() {
    let mut notifier = Notifier::new();
    notifier
        .notify("ada", "plain", HashMap::new(), &[Channel::InApp])
        .unwrap();
    let mut params = HashMap::new();
    params.insert("grouping".to_string(), "".to_string());
    notifier
        .notify("ada", "empty", params, &[Channel::InApp])
        .unwrap();
    assert_eq!(notifier.grouped("ada", "").len(), 1);
    assert_eq!(notifier.grouped("ada", "missing").len(), 0);
    assert_eq!(notifier.grouped("grace", "").len(), 0);
    assert_eq!(notifier.grouped("", "").len(), 0);
}

#[test]
fn display_and_error_trait_messages_are_descriptive() {
    assert_eq!(
        NoticeError::UnknownRecipient.to_string(),
        "recipient is empty"
    );
    assert_eq!(
        NoticeError::EmptyKind.to_string(),
        "notification kind is empty"
    );
    assert_eq!(
        NoticeError::NoChannels.to_string(),
        "at least one channel is required"
    );
    assert_eq!(
        NoticeError::InvalidEmail("bad".to_string()).to_string(),
        "invalid email address: bad"
    );
    let error: Box<dyn std::error::Error> = Box::new(NoticeError::NoChannels);
    assert_eq!(error.to_string(), "at least one channel is required");
    assert!(error.source().is_none());
}

#[test]
fn read_state_is_per_notification_and_emails_are_unaffected() {
    let mut notifier = Notifier::new();
    let first = notifier
        .notify(
            "ada",
            "a",
            HashMap::new(),
            &[Channel::Email("ada@example.test".to_string())],
        )
        .unwrap();
    let second = notifier
        .notify("ada", "b", HashMap::new(), &[Channel::InApp])
        .unwrap();
    assert!(notifier.mark_read(second, 7));
    assert_eq!(notifier.unread_count("ada"), 1);
    assert_eq!(notifier.notifications("ada")[0].id, first);
    assert_eq!(notifier.notifications("ada")[0].read_at, None);
    assert_eq!(notifier.notifications("ada")[1].read_at, Some(7));
    assert_eq!(notifier.emails().len(), 1);
    assert_eq!(notifier.emails()[0].1, "a notification for ada");
}

#[test]
fn default_notifier_matches_new_and_clone_is_independent() {
    let mut original = Notifier::new();
    assert_eq!(Notifier::default(), original);
    original
        .notify("ada", "a", HashMap::new(), &[Channel::InApp])
        .unwrap();
    let mut cloned = original.clone();
    assert_eq!(cloned, original);
    cloned
        .notify("ada", "b", HashMap::new(), &[Channel::InApp])
        .unwrap();
    assert_eq!(original.notifications("ada").len(), 1);
    assert_eq!(cloned.notifications("ada").len(), 2);
    assert_eq!(original.emails(), &[]);
}
