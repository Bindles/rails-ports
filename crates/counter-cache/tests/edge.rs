use counter_cache::{CounterCache, CounterConfig, CounterError, Record};

#[test]
fn adding_a_config_for_the_same_column_replaces_the_condition() {
    let mut cache = CounterCache::new();
    cache.add_config(CounterConfig::new("comments_count").condition("status", "approved"));
    cache.add_config(CounterConfig::new("comments_count").condition("status", "pending"));

    let approved = Record::new(1, 5).attr("status", "approved");
    let pending = Record::new(2, 5).attr("status", "pending");
    assert_eq!(
        cache.apply(&approved, true),
        Err(CounterError::UnknownColumn(
            "no counter config matches the record".to_string()
        ))
    );
    assert_eq!(cache.apply(&pending, true).unwrap(), vec!["comments_count"]);
    assert_eq!(cache.count("comments_count", 5), 1);

    let records = [
        Record::new(1, 5).attr("status", "approved"),
        Record::new(2, 5).attr("status", "pending"),
        Record::new(3, 5).attr("status", "pending"),
    ];
    assert_eq!(cache.rebuild("comments_count", records.iter()).unwrap(), 2);
    assert_eq!(cache.count("comments_count", 5), 2);
}

#[test]
fn apply_is_atomic_when_any_matching_decrement_underflows() {
    let mut cache = CounterCache::new();
    cache.add_config(CounterConfig::new("comments_count"));
    cache.add_config(CounterConfig::new("approved_count").condition("status", "approved"));
    cache.increment("comments_count", 7).unwrap();
    let record = Record::new(1, 7).attr("status", "approved");

    assert_eq!(cache.apply(&record, false), Err(CounterError::Underflow));
    assert_eq!(cache.count("comments_count", 7), 1);
    assert_eq!(cache.count("approved_count", 7), 0);
}

#[test]
fn apply_updates_every_matching_column_once_and_in_config_order() {
    let mut cache = CounterCache::new();
    cache.add_config(CounterConfig::new("all_comments"));
    cache.add_config(CounterConfig::new("approved_comments").condition("status", "approved"));
    cache.add_config(CounterConfig::new("featured_comments").condition("featured", "yes"));
    cache.add_config(CounterConfig::new("pending_comments").condition("status", "pending"));
    let record = Record::new(1, 3)
        .attr("status", "approved")
        .attr("featured", "yes");

    assert_eq!(
        cache.apply(&record, true).unwrap(),
        vec!["all_comments", "approved_comments", "featured_comments"]
    );
    assert_eq!(
        cache.apply(&record, false).unwrap(),
        vec!["all_comments", "approved_comments", "featured_comments"]
    );
    assert_eq!(cache.count("all_comments", 3), 0);
    assert_eq!(cache.count("approved_comments", 3), 0);
    assert_eq!(cache.count("featured_comments", 3), 0);
    assert_eq!(cache.count("pending_comments", 3), 0);
}

#[test]
fn repeated_apply_removals_report_underflow_without_partial_changes() {
    let mut cache = CounterCache::new();
    cache.add_config(CounterConfig::new("all"));
    cache.add_config(CounterConfig::new("featured").condition("featured", "yes"));
    let record = Record::new(1, 2).attr("featured", "yes");
    cache.apply(&record, true).unwrap();
    cache.apply(&record, false).unwrap();
    assert_eq!(cache.apply(&record, false), Err(CounterError::Underflow));
    assert_eq!(cache.count("all", 2), 0);
    assert_eq!(cache.count("featured", 2), 0);
}

#[test]
fn rebuild_with_no_matching_records_clears_old_counts() {
    let mut cache = CounterCache::new();
    cache.add_config(CounterConfig::new("comments_count"));
    cache.increment("comments_count", 1).unwrap();
    cache.increment("comments_count", 2).unwrap();
    let records: Vec<Record> = Vec::new();
    assert_eq!(cache.rebuild("comments_count", records.iter()).unwrap(), 0);
    assert_eq!(cache.count("comments_count", 1), 0);
    assert_eq!(cache.count("comments_count", 2), 0);
}

