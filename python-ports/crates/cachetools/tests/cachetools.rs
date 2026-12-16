use cachetools::{FifoCache, LfuCache, LruCache, MruCache, RrCache, TtlCache, DEFAULT_SEED};
use std::time::{Duration, Instant};

// ---------------------------------------------------------------------------
// FifoCache
// ---------------------------------------------------------------------------

#[test]
fn fifo_insert_evicts_oldest() {
    let mut cache = FifoCache::new(2);
    assert_eq!(cache.maxsize(), 2);
    assert!(cache.is_empty());
    assert_eq!(cache.len(), 0);
    assert_eq!(cache.insert("a", 1), None);
    assert_eq!(cache.insert("b", 2), None);
    assert!(!cache.is_empty());
    assert_eq!(cache.len(), 2);
    assert_eq!(cache.get(&"a"), Some(&1));
    assert_eq!(cache.get(&"b"), Some(&2));
    assert_eq!(cache.get(&"missing"), None);
    assert!(cache.contains(&"a"));
    assert!(!cache.contains(&"missing"));
    assert_eq!(cache.keys(), vec!["a", "b"]);

    // Full: adding "c" evicts the oldest inserted key, "a".
    assert_eq!(cache.insert("c", 3), None);
    assert_eq!(cache.len(), 2);
    assert_eq!(cache.get(&"a"), None);
    assert_eq!(cache.peek(&"a"), None);
    assert!(!cache.contains(&"a"));
    assert_eq!(cache.peek(&"b"), Some(&2));
    assert_eq!(cache.get(&"c"), Some(&3));
    assert_eq!(cache.keys(), vec!["b", "c"]);
}

#[test]
fn fifo_update_keeps_insertion_position() {
    let mut cache = FifoCache::new(2);
    cache.insert("a", 1);
    cache.insert("b", 2);
    // Updating "a" returns the old value and does not make it newer.
    assert_eq!(cache.insert("a", 10), Some(1));
    assert_eq!(cache.len(), 2);
    assert_eq!(cache.keys(), vec!["a", "b"]);
    assert_eq!(cache.get(&"a"), Some(&10));
    // "a" is still the oldest insertion, so it is evicted next.
    assert_eq!(cache.insert("c", 3), None);
    assert_eq!(cache.keys(), vec!["b", "c"]);
    assert_eq!(cache.get(&"a"), None);
    // Re-inserting "b" replaces in place; capacity 2 keeps b and c.
    assert_eq!(cache.insert("b", 20), Some(2));
    assert_eq!(cache.keys(), vec!["b", "c"]);
    assert_eq!(cache.get(&"b"), Some(&20));
}

#[test]
fn fifo_remove_clear_and_empty_ops() {
    let mut cache: FifoCache<&str, i32> = FifoCache::new(3);
    assert_eq!(cache.get(&"a"), None);
    assert_eq!(cache.peek(&"a"), None);
    assert!(!cache.contains(&"a"));
    assert_eq!(cache.remove(&"a"), None);
    assert!(cache.keys().is_empty());

    assert_eq!(cache.insert("a", 1), None);
    assert_eq!(cache.insert("b", 2), None);
    assert_eq!(cache.insert("c", 3), None);
    assert_eq!(cache.remove(&"b"), Some(2));
    assert_eq!(cache.remove(&"b"), None);
    assert_eq!(cache.keys(), vec!["a", "c"]);
    assert_eq!(cache.len(), 2);
    // Capacity is available again after a removal.
    assert_eq!(cache.insert("d", 4), None);
    assert_eq!(cache.keys(), vec!["a", "c", "d"]);

    cache.clear();
    assert!(cache.is_empty());
    assert_eq!(cache.len(), 0);
    assert_eq!(cache.get(&"a"), None);
    assert!(cache.keys().is_empty());
}

#[test]
fn fifo_zero_maxsize_is_unbounded() {
    let mut cache = FifoCache::new(0);
    for i in 0..100 {
        assert_eq!(cache.insert(i, i * 10), None);
    }
    assert_eq!(cache.len(), 100);
    assert_eq!(cache.maxsize(), 0);
    assert_eq!(cache.get(&0), Some(&0));
    assert_eq!(cache.get(&99), Some(&990));
    let keys = cache.keys();
    assert_eq!(keys.len(), 100);
    assert_eq!(keys[0], 0);
    assert_eq!(keys[99], 99);
    // Updating an existing key never evicts in an unbounded cache.
    assert_eq!(cache.insert(50, 5000), Some(500));
    assert_eq!(cache.len(), 100);
}

// ---------------------------------------------------------------------------
// LruCache
// ---------------------------------------------------------------------------

#[test]
fn lru_evicts_least_recently_used() {
    let mut cache = LruCache::new(2);
    assert_eq!(cache.maxsize(), 2);
    assert!(cache.is_empty());
    assert_eq!(cache.insert("a", 1), None);
    assert_eq!(cache.insert("b", 2), None);
    assert_eq!(cache.keys(), vec!["a", "b"]);
    // Touch "a": recency order becomes b (oldest), a (newest).
    assert_eq!(cache.get(&"a"), Some(&1));
    assert_eq!(cache.keys(), vec!["b", "a"]);
    assert_eq!(cache.insert("c", 3), None); // evicts "b"
    assert_eq!(cache.len(), 2);
    assert!(!cache.contains(&"b"));
    assert_eq!(cache.get(&"b"), None);
    assert_eq!(cache.keys(), vec!["a", "c"]);
    assert_eq!(cache.peek(&"a"), Some(&1));
    assert_eq!(cache.get(&"c"), Some(&3));
    assert_eq!(cache.keys(), vec!["a", "c"]);
}

