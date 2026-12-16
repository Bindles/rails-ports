use pagy::{Overflow, Pagy, PagyError, PagyMeta, SeriesItem};

fn pages(items: &[SeriesItem]) -> Vec<String> {
    items
        .iter()
        .map(|item| match item {
            SeriesItem::Page(n) => n.to_string(),
            SeriesItem::Gap => "gap".to_string(),
        })
        .collect()
}

#[test]
fn basic_math() {
    let p = Pagy::new(100, 3, 20).unwrap();
    assert_eq!(p.count(), 100);
    assert_eq!(p.page(), 3);
    assert_eq!(p.per(), 20);
    assert_eq!(p.last(), 5);
    assert_eq!(p.offset(), 40);
    assert_eq!(p.from(), 41);
    assert_eq!(p.to(), 60);
    assert_eq!(p.prev_page(), Some(2));
    assert_eq!(p.next_page(), Some(4));
    assert!(!p.empty());
}

#[test]
fn first_page() {
    let p = Pagy::new(100, 1, 20).unwrap();
    assert_eq!(p.offset(), 0);
    assert_eq!(p.from(), 1);
    assert_eq!(p.to(), 20);
    assert_eq!(p.prev_page(), None);
    assert_eq!(p.next_page(), Some(2));
}

#[test]
fn last_page_is_partial() {
    let p = Pagy::new(101, 6, 20).unwrap();
    assert_eq!(p.last(), 6);
    assert_eq!(p.offset(), 100);
    assert_eq!(p.from(), 101);
    assert_eq!(p.to(), 101);
    assert_eq!(p.prev_page(), Some(5));
    assert_eq!(p.next_page(), None);
}

#[test]
fn exact_multiple_has_no_extra_page() {
    assert_eq!(Pagy::new(40, 1, 20).unwrap().last(), 2);
    assert_eq!(Pagy::new(41, 1, 20).unwrap().last(), 3);
    assert_eq!(Pagy::new(20, 1, 20).unwrap().last(), 1);
}

#[test]
fn single_record_and_single_page() {
    let p = Pagy::new(1, 1, 20).unwrap();
    assert_eq!(p.last(), 1);
    assert_eq!(p.from(), 1);
    assert_eq!(p.to(), 1);
    assert_eq!(p.prev_page(), None);
    assert_eq!(p.next_page(), None);
    assert_eq!(p.series(), vec![SeriesItem::Page(1)]);
    assert!(p.link_header("/posts").is_none());
}

#[test]
fn zero_count() {
    let p = Pagy::new(0, 1, 20).unwrap();
    assert_eq!(p.count(), 0);
    assert_eq!(p.last(), 1);
    assert_eq!(p.offset(), 0);
    assert_eq!(p.from(), 0);
    assert_eq!(p.to(), 0);
    assert_eq!(p.prev_page(), None);
    assert_eq!(p.next_page(), None);
    assert!(p.empty());
    assert_eq!(p.series(), vec![SeriesItem::Page(1)]);
    assert!(p.link_header("/posts").is_none());
    let meta = p.metadata();
    assert_eq!(meta.from, 0);
    assert_eq!(meta.to, 0);
    assert_eq!(meta.prev, None);
    assert_eq!(meta.next, None);
}

#[test]
fn zero_count_page_two_errors_in_strict_mode() {
    assert_eq!(
        Pagy::new(0, 2, 20).unwrap_err(),
        PagyError::PageOutOfRange { page: 2, last: 1 }
    );
}

#[test]
fn page_zero_is_treated_as_one() {
    let p = Pagy::new(50, 0, 10).unwrap();
    assert_eq!(p.page(), 1);
    assert_eq!(p.offset(), 0);
    assert_eq!(p.from(), 1);
    assert_eq!(p.next_page(), Some(2));
}

#[test]
fn per_zero_is_an_error() {
    assert_eq!(Pagy::new(10, 1, 0).unwrap_err(), PagyError::PerZero);
    assert_eq!(
        Pagy::with_overflow(0, 1, 0, Overflow::LastPage).unwrap_err(),
        PagyError::PerZero
    );
}

