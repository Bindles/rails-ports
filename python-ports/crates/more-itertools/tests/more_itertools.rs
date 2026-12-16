use more_itertools::{
    chunked, drop_n, first_true, flatten, grouper, pairwise, partition, roundrobin, sliding_sum,
    take, unique_everseen, unique_justseen, windowed,
};

#[test]
fn chunked_basics() {
    assert_eq!(
        chunked(&[1, 2, 3, 4, 5], 2),
        vec![vec![1, 2], vec![3, 4], vec![5]]
    );
    assert_eq!(chunked(&[1, 2, 3, 4], 2), vec![vec![1, 2], vec![3, 4]]);
    assert_eq!(chunked(&[1, 2, 3], 1), vec![vec![1], vec![2], vec![3]]);
    assert_eq!(chunked(&[1, 2], 5), vec![vec![1, 2]]);
    assert_eq!(chunked(&[1, 2, 3], 3), vec![vec![1, 2, 3]]);
}

#[test]
fn chunked_empty_and_zero_size() {
    let empty: [i32; 0] = [];
    assert_eq!(chunked(&empty, 2), Vec::<Vec<i32>>::new());
    assert_eq!(chunked(&empty, 0), Vec::<Vec<i32>>::new());
    // A zero size never panics and yields no chunks.
    assert_eq!(chunked(&[1, 2, 3], 0), Vec::<Vec<i32>>::new());
    assert_eq!(chunked::<i32>(&[], 0), Vec::<Vec<i32>>::new());
}

#[test]
fn chunked_strings() {
    let words = ["a".to_owned(), "b".to_owned(), "c".to_owned()];
    assert_eq!(
        chunked(&words, 2),
        vec![vec!["a".to_owned(), "b".to_owned()], vec!["c".to_owned()]]
    );
    let slices = ["alpha", "beta", "gamma"];
    assert_eq!(
        chunked(&slices, 2),
        vec![vec!["alpha", "beta"], vec!["gamma"]]
    );
}

#[test]
fn windowed_basics() {
    assert_eq!(
        windowed(&[1, 2, 3, 4], 2),
        vec![vec![1, 2], vec![2, 3], vec![3, 4]]
    );
    assert_eq!(
        windowed(&[1, 2, 3, 4], 3),
        vec![vec![1, 2, 3], vec![2, 3, 4]]
    );
    assert_eq!(windowed(&[1, 2, 3, 4], 4), vec![vec![1, 2, 3, 4]]);
    assert_eq!(windowed(&[1, 2, 3], 1), vec![vec![1], vec![2], vec![3]]);
    assert_eq!(windowed(&[1, 2, 3], 2).concat(), vec![1, 2, 2, 3]);
}

#[test]
fn windowed_short_inputs_and_zero() {
    assert_eq!(windowed(&[1, 2], 3), Vec::<Vec<i32>>::new());
    assert_eq!(windowed(&[1, 2, 3], 0), Vec::<Vec<i32>>::new());
    let empty: [i32; 0] = [];
    assert_eq!(windowed(&empty, 1), Vec::<Vec<i32>>::new());
    assert_eq!(windowed(&empty, 0), Vec::<Vec<i32>>::new());
    let words = ["one", "two", "three"];
    assert_eq!(
        windowed(&words, 2),
        vec![vec!["one", "two"], vec!["two", "three"]]
    );
}

#[test]
fn pairwise_basics() {
    assert_eq!(pairwise(&[1, 2, 3]), vec![(1, 2), (2, 3)]);
    assert_eq!(pairwise(&[1, 2, 3, 4]), vec![(1, 2), (2, 3), (3, 4)]);
    assert_eq!(pairwise(&[10, 20]), vec![(10, 20)]);
    assert_eq!(pairwise(&[1, 2, 2, 3]), vec![(1, 2), (2, 2), (2, 3)]);
}