#[test]
fn lru_peek_and_contains_do_not_touch() {
    let mut cache = LruCache::new(2);
    assert_eq!(cache.insert("a", 1), None);
    assert_eq!(cache.insert("b", 2), None);
    assert_eq!(cache.peek(&"a"), Some(&1));
    assert!(cache.contains(&"a"));
    assert_eq!(cache.keys(), vec!["a", "b"]);
    // "a" is still the least recently used even after peek and contains.
    assert_eq!(cache.insert("c", 3), None);
    assert_eq!(cache.get(&"a"), None);
    assert_eq!(cache.keys(), vec!["b", "c"]);
    assert_eq!(cache.get(&"missing"), None);
}

#[test]
fn lru_insert_update_counts_as_use() {
    let mut cache = LruCache::new(2);
    assert_eq!(cache.insert("a", 1), None);
    assert_eq!(cache.insert("b", 2), None);
    assert_eq!(cache.insert("a", 10), Some(1)); // "a" becomes most recent
    assert_eq!(cache.len(), 2);
    assert_eq!(cache.keys(), vec!["b", "a"]);
    assert_eq!(cache.insert("c", 3), None); // evicts "b"
    assert_eq!(cache.get(&"b"), None);
    assert_eq!(cache.get(&"a"), Some(&10));
    assert_eq!(cache.get(&"c"), Some(&3));
    assert_eq!(cache.keys(), vec!["a", "c"]);
    // The returned reference stays valid for reading the stored value.
    let value = cache.get(&"a").copied();
    assert_eq!(value, Some(10));
}

#[test]
fn lru_remove_clear_and_unbounded() {
    let mut cache = LruCache::new(0);
    for i in 0..5 {
        assert_eq!(cache.insert(i, i * 2), None);
    }
    assert_eq!(cache.len(), 5);
    assert_eq!(cache.maxsize(), 0);
    assert_eq!(cache.keys(), vec![0, 1, 2, 3, 4]);
    assert_eq!(cache.get(&0), Some(&0));
    assert_eq!(cache.keys(), vec![1, 2, 3, 4, 0]);
    assert_eq!(cache.remove(&2), Some(4));
    assert_eq!(cache.remove(&2), None);
    assert!(!cache.contains(&2));
    assert_eq!(cache.len(), 4);
    cache.clear();
    assert!(cache.is_empty());
    assert_eq!(cache.len(), 0);
    assert!(cache.keys().is_empty());
    // Still unbounded after clear.
    for i in 0..10 {
        assert_eq!(cache.insert(i, i), None);
    }
    assert_eq!(cache.len(), 10);
}

// ---------------------------------------------------------------------------
// MruCache
// ---------------------------------------------------------------------------

#[test]
fn mru_evicts_most_recently_used() {
    let mut cache = MruCache::new(2);
    assert_eq!(cache.maxsize(), 2);
    assert_eq!(cache.insert("a", 1), None);
    assert_eq!(cache.insert("b", 2), None);
    assert_eq!(cache.keys(), vec!["a", "b"]);
    assert_eq!(cache.get(&"a"), Some(&1)); // "a" is now most recent
    assert_eq!(cache.keys(), vec!["b", "a"]);
    assert_eq!(cache.insert("c", 3), None); // evicts "a", not "b"
    assert_eq!(cache.len(), 2);
    assert_eq!(cache.get(&"a"), None);
    assert_eq!(cache.keys(), vec!["b", "c"]);
    assert_eq!(cache.peek(&"b"), Some(&2));
    assert_eq!(cache.get(&"c"), Some(&3));
}

#[test]
fn mru_peek_contains_update_and_remove() {
    let mut cache = MruCache::new(2);
    assert_eq!(cache.insert("a", 1), None);
    assert_eq!(cache.insert("b", 2), None);
    // peek and contains do not change recency.
    assert_eq!(cache.peek(&"a"), Some(&1));
    assert!(cache.contains(&"b"));
    assert_eq!(cache.keys(), vec!["a", "b"]);
    // Updating "b" makes it the most recent; inserting "c" evicts "b".
    assert_eq!(cache.insert("b", 20), Some(2));
    assert_eq!(cache.keys(), vec!["a", "b"]);
    assert_eq!(cache.insert("c", 3), None);
    assert_eq!(cache.get(&"b"), None);
    assert_eq!(cache.get(&"a"), Some(&1));
    // Touching "a" makes it most recent; inserting "d" evicts "a".
    assert_eq!(cache.get(&"a"), Some(&1));
    assert_eq!(cache.insert("d", 4), None);
    assert_eq!(cache.get(&"a"), None);
    assert_eq!(cache.keys(), vec!["c", "d"]);
    assert_eq!(cache.remove(&"c"), Some(3));
    assert_eq!(cache.remove(&"c"), None);
    assert_eq!(cache.keys(), vec!["d"]);
    assert_eq!(cache.insert("e", 5), None); // room available, no eviction
    assert_eq!(cache.len(), 2);
    assert_eq!(cache.get(&"missing"), None);
    cache.clear();
    assert!(cache.is_empty());
    assert!(cache.keys().is_empty());
}

