# more-itertools

Slice-based iteration helpers shaped like Python's `more-itertools`.

**Ports:** more-itertools (PyPI: `more-itertools`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
more-itertools = { path = "../python-ports/crates/more-itertools" }
```

Dependencies: none.

## Quick start

```rust
use more_itertools::{
    chunked, drop_n, first_true, flatten, grouper, pairwise, partition, roundrobin, sliding_sum,
    take, unique_everseen, unique_justseen, windowed,
};

fn main() {
    assert_eq!(chunked(&[1, 2, 3, 4, 5], 2), vec![vec![1, 2], vec![3, 4], vec![5]]);
    assert_eq!(windowed(&[1, 2, 3, 4], 3), vec![vec![1, 2, 3], vec![2, 3, 4]]);
    assert_eq!(pairwise(&["a", "b", "c"]), vec![("a", "b"), ("b", "c")]);
    assert_eq!(first_true(&[1, 3, 4, 6], |n| n % 2 == 0, None), Some(4));
    assert_eq!(unique_everseen(&[1, 2, 1, 3, 2]), vec![1, 2, 3]);
    assert_eq!(unique_justseen(&[1, 1, 2, 2, 1]), vec![1, 2, 1]);
    let (evens, odds) = partition(&[1, 2, 3, 4, 5], |n| n % 2 == 0);
    assert_eq!((evens, odds), (vec![2, 4], vec![1, 3, 5]));
    let lists = vec![vec![1, 2, 3], vec![4, 5], vec![6]];
    assert_eq!(roundrobin(&lists), vec![1, 4, 6, 2, 5, 3]);
    assert_eq!(flatten(&lists), vec![1, 2, 3, 4, 5, 6]);
    assert_eq!(grouper(&[1, 2, 3], 2, 0), vec![vec![1, 2], vec![3, 0]]);
    assert_eq!(sliding_sum(&[1, 2, 3, 4], 2), vec![3, 5, 7]);
    assert_eq!(take(&[1, 2, 3], 2), vec![1, 2]);
    assert_eq!(drop_n(&[1, 2, 3], 1), vec![2, 3]);
}
```

## API

| Function | Result |
|---|---|
| `chunked(&[T], size)` | Consecutive chunks of `size`; the last chunk may be shorter. `size == 0` gives `[]`. |
| `windowed(&[T], n)` | Overlapping windows of length `n`. `n == 0` or too few items gives `[]`. |
| `pairwise(&[T])` | Consecutive pairs `(items[i], items[i + 1])`. Fewer than two items gives `[]`. |
| `first_true(&[T], predicate, default)` | First matching item, or `default` when none matches. |
| `unique_everseen(&[T])` | Removes duplicates, keeping the first occurrence in order. |
| `unique_justseen(&[T])` | Removes consecutive duplicates only. |
| `partition(&[T], predicate)` | `(matching, non_matching)`, order preserved in both halves. |
| `roundrobin(&[Vec<T>])` | One item from each list in turn, skipping exhausted lists. |
| `flatten(&[Vec<T>])` | Concatenation of all lists. |
| `grouper(&[T], n, fill)` | Groups of exactly `n`; the last group is padded with `fill`. `n == 0` or empty input gives `[]`. |
| `sliding_sum(&[T], n)` | Sum of every overlapping window of length `n`. |
| `take(&[T], n)` | Copy of the first `n` items (clamped to the length). |
| `drop_n(&[T], n)` | Copy of the items after skipping the first `n` (clamped). |

All functions take a slice and clone the items they return; inputs are never
modified. `T` only needs `Clone` (plus `Eq + Hash` for `unique_everseen`, and
`Clone + Add + Default` for `sliding_sum`).

## Behaviour notes and divergences

- **Eager results.** Each helper returns an owned `Vec`, not a lazy iterator.
  This is a deliberate slice-oriented API; compose with `Iterator` adapters on
  the result if you need laziness.
- **Zero sizes.** `chunked(_, 0)`, `windowed(_, 0)`, `grouper(_, 0, _)` and
  `sliding_sum(_, 0)` return an empty `Vec` instead of raising a `ValueError`.
- **Order.** `unique_everseen` keeps first occurrences; `unique_justseen` only
  compares with the previous kept item. `partition` preserves the input order
  in both returned vectors.
- **`first_true`.** Scans from the start, stops calling the predicate at the
  first match and returns that item; when nothing matches it returns `default`
  unchanged.
- **`roundrobin`.** Takes one item from each list per round in list order.
  Lists of different lengths are fine; empty lists and empty outer slices are
  skipped. The capacity is precomputed from the total lengths.
- **`grouper`.** Every returned group has exactly `n` items; the final group is
  padded with clones of `fill`. An empty input returns `[]` (not one all-fill
  group).
- **`sliding_sum` (extra helper).** Not part of the pinned core API; it sums
  overlapping windows and starts each sum from `T::default()`, so that value
  must be the additive identity for the type (it is for standard integers).
- **`take` / `drop_n`.** Named like the itertools recipes; `n` larger than the
  input is clamped rather than an error.

## Limits

- Only the listed thirteen helpers are ported. The full `more-itertools`
  catalogue (combinatorics, lookahead/lookbehind, peekable wrappers, numeric
  recipes and so on) is not included.
- No lazy or streaming variants, no iterator-returning functions, and no
  support for unbounded sequences.
- No window size `n` larger than 0 checks other than returning an empty `Vec`.
- `sliding_sum` is defined only for element types with an additive `Default`.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/more-itertools cargo test -p more-itertools --all-features --locked --offline
```

The suite covers every helper with empty, single, short, multi-item and
zero-size inputs, duplicates, unequal list lengths, and `&str`, `String` and
integer element types, plus predicate short-circuiting and crate doctests.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/more-itertools
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/more-itertools
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/more-itertools-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
