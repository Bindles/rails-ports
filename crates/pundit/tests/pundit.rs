use std::error::Error;

use pundit::{JsonPolicy, Policy, PolicyError, Pundit};

#[derive(Debug, Clone, PartialEq)]
struct Post {
    id: i64,
    title: &'static str,
    owner: &'static str,
    published: bool,
}

#[derive(Debug)]
struct PostPolicy {
    user: &'static str,
    allow_empty_action: bool,
}

impl PostPolicy {
    fn new(user: &'static str) -> Self {
        Self {
            user,
            allow_empty_action: false,
        }
    }
}

impl Policy for PostPolicy {
    type Record = Post;

    fn can(&self, action: &str, post: &Post) -> bool {
        match action {
            "" => self.allow_empty_action,
            "show" => post.published || post.owner == self.user,
            "edit" | "destroy" => post.owner == self.user,
            "publish" => post.owner == self.user && !post.published,
            _ => false,
        }
    }

    fn scope<'a>(&self, records: &'a [Post]) -> Vec<&'a Post> {
        records
            .iter()
            .filter(|post| post.published || post.owner == self.user)
            .collect()
    }
}

/// Policy that does not override `scope`, so the default method runs.
struct AllPolicy;

impl Policy for AllPolicy {
    type Record = Post;

    fn can(&self, action: &str, record: &Post) -> bool {
        action == "show" || record.id > 0
    }
}

fn post(id: i64, owner: &'static str, published: bool) -> Post {
    Post {
        id,
        title: "post",
        owner,
        published,
    }
}

#[test]
fn can_allows_and_denies_with_exact_action_matching() {
    let policy = PostPolicy::new("ada");
    let draft = post(1, "ada", false);
    let live = post(2, "grace", true);
    let other_draft = post(3, "grace", false);

    let pundit = Pundit::new(policy);
    assert!(pundit.can("show", &draft));
    assert!(pundit.can("show", &live));
    assert!(pundit.can("edit", &draft));
    assert!(!pundit.can("edit", &live));
    assert!(pundit.can("destroy", &draft));
    assert!(!pundit.can("destroy", &other_draft));
    assert!(pundit.can("publish", &draft));
    assert!(!pundit.can("publish", &live));

    // Action matching is exact and case-sensitive.
    assert!(!pundit.can("SHOW", &live));
    assert!(!pundit.can("show ", &live));
    assert!(!pundit.can("show", &other_draft));
    assert!(!pundit.can("unknown", &draft));
}

#[test]
fn can_does_not_change_verification_flags() {
    let pundit = Pundit::new(PostPolicy::new("ada"));
    let draft = post(1, "ada", false);

    assert!(!pundit.is_authorized());
    assert!(!pundit.is_policy_scoped());
    assert!(pundit.can("edit", &draft));
    assert!(!pundit.is_authorized());
    assert!(!pundit.is_policy_scoped());
    assert_eq!(pundit.verify_authorized(), Err(PolicyError::NotVerified));
    assert_eq!(pundit.verify_policy_scoped(), Err(PolicyError::NotScoped));
}

#[test]
fn verify_flags_start_false_and_reject_before_use() {
    let pundit = Pundit::new(PostPolicy::new("ada"));
    assert!(!pundit.is_authorized());
    assert!(!pundit.is_policy_scoped());
    assert_eq!(pundit.verify_authorized(), Err(PolicyError::NotVerified));
    assert_eq!(pundit.verify_policy_scoped(), Err(PolicyError::NotScoped));
}

#[test]
fn authorize_success_sets_only_authorized_flag() {
    let mut pundit = Pundit::new(PostPolicy::new("ada"));
    let draft = post(1, "ada", false);

    assert_eq!(pundit.authorize("edit", &draft), Ok(()));
    assert!(pundit.is_authorized());
    assert!(!pundit.is_policy_scoped());
    assert_eq!(pundit.verify_authorized(), Ok(()));
    assert_eq!(pundit.verify_policy_scoped(), Err(PolicyError::NotScoped));
}

#[test]
fn authorize_denial_returns_action_and_record_type_name() {
    let mut pundit = Pundit::new(PostPolicy::new("ada"));
    let other_draft = post(3, "grace", false);

    let error = pundit.authorize("edit", &other_draft).unwrap_err();
    assert_eq!(
        error,
        PolicyError::NotAuthorized {
            action: "edit".to_owned(),
            record: std::any::type_name::<Post>().to_owned(),
        }
    );
    assert!(!pundit.is_authorized());
    assert!(!pundit.is_policy_scoped());
    assert_eq!(pundit.verify_authorized(), Err(PolicyError::NotVerified));
    assert_eq!(pundit.verify_policy_scoped(), Err(PolicyError::NotScoped));
}

