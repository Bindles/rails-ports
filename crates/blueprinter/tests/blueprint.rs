use std::sync::Arc;

use blueprinter::{Blueprint, BlueprintError, ViewConfig};
use serde_json::{json, Value};

#[derive(Clone, Debug)]
struct Comment {
    id: u64,
    body: String,
}

#[derive(Clone, Debug)]
struct Post {
    id: u64,
    title: String,
    comments: Vec<Comment>,
}

#[derive(Clone, Debug)]
struct Member {
    id: u64,
    name: String,
}

#[derive(Clone, Debug)]
struct Team {
    name: String,
    lead: Option<Member>,
}

#[derive(Clone, Debug)]
struct User {
    id: u64,
    name: String,
    email: String,
    age: u32,
    posts: Vec<Post>,
}

fn comment_blueprint() -> Blueprint<Comment> {
    Blueprint::<Comment>::new()
        .identifier("id", |comment| json!(comment.id))
        .field("body", |comment| json!(comment.body))
}

fn post_blueprint() -> Blueprint<Post> {
    Blueprint::<Post>::new()
        .identifier("id", |post| json!(post.id))
        .field("title", |post| json!(post.title))
        .has_many(
            "comments",
            |post| post.comments.clone(),
            comment_blueprint(),
        )
}

fn user_blueprint() -> Blueprint<User> {
    Blueprint::<User>::new()
        .identifier("id", |user| json!(user.id))
        .field("name", |user| json!(user.name))
        .field("email", |user| json!(user.email))
        .field("age", |user| json!(user.age))
        .has_many("posts", |user| user.posts.clone(), post_blueprint())
}

fn sample_user() -> User {
    User {
        id: 7,
        name: "Ada".into(),
        email: "ada@example.com".into(),
        age: 36,
        posts: vec![
            Post {
                id: 20,
                title: "First".into(),
                comments: vec![
                    Comment {
                        id: 301,
                        body: "Nice".into(),
                    },
                    Comment {
                        id: 302,
                        body: "More".into(),
                    },
                ],
            },
            Post {
                id: 10,
                title: "Second".into(),
                comments: vec![],
            },
        ],
    }
}

#[test]
fn base_render_has_identifier_fields_and_associations() {
    let rendered = user_blueprint().render(&sample_user());
    assert_eq!(
        rendered,
        json!({
            "id": 7,
            "name": "Ada",
            "email": "ada@example.com",
            "age": 36,
            "posts": [
                {
                    "id": 20,
                    "title": "First",
                    "comments": [
                        {"id": 301, "body": "Nice"},
                        {"id": 302, "body": "More"}
                    ]
                },
                {
                    "id": 10,
                    "title": "Second",
                    "comments": []
                }
            ]
        })
    );
}

#[test]
fn identifier_is_always_rendered_and_cannot_be_excluded() {
    let bp = user_blueprint()
        .view("no_id", |view| view.exclude(&["id"]))
        .view("only_email", |view| {
            view.include(&["email"]).exclude(&["id"])
        });

    let without_id = bp.render_view(&sample_user(), "no_id").unwrap();
    assert_eq!(without_id["id"], json!(7));
    assert_eq!(without_id["name"], json!("Ada"));

    let only_email = bp.render_view(&sample_user(), "only_email").unwrap();
    assert_eq!(only_email, json!({"id": 7, "email": "ada@example.com"}));
}

#[test]
fn view_include_only_keeps_identifier_and_listed_names() {
    let bp = user_blueprint()
        .view("summary", |view| view.include(&["name", "age"]))
        .view("with_posts", |view| view.include(&["posts"]))
        .view("identifier_only", |view| view.include(&["id"]));

    assert_eq!(
        bp.render_view(&sample_user(), "summary").unwrap(),
        json!({"id": 7, "name": "Ada", "age": 36})
    );

    let with_posts = bp.render_view(&sample_user(), "with_posts").unwrap();
    assert_eq!(
        with_posts,
        json!({
            "id": 7,
            "posts": [
                {"id": 20, "title": "First", "comments": [{"id": 301, "body": "Nice"}, {"id": 302, "body": "More"}]},
                {"id": 10, "title": "Second", "comments": []}
            ]
        })
    );

    assert_eq!(
        bp.render_view(&sample_user(), "identifier_only").unwrap(),
        json!({"id": 7})
    );
}