#[test]
fn mru_zero_maxsize_is_unbounded() {
    let mut cache = MruCache::new(0);
    for i in 0..4 {
        assert_eq!(cache.insert(i, i), None);
    }
    assert_eq!(cache.len(), 4);
    assert_eq!(cache.get(&0), Some(&0));
    assert_eq!(cache.keys(), vec![1, 2, 3, 0]);
    assert_eq!(cache.insert(4, 4), None); // no eviction
    assert_eq!(cache.len(), 5);
    assert_eq!(cache.peek(&1), Some(&1));
    assert_eq!(cache.keys(), vec![1, 2, 3, 0, 4]);
    assert_eq!(cache.remove(&0), Some(0));
    assert_eq!(cache.len(), 4);
}

// ---------------------------------------------------------------------------
// LfuCache
// ---------------------------------------------------------------------------

#[test]
fn lfu_counts_get_and_insert() {
    let mut cache = LfuCache::new(3);
    assert_eq!(cache.maxsize(), 3);
    assert_eq!(cache.insert("a", 1), None);
    assert_eq!(cache.insert("b", 2), None);
    assert_eq!(cache.insert("c", 3), None);
    assert_eq!(cache.keys(), vec!["a", "b", "c"]); // all use count 1

    // "a" gets a second use and moves behind the count-1 entries.
    assert_eq!(cache.get(&"a"), Some(&1));
    assert_eq!(cache.keys(), vec!["b", "c", "a"]);
    // "b" also gets a second use; "c" is now the only count-1 entry.
    assert_eq!(cache.get(&"b"), Some(&2));
    assert_eq!(cache.keys(), vec!["c", "a", "b"]);

    // "c" has the lowest count and is evicted.
    assert_eq!(cache.insert("d", 4), None);
    assert_eq!(cache.get(&"c"), None);
    assert_eq!(cache.len(), 3);
    assert_eq!(cache.keys(), vec!["d", "a", "b"]);

    // "d" (count 1) is evicted next.
    assert_eq!(cache.insert("e", 5), None);
    assert_eq!(cache.get(&"d"), None);
    assert_eq!(cache.keys(), vec!["e", "a", "b"]);

    // Re-inserting an existing key adds a use and returns the old value.
    assert_eq!(cache.insert("e", 50), Some(5));
    assert_eq!(cache.insert("f", 6), None); // evicts "a" (count 2, older than b)
    assert_eq!(cache.get(&"a"), None);
    assert_eq!(cache.get(&"e"), Some(&50));
    assert_eq!(cache.get(&"b"), Some(&2));
    assert_eq!(cache.get(&"f"), Some(&6));
    assert_eq!(cache.len(), 3);
}

#[test]
fn lfu_tie_breaks_by_least_recently_used() {
    // Two entries with the same use count: the older use loses.
    let mut cache = LfuCache::new(2);
    assert_eq!(cache.insert("a", 1), None);
    assert_eq!(cache.insert("b", 2), None);
    assert_eq!(cache.get(&"a"), Some(&1));
    assert_eq!(cache.get(&"b"), Some(&2));
    // Both have 2 uses; "a" was last used before "b".
    assert_eq!(cache.keys(), vec!["a", "b"]);
    assert_eq!(cache.insert("c", 3), None);
    assert_eq!(cache.get(&"a"), None);
    assert_eq!(cache.keys(), vec!["c", "b"]);
    assert_eq!(cache.get(&"b"), Some(&2));

    // Peek and contains do not raise the use count.
    let mut cache = LfuCache::new(2);
    assert_eq!(cache.insert("x", 1), None);
    assert_eq!(cache.insert("y", 2), None);
    assert_eq!(cache.peek(&"x"), Some(&1));
    assert!(cache.contains(&"x"));
    assert_eq!(cache.insert("z", 3), None); // x and y tie at 1 use; x is older
    assert_eq!(cache.get(&"x"), None);
    assert_eq!(cache.keys(), vec!["y", "z"]);
    assert_eq!(cache.get(&"y"), Some(&2));
}

#[test]
fn lfu_unbounded_remove_clear_and_keys_order() {
    let mut cache = LfuCache::new(0);
    assert_eq!(cache.insert("x", 1), None);
    assert_eq!(cache.insert("y", 2), None);
    assert_eq!(cache.insert("z", 3), None);
    assert_eq!(cache.keys(), vec!["x", "y", "z"]);
    assert_eq!(cache.get(&"x"), Some(&1)); // x now has 2 uses
    assert_eq!(cache.keys(), vec!["y", "z", "x"]);
    assert_eq!(cache.insert("w", 4), None); // unbounded: no eviction
    assert_eq!(cache.len(), 4);
    // Count 1 entries first (by recency), then count 2 entries.
    assert_eq!(cache.keys(), vec!["y", "z", "w", "x"]);
    assert_eq!(cache.remove(&"x"), Some(1));
    assert_eq!(cache.remove(&"x"), None);
    assert!(!cache.contains(&"x"));
    assert_eq!(cache.keys(), vec!["y", "z", "w"]);
    cache.clear();
    assert!(cache.is_empty());
    assert_eq!(cache.len(), 0);
    assert_eq!(cache.get(&"missing"), None);
    assert!(cache.keys().is_empty());
}