#[test]
fn pairwise_short_and_empty() {
    assert_eq!(pairwise(&[1]), Vec::<(i32, i32)>::new());
    let empty: [i32; 0] = [];
    assert_eq!(pairwise(&empty), Vec::<(i32, i32)>::new());
    let words = ["a", "b", "c"];
    assert_eq!(pairwise(&words), vec![("a", "b"), ("b", "c")]);
    let strings = ["x".to_owned(), "y".to_owned()];
    assert_eq!(pairwise(&strings), vec![("x".to_owned(), "y".to_owned())]);
}

#[test]
fn first_true_basics() {
    assert_eq!(first_true(&[1, 3, 4, 6], |n| n % 2 == 0, None), Some(4));
    assert_eq!(first_true(&[1, 3, 5], |n| n % 2 == 0, None), None);
    assert_eq!(first_true(&[1, 3, 5], |n| n % 2 == 0, Some(0)), Some(0));
    assert_eq!(first_true(&[2, 4], |n| *n > 10, Some(-1)), Some(-1));
    // The first match wins, not the smallest.
    assert_eq!(first_true(&[9, 4, 6, 8], |n| n % 2 == 0, None), Some(4));
}

#[test]
fn first_true_empty_and_strings() {
    let empty: [i32; 0] = [];
    assert_eq!(first_true(&empty, |n| *n > 0, None), None);
    assert_eq!(first_true(&empty, |n| *n > 0, Some(42)), Some(42));
    let words = ["cat", "bear", "bee"];
    assert_eq!(
        first_true(&words, |word| word.starts_with('b'), None),
        Some("bear")
    );
    let strings = ["aa".to_owned(), "bbb".to_owned()];
    assert_eq!(
        first_true(&strings, |s| s.len() == 3, None),
        Some("bbb".to_owned())
    );
}

#[test]
fn unique_everseen_basics() {
    assert_eq!(unique_everseen(&[1, 2, 1, 3, 2, 4]), vec![1, 2, 3, 4]);
    assert_eq!(unique_everseen(&[5, 5, 5]), vec![5]);
    assert_eq!(unique_everseen(&[1, 2, 3]), vec![1, 2, 3]);
    assert_eq!(unique_everseen(&[3, 1, 3, 2, 1]), vec![3, 1, 2]);
    assert_eq!(unique_everseen(&[1, 2, 2, 1, 3]), vec![1, 2, 3]);
}

#[test]
fn unique_everseen_empty_and_strings() {
    let empty: [i32; 0] = [];
    assert_eq!(unique_everseen(&empty), Vec::<i32>::new());
    let words = ["a", "b", "a", "c", "b"];
    assert_eq!(unique_everseen(&words), vec!["a", "b", "c"]);
    let strings = ["x".to_owned(), "y".to_owned(), "x".to_owned()];
    assert_eq!(
        unique_everseen(&strings),
        vec!["x".to_owned(), "y".to_owned()]
    );
}

#[test]
fn unique_justseen_basics() {
    assert_eq!(unique_justseen(&[1, 1, 2, 2, 2, 1, 3, 3]), vec![1, 2, 1, 3]);
    assert_eq!(unique_justseen(&[1, 2, 1, 2]), vec![1, 2, 1, 2]);
    assert_eq!(unique_justseen(&[5]), vec![5]);
    assert_eq!(unique_justseen(&[4, 4, 4, 4]), vec![4]);
    assert_eq!(unique_justseen(&[1, 2, 2, 3, 1, 1]), vec![1, 2, 3, 1]);
}

#[test]
fn unique_justseen_empty_and_strings() {
    let empty: [i32; 0] = [];
    assert_eq!(unique_justseen(&empty), Vec::<i32>::new());
    let words = ["a", "a", "b", "a"];
    assert_eq!(unique_justseen(&words), vec!["a", "b", "a"]);
    let strings = [
        "aa".to_owned(),
        "aa".to_owned(),
        "bb".to_owned(),
        "aa".to_owned(),
    ];
    assert_eq!(
        unique_justseen(&strings),
        vec!["aa".to_owned(), "bb".to_owned(), "aa".to_owned()]
    );
}