#[test]
fn out_of_range_strict_error() {
    let err = Pagy::new(100, 7, 20).unwrap_err();
    assert_eq!(err, PagyError::PageOutOfRange { page: 7, last: 5 });
    assert_eq!(err.to_string(), "page 7 is out of range (last page is 5)");
    assert_eq!(
        PagyError::PerZero.to_string(),
        "per must be greater than zero"
    );
}

#[test]
fn overflow_last_page_clamps() {
    let p = Pagy::with_overflow(100, 7, 20, Overflow::LastPage).unwrap();
    assert_eq!(p.page(), 5);
    assert_eq!(p.last(), 5);
    assert_eq!(p.from(), 81);
    assert_eq!(p.to(), 100);
    assert_eq!(p.next_page(), None);
    assert_eq!(p.prev_page(), Some(4));
    assert_eq!(p.count(), 100);
    assert!(!p.empty());
}

#[test]
fn overflow_empty_page_returns_empty_result() {
    let p = Pagy::with_overflow(100, 7, 20, Overflow::EmptyPage).unwrap();
    assert_eq!(p.count(), 0);
    assert_eq!(p.page(), 1);
    assert_eq!(p.per(), 20);
    assert_eq!(p.last(), 1);
    assert!(p.empty());
    assert_eq!(p.from(), 0);
    assert_eq!(p.to(), 0);
    assert_eq!(p.series(), vec![SeriesItem::Page(1)]);
}

#[test]
fn overflow_with_zero_count_and_out_of_range_page() {
    let last = Pagy::with_overflow(0, 5, 10, Overflow::LastPage).unwrap();
    assert_eq!(last.page(), 1);
    assert_eq!(last.count(), 0);
    assert!(last.empty());

    let empty = Pagy::with_overflow(0, 5, 10, Overflow::EmptyPage).unwrap();
    assert_eq!(empty.page(), 1);
    assert_eq!(empty.count(), 0);
    assert_eq!(empty.per(), 10);
    assert!(empty.empty());

    assert_eq!(
        Pagy::with_overflow(0, 5, 10, Overflow::Error).unwrap_err(),
        PagyError::PageOutOfRange { page: 5, last: 1 }
    );
}

#[test]
fn overflow_default_is_error() {
    assert_eq!(Overflow::default(), Overflow::Error);
    assert_eq!(
        Pagy::with_overflow(10, 2, 10, Overflow::default()).unwrap_err(),
        PagyError::PageOutOfRange { page: 2, last: 1 }
    );
}

#[test]
fn series_examples_from_contract() {
    let p = Pagy::new(100, 5, 10).unwrap(); // last 10, page 5
    assert_eq!(p.last(), 10);
    assert_eq!(
        pages(&p.series()),
        vec!["1", "gap", "3", "4", "5", "6", "7", "gap", "10"]
    );

    let first = Pagy::new(100, 1, 10).unwrap();
    assert_eq!(pages(&first.series()), vec!["1", "2", "3", "gap", "10"]);

    let near_end = Pagy::new(50, 4, 10).unwrap(); // last 5, page 4
    assert_eq!(pages(&near_end.series()), vec!["1", "2", "3", "4", "5"]);

    let single = Pagy::new(5, 1, 10).unwrap();
    assert_eq!(single.series(), vec![SeriesItem::Page(1)]);
}

#[test]
fn series_last_page_and_second_page() {
    let last_page = Pagy::new(100, 10, 10).unwrap();
    assert_eq!(pages(&last_page.series()), vec!["1", "gap", "8", "9", "10"]);

    let second = Pagy::new(100, 2, 10).unwrap();
    assert_eq!(
        pages(&second.series()),
        vec!["1", "2", "3", "4", "gap", "10"]
    );

    let third = Pagy::new(100, 3, 10).unwrap();
    assert_eq!(
        pages(&third.series()),
        vec!["1", "2", "3", "4", "5", "gap", "10"]
    );
}

#[test]
fn series_has_no_gap_when_continuous() {
    let p = Pagy::new(70, 4, 10).unwrap(); // last 7, page 4: window 2..=6 plus 1 and 7
    assert_eq!(pages(&p.series()), vec!["1", "2", "3", "4", "5", "6", "7"]);
}