// ---------------------------------------------------------------------------
// RrCache
// ---------------------------------------------------------------------------

#[test]
fn rr_seed_42_exact_victims() {
    assert_eq!(DEFAULT_SEED, 0x9E37_79B9_7F4A_7C15);
    let mut cache = RrCache::with_seed(3, 42);
    assert_eq!(cache.maxsize(), 3);
    assert_eq!(cache.insert("a", 1), None);
    assert_eq!(cache.insert("b", 2), None);
    assert_eq!(cache.insert("c", 3), None);
    assert_eq!(cache.keys(), vec!["a", "b", "c"]);

    // Draw 1: 0xbdd732262feb6e95 % 3 == 1 -> ring index 1 is "b".
    assert_eq!(cache.insert("d", 4), None);
    assert_eq!(cache.keys(), vec!["a", "c", "d"]);
    assert_eq!(cache.get(&"b"), None);
    assert_eq!(cache.len(), 3);

    // Draw 2: 0x28efe333b266f103 % 3 == 1 -> ring index 1 is "c".
    assert_eq!(cache.insert("e", 5), None);
    assert_eq!(cache.keys(), vec!["a", "d", "e"]);
    assert_eq!(cache.get(&"c"), None);

    // Draw 3: 0x47526757130f9f52 % 3 == 0 -> ring index 0 is "a".
    assert_eq!(cache.insert("f", 6), None);
    assert_eq!(cache.keys(), vec!["d", "e", "f"]);
    assert_eq!(cache.get(&"a"), None);
    assert_eq!(cache.get(&"d"), Some(&4));
    assert_eq!(cache.get(&"e"), Some(&5));
    assert_eq!(cache.get(&"f"), Some(&6));
}

#[test]
fn rr_seed_zero_exact_victims_and_non_drawing_ops() {
    let mut cache = RrCache::with_seed(3, 0);
    assert_eq!(cache.insert("a", 1), None);
    assert_eq!(cache.insert("b", 2), None);
    assert_eq!(cache.insert("c", 3), None);

    // Updating an existing key must not draw a random number or move the key.
    assert_eq!(cache.insert("a", 10), Some(1));
    assert_eq!(cache.keys(), vec!["a", "b", "c"]);

    // Draw 1 (seed 0): 0xe220a8397b1dcdaf % 3 == 1 -> victim "b".
    assert_eq!(cache.insert("d", 4), None);
    assert_eq!(cache.keys(), vec!["a", "c", "d"]);
    assert_eq!(cache.get(&"b"), None);

    // get / peek / contains do not draw.
    assert_eq!(cache.get(&"c"), Some(&3));
    assert_eq!(cache.peek(&"d"), Some(&4));
    assert!(cache.contains(&"a"));

    // Draw 2: 0x6e789e6aa1b965f4 % 3 == 0 -> victim "a".
    assert_eq!(cache.insert("e", 5), None);
    assert_eq!(cache.keys(), vec!["c", "d", "e"]);

    // Draw 3: 0x06c45d188009454f % 3 == 1 -> victim "d" (ring index 1).
    assert_eq!(cache.insert("f", 6), None);
    assert_eq!(cache.keys(), vec!["c", "e", "f"]);
    assert_eq!(cache.get(&"d"), None);
    assert_eq!(cache.get(&"c"), Some(&3));
    assert_eq!(cache.get(&"e"), Some(&5));
    assert_eq!(cache.get(&"f"), Some(&6));
}

#[test]
fn rr_same_seed_is_deterministic_and_new_uses_default_seed() {
    fn run(cache: &mut RrCache<&'static str, i32>) -> (Vec<&'static str>, Vec<&'static str>) {
        let mut victims = Vec::new();
        for (key, value) in [
            ("a", 1),
            ("b", 2),
            ("c", 3),
            ("d", 4),
            ("e", 5),
            ("f", 6),
            ("g", 7),
            ("h", 8),
        ] {
            let before = cache.keys();
            assert_eq!(cache.insert(key, value), None);
            let after = cache.keys();
            for old in before {
                if !after.contains(&old) {
                    victims.push(old);
                }
            }
        }
        (victims, cache.keys())
    }

    let (victims_a, keys_a) = run(&mut RrCache::with_seed(3, 42));
    let (victims_b, keys_b) = run(&mut RrCache::with_seed(3, 42));
    assert_eq!(victims_a, victims_b);
    assert_eq!(keys_a, keys_b);
    // Draw 4: 0x581ce1ff0e4ae394 % 3 == 0 -> "d".
    // Draw 5: 0x09bc585a244823f2 % 3 == 1 -> "f".
    assert_eq!(victims_a, vec!["b", "c", "a", "d", "f"]);
    assert_eq!(keys_a, vec!["e", "g", "h"]);

    // RrCache::new uses DEFAULT_SEED, whose draws begin with
    // 0x6e789e6aa1b965f4 % 3 == 0 (victim "a").
    let (default_victims, default_keys) = run(&mut RrCache::new(3));
    let (seeded_victims, seeded_keys) = run(&mut RrCache::with_seed(3, DEFAULT_SEED));
    assert_eq!(default_victims, seeded_victims);
    assert_eq!(default_keys, seeded_keys);
    assert_eq!(default_victims, vec!["a", "c", "d", "e", "b"]);
    assert_eq!(default_keys, vec!["f", "g", "h"]);

    // A different seed gives a different victim order (seed 7).
    let (seed7_victims, seed7_keys) = run(&mut RrCache::with_seed(3, 7));
    assert_eq!(seed7_victims, vec!["a", "b", "c", "d", "f"]);
    assert_eq!(seed7_keys, vec!["e", "g", "h"]);
    assert_ne!(victims_a, seed7_victims);
}

