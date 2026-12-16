#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Slice-based iteration helpers shaped like Python's `more-itertools`.
//!
//! Every function takes a slice and returns owned `Vec` values, so the helpers
//! work with any element type that can be cloned. Inputs are never modified.
//! Zero sizes are handled without panicking.
//!
//! ```
//! use more_itertools::{chunked, grouper, pairwise, windowed};
//!
//! assert_eq!(chunked(&[1, 2, 3, 4, 5], 2), vec![vec![1, 2], vec![3, 4], vec![5]]);
//! assert_eq!(windowed(&[1, 2, 3, 4], 2), vec![vec![1, 2], vec![2, 3], vec![3, 4]]);
//! assert_eq!(pairwise(&["a", "b", "c"]), vec![("a", "b"), ("b", "c")]);
//! assert_eq!(grouper(&[1, 2, 3], 2, 0), vec![vec![1, 2], vec![3, 0]]);
//! ```
//!
//! # What is not here
//!
//! - Only the listed recipes are ported; the full `more-itertools` catalogue is
//!   much larger.
//! - Functions are eager and return `Vec`s, not lazy iterators.
//! - Functions with `size == 0` or `n == 0` return an empty `Vec` instead of
//!   raising an error.
//! - `sliding_sum` requires `T::default()` to act as the additive identity
//!   (true for the numeric types it is meant for).

use std::collections::HashSet;
use std::hash::Hash;

/// Splits `items` into consecutive chunks of `size` elements.
///
/// The last chunk may be shorter than `size`. A `size` of `0` returns an empty
/// `Vec`, and so does an empty input.
///
/// ```
/// assert_eq!(more_itertools::chunked(&[1, 2, 3, 4, 5], 2), vec![vec![1, 2], vec![3, 4], vec![5]]);
/// assert_eq!(more_itertools::chunked::<i32>(&[1, 2], 0), Vec::<Vec<i32>>::new());
/// ```
pub fn chunked<T: Clone>(items: &[T], size: usize) -> Vec<Vec<T>> {
    if size == 0 || items.is_empty() {
        return Vec::new();
    }
    let mut chunks = Vec::with_capacity(items.len().div_ceil(size));
    for chunk in items.chunks(size) {
        chunks.push(chunk.to_vec());
    }
    chunks
}

/// Returns all overlapping windows of length `n`.
///
/// Returns an empty `Vec` when `n == 0` or when there are fewer than `n`
/// items.
///
/// ```
/// assert_eq!(more_itertools::windowed(&[1, 2, 3, 4], 3), vec![vec![1, 2, 3], vec![2, 3, 4]]);
/// assert!(more_itertools::windowed(&[1, 2], 3).is_empty());
/// ```
pub fn windowed<T: Clone>(items: &[T], n: usize) -> Vec<Vec<T>> {
    if n == 0 || items.len() < n {
        return Vec::new();
    }
    let mut windows = Vec::with_capacity(items.len() - n + 1);
    for window in items.windows(n) {
        windows.push(window.to_vec());
    }
    windows
}

/// Returns consecutive pairs `(items[i], items[i + 1])`.
///
/// Inputs with zero or one item give an empty `Vec`.
///
/// ```
/// assert_eq!(more_itertools::pairwise(&[1, 2, 3]), vec![(1, 2), (2, 3)]);
/// assert!(more_itertools::pairwise(&[1]).is_empty());
/// ```
pub fn pairwise<T: Clone>(items: &[T]) -> Vec<(T, T)> {
    let mut pairs = Vec::with_capacity(items.len().saturating_sub(1));
    for window in items.windows(2) {
        pairs.push((window[0].clone(), window[1].clone()));
    }
    pairs
}

/// Returns the first item that matches `predicate`, or `default`.
///
/// ```
/// let first_even = more_itertools::first_true(&[1, 3, 4, 6], |n| n % 2 == 0, None);
/// assert_eq!(first_even, Some(4));
/// let none = more_itertools::first_true(&[1, 3], |n| n % 2 == 0, Some(0));
/// assert_eq!(none, Some(0));
/// ```
pub fn first_true<T, F>(items: &[T], predicate: F, default: Option<T>) -> Option<T>
where
    T: Clone,
    F: Fn(&T) -> bool,
{
    match items.iter().find(|item| predicate(item)) {
        Some(item) => Some(item.clone()),
        None => default,
    }
}

/// Removes duplicates, keeping the first occurrence of each item in order.
///
/// ```
/// assert_eq!(
///     more_itertools::unique_everseen(&[1, 2, 1, 3, 2]),
///     vec![1, 2, 3]
/// );
/// ```
pub fn unique_everseen<T: Eq + Hash + Clone>(items: &[T]) -> Vec<T> {
    let mut seen: HashSet<&T> = HashSet::with_capacity(items.len());
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if seen.insert(item) {
            out.push(item.clone());
        }
    }
    out
}

/// Removes consecutive duplicate items only.
///
/// Non-consecutive duplicates are kept.
///
/// ```
/// assert_eq!(
///     more_itertools::unique_justseen(&[1, 1, 2, 2, 2, 1, 3]),
///     vec![1, 2, 1, 3]
/// );
/// ```
pub fn unique_justseen<T: Eq + Clone>(items: &[T]) -> Vec<T> {
    let mut out: Vec<T> = Vec::with_capacity(items.len());
    for item in items {
        if out.last() != Some(item) {
            out.push(item.clone());
        }
    }
    out
}