#[test]
fn view_exclude_removes_fields_and_associations() {
    let bp = user_blueprint()
        .view("internal", |view| view.exclude(&["email", "posts"]))
        .view("public", |view| view.exclude(&["email", "posts", "age"]));

    assert_eq!(
        bp.render_view(&sample_user(), "internal").unwrap(),
        json!({"id": 7, "name": "Ada", "age": 36})
    );
    assert_eq!(
        bp.render_view(&sample_user(), "public").unwrap(),
        json!({"id": 7, "name": "Ada"})
    );
}

#[test]
fn view_include_and_exclude_combine() {
    let bp = user_blueprint().view("combo", |view| {
        view.include(&["name", "email", "age", "posts"])
            .exclude(&["age", "posts"])
    });

    assert_eq!(
        bp.render_view(&sample_user(), "combo").unwrap(),
        json!({"id": 7, "name": "Ada", "email": "ada@example.com"})
    );
}

#[test]
fn multiple_include_and_exclude_calls_accumulate() {
    let bp = user_blueprint().view("accumulated", |view| {
        view.include(&["name"])
            .include(&["age", "email"])
            .exclude(&["email"])
            .exclude(&["age"])
    });

    assert_eq!(
        bp.render_view(&sample_user(), "accumulated").unwrap(),
        json!({"id": 7, "name": "Ada"})
    );
}

#[test]
fn view_config_accessors() {
    let config = ViewConfig::new()
        .include(&["name", "age"])
        .exclude(&["age"]);
    assert_eq!(config.includes(), &["name".to_string(), "age".to_string()]);
    assert_eq!(config.excludes(), &["age".to_string()]);
    assert_eq!(ViewConfig::default(), ViewConfig::new());
}

#[test]
fn identifier_name_is_valid_in_include_and_exclude() {
    let bp = user_blueprint()
        .view("with_id_include", |view| view.include(&["id", "name"]))
        .view("with_id_exclude", |view| {
            view.include(&["id", "name"]).exclude(&["id"])
        });

    assert_eq!(
        bp.render_view(&sample_user(), "with_id_include").unwrap(),
        json!({"id": 7, "name": "Ada"})
    );
    assert_eq!(
        bp.render_view(&sample_user(), "with_id_exclude").unwrap(),
        json!({"id": 7, "name": "Ada"})
    );
}

#[test]
fn unknown_view_errors_everywhere() {
    let bp = user_blueprint();
    let user = sample_user();

    assert_eq!(
        bp.render_view(&user, "missing"),
        Err(BlueprintError::UnknownView("missing".to_string()))
    );
    assert_eq!(
        bp.render_view_with_root(&user, "missing", "user"),
        Err(BlueprintError::UnknownView("missing".to_string()))
    );
    assert_eq!(
        bp.render_many_view(&[], "missing"),
        Err(BlueprintError::UnknownView("missing".to_string()))
    );
    assert_eq!(
        bp.render_many_view(&[user], "missing"),
        Err(BlueprintError::UnknownView("missing".to_string()))
    );
}

#[test]
fn unknown_field_errors_in_include_and_exclude() {
    let bp = user_blueprint()
        .view("bad_include", |view| view.include(&["name", "missing"]))
        .view("bad_exclude", |view| view.exclude(&["ghost"]));
    let user = sample_user();

    assert_eq!(
        bp.render_view(&user, "bad_include"),
        Err(BlueprintError::UnknownField("missing".to_string()))
    );
    assert_eq!(
        bp.render_view(&user, "bad_exclude"),
        Err(BlueprintError::UnknownField("ghost".to_string()))
    );
    assert_eq!(
        bp.render_view_with_root(&user, "bad_include", "user"),
        Err(BlueprintError::UnknownField("missing".to_string()))
    );
}

#[test]
fn unknown_fields_are_validated_on_empty_render_many_view() {
    let bp = user_blueprint()
        .view("bad_include", |view| view.include(&["nope"]))
        .view("bad_exclude", |view| view.exclude(&["also_nope"]));

    assert_eq!(
        bp.render_many_view(&[], "bad_include"),
        Err(BlueprintError::UnknownField("nope".to_string()))
    );
    assert_eq!(
        bp.render_many_view(&[], "bad_exclude"),
        Err(BlueprintError::UnknownField("also_nope".to_string()))
    );
}

#[test]
fn unknown_field_error_reports_first_unknown_in_order() {
    let bp = user_blueprint()
        .view("bad_both", |view| {
            view.include(&["name", "bad1"]).exclude(&["bad2"])
        })
        .view("bad_exclude_order", |view| {
            view.include(&["name"]).exclude(&["bad2", "bad3"])
        });

    assert_eq!(
        bp.render_view(&sample_user(), "bad_both"),
        Err(BlueprintError::UnknownField("bad1".to_string()))
    );
    assert_eq!(
        bp.render_view(&sample_user(), "bad_exclude_order"),
        Err(BlueprintError::UnknownField("bad2".to_string()))
    );
}

