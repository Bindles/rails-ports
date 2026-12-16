use taggable::{TagCount, TagList, TagMatch, TagOptions, Taggings};

fn names(list: &[String]) -> Vec<&str> {
    list.iter().map(String::as_str).collect()
}

#[test]
fn parse_splits_trims_and_dedupes() {
    let list = TagList::parse("rust, rails , , rust, Wasm");
    assert_eq!(names(list.tags()), vec!["rust", "rails", "Wasm"]);
    assert_eq!(list.len(), 3);
    assert!(!list.is_empty());
    assert!(list.contains("WASM"));
    assert!(!list.contains("python"));
    assert_eq!(list.to_string(), "rust, rails, Wasm");
    assert_eq!(list.into_tags().len(), 3);
}

#[test]
fn options_control_delimiters_and_case() {
    let options = TagOptions::new().with_delimiters(&[';', '|']);
    let list = TagList::parse_with("rust; rails | wasm", &options);
    assert_eq!(names(list.tags()), vec!["rust", "rails", "wasm"]);

    let options = TagOptions::new().force_lowercase();
    let list = TagList::parse_with("Rust, RAILS", &options);
    assert_eq!(names(list.tags()), vec!["rust", "rails"]);
    assert!(list.contains("RUST"));

    let strict = TagOptions::new().strict_case();
    let mut list = TagList::parse_with("Rust, rust", &strict);
    assert_eq!(list.len(), 2);
    assert!(!list.contains_with("RUST", &strict));
    assert_eq!(list.add("rust", &strict), 0);
    assert_eq!(list.remove("Rust", &strict), 1);
    assert_eq!(names(list.tags()), vec!["rust"]);

    let loose = TagOptions::new();
    let mut list = TagList::parse("Rust, rust");
    assert_eq!(list.len(), 1);
    assert_eq!(list.add("RUST", &loose), 0);
}

#[test]
fn taggings_track_tags_by_context_and_counts() {
    let mut store = Taggings::default();
    store.set("post:1", "tags", "rust, rails, rust");
    store.set("post:2", "tags", "rust, wasm");
    store.set("post:3", "tags", "Rails");
    store.set("post:1", "skills", "rust, writing");
    assert_eq!(store.tags("post:1", "tags").len(), 2);
    assert_eq!(names(store.tags("post:1", "tags")), vec!["rust", "rails"]);
    assert_eq!(
        names(store.tags("post:1", "skills")),
        vec!["rust", "writing"]
    );
    assert!(store.tags("post:9", "tags").is_empty());

    let counts = store.counts("tags");
    let expected = vec![
        TagCount {
            name: "rails".to_string(),
            count: 2,
        },
        TagCount {
            name: "rust".to_string(),
            count: 2,
        },
        TagCount {
            name: "wasm".to_string(),
            count: 1,
        },
    ];
    assert_eq!(counts, expected);

    let most = store.most_used("tags", 2);
    assert_eq!(most.len(), 2);
    assert_eq!(most[0].name, "rails");
    assert_eq!(most[1].name, "rust");
    let least = store.least_used("tags", 1);
    assert_eq!(least.len(), 1);
    assert_eq!(least[0].name, "wasm");
    assert_eq!(least[0].count, 1);
}

#[test]
fn queries_match_any_all_and_exclude() {
    let mut store = Taggings::new(TagOptions::default());
    store.set("post:1", "tags", "rust, rails");
    store.set("post:2", "tags", "rust, wasm");
    store.set("post:3", "tags", "rails, wasm");
    let any = store.tagged_with("tags", &["rust", "wasm"], TagMatch::Any, false);
    assert_eq!(any, vec!["post:1", "post:2", "post:3"]);
    let all = store.tagged_with("tags", &["rust", "wasm"], TagMatch::All, false);
    assert_eq!(all, vec!["post:2"]);
    let excluded = store.tagged_with("tags", &["rust"], TagMatch::Any, true);
    assert_eq!(excluded, vec!["post:3"]);
    let empty_any = store.tagged_with("tags", &[], TagMatch::Any, false);
    assert!(empty_any.is_empty());
    let empty_all = store.tagged_with("tags", &[], TagMatch::All, false);
    assert!(empty_all.is_empty());
    let all_excluded = store.tagged_with("tags", &[], TagMatch::Any, true);
    assert_eq!(all_excluded, vec!["post:1", "post:2", "post:3"]);
    let other_context = store.tagged_with("skills", &["rust"], TagMatch::Any, false);
    assert!(other_context.is_empty());
}

#[test]
fn empty_add_does_not_create_an_entry() {
    let mut store = Taggings::default();
    assert_eq!(store.add("post:1", "tags", " , "), 0);
    assert!(store.tags("post:1", "tags").is_empty());
    assert!(store
        .tagged_with("tags", &[], TagMatch::Any, true)
        .is_empty());
    assert!(store.counts("tags").is_empty());
}

#[test]
fn options_control_storage_and_case_matching() {
    let options = TagOptions::new().with_delimiters(&[';']).force_lowercase();
    let list = TagList::parse_with("Rust; RUST; Web", &options);
    assert_eq!(list.tags(), &["rust", "web"]);
    assert!(list.contains("Rust"));
    let strict = TagOptions::new().strict_case();
    let list = TagList::parse_with("Rust, rust", &strict);
    assert_eq!(list.tags(), &["Rust", "rust"]);
    assert!(list.contains_with("Rust", &strict));
    assert!(!list.contains_with("RUST", &strict));
}

#[test]
fn add_remove_and_clear_entries() {
    let mut store = Taggings::default();
    assert_eq!(store.add("post:1", "tags", "rust, rails"), 2);
    assert_eq!(store.add("post:1", "tags", "rust, wasm"), 1);
    assert_eq!(
        names(store.tags("post:1", "tags")),
        vec!["rust", "rails", "wasm"]
    );
    assert_eq!(store.remove("post:1", "tags", "rails, missing"), 1);
    assert_eq!(names(store.tags("post:1", "tags")), vec!["rust", "wasm"]);
    assert_eq!(store.remove("post:9", "tags", "rust"), 0);
    store.set("post:1", "tags", "");
    assert!(store.tags("post:1", "tags").is_empty());
    assert_eq!(store.options(), &TagOptions::default());
    assert!(store.counts("tags").is_empty());
}
