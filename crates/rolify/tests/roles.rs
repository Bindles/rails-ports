use rolify::{Resource, RoleError, RoleStore};

fn article() -> Resource {
    Resource::new("Article", "42").unwrap()
}

fn project() -> Resource {
    Resource::new("Project", "7").unwrap()
}

#[test]
fn resource_validation_and_trimming() {
    let resource = Resource::new(" Article ", " 42 ").unwrap();
    assert_eq!(resource.class, "Article");
    assert_eq!(resource.id, "42");
    assert_eq!(Resource::new("", "1"), Err(RoleError::EmptyResource));
    assert_eq!(
        Resource::new("Article", "  "),
        Err(RoleError::EmptyResource)
    );
    assert!(matches!(
        Resource::new("a".repeat(201), "1"),
        Err(RoleError::InvalidResource(_))
    ));
}

#[test]
fn grants_are_normalized_and_idempotent() {
    let mut store = RoleStore::new();
    assert!(store.is_empty());
    assert_eq!(store.grant(" alice ", " Admin "), Ok(true));
    assert_eq!(store.grant("alice", "ADMIN"), Ok(false));
    assert_eq!(store.grant_on("alice", "Editor", &article()), Ok(true));
    assert_eq!(store.grant_on("alice", "editor", &article()), Ok(false));
    assert_eq!(store.len(), 2);
    assert!(!store.is_empty());
    assert_eq!(store.roles("alice"), vec!["admin"]);
    assert_eq!(store.scoped_roles("alice", &article()), vec!["editor"]);
    assert_eq!(store.all_roles("alice"), vec!["admin", "editor"]);
}

#[test]
fn invalid_inputs_return_errors() {
    let mut store = RoleStore::new();
    assert_eq!(store.grant("", "admin"), Err(RoleError::EmptySubject));
    assert_eq!(store.grant("alice", "  "), Err(RoleError::EmptyRole));
    assert_eq!(
        store.grant("alice", "bad role"),
        Err(RoleError::InvalidRole("bad role".into()))
    );
    assert_eq!(
        store.grant("alice", "bad!"),
        Err(RoleError::InvalidRole("bad!".into()))
    );
    assert_eq!(
        store.grant("alice", "ad/mim"),
        Err(RoleError::InvalidRole("ad/mim".into()))
    );
    assert!(matches!(
        store.grant(&"x".repeat(201), "admin"),
        Err(RoleError::InvalidSubject(_))
    ));
    assert!(matches!(
        store.grant("alice", &"a".repeat(101)),
        Err(RoleError::InvalidRole(_))
    ));
    assert!(RoleError::EmptyRole.to_string().contains("role"));
}

#[test]
fn role_names_allow_hyphen_and_underscore() {
    let mut store = RoleStore::new();
    store.grant("alice", "super_admin").unwrap();
    store.grant("alice", "content-editor").unwrap();
    assert!(store.has_role("alice", "SUPER_ADMIN"));
    assert!(store.has_role("alice", "Content-Editor"));
}

#[test]
fn global_and_scoped_roles_are_separate() {
    let mut store = RoleStore::new();
    store.grant_on("alice", "editor", &article()).unwrap();
    store.grant_on("alice", "editor", &project()).unwrap();
    assert!(store.has_role_on("alice", "editor", &article()));
    assert!(store.has_role_on("alice", "editor", &project()));
    assert!(!store.has_role("alice", "editor"));
    assert!(store.has_role_anywhere("alice", "editor"));
    assert!(!store.has_role_anywhere("alice", "admin"));
    assert!(!store.has_role_on("alice", "editor", &Resource::new("Article", "99").unwrap()));

    store.grant("alice", "editor").unwrap();
    assert!(store.has_role("alice", "editor"));
    assert_eq!(store.roles("alice"), vec!["editor"]);
    assert_eq!(
        store.resources_for("alice", "editor"),
        vec![article(), project()]
    );
}

#[test]
fn revokes_and_revoke_all_report_counts() {
    let mut store = RoleStore::new();
    store.grant("alice", "admin").unwrap();
    store.grant_on("alice", "editor", &article()).unwrap();
    store.grant("bob", "admin").unwrap();

    assert_eq!(store.revoke("alice", "admin"), Ok(true));
    assert_eq!(store.revoke("alice", "admin"), Ok(false));
    assert_eq!(store.revoke_on("alice", "editor", &article()), Ok(true));
    assert_eq!(store.revoke_on("alice", "editor", &article()), Ok(false));
    assert!(store.roles("alice").is_empty());

    store.grant_on("bob", "editor", &article()).unwrap();
    store.grant("carol", "viewer").unwrap();
    assert_eq!(store.revoke_all("bob"), Ok(2));
    assert_eq!(store.revoke_all("bob"), Ok(0));
    assert_eq!(store.revoke_all(""), Err(RoleError::EmptySubject));
    assert!(store.subjects_with_role("admin").is_empty());
    assert_eq!(store.subjects_with_role("viewer"), vec!["carol"]);
    store.clear();
    assert!(store.is_empty());
}