#[test]
fn series_never_emits_double_gap() {
    let p = Pagy::new(1000, 50, 10).unwrap();
    let series = p.series();
    for pair in series.windows(2) {
        assert!(
            !matches!(pair, [SeriesItem::Gap, SeriesItem::Gap]),
            "double gap in {series:?}"
        );
    }
    assert_eq!(series.first(), Some(&SeriesItem::Page(1)));
    assert_eq!(series.last(), Some(&SeriesItem::Page(100)));
}

#[test]
fn metadata_fields() {
    let p = Pagy::new(95, 3, 10).unwrap();
    assert_eq!(
        p.metadata(),
        PagyMeta {
            count: 95,
            page: 3,
            per: 10,
            last: 10,
            offset: 20,
            from: 21,
            to: 30,
            prev: Some(2),
            next: Some(4),
        }
    );
}

#[test]
fn metadata_json_shape() {
    let p = Pagy::new(95, 10, 10).unwrap();
    let value = serde_json::to_value(p.metadata()).unwrap();
    assert_eq!(
        value,
        serde_json::json!({
            "count": 95,
            "page": 10,
            "per": 10,
            "last": 10,
            "offset": 90,
            "from": 91,
            "to": 95,
            "prev": 9,
            "next": null
        })
    );
    let round: PagyMeta = serde_json::from_value(value).unwrap();
    assert_eq!(round, p.metadata());
}

#[test]
fn link_header_for_middle_page() {
    let p = Pagy::new(100, 3, 20).unwrap();
    assert_eq!(
        p.link_header("/posts").unwrap(),
        "</posts?page=1>; rel=\"first\", </posts?page=2>; rel=\"prev\", </posts?page=4>; rel=\"next\", </posts?page=5>; rel=\"last\""
    );
}

#[test]
fn link_header_first_page_has_no_prev() {
    let p = Pagy::new(100, 1, 20).unwrap();
    assert_eq!(
        p.link_header("https://example.com/posts").unwrap(),
        "<https://example.com/posts?page=1>; rel=\"first\", <https://example.com/posts?page=2>; rel=\"next\", <https://example.com/posts?page=5>; rel=\"last\""
    );
}

#[test]
fn link_header_last_page_has_no_next() {
    let p = Pagy::new(100, 5, 20).unwrap();
    assert_eq!(
        p.link_header("/posts").unwrap(),
        "</posts?page=1>; rel=\"first\", </posts?page=4>; rel=\"prev\", </posts?page=5>; rel=\"last\""
    );
}

#[test]
fn link_header_preserves_query_params() {
    let p = Pagy::new(60, 2, 20).unwrap();
    assert_eq!(
        p.link_header("/posts?q=rust&tag=web").unwrap(),
        "</posts?q=rust&tag=web&page=1>; rel=\"first\", </posts?q=rust&tag=web&page=1>; rel=\"prev\", </posts?q=rust&tag=web&page=3>; rel=\"next\", </posts?q=rust&tag=web&page=3>; rel=\"last\""
    );
}

#[test]
fn link_header_replaces_existing_page_param_in_place() {
    let p = Pagy::new(60, 2, 20).unwrap();
    assert_eq!(
        p.link_header("/posts?page=9&q=rust").unwrap(),
        "</posts?page=1&q=rust>; rel=\"first\", </posts?page=1&q=rust>; rel=\"prev\", </posts?page=3&q=rust>; rel=\"next\", </posts?page=3&q=rust>; rel=\"last\""
    );
}

#[test]
fn link_header_replaces_and_drops_duplicate_page_params() {
    let p = Pagy::new(60, 2, 20).unwrap();
    assert_eq!(
        p.link_header("/posts?page=9&q=rust&page=4").unwrap(),
        "</posts?page=1&q=rust>; rel=\"first\", </posts?page=1&q=rust>; rel=\"prev\", </posts?page=3&q=rust>; rel=\"next\", </posts?page=3&q=rust>; rel=\"last\""
    );
}

