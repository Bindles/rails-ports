use std::error::Error;

use cancan::{Ability, Unauthorized};
use serde_json::{json, Value};

fn post(user_id: i64, locked: bool) -> Value {
    json!({ "id": 1, "user_id": user_id, "locked": locked, "title": "Hello" })
}

#[test]
fn new_ability_denies_everything() {
    let ability = Ability::new();
    assert!(!ability.can("read", "Post"));
    assert!(!ability.can("manage", "all"));
    assert!(!ability.can_record("read", "Post", &post(1, false)));
    assert_eq!(
        ability.authorize("read", "Post"),
        Err(Unauthorized {
            action: "read".to_string(),
            subject: "Post".to_string(),
        })
    );
    assert!(ability
        .authorize_record("read", "Post", &post(1, false))
        .is_err());
    assert!(ability
        .accessible_by("read", "Post", &[post(1, false)])
        .is_empty());
}

#[test]
fn allow_by_action_and_subject() {
    let ability = Ability::new().allow("read", "Post");

    assert!(ability.can("read", "Post"));
    assert!(!ability.can("update", "Post"));
    assert!(!ability.can("read", "Comment"));
    assert!(!ability.can("read", "post"));

    // Unconditional allow applies to every record.
    assert!(ability.can_record("read", "Post", &post(1, false)));
    assert!(ability.can_record("read", "Post", &json!({})));
    assert!(ability.can_record("read", "Post", &Value::Null));
}

#[test]
fn deny_rule_blocks_matching_action_and_subject() {
    let ability = Ability::new().deny("destroy", "Post");

    assert!(!ability.can("destroy", "Post"));
    assert!(!ability.can_record("destroy", "Post", &post(1, false)));
    // A deny rule on one subject does not touch other subjects.
    assert!(!ability.can("destroy", "Comment"));
    // Nor other actions on the denied subject.
    assert!(!ability.can("read", "Post"));
}

#[test]
fn manage_and_all_wildcards() {
    let ability = Ability::new().allow("manage", "all");
    for action in ["read", "create", "update", "destroy", "anything"] {
        assert!(ability.can(action, "Post"));
        assert!(ability.can(action, "Comment"));
        assert!(ability.can_record(action, "User", &json!({ "id": 1 })));
    }

    let posts_only = Ability::new().allow("manage", "Post");
    assert!(posts_only.can("destroy", "Post"));
    assert!(!posts_only.can("destroy", "Comment"));

    let read_only = Ability::new().allow("read", "all");
    assert!(read_only.can("read", "Post"));
    assert!(read_only.can("read", "Comment"));
    assert!(!read_only.can("update", "Post"));
}

#[test]
fn wildcard_rule_can_be_overridden_by_a_specific_deny() {
    let ability = Ability::new()
        .allow("manage", "all")
        .deny("destroy", "Post");

    assert!(ability.can("destroy", "Comment"));
    assert!(ability.can("update", "Post"));
    assert!(!ability.can("destroy", "Post"));
    assert!(!ability.can_record("destroy", "Post", &post(1, false)));
    assert!(ability.can_record("destroy", "Comment", &post(1, false)));
}

#[test]
fn last_rule_wins() {
    let deny_after_allow = Ability::new().allow("read", "Post").deny("read", "Post");
    assert!(!deny_after_allow.can("read", "Post"));
    assert!(!deny_after_allow.can_record("read", "Post", &post(1, false)));

    let allow_after_deny = Ability::new().deny("read", "Post").allow("read", "Post");
    assert!(allow_after_deny.can("read", "Post"));
    assert!(allow_after_deny.can_record("read", "Post", &post(1, false)));
}

#[test]
fn earlier_different_predicate_does_not_override_later_one() {
    let ability = Ability::new()
        .allow("update", "Post")
        .allow("read", "Post")
        .deny("update", "Post");

    assert!(!ability.can("update", "Post"));
    assert!(ability.can("read", "Post"));
}

#[test]
fn conditional_allow_checks_the_record() {
    let ability = Ability::new().allow_when("update", "Post", |p| p["user_id"] == json!(1));

    assert!(ability.can_record("update", "Post", &post(1, true)));
    assert!(!ability.can_record("update", "Post", &post(2, false)));
    assert!(!ability.can_record("update", "Post", &json!({})));
    assert!(!ability.can_record("update", "Comment", &post(1, false)));

    // Class-level checks ignore conditions and report the rule's behaviour.
    assert!(ability.can("update", "Post"));
}

#[test]
fn conditional_deny_false_falls_through_to_earlier_allow() {
    let ability = Ability::new()
        .allow("update", "Post")
        .deny_when("update", "Post", |p| p["locked"] == json!(true));

    // Deny rule matches action+subject, but its condition is false, so the
    // earlier unconditional allow applies.
    assert!(ability.can_record("update", "Post", &post(2, false)));
    // Condition true: the deny rule applies.
    assert!(!ability.can_record("update", "Post", &post(1, true)));
}