/// Splits `items` into `(matching, non_matching)` while preserving order in
/// both halves.
///
/// ```
/// let (evens, odds) = more_itertools::partition(&[1, 2, 3, 4, 5], |n| n % 2 == 0);
/// assert_eq!(evens, vec![2, 4]);
/// assert_eq!(odds, vec![1, 3, 5]);
/// ```
pub fn partition<T: Clone, F>(items: &[T], predicate: F) -> (Vec<T>, Vec<T>)
where
    F: Fn(&T) -> bool,
{
    let mut matching = Vec::new();
    let mut rest = Vec::new();
    for item in items {
        if predicate(item) {
            matching.push(item.clone());
        } else {
            rest.push(item.clone());
        }
    }
    (matching, rest)
}

/// Takes one item from each list in turn, skipping lists that are exhausted.
///
/// Lists may have different lengths; empty lists are skipped. An empty outer
/// slice gives an empty `Vec`.
///
/// ```
/// let lists = vec![vec![1, 2, 3], vec![4, 5], vec![6]];
/// assert_eq!(more_itertools::roundrobin(&lists), vec![1, 4, 6, 2, 5, 3]);
/// ```
pub fn roundrobin<T: Clone>(lists: &[Vec<T>]) -> Vec<T> {
    let mut total = 0usize;
    let mut max_len = 0usize;
    for list in lists {
        let len = list.len();
        total += len;
        max_len = max_len.max(len);
    }
    let mut out = Vec::with_capacity(total);
    for index in 0..max_len {
        for list in lists {
            if let Some(item) = list.get(index) {
                out.push(item.clone());
            }
        }
    }
    out
}

/// Concatenates all lists into one `Vec`.
///
/// ```
/// let lists = vec![vec![1, 2], vec![], vec![3]];
/// assert_eq!(more_itertools::flatten(&lists), vec![1, 2, 3]);
/// ```
pub fn flatten<T: Clone>(lists: &[Vec<T>]) -> Vec<T> {
    let mut out = Vec::with_capacity(lists.iter().map(Vec::len).sum());
    for list in lists {
        out.extend_from_slice(list);
    }
    out
}

/// Groups `items` into groups of `n`, padding the last group with `fill`.
///
/// Returns an empty `Vec` when `n == 0` or when `items` is empty. Every
/// returned group has exactly `n` items.
///
/// ```
/// assert_eq!(
///     more_itertools::grouper(&[1, 2, 3, 4, 5], 3, 0),
///     vec![vec![1, 2, 3], vec![4, 5, 0]]
/// );
/// assert_eq!(more_itertools::grouper(&[1, 2, 3], 3, 0), vec![vec![1, 2, 3]]);
/// ```
pub fn grouper<T: Clone>(items: &[T], n: usize, fill: T) -> Vec<Vec<T>> {
    if n == 0 || items.is_empty() {
        return Vec::new();
    }
    let mut groups = Vec::with_capacity(items.len().div_ceil(n));
    for chunk in items.chunks(n) {
        let mut group = chunk.to_vec();
        if group.len() < n {
            group.resize(n, fill.clone());
        }
        groups.push(group);
    }
    groups
}

/// Sums every overlapping window of length `n`.
///
/// Returns an empty `Vec` when `n == 0` or when there are fewer than `n`
/// items. `T::default()` is used as the starting value, so it must act as the
/// additive identity for the type.
///
/// ```
/// assert_eq!(more_itertools::sliding_sum(&[1, 2, 3, 4], 2), vec![3, 5, 7]);
/// assert_eq!(more_itertools::sliding_sum(&[1, 2, 3], 1), vec![1, 2, 3]);
/// ```
pub fn sliding_sum<T>(items: &[T], n: usize) -> Vec<T>
where
    T: Clone + std::ops::Add<Output = T> + Default,
{
    if n == 0 || items.len() < n {
        return Vec::new();
    }
    items
        .windows(n)
        .map(|window| {
            let mut acc = T::default();
            for item in window {
                acc = acc + item.clone();
            }
            acc
        })
        .collect()
}

/// Returns a copy of the first `n` items (or all items when `n` is larger
/// than the input).
///
/// ```
/// assert_eq!(more_itertools::take(&[1, 2, 3], 2), vec![1, 2]);
/// assert_eq!(more_itertools::take(&[1, 2, 3], 10), vec![1, 2, 3]);
/// ```
pub fn take<T: Clone>(items: &[T], n: usize) -> Vec<T> {
    items[..n.min(items.len())].to_vec()
}

/// Returns a copy of the items after skipping the first `n` items.
///
/// When `n` is larger than the input, the result is empty.
///
/// ```
/// assert_eq!(more_itertools::drop_n(&[1, 2, 3, 4], 2), vec![3, 4]);
/// assert!(more_itertools::drop_n(&[1, 2], 5).is_empty());
/// ```
pub fn drop_n<T: Clone>(items: &[T], n: usize) -> Vec<T> {
    items[n.min(items.len())..].to_vec()
}