#[test]
fn associations_are_filtered_by_views() {
    let bp = user_blueprint()
        .view("no_posts", |view| view.exclude(&["posts"]))
        .view("only_posts", |view| view.include(&["posts"]));

    let no_posts = bp.render_view(&sample_user(), "no_posts").unwrap();
    assert!(no_posts.get("posts").is_none());
    assert_eq!(no_posts["name"], json!("Ada"));

    let only_posts = bp.render_view(&sample_user(), "only_posts").unwrap();
    assert_eq!(only_posts.as_object().unwrap().len(), 2);
    assert!(only_posts.get("posts").is_some());
    assert!(only_posts.get("name").is_none());
}

#[test]
fn has_one_renders_object_or_null() {
    let member_bp = Blueprint::<Member>::new()
        .identifier("id", |member| json!(member.id))
        .field("name", |member| json!(member.name));
    let team_bp = Blueprint::<Team>::new()
        .field("name", |team| json!(team.name))
        .has_one("lead", |team| team.lead.clone(), member_bp);

    let with_lead = Team {
        name: "Core".into(),
        lead: Some(Member {
            id: 1,
            name: "Grace".into(),
        }),
    };
    let without_lead = Team {
        name: "Core".into(),
        lead: None,
    };

    assert_eq!(
        team_bp.render(&with_lead),
        json!({"name": "Core", "lead": {"id": 1, "name": "Grace"}})
    );
    assert_eq!(
        team_bp.render(&without_lead),
        json!({"name": "Core", "lead": null})
    );
    assert_eq!(
        team_bp.render_with_root(&without_lead, "team"),
        json!({"team": {"name": "Core", "lead": null}})
    );
}

#[test]
fn has_many_preserves_order_and_renders_empty_array() {
    let member_bp = Blueprint::<Member>::new().field("name", |member| json!(member.name));
    let team_bp = Blueprint::<Team>::new()
        .field("name", |team| json!(team.name))
        .has_many("members", |_| Vec::<Member>::new(), member_bp);

    let empty = team_bp.render(&Team {
        name: "Empty".into(),
        lead: None,
    });
    assert_eq!(empty, json!({"name": "Empty", "members": []}));

    let user_bp = Blueprint::<User>::new()
        .identifier("id", |user| json!(user.id))
        .has_many("posts", |user| user.posts.clone(), post_blueprint());

    let rendered = user_bp.render(&sample_user());
    let posts = rendered["posts"].as_array().unwrap();
    assert_eq!(posts.len(), 2);
    assert_eq!(posts[0]["id"], json!(20));
    assert_eq!(posts[0]["title"], json!("First"));
    assert_eq!(posts[1]["id"], json!(10));
    assert_eq!(posts[1]["title"], json!("Second"));
}

#[test]
fn nested_blueprints_render_children_with_base_view() {
    let bp = post_blueprint().view("summary", |view| view.exclude(&["comments"]));

    // Parent view filtering does not propagate into children: "summary" has no
    // influence on the parent blueprint's base render, and child comments
    // always use the child's base view.
    let rendered = bp.render(&sample_user().posts[0]);
    assert_eq!(
        rendered,
        json!({
            "id": 20,
            "title": "First",
            "comments": [
                {"id": 301, "body": "Nice"},
                {"id": 302, "body": "More"}
            ]
        })
    );

    let custom_comment_bp = Blueprint::<Comment>::new();
    let post_with_custom = Blueprint::<Post>::new()
        .identifier("id", |post| json!(post.id))
        .has_many("comments", |post| post.comments.clone(), custom_comment_bp);
    assert_eq!(
        post_with_custom.render(&sample_user().posts[0]),
        json!({"id": 20, "comments": [{}, {}]})
    );
}