#[test]
fn conditional_deny_true_blocks_unconditional_allow() {
    let ability = Ability::new()
        .allow("manage", "all")
        .deny_when("destroy", "Post", |p| p["locked"] == json!(true));

    assert!(!ability.can_record("destroy", "Post", &post(1, true)));
    assert!(ability.can_record("destroy", "Post", &post(1, false)));
    assert!(ability.can_record("destroy", "Comment", &post(1, true)));
    // Class-level `can` ignores guards, so the last matching rule is the deny.
    assert!(!ability.can("destroy", "Post"));
}

#[test]
fn conditional_allow_false_falls_through_to_earlier_allow() {
    let ability = Ability::new()
        .allow("update", "Post")
        .allow_when("update", "Post", |p| p["user_id"] == json!(1));

    // The later guarded allow fails for user 2, so the earlier allow wins.
    assert!(ability.can_record("update", "Post", &post(2, false)));
    assert!(ability.can_record("update", "Post", &post(1, false)));
}

#[test]
fn conditional_deny_without_earlier_allow_denies() {
    let ability = Ability::new().deny_when("update", "Post", |p| p["locked"] == json!(true));

    assert!(!ability.can_record("update", "Post", &post(1, true)));
    // Guard false and no earlier allow -> no matching rule -> false.
    assert!(!ability.can_record("update", "Post", &post(1, false)));
    // Class-level check ignores the guard and returns the deny.
    assert!(!ability.can("update", "Post"));
}

#[test]
fn class_level_can_ignores_allow_guard_even_when_it_would_fail() {
    let ability = Ability::new().allow_when("update", "Post", |_| false);
    assert!(ability.can("update", "Post"));
    assert!(!ability.can_record("update", "Post", &post(1, false)));
}

#[test]
fn conditions_see_the_whole_record() {
    let ability = Ability::new().allow_when("publish", "Post", |p| {
        p["user_id"] == json!(7) && p["published"] == json!(false) && p["title"] == json!("Draft")
    });

    let draft = json!({ "user_id": 7, "published": false, "title": "Draft" });
    let published = json!({ "user_id": 7, "published": true, "title": "Draft" });
    let other_title = json!({ "user_id": 7, "published": false, "title": "Other" });

    assert!(ability.can_record("publish", "Post", &draft));
    assert!(!ability.can_record("publish", "Post", &published));
    assert!(!ability.can_record("publish", "Post", &other_title));
}

#[test]
fn authorize_returns_error_with_given_arguments() {
    let ability = Ability::new().allow("read", "Post");

    assert_eq!(ability.authorize("read", "Post"), Ok(()));
    assert_eq!(
        ability.authorize_record("read", "Post", &post(1, false)),
        Ok(())
    );

    let err = ability.authorize("update", "Post").unwrap_err();
    assert_eq!(
        err,
        Unauthorized {
            action: "update".to_string(),
            subject: "Post".to_string(),
        }
    );
    assert_eq!(err.to_string(), "not authorized to update Post");
    // Arguments are kept as given, including case.
    let err = ability.authorize("Edit", "post").unwrap_err();
    assert_eq!(err.action, "Edit");
    assert_eq!(err.subject, "post");
    assert_eq!(err.to_string(), "not authorized to Edit post");

    let record_err = ability
        .authorize_record("update", "Post", &post(1, false))
        .unwrap_err();
    assert_eq!(record_err, err_for("update", "Post"));

    // It is a std error.
    let boxed: Box<dyn Error> = Box::new(record_err);
    assert_eq!(boxed.to_string(), "not authorized to update Post");
}

fn err_for(action: &str, subject: &str) -> Unauthorized {
    Unauthorized {
        action: action.to_string(),
        subject: subject.to_string(),
    }
}