#[test]
fn rr_update_remove_clear_and_unbounded() {
    let mut cache = RrCache::new(0);
    for i in 0..5 {
        assert_eq!(cache.insert(i, i * 10), None);
    }
    assert_eq!(cache.len(), 5);
    assert_eq!(cache.maxsize(), 0);
    assert_eq!(cache.keys(), vec![0, 1, 2, 3, 4]);
    assert_eq!(cache.get(&2), Some(&20));
    assert_eq!(cache.peek(&3), Some(&30));
    assert!(cache.contains(&4));
    assert_eq!(cache.insert(2, 200), Some(20));
    assert_eq!(cache.get(&2), Some(&200));
    assert_eq!(cache.keys(), vec![0, 1, 2, 3, 4]);
    assert_eq!(cache.remove(&1), Some(10));
    assert_eq!(cache.remove(&1), None);
    assert_eq!(cache.keys(), vec![0, 2, 3, 4]);
    assert_eq!(cache.len(), 4);
    cache.clear();
    assert!(cache.is_empty());
    assert_eq!(cache.len(), 0);
    assert_eq!(cache.get(&0), None);
    assert!(cache.keys().is_empty());
}

// ---------------------------------------------------------------------------
// TtlCache
// ---------------------------------------------------------------------------

#[test]
fn ttl_expiry_boundary() {
    let t0 = Instant::now();
    let at = |millis: u64| t0 + Duration::from_millis(millis);
    let mut cache = TtlCache::new(2, Duration::from_secs(10));
    assert_eq!(cache.maxsize(), 2);
    assert_eq!(cache.ttl(), Duration::from_secs(10));
    assert!(cache.is_empty());

    assert_eq!(cache.insert_at("a", 1, t0), None);
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.peek_at(&"a", at(9_999)), Some(&1));
    assert!(cache.contains_at(&"a", at(9_999)));
    // Exactly ttl is expired.
    assert_eq!(cache.peek_at(&"a", at(10_000)), None);
    assert!(!cache.contains_at(&"a", at(10_000)));
    // peek_at and contains_at do not purge the stored entry.
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.keys(), vec!["a"]);
    // get_at purges the expired entry and returns None.
    assert_eq!(cache.get_at(&"a", at(10_000)), None);
    assert_eq!(cache.len(), 0);
    assert!(cache.is_empty());
    assert!(cache.keys().is_empty());
    // A time before the insertion time is not expired.
    assert_eq!(cache.insert_at("b", 2, at(5_000)), None);
    assert_eq!(cache.peek_at(&"b", at(5_000)), Some(&2));
}

#[test]
fn ttl_lazy_cleanup_and_remove_expired() {
    let t0 = Instant::now();
    let at = |millis: u64| t0 + Duration::from_millis(millis);
    let mut cache = TtlCache::new(5, Duration::from_secs(5));
    assert_eq!(cache.insert_at("a", 1, t0), None);
    assert_eq!(cache.insert_at("b", 2, at(1_000)), None);
    assert_eq!(cache.insert_at("c", 3, at(2_000)), None);
    assert_eq!(cache.keys(), vec!["a", "b", "c"]);

    // At 6s: "a" is 6s old and "b" is 5s old (both expired); "c" is 4s old.
    assert_eq!(cache.remove_expired(at(6_000)), 2);
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.keys(), vec!["c"]);
    assert_eq!(cache.get_at(&"a", at(6_000)), None);
    assert_eq!(cache.get_at(&"b", at(6_000)), None);
    assert_eq!(cache.get_at(&"c", at(6_000)), Some(&3));

    assert_eq!(cache.remove_expired(at(6_000)), 0);
    // remove returns the value even if the entry has expired.
    assert_eq!(cache.remove(&"c"), Some(3));
    assert_eq!(cache.remove(&"c"), None);
    assert!(cache.is_empty());
}

