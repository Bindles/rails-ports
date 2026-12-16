use dry_monads::{collect_results, try_fn, DryResult, Maybe};

#[test]
fn maybe_chains_and_falls_back() {
    let some = Maybe::some(3);
    assert!(some.is_some());
    assert!(!some.is_none());
    assert_eq!(some.map(|value| value * 2), Maybe::Some(6));
    let chained = Maybe::some(3).and_then(|value| {
        if value > 2 {
            Maybe::some(value + 1)
        } else {
            Maybe::none()
        }
    });
    assert_eq!(chained, Maybe::Some(4));
    let none: Maybe<i32> = Maybe::none();
    assert!(none.is_none());
    assert_eq!(none.map(|value| value * 2), Maybe::None);
    assert_eq!(none.and_then(Maybe::some), Maybe::None);
    assert_eq!(none.or_else(|| Maybe::some(9)), Maybe::Some(9));
    assert_eq!(Maybe::some(1).or_else(|| Maybe::some(9)), Maybe::Some(1));
    assert_eq!(none.unwrap_or(7), 7);
    assert_eq!(none.unwrap_or_else(|| 8), 8);
    assert_eq!(Maybe::some(5).unwrap_or(7), 5);
    assert_eq!(
        Maybe::<i32>::none().ok_or("missing"),
        DryResult::Err("missing")
    );
    assert_eq!(Maybe::some(5).ok_or("missing"), DryResult::Ok(5));
}

#[test]
fn result_chains_maps_errors_and_short_circuits() {
    let ok: DryResult<i32, &str> = DryResult::ok(21);
    assert!(ok.is_ok());
    assert!(!ok.is_err());
    assert_eq!(ok.map(|value| value * 2), DryResult::ok(42));
    assert_eq!(
        DryResult::<i32, &str>::ok(2).and_then(|value| DryResult::ok(value + 1)),
        DryResult::ok(3)
    );
    let err: DryResult<i32, &str> = DryResult::err("bad");
    assert!(err.is_err());
    assert_eq!(err.map(|value| value * 2), DryResult::err("bad"));
    assert_eq!(
        err.and_then(|value| DryResult::ok(value + 1)),
        DryResult::err("bad")
    );
    assert_eq!(err.map_err(|message| message.len()), DryResult::err(3));
    assert_eq!(
        err.or_else(|_| DryResult::<i32, String>::ok(7)),
        DryResult::ok(7)
    );
    assert_eq!(err.unwrap_or(9), 9);
    assert_eq!(err.unwrap_or_else(|message| message.len() as i32), 3);
}

#[test]
fn collects_results_and_lifts_std_results() {
    let all_ok = vec![
        DryResult::<i32, &str>::ok(1),
        DryResult::ok(2),
        DryResult::ok(3),
    ];
    assert_eq!(collect_results(all_ok), DryResult::ok(vec![1, 2, 3]));
    let with_err = vec![
        DryResult::<i32, &str>::ok(1),
        DryResult::err("stop"),
        DryResult::err("later"),
    ];
    assert_eq!(collect_results(with_err), DryResult::err("stop"));
    assert_eq!(try_fn(|| Ok::<i32, &str>(4)), DryResult::ok(4));
    assert_eq!(try_fn(|| Err::<i32, &str>("no")), DryResult::err("no"));
}