#[test]
fn accessible_by_filters_and_preserves_order() {
    let ability = Ability::new()
        .allow("update", "Post")
        .deny_when("update", "Post", |p| p["locked"] == json!(true));

    let records = vec![
        json!({ "id": 1, "locked": false }),
        json!({ "id": 2, "locked": true }),
        json!({ "id": 3, "locked": false }),
        json!({ "id": 4 }),
        json!({ "id": 5, "locked": true }),
    ];

    let visible = ability.accessible_by("update", "Post", &records);
    let ids: Vec<i64> = visible
        .iter()
        .map(|record| record["id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, vec![1, 3, 4]);

    // Order and multiplicities of the source slice are preserved.
    let repeated = vec![
        json!({ "id": 9, "locked": false }),
        json!({ "id": 1, "locked": false }),
        json!({ "id": 9, "locked": false }),
    ];
    let ids: Vec<i64> = ability
        .accessible_by("update", "Post", &repeated)
        .iter()
        .map(|record| record["id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, vec![9, 1, 9]);

    // Different action / subject returns nothing.
    assert!(ability.accessible_by("read", "Post", &records).is_empty());
    assert!(ability
        .accessible_by("update", "Comment", &records)
        .is_empty());
    assert!(ability.accessible_by("update", "Post", &[]).is_empty());
}

#[test]
fn accessible_by_with_conditional_allow() {
    let ability = Ability::new().allow_when("read", "Post", |p| p["user_id"] == json!(1));

    let records = vec![
        json!({ "id": 10, "user_id": 2 }),
        json!({ "id": 11, "user_id": 1 }),
        json!({ "id": 12, "user_id": 1 }),
    ];
    let ids: Vec<i64> = ability
        .accessible_by("read", "Post", &records)
        .iter()
        .map(|record| record["id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, vec![11, 12]);
}

#[test]
fn accessible_by_with_unconditional_allow_keeps_everything() {
    let ability = Ability::new().allow("manage", "all");
    let records = vec![json!({}), json!(null), json!([1, 2, 3]), json!("text")];
    assert_eq!(ability.accessible_by("read", "Post", &records).len(), 4);
}

#[test]
fn cloning_shares_rules_and_branching_does_not_leak() {
    let base = Ability::new().allow("read", "all");

    // Branch the clone by adding a deny rule: the original is unchanged.
    let restricted = base.clone().deny("read", "Secret");
    assert!(!restricted.can("read", "Secret"));
    assert!(restricted.can("read", "Post"));
    assert!(base.can("read", "Secret"));
    assert!(base.can("read", "Post"));

    // A plain clone behaves identically, even after the original is dropped.
    let copy = restricted.clone();
    drop(restricted);
    assert!(!copy.can("read", "Secret"));
    assert!(copy.can("read", "Post"));

    // Cloned conditions work on the same records.
    let guarded = Ability::new().allow_when("update", "Post", |p| p["user_id"] == json!(1));
    let guarded_clone = guarded.clone();
    drop(guarded);
    assert!(guarded_clone.can_record("update", "Post", &post(1, false)));
    assert!(!guarded_clone.can_record("update", "Post", &post(2, false)));
}

#[test]
fn ability_and_unauthorized_implement_traits() {
    let ability = Ability::default();
    let debug = format!("{ability:?}");
    assert!(debug.starts_with("Ability"));
    assert!(debug.contains("rules"));

    let err = Unauthorized {
        action: "a".to_string(),
        subject: "B".to_string(),
    };
    assert_eq!(err.clone(), err);
    assert_eq!(err.to_string(), "not authorized to a B");
}

#[test]
fn rule_closures_can_capture_state() {
    let allowed_owner = 42_i64;
    let ability = Ability::new().allow_when("update", "Post", move |p| {
        p["user_id"] == json!(allowed_owner)
    });

    assert!(ability.can_record("update", "Post", &post(42, false)));
    assert!(!ability.can_record("update", "Post", &post(7, false)));
}

#[test]
fn scenario_with_multiple_rules_in_declaration_order() {
    let ability = Ability::new()
        .allow("read", "all")
        .allow_when("update", "Post", |p| p["user_id"] == json!(1))
        .deny_when("update", "Post", |p| p["locked"] == json!(true))
        .allow("manage", "Comment")
        .deny("destroy", "Comment");

    // Reads are open.
    assert!(ability.can("read", "Post"));
    assert!(ability.can_record("read", "Comment", &post(2, true)));

    // Update: owner allowed unless locked; non-owner denied.
    assert!(ability.can_record("update", "Post", &post(1, false)));
    assert!(!ability.can_record("update", "Post", &post(1, true)));
    assert!(!ability.can_record("update", "Post", &post(2, false)));
    // Class-level ignores the guards; last matching rule is the conditional deny.
    assert!(!ability.can("update", "Post"));

    // Comments: manage allows everything except destroy.
    assert!(ability.can("update", "Comment"));
    assert!(ability.can("create", "Comment"));
    assert!(!ability.can("destroy", "Comment"));
    assert!(!ability.can_record("destroy", "Comment", &post(1, false)));

    assert_eq!(ability.authorize("update", "Comment"), Ok(()));
    assert_eq!(
        ability.authorize("destroy", "Comment"),
        Err(err_for("destroy", "Comment"))
    );
}

#[test]
fn nested_conditions_are_safe_for_missing_keys_and_non_objects() {
    let ability =
        Ability::new().allow_when("update", "Post", |post| post["owner"]["id"] == json!(1));
    assert!(!ability.can_record("update", "Post", &json!({})));
    assert!(!ability.can_record("update", "Post", &json!(null)));
    assert!(!ability.can_record("update", "Post", &json!({"owner": {"id": 2}})));
    assert!(ability.can_record("update", "Post", &json!({"owner": {"id": 1}})));
}