#[test]
fn partition_basics() {
    let (evens, odds) = partition(&[1, 2, 3, 4, 5], |n| n % 2 == 0);
    assert_eq!(evens, vec![2, 4]);
    assert_eq!(odds, vec![1, 3, 5]);

    let (matching, rest) = partition(&[1, 2, 3], |n| *n > 0);
    assert_eq!(matching, vec![1, 2, 3]);
    assert!(rest.is_empty());

    let (matching, rest) = partition(&[1, 2, 3], |n| *n > 10);
    assert!(matching.is_empty());
    assert_eq!(rest, vec![1, 2, 3]);
}

#[test]
fn partition_empty_and_strings() {
    let empty: [i32; 0] = [];
    let (matching, rest) = partition(&empty, |n| *n > 0);
    assert!(matching.is_empty());
    assert!(rest.is_empty());

    let (short, long) = partition(&["a", "bbb", "cc", "dddd"], |s| s.len() <= 2);
    assert_eq!(short, vec!["a", "cc"]);
    assert_eq!(long, vec!["bbb", "dddd"]);

    let words = ["alpha".to_owned(), "bb".to_owned(), "gamma".to_owned()];
    let (long_words, short_words) = partition(&words, |s| s.len() > 2);
    assert_eq!(long_words, vec!["alpha".to_owned(), "gamma".to_owned()]);
    assert_eq!(short_words, vec!["bb".to_owned()]);
}

#[test]
fn roundrobin_basics() {
    let lists = vec![vec![1, 2, 3], vec![4, 5], vec![6]];
    assert_eq!(roundrobin(&lists), vec![1, 4, 6, 2, 5, 3]);

    let equal = vec![vec![1, 2], vec![3, 4], vec![5, 6]];
    assert_eq!(roundrobin(&equal), vec![1, 3, 5, 2, 4, 6]);

    let single = vec![vec![1, 2, 3]];
    assert_eq!(roundrobin(&single), vec![1, 2, 3]);

    let with_empty = vec![vec![1, 2], vec![], vec![3], vec![]];
    assert_eq!(roundrobin(&with_empty), vec![1, 3, 2]);
}

#[test]
fn roundrobin_empty_and_strings() {
    let no_lists: Vec<Vec<i32>> = Vec::new();
    assert_eq!(roundrobin(&no_lists), Vec::<i32>::new());
    let all_empty: Vec<Vec<i32>> = vec![Vec::new(), Vec::new()];
    assert_eq!(roundrobin(&all_empty), Vec::<i32>::new());

    let words = vec![vec!["a".to_owned(), "b".to_owned()], vec!["c".to_owned()]];
    assert_eq!(
        roundrobin(&words),
        vec!["a".to_owned(), "c".to_owned(), "b".to_owned()]
    );
    let slices = vec![vec!["x", "y"], vec!["z"]];
    assert_eq!(roundrobin(&slices), vec!["x", "z", "y"]);
}

#[test]
fn flatten_basics() {
    let lists = vec![vec![1, 2], vec![], vec![3], vec![4, 5]];
    assert_eq!(flatten(&lists), vec![1, 2, 3, 4, 5]);
    assert_eq!(flatten(&[vec![7]]), vec![7]);

    let empty_outer: Vec<Vec<i32>> = Vec::new();
    assert_eq!(flatten(&empty_outer), Vec::<i32>::new());
    let all_empty: Vec<Vec<i32>> = vec![vec![], vec![]];
    assert_eq!(flatten(&all_empty), Vec::<i32>::new());

    let words = vec![vec!["a".to_owned()], vec!["b".to_owned(), "c".to_owned()]];
    assert_eq!(
        flatten(&words),
        vec!["a".to_owned(), "b".to_owned(), "c".to_owned()]
    );
    let slices = vec![vec!["a", "b"], vec!["c"]];
    assert_eq!(flatten(&slices), vec!["a", "b", "c"]);
}