#[test]
fn ttl_eviction_drops_expired_first() {
    let t0 = Instant::now();
    let at = |millis: u64| t0 + Duration::from_millis(millis);
    let mut cache = TtlCache::new(2, Duration::from_secs(10));
    assert_eq!(cache.insert_at("a", 1, t0), None);
    assert_eq!(cache.insert_at("b", 2, at(5_000)), None);

    // At 10s "a" is exactly expired and "b" is alive. The new key "c" must
    // reuse the slot freed by "a", not evict the live "b".
    assert_eq!(cache.insert_at("c", 3, at(10_000)), None);
    assert_eq!(cache.len(), 2);
    assert_eq!(cache.keys(), vec!["b", "c"]);
    assert_eq!(cache.peek_at(&"a", at(10_000)), None);
    assert_eq!(cache.get_at(&"b", at(10_000)), Some(&2));

    // At 11s both "b" (6s) and "c" (1s) are alive; the oldest inserted, "b",
    // is evicted.
    assert_eq!(cache.insert_at("d", 4, at(11_000)), None);
    assert_eq!(cache.len(), 2);
    assert_eq!(cache.keys(), vec!["c", "d"]);
    assert_eq!(cache.get_at(&"b", at(11_000)), None);
    assert_eq!(cache.get_at(&"c", at(11_000)), Some(&3));
    assert_eq!(cache.get_at(&"d", at(11_000)), Some(&4));
}

#[test]
fn ttl_evicts_oldest_when_nothing_expired() {
    let t0 = Instant::now();
    let mut cache = TtlCache::new(2, Duration::from_secs(100));
    assert_eq!(cache.insert_at("a", 1, t0), None);
    assert_eq!(cache.insert_at("b", 2, t0), None);
    assert_eq!(cache.insert_at("c", 3, t0), None);
    assert_eq!(cache.len(), 2);
    assert_eq!(cache.keys(), vec!["b", "c"]);
    assert_eq!(cache.peek_at(&"a", t0), None);
    assert_eq!(cache.get_at(&"a", t0), None);
    assert_eq!(cache.get_at(&"b", t0), Some(&2));
    assert_eq!(cache.get_at(&"c", t0), Some(&3));
}

#[test]
fn ttl_update_existing_key_refreshes_expiry_and_keeps_position() {
    let t0 = Instant::now();
    let at = |millis: u64| t0 + Duration::from_millis(millis);
    let mut cache = TtlCache::new(2, Duration::from_secs(10));
    assert_eq!(cache.insert_at("a", 1, t0), None);
    assert_eq!(cache.insert_at("b", 2, at(1_000)), None);

    // Re-insert "a" at 4s: returns old value, restarts its TTL, keeps position.
    assert_eq!(cache.insert_at("a", 10, at(4_000)), Some(1));
    assert_eq!(cache.len(), 2);
    assert_eq!(cache.keys(), vec!["a", "b"]);

    // At 11s "b" (age 10s) is expired; "a" (age 7s) is alive.
    assert_eq!(cache.get_at(&"b", at(11_000)), None);
    assert_eq!(cache.peek_at(&"a", at(11_000)), Some(&10));
    assert_eq!(cache.len(), 1);

    // "c" fits without evicting "a".
    assert_eq!(cache.insert_at("c", 3, at(12_000)), None);
    assert_eq!(cache.keys(), vec!["a", "c"]);
    assert_eq!(cache.get_at(&"a", at(12_000)), Some(&10));
    // "a" expires at 14s (4s + 10s); "c" was inserted at 12s.
    assert_eq!(cache.get_at(&"a", at(13_999)), Some(&10));
    assert_eq!(cache.get_at(&"a", at(14_000)), None);
    assert_eq!(cache.get_at(&"c", at(14_000)), Some(&3));
}

#[test]
fn ttl_insert_over_expired_same_key_returns_old_value() {
    let t0 = Instant::now();
    let at = |millis: u64| t0 + Duration::from_millis(millis);
    let mut cache = TtlCache::new(2, Duration::from_secs(5));
    assert_eq!(cache.insert_at("a", 1, t0), None);
    assert_eq!(cache.peek_at(&"a", at(6_000)), None); // expired, still stored

    // Re-inserting the same key replaces the stored expired entry.
    assert_eq!(cache.insert_at("a", 2, at(6_000)), Some(1));
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.keys(), vec!["a"]);
    assert_eq!(cache.get_at(&"a", at(10_999)), Some(&2));
    assert_eq!(cache.get_at(&"a", at(11_000)), None);
    assert!(cache.is_empty());
}

#[test]
fn ttl_zero_ttl_expires_immediately() {
    let t0 = Instant::now();
    let mut cache = TtlCache::new(2, Duration::ZERO);
    assert_eq!(cache.insert_at("a", 1, t0), None);
    assert_eq!(cache.peek_at(&"a", t0), None);
    assert!(!cache.contains_at(&"a", t0));
    assert_eq!(cache.get_at(&"a", t0), None);
    assert!(cache.is_empty());

    // Expired entries are purged when an insert overflows the cache: adding a
    // third entry to the full cache removes both expired entries first, so no
    // live eviction is needed and only the new entry remains.
    assert_eq!(cache.insert_at("a", 1, t0), None);
    assert_eq!(cache.insert_at("b", 2, t0), None);
    assert_eq!(cache.len(), 2); // full; expired entries are not purged yet
    assert_eq!(cache.insert_at("c", 3, t0), None);
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.keys(), vec!["c"]);
    assert_eq!(cache.get_at(&"c", t0), None);
}

