use dry_monads::{collect_results, try_fn, DryResult, Maybe};
use std::cell::Cell;

fn assert_copy<T: Copy>() {}

#[test]
fn maybe_does_not_call_closures_on_some() {
    let calls = Cell::new(0);
    let value = Maybe::some(4);
    assert_eq!(
        value.map(|item| {
            calls.set(calls.get() + 1);
            item + 1
        }),
        Maybe::some(5)
    );
    assert_eq!(value.and_then(|item| Maybe::some(item * 2)), Maybe::some(8));
    assert_eq!(
        value.or_else(|| {
            calls.set(calls.get() + 10);
            Maybe::some(0)
        }),
        Maybe::some(4)
    );
    assert_eq!(
        value.unwrap_or_else(|| {
            calls.set(calls.get() + 100);
            0
        }),
        4
    );
    assert_eq!(value.unwrap_or(0), 4);
    assert_eq!(calls.get(), 1);
}

#[test]
fn maybe_does_not_call_closures_for_none_mapping_or_ok_or() {
    let calls = Cell::new(0);
    let none: Maybe<i32> = Maybe::none();
    let mapped = none.map(|value| {
        calls.set(calls.get() + 1);
        value * 2
    });
    assert_eq!(mapped, Maybe::None);
    let chained = none.and_then(|value| {
        calls.set(calls.get() + 10);
        Maybe::some(value)
    });
    assert_eq!(chained, Maybe::None);
    let recovered = none.or_else(|| Maybe::some(7));
    assert_eq!(recovered, Maybe::Some(7));
    let default = none.unwrap_or_else(|| 9);
    assert_eq!(default, 9);
    assert_eq!(none.unwrap_or(3), 3);
    assert_eq!(calls.get(), 0);
}

#[test]
fn maybe_ok_or_preserves_value_and_converts_none() {
    assert_eq!(Maybe::some(11).ok_or("missing"), DryResult::ok(11));
    assert_eq!(Maybe::<i32>::none().ok_or(42), DryResult::err(42));
    assert_eq!(
        Maybe::<&str>::none().ok_or(String::new()),
        DryResult::err(String::new())
    );
}

#[test]
fn result_does_not_call_closures_on_the_skipped_branch() {
    let calls = Cell::new(0);
    let ok: DryResult<i32, &str> = DryResult::ok(3);
    assert_eq!(
        ok.map_err(|error| {
            calls.set(calls.get() + 1);
            error.len()
        }),
        DryResult::ok(3)
    );
    assert_eq!(
        ok.or_else(|error| {
            calls.set(calls.get() + 10);
            DryResult::<i32, &str>::ok(error.len() as i32)
        }),
        DryResult::ok(3)
    );
    assert_eq!(
        ok.unwrap_or_else(|error| {
            calls.set(calls.get() + 100);
            error.len() as i32
        }),
        3
    );
    assert_eq!(ok.unwrap_or(0), 3);

    let err: DryResult<i32, &str> = DryResult::err("oops");
    assert_eq!(
        err.map(|value| {
            calls.set(calls.get() + 1);
            value + 1
        }),
        DryResult::err("oops")
    );
    assert_eq!(
        err.and_then(|value| {
            calls.set(calls.get() + 10);
            DryResult::ok(value)
        }),
        DryResult::err("oops")
    );
    assert_eq!(calls.get(), 0);
}

#[test]
fn result_recovers_and_maps_errors_in_sequence() {
    let result: DryResult<i32, &str> = DryResult::err("bad");
    let recovered = result
        .map_err(str::len)
        .or_else(|length| {
            if length == 3 {
                DryResult::ok(10)
            } else {
                DryResult::err(length)
            }
        })
        .map(|value| value + 5);
    assert_eq!(recovered, DryResult::ok(15));

    let failed: DryResult<i32, usize> =
        DryResult::<i32, usize>::err(2).and_then(|value| DryResult::ok(value * 2));
    assert_eq!(failed, DryResult::err(2));
}

#[test]
fn collect_results_handles_empty_and_preserves_order() {
    let empty: Vec<DryResult<i32, &str>> = Vec::new();
    assert_eq!(collect_results(empty), DryResult::ok(Vec::new()));
    let values = (1..=4).map(DryResult::<i32, &str>::ok);
    assert_eq!(collect_results(values), DryResult::ok(vec![1, 2, 3, 4]));
}

#[test]
fn collect_results_stops_consuming_after_first_error() {
    let consumed = Cell::new(0);
    let items = (0..5).map(|value| {
        consumed.set(consumed.get() + 1);
        if value == 2 {
            DryResult::<i32, &str>::err("stop")
        } else {
            DryResult::ok(value)
        }
    });
    assert_eq!(collect_results(items), DryResult::err("stop"));
    assert_eq!(consumed.get(), 3);
}

#[test]
fn collect_results_returns_first_of_several_errors() {
    let items = vec![
        DryResult::<i32, &str>::ok(1),
        DryResult::err("first"),
        DryResult::err("second"),
    ];
    assert_eq!(collect_results(items), DryResult::err("first"));
}

#[test]
fn try_fn_calls_the_closure_once_and_lifts_both_outcomes() {
    let calls = Cell::new(0);
    let ok = try_fn(|| {
        calls.set(calls.get() + 1);
        Ok::<i32, &str>(5)
    });
    assert_eq!(ok, DryResult::ok(5));
    assert_eq!(calls.get(), 1);
    let err = try_fn(|| Err::<i32, &str>("no"));
    assert_eq!(err, DryResult::err("no"));
    let plain_std_result: Result<i32, &str> = "12".parse::<i32>().map_err(|_| "parse");
    assert_eq!(try_fn(|| plain_std_result), DryResult::ok(12));
}

#[test]
fn copy_and_clone_traits_follow_the_contents() {
    assert_copy::<Maybe<i32>>();
    assert_copy::<DryResult<i32, &'static str>>();
    let maybe = Maybe::some(1);
    assert_eq!(maybe, maybe.clone());
    let result = DryResult::<i32, &str>::ok(2);
    assert_eq!(result, result.clone());
    let owned = Maybe::some(String::from("x"));
    assert_eq!(owned.clone(), owned);
    let err = DryResult::<String, String>::err(String::from("e"));
    assert_eq!(err.clone(), err);
}

#[test]
fn chaining_maybe_into_a_result_is_type_safe() {
    let parsed = Maybe::some("42")
        .and_then(|text| {
            text.parse::<i32>()
                .ok()
                .map(Maybe::some)
                .unwrap_or(Maybe::none())
        })
        .ok_or("invalid")
        .map(|number| number * 2)
        .and_then(|number| {
            if number > 80 {
                DryResult::ok(number)
            } else {
                DryResult::err("too small")
            }
        })
        .unwrap_or(0);
    assert_eq!(parsed, 84);
    let invalid = Maybe::some("x")
        .and_then(|text| {
            text.parse::<i32>()
                .ok()
                .map(Maybe::some)
                .unwrap_or(Maybe::none())
        })
        .ok_or("invalid")
        .unwrap_or(0);
    assert_eq!(invalid, 0);
}