#[test]
fn grouper_basics() {
    assert_eq!(
        grouper(&[1, 2, 3, 4, 5], 3, 0),
        vec![vec![1, 2, 3], vec![4, 5, 0]]
    );
    assert_eq!(grouper(&[1, 2, 3], 3, 0), vec![vec![1, 2, 3]]);
    assert_eq!(
        grouper(&[1, 2, 3, 4, 5, 6], 3, 0),
        vec![vec![1, 2, 3], vec![4, 5, 6]]
    );
    assert_eq!(grouper(&[1, 2], 4, 9), vec![vec![1, 2, 9, 9]]);
    assert_eq!(grouper(&[1, 2, 3], 1, 0), vec![vec![1], vec![2], vec![3]]);
}

#[test]
fn grouper_empty_zero_and_strings() {
    let empty: [i32; 0] = [];
    assert_eq!(grouper(&empty, 3, 0), Vec::<Vec<i32>>::new());
    assert_eq!(grouper(&[1, 2, 3], 0, 0), Vec::<Vec<i32>>::new());
    let words = ["a".to_owned(), "b".to_owned(), "c".to_owned()];
    assert_eq!(
        grouper(&words, 2, "-".to_owned()),
        vec![
            vec!["a".to_owned(), "b".to_owned()],
            vec!["c".to_owned(), "-".to_owned()]
        ]
    );
    let slices = ["a", "b"];
    assert_eq!(grouper(&slices, 3, ""), vec![vec!["a", "b", ""]]);
}

#[test]
fn sliding_sum_basics() {
    assert_eq!(sliding_sum(&[1, 2, 3, 4], 2), vec![3, 5, 7]);
    assert_eq!(sliding_sum(&[1, 2, 3, 4], 3), vec![6, 9]);
    assert_eq!(sliding_sum(&[1, 2, 3, 4], 4), vec![10]);
    assert_eq!(sliding_sum(&[1, 2, 3], 1), vec![1, 2, 3]);
}

#[test]
fn sliding_sum_short_zero_and_empty() {
    assert_eq!(sliding_sum(&[1, 2, 3], 0), Vec::<i32>::new());
    assert_eq!(sliding_sum(&[1, 2, 3], 4), Vec::<i32>::new());
    let empty: [i32; 0] = [];
    assert_eq!(sliding_sum(&empty, 1), Vec::<i32>::new());
    assert_eq!(sliding_sum(&empty, 0), Vec::<i32>::new());
    assert_eq!(sliding_sum(&[1, 2, 3], 2), vec![3, 5]);
}

#[test]
fn take_basics() {
    assert_eq!(take(&[1, 2, 3, 4], 2), vec![1, 2]);
    assert_eq!(take(&[1, 2, 3], 0), Vec::<i32>::new());
    assert_eq!(take(&[1, 2, 3], 3), vec![1, 2, 3]);
    assert_eq!(take(&[1, 2, 3], 10), vec![1, 2, 3]);
    let empty: [i32; 0] = [];
    assert_eq!(take(&empty, 2), Vec::<i32>::new());
    assert_eq!(take(&empty, 0), Vec::<i32>::new());
    let words = ["a".to_owned(), "b".to_owned()];
    assert_eq!(take(&words, 1), vec!["a".to_owned()]);
    let slices = ["x", "y", "z"];
    assert_eq!(take(&slices, 2), vec!["x", "y"]);
}

#[test]
fn drop_n_basics() {
    assert_eq!(drop_n(&[1, 2, 3, 4], 2), vec![3, 4]);
    assert_eq!(drop_n(&[1, 2, 3], 0), vec![1, 2, 3]);
    assert_eq!(drop_n(&[1, 2, 3], 3), Vec::<i32>::new());
    assert_eq!(drop_n(&[1, 2], 5), Vec::<i32>::new());
    let empty: [i32; 0] = [];
    assert_eq!(drop_n(&empty, 1), Vec::<i32>::new());
    let words = ["a".to_owned(), "b".to_owned(), "c".to_owned()];
    assert_eq!(drop_n(&words, 1), vec!["b".to_owned(), "c".to_owned()]);
    let slices = ["x", "y", "z"];
    assert_eq!(drop_n(&slices, 2), vec!["z"]);
}

