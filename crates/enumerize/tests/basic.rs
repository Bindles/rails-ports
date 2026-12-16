use enumerize::Enumerize;

fn status() -> Enumerize {
    Enumerize::new()
        .value("active", "active", Some("Active"))
        .value("archived", "archived", None)
        .value("pending", "2", Some("Pending review"))
}

#[test]
fn looks_up_names_values_and_labels() {
    let status = status();
    assert_eq!(status.values().len(), 3);
    assert_eq!(status.from_name("pending").unwrap().value, "2");
    assert_eq!(status.from_value("2").unwrap().name, "pending");
    assert_eq!(status.label("active"), Some("Active"));
    assert_eq!(status.label("archived"), Some("archived"));
    assert_eq!(status.label("active"), Some("Active"));
    assert_eq!(status.from_name("unknown"), None);
    assert_eq!(status.label("unknown"), None);
}

#[test]
fn validates_values_and_matches_predicates() {
    let status = status();
    assert!(status.valid_value("active"));
    assert!(status.valid_value("2"));
    assert!(!status.valid_value("active ".trim()));
    assert!(!status.valid_value("3"));
    assert!(status.predicate("active", "active"));
    assert!(!status.predicate("active", "archived"));
    assert!(!status.predicate("unknown", "active"));
}

#[test]
fn filters_records_by_value() {
    let status = status();
    let records = [("1", "active"), ("2", "archived"), ("3", "active")];
    assert_eq!(status.matching(&records, "active"), vec!["1", "3"]);
    assert_eq!(status.matching(&records, "2"), Vec::<&str>::new());
    assert_eq!(status.matching(&records, "archived"), vec!["2"]);
}