#[test]
fn roots_wrap_single_and_many() {
    let bp = user_blueprint().view("summary", |view| view.include(&["name"]));
    let user = sample_user();

    assert_eq!(
        bp.render_with_root(&user, "user"),
        json!({"user": {
            "id": 7, "name": "Ada", "email": "ada@example.com", "age": 36,
            "posts": [
                {"id": 20, "title": "First", "comments": [{"id": 301, "body": "Nice"}, {"id": 302, "body": "More"}]},
                {"id": 10, "title": "Second", "comments": []}
            ]
        }})
    );
    assert_eq!(
        bp.render_view_with_root(&user, "summary", "user"),
        Ok(json!({"user": {"id": 7, "name": "Ada"}}))
    );
    assert_eq!(
        bp.render_many_with_root(&[user.clone(), user.clone()], "users"),
        json!({"users": [
            {
                "id": 7, "name": "Ada", "email": "ada@example.com", "age": 36,
                "posts": [
                    {"id": 20, "title": "First", "comments": [{"id": 301, "body": "Nice"}, {"id": 302, "body": "More"}]},
                    {"id": 10, "title": "Second", "comments": []}
                ]
            },
            {
                "id": 7, "name": "Ada", "email": "ada@example.com", "age": 36,
                "posts": [
                    {"id": 20, "title": "First", "comments": [{"id": 301, "body": "Nice"}, {"id": 302, "body": "More"}]},
                    {"id": 10, "title": "Second", "comments": []}
                ]
            }
        ]})
    );
    assert_eq!(bp.render_many_with_root(&[], "users"), json!({"users": []}));
    assert_eq!(
        bp.render_view_with_root(&user, "nope", "user"),
        Err(BlueprintError::UnknownView("nope".to_string()))
    );
}

#[test]
fn render_many_and_render_many_view() {
    let bp = user_blueprint().view("summary", |view| view.include(&["name"]));
    let first = sample_user();
    let mut second = sample_user();
    second.id = 8;
    second.name = "Grace".into();
    second.posts.clear();

    let many = bp.render_many(&[first.clone(), second.clone()]);
    assert_eq!(many.len(), 2);
    assert_eq!(many[0]["id"], json!(7));
    assert_eq!(many[1]["id"], json!(8));
    assert_eq!(many[1]["posts"], json!([]));

    let view_many = bp.render_many_view(&[first, second], "summary").unwrap();
    assert_eq!(
        view_many,
        vec![
            json!({"id": 7, "name": "Ada"}),
            json!({"id": 8, "name": "Grace"})
        ]
    );
    assert_eq!(bp.render_many_view(&[], "summary"), Ok(vec![]));
}

#[test]
fn duplicate_fields_last_declaration_wins() {
    let bp = Blueprint::<User>::new()
        .identifier("id", |user| json!(user.id))
        .field("name", |_| json!("first"))
        .field("name", |user| json!(user.name))
        .field("email", |_| json!("old@example.com"))
        .field("email", |user| json!(user.email))
        .field("age", |user| json!(user.age))
        .field("age", |user| json!(user.age + 1));

    let rendered = bp.render(&sample_user());
    assert_eq!(rendered["name"], json!("Ada"));
    assert_eq!(rendered["email"], json!("ada@example.com"));
    assert_eq!(rendered["age"], json!(37));
    assert_eq!(rendered.as_object().unwrap().len(), 4);
    assert_eq!(
        rendered,
        json!({"id": 7, "name": "Ada", "email": "ada@example.com", "age": 37})
    );
}

#[test]
fn duplicate_identifier_last_declaration_wins() {
    let bp = Blueprint::<User>::new()
        .identifier("old_id", |user| json!(user.id))
        .identifier("id", |user| json!(user.id))
        .field("name", |user| json!(user.name));

    assert_eq!(bp.render(&sample_user()), json!({"id": 7, "name": "Ada"}));
}

#[test]
fn duplicate_association_replaces_earlier_entry() {
    let bp = Blueprint::<User>::new()
        .identifier("id", |user| json!(user.id))
        .has_many("posts", |user| user.posts.clone(), post_blueprint())
        .field("posts", |_| json!("replaced"));

    assert_eq!(
        bp.render(&sample_user()),
        json!({"id": 7, "posts": "replaced"})
    );
}

#[test]
fn duplicate_view_last_declaration_wins() {
    let bp = user_blueprint()
        .view("pick", |view| view.include(&["name"]))
        .view("pick", |view| view.include(&["email"]));

    assert_eq!(
        bp.render_view(&sample_user(), "pick").unwrap(),
        json!({"id": 7, "email": "ada@example.com"})
    );
}

#[test]
fn blueprint_without_identifier_works() {
    let bp = Blueprint::<Member>::new()
        .field("name", |member| json!(member.name))
        .view("only_name", |view| view.include(&["name"]))
        .view("bad", |view| view.include(&["id"]));
    let member = Member {
        id: 1,
        name: "Grace".into(),
    };

    assert_eq!(bp.render(&member), json!({"name": "Grace"}));
    assert_eq!(
        bp.render_view(&member, "only_name").unwrap(),
        json!({"name": "Grace"})
    );
    assert_eq!(
        bp.render_view(&member, "bad"),
        Err(BlueprintError::UnknownField("id".to_string()))
    );
}