#[test]
fn optimized_helpers_clone_items_only_as_needed() {
    use std::cell::Cell;
    use std::rc::Rc;

    #[derive(Debug)]
    struct Tracked {
        id: i32,
        clones: Rc<Cell<usize>>,
    }

    impl Clone for Tracked {
        fn clone(&self) -> Self {
            self.clones.set(self.clones.get() + 1);
            Self {
                id: self.id,
                clones: Rc::clone(&self.clones),
            }
        }
    }

    impl PartialEq for Tracked {
        fn eq(&self, other: &Self) -> bool {
            self.id == other.id
        }
    }

    let clones = Rc::new(Cell::new(0));
    let items: Vec<Tracked> = [1, 2, 3, 4]
        .into_iter()
        .map(|id| Tracked {
            id,
            clones: Rc::clone(&clones),
        })
        .collect();
    assert_eq!(
        take(&items, 2),
        vec![
            Tracked {
                id: 1,
                clones: Rc::clone(&clones)
            },
            Tracked {
                id: 2,
                clones: Rc::clone(&clones)
            }
        ]
    );
    assert_eq!(clones.get(), 2);
    clones.set(0);
    assert_eq!(
        drop_n(&items, 2),
        vec![
            Tracked {
                id: 3,
                clones: Rc::clone(&clones)
            },
            Tracked {
                id: 4,
                clones: Rc::clone(&clones)
            }
        ]
    );
    assert_eq!(clones.get(), 2);

    clones.set(0);
    let fill = Tracked {
        id: 0,
        clones: Rc::clone(&clones),
    };
    let groups = grouper(&items, 2, fill);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0][0], items[0]);
    assert_eq!(groups[1][1].id, 4);
    assert_eq!(clones.get(), 4); // four items, no fill clones for complete groups

    clones.set(0);
    let padded = grouper(
        &items[..3],
        2,
        Tracked {
            id: 9,
            clones: Rc::clone(&clones),
        },
    );
    assert_eq!(padded.len(), 2);
    assert_eq!(padded[1][1].id, 9);
    assert_eq!(clones.get(), 4); // three items plus one padding clone
}

#[test]
fn roundrobin_skips_empty_lists_and_preserves_clone_order() {
    let lists = vec![vec![], vec![1, 2], vec![], vec![3], vec![]];
    assert_eq!(roundrobin(&lists), vec![1, 3, 2]);
    let many_empty: Vec<Vec<i32>> = vec![vec![]; 64];
    assert!(roundrobin(&many_empty).is_empty());
}

#[test]
fn chunked_and_windowed_large_inputs_keep_exact_sizes() {
    let input: Vec<i32> = (0..101).collect();
    let chunks = chunked(&input, 10);
    assert_eq!(chunks.len(), 11);
    assert_eq!(chunks.last().unwrap(), &vec![100]);
    let windows = windowed(&input, 100);
    assert_eq!(windows.len(), 2);
    assert_eq!(windows[0], input[..100]);
    assert_eq!(windows[1], input[1..]);
}

#[test]
fn first_true_short_circuits_and_partition_handles_empty() {
    use std::cell::Cell;

    let calls = Cell::new(0usize);
    let found = first_true(
        &[1, 3, 4, 6, 8],
        |n| {
            calls.set(calls.get() + 1);
            n % 2 == 0
        },
        None,
    );
    assert_eq!(found, Some(4));
    assert_eq!(calls.get(), 3, "predicate must stop at the first match");

    let empty: [i32; 0] = [];
    assert_eq!(partition(&empty, |n| *n > 0), (vec![], vec![]));
    assert_eq!(pairwise(&[1, 2]), vec![(1, 2)]);
    assert_eq!(take(&[1, 2, 3], 0), Vec::<i32>::new());
    assert_eq!(drop_n(&[1, 2, 3], 0), vec![1, 2, 3]);
    assert!(roundrobin::<i32>(&[]).is_empty());
    assert!(flatten::<i32>(&[]).is_empty());
    assert_eq!(sliding_sum(&[4, 2, 7, 1], 2), vec![6, 9, 8]);
}