#[test]
fn link_header_strips_fragment() {
    let p = Pagy::new(60, 2, 20).unwrap();
    assert_eq!(
        p.link_header("/posts?q=rust#comments").unwrap(),
        "</posts?q=rust&page=1>; rel=\"first\", </posts?q=rust&page=1>; rel=\"prev\", </posts?q=rust&page=3>; rel=\"next\", </posts?q=rust&page=3>; rel=\"last\""
    );
    assert_eq!(
        p.link_header("/posts#comments").unwrap(),
        "</posts?page=1>; rel=\"first\", </posts?page=1>; rel=\"prev\", </posts?page=3>; rel=\"next\", </posts?page=3>; rel=\"last\""
    );
}

#[test]
fn link_header_encodes_existing_query_values() {
    let p = Pagy::new(60, 2, 20).unwrap();
    let header = p.link_header("/posts?q=hello%20world&x=1").unwrap();
    assert!(header.starts_with("</posts?q=hello+world&x=1&page=1>; rel=\"first\""));
}

#[test]
fn link_header_none_for_single_page_or_empty() {
    assert!(Pagy::new(20, 1, 20).unwrap().link_header("/p").is_none());
    assert!(Pagy::new(0, 1, 20).unwrap().link_header("/p").is_none());
    assert!(Pagy::with_overflow(100, 9, 20, Overflow::EmptyPage)
        .unwrap()
        .link_header("/p")
        .is_none());
}

#[test]
fn huge_counts_do_not_overflow() {
    let p = Pagy::new(u64::MAX, u32::MAX, 1).unwrap();
    assert_eq!(p.last(), u32::MAX);
    assert_eq!(p.offset(), (u32::MAX - 1) as u64);
    assert_eq!(p.from(), (u32::MAX - 1) as u64 + 1);
    assert_eq!(p.to(), u32::MAX as u64);
    assert_eq!(p.next_page(), None);
    let series = p.series();
    assert_eq!(series.last(), Some(&SeriesItem::Page(u32::MAX)));
    assert!(series.starts_with(&[SeriesItem::Page(1), SeriesItem::Gap]));

    let q = Pagy::new(u64::MAX, 1, u32::MAX).unwrap();
    // ceil((2^64 - 1) / (2^32 - 1)) = 2^32 + 2 ... capped at u32::MAX
    assert_eq!(q.last(), u32::MAX);
    assert_eq!(q.to(), u32::MAX as u64);
}

#[test]
fn per_larger_than_count() {
    let p = Pagy::new(3, 1, 50).unwrap();
    assert_eq!(p.last(), 1);
    assert_eq!(p.from(), 1);
    assert_eq!(p.to(), 3);
    assert_eq!(p.next_page(), None);
    assert!(p.link_header("/x").is_none());
}

#[test]
fn empty_overflow_metadata_and_link_header_are_empty() {
    let p = Pagy::with_overflow(100, 99, 10, Overflow::EmptyPage).unwrap();
    let meta = p.metadata();
    assert_eq!(meta.count, 0);
    assert_eq!(meta.page, 1);
    assert_eq!(meta.per, 10);
    assert_eq!(meta.last, 1);
    assert_eq!(meta.offset, 0);
    assert_eq!((meta.from, meta.to), (0, 0));
    assert_eq!((meta.prev, meta.next), (None, None));
    assert!(p.link_header("/posts").is_none());
}

#[test]
fn link_header_handles_empty_query_and_fragment_only_base() {
    let p = Pagy::new(20, 1, 10).unwrap();
    assert_eq!(
        p.link_header("/items?#section").unwrap(),
        "</items?page=1>; rel=\"first\", </items?page=2>; rel=\"next\", </items?page=2>; rel=\"last\""
    );
    let p2 = Pagy::new(30, 2, 10).unwrap();
    assert_eq!(
        p2.link_header("/items?q=rust&").unwrap(),
        "</items?q=rust&page=1>; rel=\"first\", </items?q=rust&page=1>; rel=\"prev\", </items?q=rust&page=3>; rel=\"next\", </items?q=rust&page=3>; rel=\"last\""
    );
}