#[test]
fn default_matches_new() {
    let from_default = Blueprint::<Member>::default().field("name", |member| json!(member.name));
    let from_new = Blueprint::<Member>::new().field("name", |member| json!(member.name));
    let member = Member {
        id: 2,
        name: "Lin".into(),
    };

    assert_eq!(from_default.render(&member), from_new.render(&member));
    assert_eq!(from_default.render(&member), json!({"name": "Lin"}));
}

#[test]
fn clone_and_reuse_blueprints() {
    let base = Blueprint::<User>::new()
        .identifier("id", |user| json!(user.id))
        .field("name", |user| json!(user.name));
    let extended = base.clone().field("email", |user| json!(user.email));
    let user = sample_user();

    assert_eq!(base.render(&user), json!({"id": 7, "name": "Ada"}));
    assert_eq!(
        extended.render(&user),
        json!({"id": 7, "name": "Ada", "email": "ada@example.com"})
    );

    // A shared child blueprint (Arc'd closures) is reused by two parents.
    let post_bp = post_blueprint();
    let author_bp = Blueprint::<Member>::new()
        .identifier("id", |member| json!(member.id))
        .has_many("posts", |_| vec![sample_user().posts[1].clone()], post_bp);
    let member = Member {
        id: 9,
        name: "Hopper".into(),
    };
    let rendered = author_bp.render(&member);
    assert_eq!(rendered["posts"][0]["title"], json!("Second"));
    assert_eq!(rendered["posts"][0]["id"], json!(10));
}

#[test]
fn fields_can_return_any_json_value() {
    let bp = Blueprint::<Member>::new()
        .field("null", |_| Value::Null)
        .field("number", |member| json!(member.id as f64 / 2.0))
        .field("bool", |_| json!(true))
        .field("array", |member| json!([member.name, "x"]))
        .field("object", |member| json!({"nested": {"id": member.id}}));

    let rendered = bp.render(&Member {
        id: 5,
        name: "Ada".into(),
    });
    assert_eq!(
        rendered,
        json!({
            "null": null,
            "number": 2.5,
            "bool": true,
            "array": ["Ada", "x"],
            "object": {"nested": {"id": 5}}
        })
    );
}

#[test]
fn closures_can_capture_state() {
    let prefix = Arc::new(String::from("user:"));
    let captured = Arc::clone(&prefix);
    let bp = Blueprint::<Member>::new()
        .identifier("id", |member| json!(member.id))
        .field("label", move |member| {
            let label = format!("{}{}", captured, member.name);
            json!(label)
        });

    let rendered = bp.render(&Member {
        id: 3,
        name: "Ada".into(),
    });
    assert_eq!(rendered, json!({"id": 3, "label": "user:Ada"}));
    assert_eq!(prefix.as_str(), "user:");
}

#[test]
fn error_display_and_std_error() {
    let view_error = BlueprintError::UnknownView("public".into());
    let field_error = BlueprintError::UnknownField("missing".into());

    assert_eq!(view_error.to_string(), "unknown view: public");
    assert_eq!(field_error.to_string(), "unknown field: missing");
    let _: &dyn std::error::Error = &view_error;
    let _: &dyn std::error::Error = &field_error;
    assert_ne!(view_error, field_error);
    assert_eq!(
        view_error.clone(),
        BlueprintError::UnknownView("public".into())
    );
}

#[test]
fn field_named_like_identifier_is_overwritten_by_identifier() {
    let bp = Blueprint::<User>::new()
        .identifier("id", |user| json!(user.id))
        .field("id", |_| json!("not the identifier"));

    assert_eq!(bp.render(&sample_user()), json!({"id": 7}));
}

#[test]
fn empty_blueprint_and_empty_view_include() {
    let empty = Blueprint::<User>::new();
    assert_eq!(empty.render(&sample_user()), json!({}));
    assert_eq!(empty.render_many(&[]), Vec::<Value>::new());
    assert_eq!(
        empty.render_many_with_root(&[], "users"),
        json!({"users": []})
    );

    // A view with no include and no exclude keeps every declared field.
    let bp = Blueprint::<User>::new()
        .identifier("id", |user| json!(user.id))
        .field("name", |user| json!(user.name))
        .view("all", |view| view);
    assert_eq!(
        bp.render_view(&sample_user(), "all").unwrap(),
        json!({"id": 7, "name": "Ada"})
    );
}