#[test]
fn failed_authorize_after_success_leaves_state_unchanged() {
    let mut pundit = Pundit::new(PostPolicy::new("ada"));
    let draft = post(1, "ada", false);
    let live = post(2, "grace", true);

    pundit.authorize("edit", &draft).unwrap();
    assert!(pundit.is_authorized());

    let error = pundit.authorize("edit", &live).unwrap_err();
    assert!(matches!(error, PolicyError::NotAuthorized { .. }));
    assert!(pundit.is_authorized());
    assert_eq!(pundit.verify_authorized(), Ok(()));
    assert!(!pundit.is_policy_scoped());
}

#[test]
fn default_scope_returns_all_records_in_input_order() {
    let posts = [
        post(1, "ada", false),
        post(2, "grace", true),
        post(3, "ada", true),
    ];
    let mut pundit = Pundit::new(AllPolicy);

    let ids: Vec<i64> = pundit.scope(&posts).iter().map(|post| post.id).collect();
    assert_eq!(ids, vec![1, 2, 3]);
    assert!(pundit.is_policy_scoped());
    assert!(!pundit.is_authorized());
    assert_eq!(pundit.verify_policy_scoped(), Ok(()));
    assert_eq!(pundit.verify_authorized(), Err(PolicyError::NotVerified));
}

#[test]
fn custom_scope_filters_and_preserves_input_order() {
    let posts = [
        post(1, "ada", false),
        post(2, "grace", true),
        post(3, "ada", true),
        post(4, "grace", false),
    ];
    let mut pundit = Pundit::new(PostPolicy::new("ada"));

    let visible: Vec<&Post> = pundit.scope(&posts);
    let ids: Vec<i64> = visible.iter().map(|post| post.id).collect();
    assert_eq!(ids, vec![1, 2, 3]);
    assert_eq!(visible[0].owner, "ada");
    assert_eq!(visible[1].id, 2);
    assert_eq!(visible[2].id, 3);
    assert!(pundit.is_policy_scoped());
    assert!(!pundit.is_authorized());
    assert_eq!(pundit.verify_policy_scoped(), Ok(()));
    assert_eq!(pundit.verify_authorized(), Err(PolicyError::NotVerified));
}

#[test]
fn custom_scope_can_return_no_records() {
    let posts = [post(1, "grace", false), post(2, "grace", false)];
    let mut pundit = Pundit::new(PostPolicy::new("ada"));
    let visible: Vec<&Post> = pundit.scope(&posts);
    assert!(visible.is_empty());
    assert!(pundit.is_policy_scoped());
}

#[test]
fn scope_with_empty_slice_still_sets_flag() {
    let posts: [Post; 0] = [];
    let mut pundit = Pundit::new(AllPolicy);
    let visible: Vec<&Post> = pundit.scope(&posts);
    assert!(visible.is_empty());
    assert!(pundit.is_policy_scoped());
    assert_eq!(pundit.verify_policy_scoped(), Ok(()));
}

#[test]
fn verification_flags_are_independent_in_both_directions() {
    let mut pundit = Pundit::new(PostPolicy::new("ada"));
    let draft = post(1, "ada", false);

    pundit.scope(std::slice::from_ref(&draft));
    assert!(pundit.is_policy_scoped());
    assert!(!pundit.is_authorized());
    assert_eq!(pundit.verify_authorized(), Err(PolicyError::NotVerified));

    pundit.authorize("show", &draft).unwrap();
    assert!(pundit.is_authorized());
    assert!(pundit.is_policy_scoped());
    assert_eq!(pundit.verify_authorized(), Ok(()));
    assert_eq!(pundit.verify_policy_scoped(), Ok(()));
}

#[test]
fn policy_accessors_and_policy_mutation() {
    let mut pundit = Pundit::new(PostPolicy::new("ada"));
    let other_post = post(3, "grace", false);

    assert_eq!(pundit.policy().user, "ada");
    assert!(!pundit.can("edit", &other_post));

    pundit.policy_mut().user = "grace";
    assert_eq!(pundit.policy().user, "grace");
    assert!(pundit.can("edit", &other_post));

    // Mutating the policy does not verify anything.
    assert!(!pundit.is_authorized());
    assert!(!pundit.is_policy_scoped());

    let policy = pundit.into_policy();
    assert_eq!(policy.user, "grace");
    assert!(!policy.allow_empty_action);
}

#[test]
fn into_policy_discards_verification_state() {
    let mut pundit = Pundit::new(AllPolicy);
    let draft = post(1, "ada", false);
    pundit.authorize("show", &draft).unwrap();
    pundit.scope(std::slice::from_ref(&draft));
    assert!(pundit.is_authorized());
    assert!(pundit.is_policy_scoped());

    let policy = pundit.into_policy();
    let mut fresh = Pundit::new(policy);
    assert!(!fresh.is_authorized());
    assert!(!fresh.is_policy_scoped());
    fresh.authorize("show", &draft).unwrap();
    fresh.verify_authorized().unwrap();
}