#[test]
fn subject_and_resource_queries_are_sorted_and_filtered() {
    let mut store = RoleStore::new();
    store.grant("carol", "admin").unwrap();
    store.grant("alice", "admin").unwrap();
    store.grant("bob", "admin").unwrap();
    store.revoke("bob", "admin").unwrap();
    store.grant_on("carol", "editor", &article()).unwrap();
    store.grant_on("alice", "editor", &article()).unwrap();
    store.grant_on("alice", "editor", &project()).unwrap();

    assert_eq!(store.subjects_with_role("ADMIN"), vec!["alice", "carol"]);
    assert_eq!(
        store.subjects_with_role_on("editor", &article()),
        vec!["alice", "carol"]
    );
    assert_eq!(
        store.resources_with_role("editor"),
        vec![article(), project()]
    );
    assert_eq!(
        store.resources_for("alice", "editor"),
        vec![article(), project()]
    );
    assert_eq!(store.resources_for("alice", "admin"), Vec::new());
    assert!(store.subjects_with_role("nope").is_empty());
    assert!(store.resources_for("nope", "editor").is_empty());
}

#[test]
fn invalid_lookup_arguments_return_empty_or_false() {
    let store = RoleStore::new();
    assert!(!store.has_role("", "admin"));
    assert!(!store.has_role("alice", "bad role"));
    assert!(!store.has_role_anywhere("alice", "bad role"));
    assert!(!store.has_role_on("alice", "admin", &article()));
    assert!(store.roles(" ").is_empty());
    assert!(store.scoped_roles("", &article()).is_empty());
    assert!(store.all_roles("").is_empty());
    assert!(store.subjects_with_role("bad role").is_empty());
    assert!(store.resources_with_role("bad role").is_empty());
}

#[test]
fn boundary_lengths_and_trimmed_queries() {
    let mut store = RoleStore::new();
    let subject = "s".repeat(200);
    let role = "r".repeat(100);
    let resource = Resource::new("c".repeat(200), "i".repeat(300)).unwrap();
    assert_eq!(store.grant(&subject, &role), Ok(true));
    assert_eq!(store.grant_on(" alice ", " Editor ", &resource), Ok(true));
    assert!(store.has_role(&format!(" {subject} "), &role.to_uppercase()));
    assert!(store.has_role_on(" alice ", "EDITOR", &resource));
    assert_eq!(store.scoped_roles(" alice ", &resource), vec!["editor"]);
    assert_eq!(store.all_roles(" alice "), vec!["editor"]);

    assert_eq!(
        store.grant(&"s".repeat(201), "x"),
        Err(RoleError::InvalidSubject("s".repeat(201)))
    );
    assert_eq!(
        store.grant("alice", &"r".repeat(101)),
        Err(RoleError::InvalidRole("r".repeat(101)))
    );
    assert!(matches!(
        Resource::new("c".repeat(201), "1"),
        Err(RoleError::InvalidResource(_))
    ));
    assert!(matches!(
        Resource::new("C", "i".repeat(301)),
        Err(RoleError::InvalidResource(_))
    ));
}

#[test]
fn all_roles_deduplicates_and_clear_allows_fresh_grants() {
    let mut store = RoleStore::new();
    let article = article();
    store.grant("alice", "editor").unwrap();
    store.grant_on("alice", "editor", &article).unwrap();
    assert_eq!(store.all_roles("alice"), vec!["editor"]);
    assert_eq!(
        store.resources_for("alice", "editor"),
        vec![article.clone()]
    );
    assert_eq!(store.revoke("alice", "editor"), Ok(true));
    assert!(store.has_role_on("alice", "editor", &article));
    assert_eq!(store.all_roles("alice"), vec!["editor"]);
    assert_eq!(store.len(), 1);
    store.clear();
    assert!(store.is_empty());
    assert_eq!(store.len(), 0);
    assert_eq!(store.grant("bob", "admin"), Ok(true));
}

#[test]
fn stores_with_different_insertion_order_are_equal() {
    let mut first = RoleStore::new();
    first.grant("alice", "admin").unwrap();
    first.grant_on("bob", "editor", &article()).unwrap();
    let mut second = RoleStore::new();
    second.grant_on("bob", "editor", &article()).unwrap();
    second.grant("alice", "admin").unwrap();
    assert_eq!(first, second);
}

#[test]
fn error_display_messages_are_stable() {
    let cases = [
        (RoleError::EmptySubject, "subject must not be empty"),
        (RoleError::InvalidSubject("x".into()), "invalid subject `x`"),
        (RoleError::EmptyRole, "role name must not be empty"),
        (RoleError::InvalidRole("x".into()), "invalid role name `x`"),
        (
            RoleError::EmptyResource,
            "resource class and id must not be empty",
        ),
        (
            RoleError::InvalidResource("x".into()),
            "invalid resource `x`",
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(error.to_string(), expected);
    }
}
