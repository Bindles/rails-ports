use enumerize::Enumerize;

#[test]
fn empty_definition_has_no_lookups() {
    let empty = Enumerize::new();
    assert!(empty.is_empty());
    assert_eq!(empty.len(), 0);
    assert!(empty.values().is_empty());
    assert_eq!(empty.from_name("active"), None);
    assert_eq!(empty.from_value("active"), None);
    assert!(!empty.valid_value("active"));
    assert_eq!(empty.label("active"), None);
    assert!(!empty.predicate("active", "active"));
}

#[test]
fn duplicate_names_keep_first_lookup_and_both_values() {
    let enum_def =
        Enumerize::new()
            .value("active", "1", Some("First"))
            .value("active", "2", Some("Second"));
    assert_eq!(enum_def.len(), 2);
    let first = enum_def.from_name("active").unwrap();
    assert_eq!(first.value, "1");
    assert_eq!(first.label, "First");
    assert_eq!(enum_def.from_value("2").unwrap().name, "active");
    assert_eq!(enum_def.label("2"), Some("Second"));
}

#[test]
fn duplicate_stored_values_keep_first_match() {
    let enum_def =
        Enumerize::new()
            .value("first", "x", Some("First"))
            .value("second", "x", Some("Second"));
    assert_eq!(enum_def.from_value("x").unwrap().name, "first");
    assert_eq!(enum_def.label("x"), Some("First"));
    assert!(enum_def.valid_value("x"));
    assert!(enum_def.predicate("x", "first"));
    assert!(!enum_def.predicate("x", "second"));
}

#[test]
fn label_fallback_and_explicit_empty_label() {
    let enum_def = Enumerize::new()
        .value("draft", "draft", None)
        .value("blank", "blank", Some(""));
    assert_eq!(enum_def.label("draft"), Some("draft"));
    assert_eq!(enum_def.label("blank"), Some(""));
    assert_eq!(enum_def.from_name("draft").unwrap().label, "draft");
}

#[test]
fn names_and_stored_values_are_distinct() {
    let enum_def = Enumerize::new().value("pending", "2", Some("Pending review"));
    assert_eq!(enum_def.from_name("pending").unwrap().value, "2");
    assert_eq!(enum_def.from_value("2").unwrap().name, "pending");
    assert!(!enum_def.valid_value("pending"));
    assert!(enum_def.valid_value("2"));
    assert!(enum_def.predicate("2", "pending"));
    assert!(!enum_def.predicate("2", "2"));
    assert!(!enum_def.predicate("pending", "pending"));
}

#[test]
fn lookups_are_exact_and_case_sensitive() {
    let enum_def = Enumerize::new().value("active", "Active", Some("Active label"));
    assert!(enum_def.valid_value("Active"));
    assert!(!enum_def.valid_value("active"));
    assert!(!enum_def.valid_value("Active "));
    assert_eq!(enum_def.from_name("Active"), None);
    assert_eq!(enum_def.label("active"), None);
    assert!(enum_def.predicate("Active", "active"));
    assert!(!enum_def.predicate("Active", "Active"));
    assert!(!enum_def.predicate("Active", "active "));
}

#[test]
fn matching_preserves_input_order_and_duplicate_ids() {
    let enum_def = Enumerize::new().value("active", "active", None);
    let records = [
        ("1", "active"),
        ("2", "archived"),
        ("3", "active"),
        ("1", "active"),
    ];
    assert_eq!(enum_def.matching(&records, "active"), vec!["1", "3", "1"]);
    assert_eq!(enum_def.matching(&records, "archived"), vec!["2"]);
    assert!(enum_def.matching(&records, "ACTIVE").is_empty());
}

#[test]
fn matching_is_a_literal_filter_independent_of_definitions() {
    let empty = Enumerize::new();
    let records = [("a", "unknown-value"), ("b", "other")];
    assert_eq!(empty.matching(&records, "unknown-value"), vec!["a"]);
    assert_eq!(empty.matching(&records, "other"), vec!["b"]);
    assert!(empty.matching(&records, "missing").is_empty());
    assert!(empty.matching(&[], "unknown-value").is_empty());
}

#[test]
fn values_keep_insertion_order_and_full_fields() {
    let enum_def = Enumerize::new()
        .value("active", "1", Some("Active"))
        .value("archived", "2", None);
    let values = enum_def.values();
    assert_eq!(values.len(), 2);
    assert_eq!(values[0].name, "active");
    assert_eq!(values[0].value, "1");
    assert_eq!(values[0].label, "Active");
    assert_eq!(values[1].name, "archived");
    assert_eq!(values[1].value, "2");
    assert_eq!(values[1].label, "archived");
}

#[test]
fn unicode_and_empty_strings_are_preserved() {
    let enum_def = Enumerize::new().value("", "", Some("Étiquette"));
    assert_eq!(enum_def.len(), 1);
    assert!(enum_def.valid_value(""));
    assert_eq!(enum_def.from_name("").unwrap().value, "");
    assert_eq!(enum_def.label(""), Some("Étiquette"));
    assert!(enum_def.predicate("", ""));
    let records = [("id-1", "")];
    assert_eq!(enum_def.matching(&records, ""), vec!["id-1"]);
}

#[test]
fn clone_and_equality_are_independent() {
    let original = Enumerize::new().value("active", "1", Some("Active"));
    let snapshot = original.clone();
    assert_eq!(original, snapshot);
    let extended = original.clone().value("archived", "2", None);
    assert_ne!(original, extended);
    assert_eq!(original.len(), 1);
    assert_eq!(extended.len(), 2);
}