#[test]
fn separate_pundit_values_have_separate_state() {
    let draft = post(1, "ada", false);
    let mut first = Pundit::new(PostPolicy::new("ada"));
    let mut second = Pundit::new(PostPolicy::new("ada"));

    first.authorize("edit", &draft).unwrap();
    assert!(first.is_authorized());
    assert!(!second.is_authorized());
    assert_eq!(second.verify_authorized(), Err(PolicyError::NotVerified));

    second.scope(std::slice::from_ref(&draft));
    assert!(second.is_policy_scoped());
    assert!(!first.is_policy_scoped());
    assert_eq!(first.verify_policy_scoped(), Err(PolicyError::NotScoped));
}

#[test]
fn empty_action_is_legal_and_passed_to_policy() {
    let draft = post(1, "ada", false);
    let mut denied = Pundit::new(PostPolicy::new("ada"));
    assert!(!denied.can("", &draft));
    assert_eq!(
        denied.authorize("", &draft),
        Err(PolicyError::NotAuthorized {
            action: String::new(),
            record: std::any::type_name::<Post>().to_owned(),
        })
    );

    let mut allowed = Pundit::new(PostPolicy {
        user: "ada",
        allow_empty_action: true,
    });
    assert!(allowed.can("", &draft));
    assert_eq!(allowed.authorize("", &draft), Ok(()));
    assert!(allowed.is_authorized());
}

#[test]
fn errors_display_and_implement_error() {
    let cases = [
        (
            PolicyError::NotAuthorized {
                action: "edit".to_owned(),
                record: "Post".to_owned(),
            },
            "not authorized for `edit` on Post",
        ),
        (PolicyError::NotVerified, "authorization was not verified"),
        (PolicyError::NotScoped, "policy scope was not verified"),
    ];

    for (error, expected) in cases {
        assert_eq!(error.to_string(), expected);
        let as_error: &dyn Error = &error;
        assert_eq!(as_error.to_string(), expected);
    }
}

#[test]
fn pundit_is_debug_when_policy_is_debug() {
    let pundit = Pundit::new(PostPolicy::new("ada"));
    let rendered = format!("{pundit:?}");
    assert!(rendered.contains("PostPolicy"));
    assert!(rendered.contains("authorized: false"));
    assert!(rendered.contains("policy_scoped: false"));
}

#[test]
fn default_scope_method_works_directly_on_a_slice() {
    let policy = AllPolicy;
    let posts = [post(10, "ada", false), post(20, "grace", true)];
    let scoped: Vec<&Post> = Policy::scope(&policy, &posts);
    assert_eq!(scoped.len(), 2);
    assert_eq!(scoped[0].id, 10);
    assert_eq!(scoped[1].id, 20);

    let empty: [Post; 0] = [];
    assert!(Policy::scope(&policy, &empty).is_empty());
}

#[test]
fn json_policy_convenience_wraps_json_records() {
    let mut pundit = Pundit::new(JsonPolicy::new(|action, record| {
        action == "read" && record["public"] == serde_json::json!(true)
    }));
    let public = serde_json::json!({"public": true, "title": "hello"});
    let private = serde_json::json!({"public": false, "title": "secret"});

    assert!(pundit.authorize("read", &public).is_ok());
    assert!(!pundit.can("read", &private));
    assert!(pundit.scope(&[private, public]).len() == 2);
    let inner = pundit.into_policy().into_inner();
    assert!(inner("read", &serde_json::json!({"public": true})));
}

#[test]
fn repeated_authorize_and_scope_calls_are_idempotent_for_flags() {
    let mut pundit = Pundit::new(PostPolicy::new("ada"));
    let draft = post(1, "ada", false);

    pundit.authorize("show", &draft).unwrap();
    pundit.authorize("edit", &draft).unwrap();
    assert!(pundit.is_authorized());
    assert_eq!(pundit.verify_authorized(), Ok(()));

    pundit.scope(std::slice::from_ref(&draft));
    pundit.scope(&[]);
    assert!(pundit.is_policy_scoped());
    assert_eq!(pundit.verify_policy_scoped(), Ok(()));
}

#[test]
fn json_policy_default_scope_order_and_error_type_name() {
    let records = [
        serde_json::json!({"public": false, "id": 1}),
        serde_json::json!({"public": true, "id": 2}),
    ];
    let mut pundit = Pundit::new(JsonPolicy::new(|action, record| {
        action == "read" && record["public"] == serde_json::json!(true)
    }));

    let scoped = pundit.scope(&records);
    assert_eq!(scoped.len(), 2);
    assert_eq!(scoped[0]["id"], serde_json::json!(1));
    assert_eq!(scoped[1]["id"], serde_json::json!(2));
    assert!(pundit.is_policy_scoped());
    assert!(!pundit.is_authorized());

    let error = pundit.authorize("write", &records[1]).unwrap_err();
    assert_eq!(
        error,
        PolicyError::NotAuthorized {
            action: "write".to_string(),
            record: std::any::type_name::<serde_json::Value>().to_string(),
        }
    );
    assert!(!pundit.is_authorized());
    assert!(pundit.is_policy_scoped());
}
