use counter_cache::{CounterCache, CounterConfig, CounterError, Record};

#[test]
fn increments_decrements_and_rejects_underflow() {
    let mut cache = CounterCache::new();
    cache.add_config(CounterConfig::new("comments_count"));
    assert_eq!(cache.increment("comments_count", 10), Ok(1));
    assert_eq!(cache.increment("comments_count", 10), Ok(2));
    assert_eq!(cache.increment("comments_count", 11), Ok(1));
    assert_eq!(cache.count("comments_count", 10), 2);
    assert_eq!(cache.count("comments_count", 11), 1);
    assert_eq!(cache.count("comments_count", 99), 0);
    assert_eq!(cache.decrement("comments_count", 11), Ok(0));
    assert_eq!(
        cache.decrement("comments_count", 11),
        Err(CounterError::Underflow)
    );
    assert_eq!(cache.count("comments_count", 11), 0);
    assert_eq!(
        cache.increment("missing", 1),
        Err(CounterError::UnknownColumn("missing".to_string()))
    );
    assert_eq!(
        cache.decrement("missing", 1),
        Err(CounterError::UnknownColumn("missing".to_string()))
    );
}

#[test]
fn conditional_configs_apply_to_matching_records() {
    let mut cache = CounterCache::new();
    cache.add_config(CounterConfig::new("comments_count"));
    cache.add_config(CounterConfig::new("approved_comments_count").condition("status", "approved"));
    let approved = Record::new(1, 5).attr("status", "approved");
    let pending = Record::new(2, 5).attr("status", "pending");
    assert_eq!(
        cache.apply(&approved, true).unwrap(),
        vec![
            "comments_count".to_string(),
            "approved_comments_count".to_string()
        ]
    );
    assert_eq!(
        cache.apply(&pending, true).unwrap(),
        vec!["comments_count".to_string()]
    );
    assert_eq!(cache.count("comments_count", 5), 2);
    assert_eq!(cache.count("approved_comments_count", 5), 1);
    cache.apply(&approved, false).unwrap();
    assert_eq!(cache.count("comments_count", 5), 1);
    assert_eq!(cache.count("approved_comments_count", 5), 0);
    let orphan = Record {
        id: 3,
        parent_id: None,
        attrs: Vec::new(),
    };
    assert_eq!(cache.apply(&orphan, true), Err(CounterError::MissingParent));
}

#[test]
fn rebuild_is_idempotent_and_atomic() {
    let mut cache = CounterCache::new();
    cache.add_config(CounterConfig::new("comments_count"));
    cache.add_config(CounterConfig::new("approved_comments_count").condition("status", "approved"));
    cache.increment("comments_count", 1).unwrap();
    cache.increment("comments_count", 1).unwrap();
    let records = vec![
        Record::new(1, 10).attr("status", "approved"),
        Record::new(2, 10).attr("status", "pending"),
        Record::new(3, 10).attr("status", "approved"),
        Record::new(4, 11).attr("status", "approved"),
    ];
    assert_eq!(cache.rebuild("comments_count", records.iter()).unwrap(), 4);
    assert_eq!(cache.count("comments_count", 1), 0);
    assert_eq!(cache.count("comments_count", 10), 3);
    assert_eq!(cache.count("comments_count", 11), 1);
    assert_eq!(
        cache
            .rebuild("approved_comments_count", records.iter())
            .unwrap(),
        3
    );
    assert_eq!(cache.count("approved_comments_count", 10), 2);
    assert_eq!(cache.count("approved_comments_count", 11), 1);
    assert_eq!(cache.rebuild("comments_count", records.iter()).unwrap(), 4);
    assert_eq!(cache.count("comments_count", 10), 3);
    let mut broken = records.clone();
    broken.push(Record {
        id: 9,
        parent_id: None,
        attrs: Vec::new(),
    });
    assert_eq!(
        cache.rebuild("comments_count", broken.iter()),
        Err(CounterError::MissingParent)
    );
    assert_eq!(cache.count("comments_count", 10), 3);
    assert_eq!(
        cache.rebuild("missing", records.iter()),
        Err(CounterError::UnknownColumn("missing".to_string()))
    );
}