#[test]
fn ttl_zero_maxsize_is_unbounded() {
    let t0 = Instant::now();
    let at = |millis: u64| t0 + Duration::from_millis(millis);
    let mut cache = TtlCache::new(0, Duration::from_secs(10));
    assert_eq!(cache.maxsize(), 0);
    for i in 0..5 {
        assert_eq!(cache.insert_at(i, i * 10, t0), None);
    }
    assert_eq!(cache.len(), 5);
    assert_eq!(cache.keys(), vec![0, 1, 2, 3, 4]);
    // No eviction even when adding more entries.
    assert_eq!(cache.insert_at(10, 100, at(1_000)), None);
    assert_eq!(cache.len(), 6);
    assert_eq!(cache.peek_at(&0, at(1_000)), Some(&0));

    // Entries 0..=4 are 10s old at 10s and expire; entry 10 is 9s old.
    assert_eq!(cache.remove_expired(at(10_000)), 5);
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.keys(), vec![10]);
    assert_eq!(cache.get_at(&10, at(10_000)), Some(&100));
    // Without eviction pressure, expired entries are only purged by lookups
    // or remove_expired. Entry 10 expires at 11s; entry 20 is inserted at 15s.
    assert_eq!(cache.insert_at(20, 200, at(15_000)), None);
    assert_eq!(cache.len(), 2); // entry 10 is expired but still stored
    assert_eq!(cache.keys(), vec![10, 20]);
    assert_eq!(cache.remove_expired(at(19_999)), 1);
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.keys(), vec![20]);
    assert_eq!(cache.remove_expired(at(24_999)), 0); // entry 20 is still alive
    assert_eq!(cache.remove_expired(at(25_000)), 1); // exactly ttl after 15s
    assert!(cache.is_empty());
}

#[test]
fn ttl_plain_methods_delegate_to_now() {
    let mut cache = TtlCache::new(2, Duration::from_secs(3_600));
    assert!(cache.is_empty());
    assert_eq!(cache.insert("a", 1), None);
    assert_eq!(cache.insert("b", 2), None);
    assert_eq!(cache.peek(&"a"), Some(&1));
    assert!(cache.contains(&"a"));
    assert_eq!(cache.get(&"a"), Some(&1));
    assert_eq!(cache.insert("c", 3), None); // evicts "a"
    assert_eq!(cache.len(), 2);
    assert!(!cache.contains(&"a"));
    assert_eq!(cache.keys(), vec!["b", "c"]);
    assert_eq!(cache.get(&"b"), Some(&2));
    assert_eq!(cache.get(&"c"), Some(&3));
    assert_eq!(cache.remove(&"b"), Some(2));
    assert_eq!(cache.remove(&"b"), None);
    cache.clear();
    assert!(cache.is_empty());
    assert_eq!(cache.len(), 0);
    assert_eq!(cache.insert("d", 4), None);
    assert!(cache.contains(&"d"));
    assert_eq!(cache.get(&"d"), Some(&4));
}

#[test]
fn lru_order_survives_remove_middle_and_slot_reuse() {
    let mut cache = LruCache::new(3);
    for (key, value) in [("a", 1), ("b", 2), ("c", 3)] {
        assert_eq!(cache.insert(key, value), None);
    }
    assert_eq!(cache.remove(&"b"), Some(2));
    assert_eq!(cache.keys(), vec!["a", "c"]);
    assert_eq!(cache.get(&"a"), Some(&1));
    assert_eq!(cache.keys(), vec!["c", "a"]);
    assert_eq!(cache.insert("d", 4), None);
    assert_eq!(cache.keys(), vec!["c", "a", "d"]);
    assert_eq!(cache.insert("e", 5), None); // evicts "c"
    assert_eq!(cache.keys(), vec!["a", "d", "e"]);
    assert_eq!(cache.remove(&"d"), Some(4));
    assert_eq!(cache.insert("f", 6), None);
    assert_eq!(cache.keys(), vec!["a", "e", "f"]);
    assert_eq!(cache.insert("a", 10), Some(1)); // update moves "a" to newest
    assert_eq!(cache.keys(), vec!["e", "f", "a"]);
    assert_eq!(cache.remove(&"a"), Some(10));
    assert_eq!(cache.remove(&"f"), Some(6));
    assert_eq!(cache.keys(), vec!["e"]);
    cache.clear();
    assert!(cache.is_empty());
    assert_eq!(cache.insert("x", 7), None);
    assert_eq!(cache.keys(), vec!["x"]);
}