#[test]
fn rebuild_ignores_orphans_that_do_not_match_the_condition() {
    let mut cache = CounterCache::new();
    cache.add_config(CounterConfig::new("approved").condition("status", "approved"));
    let records = [
        Record {
            id: 1,
            parent_id: None,
            attrs: vec![("status".to_string(), "pending".to_string())],
        },
        Record::new(2, 4).attr("status", "approved"),
    ];
    assert_eq!(cache.rebuild("approved", records.iter()).unwrap(), 1);
    assert_eq!(cache.count("approved", 4), 1);
}

#[test]
fn rebuild_missing_parent_failure_leaves_every_count_unchanged() {
    let mut cache = CounterCache::new();
    cache.add_config(CounterConfig::new("comments_count"));
    cache.increment("comments_count", 9).unwrap();
    let records = [
        Record::new(1, 1),
        Record {
            id: 2,
            parent_id: None,
            attrs: Vec::new(),
        },
    ];
    assert_eq!(
        cache.rebuild("comments_count", records.iter()),
        Err(CounterError::MissingParent)
    );
    assert_eq!(cache.count("comments_count", 1), 0);
    assert_eq!(cache.count("comments_count", 9), 1);
}

#[test]
fn unknown_column_errors_do_not_store_zero_counts() {
    let mut cache = CounterCache::new();
    assert_eq!(
        cache.increment("missing", 5),
        Err(CounterError::UnknownColumn("missing".to_string()))
    );
    assert_eq!(
        cache.decrement("missing", 5),
        Err(CounterError::UnknownColumn("missing".to_string()))
    );
    cache.add_config(CounterConfig::new("comments_count"));
    assert_eq!(cache.count("comments_count", 5), 0);
}

#[test]
fn record_attributes_keep_the_first_value_for_duplicate_keys() {
    let record = Record::new(1, 2)
        .attr("status", "first")
        .attr("status", "second");
    assert_eq!(record.attr_value("status"), Some("first"));
    assert_eq!(record.attr_value("missing"), None);
    assert_eq!(record.attrs.len(), 2);
    assert_eq!(record.parent_id, Some(2));
}

#[test]
fn record_can_be_constructed_without_a_parent() {
    let orphan = Record {
        id: 4,
        parent_id: None,
        attrs: Vec::new(),
    };
    assert_eq!(orphan.parent_id, None);
    let mut cache = CounterCache::new();
    cache.add_config(CounterConfig::new("comments_count"));
    assert_eq!(cache.apply(&orphan, true), Err(CounterError::MissingParent));
}

#[test]
fn error_messages_and_std_error_impl_are_stable() {
    let errors = [
        (
            CounterError::UnknownColumn("likes".to_string()),
            "no counter config for: likes",
        ),
        (CounterError::MissingParent, "record has no parent id"),
        (CounterError::Underflow, "counter cannot go below zero"),
    ];
    for (error, message) in errors {
        assert_eq!(error.to_string(), message);
    }
    fn assert_error<T: std::error::Error + Send + Sync + 'static>() {}
    assert_error::<CounterError>();
}

#[test]
fn counts_are_isolated_by_parent_and_column() {
    let mut cache = CounterCache::new();
    cache.add_config(CounterConfig::new("likes"));
    cache.add_config(CounterConfig::new("comments"));
    assert_eq!(cache.increment("likes", 1), Ok(1));
    assert_eq!(cache.increment("likes", 2), Ok(1));
    assert_eq!(cache.increment("comments", 1), Ok(1));
    assert_eq!(cache.count("likes", 1), 1);
    assert_eq!(cache.count("comments", 1), 1);
    assert_eq!(cache.count("comments", 2), 0);
    assert_eq!(cache.decrement("likes", 2), Ok(0));
    assert_eq!(cache.decrement("likes", 2), Err(CounterError::Underflow));
}