#[test]
fn mru_order_survives_remove_middle_and_slot_reuse() {
    let mut cache = MruCache::new(3);
    for (key, value) in [("a", 1), ("b", 2), ("c", 3)] {
        assert_eq!(cache.insert(key, value), None);
    }
    assert_eq!(cache.remove(&"b"), Some(2));
    assert_eq!(cache.get(&"a"), Some(&1));
    assert_eq!(cache.keys(), vec!["c", "a"]);
    assert_eq!(cache.insert("d", 4), None);
    assert_eq!(cache.insert("e", 5), None); // evicts most recent "d"
    assert_eq!(cache.keys(), vec!["c", "a", "e"]);
    assert_eq!(cache.insert("a", 10), Some(1));
    assert_eq!(cache.insert("f", 6), None); // evicts updated "a"
    assert_eq!(cache.keys(), vec!["c", "e", "f"]);
    assert_eq!(cache.remove(&"c"), Some(3));
    assert_eq!(cache.remove(&"f"), Some(6));
    assert_eq!(cache.keys(), vec!["e"]);
    let cloned = cache.clone();
    assert_eq!(cache.insert("g", 7), None);
    assert_eq!(cache.keys(), vec!["e", "g"]);
    assert_eq!(cloned.keys(), vec!["e"]);
}

#[test]
fn ttl_remove_expired_keeps_live_order_and_reports_count() {
    let t0 = Instant::now();
    let at = |millis: u64| t0 + Duration::from_millis(millis);
    let mut cache = TtlCache::new(4, Duration::from_secs(5));
    assert_eq!(cache.insert_at("a", 1, t0), None);
    assert_eq!(cache.insert_at("b", 2, at(2_000)), None);
    assert_eq!(cache.insert_at("c", 3, at(5_000)), None);
    assert_eq!(cache.insert_at("d", 4, at(7_000)), None);
    assert_eq!(cache.remove_expired(at(7_000)), 2); // a and b expired
    assert_eq!(cache.len(), 2);
    assert_eq!(cache.keys(), vec!["c", "d"]);
    assert_eq!(cache.get_at(&"c", at(9_999)), Some(&3));
    assert_eq!(cache.get_at(&"c", at(10_000)), None);
    assert_eq!(cache.keys(), vec!["d"]);
    assert_eq!(cache.remove_expired(at(7_000)), 0);
    assert_eq!(cache.insert_at("e", 5, at(7_000)), None);
    assert_eq!(cache.keys(), vec!["d", "e"]);
}

#[test]
fn lru_and_mru_match_reference_order_under_mixed_operations() {
    fn model_insert(model: &mut Vec<(i32, i32)>, key: i32, value: i32, cap: usize, mru: bool) {
        if let Some(pos) = model.iter().position(|(stored, _)| *stored == key) {
            model.remove(pos);
            model.push((key, value));
            return;
        }
        if model.len() >= cap {
            if mru {
                model.pop();
            } else {
                model.remove(0);
            }
        }
        model.push((key, value));
    }

    fn model_touch(model: &mut Vec<(i32, i32)>, key: i32) -> Option<i32> {
        let pos = model.iter().position(|(stored, _)| *stored == key)?;
        let entry = model.remove(pos);
        model.push(entry);
        Some(entry.1)
    }

    let mut lru = LruCache::new(4);
    let mut lru_model: Vec<(i32, i32)> = Vec::new();
    let mut mru = MruCache::new(4);
    let mut mru_model: Vec<(i32, i32)> = Vec::new();
    for step in 0..400i32 {
        let key = (step * 37) % 13;
        match step % 7 {
            0 => {
                assert_eq!(
                    lru.remove(&key),
                    lru_model
                        .iter()
                        .position(|(k, _)| *k == key)
                        .map(|pos| lru_model.remove(pos).1)
                );
                assert_eq!(
                    mru.remove(&key),
                    mru_model
                        .iter()
                        .position(|(k, _)| *k == key)
                        .map(|pos| mru_model.remove(pos).1)
                );
            }
            1..=3 => {
                assert_eq!(
                    lru.insert(key, step),
                    lru_model.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
                );
                model_insert(&mut lru_model, key, step, 4, false);
                assert_eq!(
                    mru.insert(key, step),
                    mru_model.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
                );
                model_insert(&mut mru_model, key, step, 4, true);
            }
            _ => {
                assert_eq!(lru.get(&key).copied(), model_touch(&mut lru_model, key));
                assert_eq!(mru.get(&key).copied(), model_touch(&mut mru_model, key));
            }
        }
        assert_eq!(
            lru.keys(),
            lru_model.iter().map(|(k, _)| *k).collect::<Vec<_>>()
        );
        assert_eq!(
            mru.keys(),
            mru_model.iter().map(|(k, _)| *k).collect::<Vec<_>>()
        );
        assert_eq!(lru.len(), lru_model.len());
        assert_eq!(mru.len(), mru_model.len());
    }
}

#[test]
fn rr_clear_keeps_generator_state() {
    let mut cache = RrCache::with_seed(3, 42);
    for key in ["a", "b", "c", "d", "e"] {
        assert_eq!(cache.insert(key, key.len() as i32), None);
    }
    // Draws 1 and 2 evicted "b", then "c".
    assert_eq!(cache.keys(), vec!["a", "d", "e"]);
    cache.clear();
    assert!(cache.is_empty());
    for key in ["a", "b", "c"] {
        assert_eq!(cache.insert(key, 0), None);
    }
    // The preserved state uses draw 3 (ring index 0 -> "a"), not draw 1
    // (ring index 1 -> "b").
    assert_eq!(cache.insert("d", 4), None);
    assert_eq!(cache.keys(), vec!["b", "c", "d"]);
}
