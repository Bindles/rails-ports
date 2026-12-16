#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Bounded in-memory caches shaped like the Python `cachetools` package.
//!
//! Six cache types share one inherent API: [`FifoCache`], [`LruCache`],
//! [`LfuCache`], [`MruCache`], [`RrCache`] and [`TtlCache`]. A `maxsize` of `0`
//! means "unbounded". `insert` returns the previous value when the same key
//! was already present. Keys need `Eq + Hash + Clone`.
//!
//! ```
//! use cachetools::{FifoCache, LruCache};
//!
//! let mut fifo = FifoCache::new(2);
//! assert_eq!(fifo.insert("a", 1), None);
//! assert_eq!(fifo.insert("b", 2), None);
//! assert_eq!(fifo.insert("c", 3), None); // evicts "a"
//! assert_eq!(fifo.keys(), vec!["b", "c"]);
//!
//! let mut lru = LruCache::new(2);
//! lru.insert("a", 1);
//! lru.insert("b", 2);
//! assert_eq!(lru.get(&"a"), Some(&1)); // "a" becomes most recently used
//! assert_eq!(lru.insert("c", 3), None); // evicts "b"
//! assert!(!lru.contains(&"b"));
//! assert_eq!(lru.keys(), vec!["a", "c"]);
//! ```
//!
//! # Key order
//!
//! `keys()` returns keys in a deterministic order documented on each type:
//! eviction priority (next victim first) for `LruCache`, `LfuCache` and
//! `TtlCache`; oldest insertion first for `FifoCache` and `RrCache` (for
//! `MruCache` the next victim is the *last* element).
//!
//! # Limits
//!
//! - No `@cached` / `@cachedmethod` decorators, no `Cache` trait object and no
//!   `count` / `timer` statistics hooks.
//! - Caches use `std::collections::HashMap`; there is no custom mapping hook.
//! - `get` needs `&mut self` on the caches that record uses (LRU, LFU, MRU).
//!   `peek` and `contains` never change recency or use counts.

use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::time::{Duration, Instant};

/// A first-in, first-out cache. When full, the oldest inserted key is evicted.
///
/// Updating an existing key replaces its value in place and keeps its original
/// insertion position. [`keys`](FifoCache::keys) returns keys from oldest to
/// newest insertion.
///
/// ```
/// use cachetools::FifoCache;
///
/// let mut cache = FifoCache::new(2);
/// assert_eq!(cache.insert("a", 1), None);
/// assert_eq!(cache.insert("b", 2), None);
/// assert_eq!(cache.insert("a", 10), Some(1)); // position of "a" does not change
/// assert_eq!(cache.insert("c", 3), None); // evicts "a"
/// assert_eq!(cache.get(&"a"), None);
/// assert_eq!(cache.keys(), vec!["b", "c"]);
/// ```
#[derive(Debug, Clone)]
pub struct FifoCache<K, V> {
    maxsize: usize,
    map: HashMap<K, V>,
    order: VecDeque<K>,
}

impl<K: Eq + Hash + Clone, V> FifoCache<K, V> {
    /// Creates an empty cache that holds at most `maxsize` entries (`0` means
    /// unbounded).
    pub fn new(maxsize: usize) -> FifoCache<K, V> {
        FifoCache {
            maxsize,
            map: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    /// Returns the configured capacity (`0` means unbounded).
    pub fn maxsize(&self) -> usize {
        self.maxsize
    }

    /// Returns the number of stored entries.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Returns `true` when the cache holds no entries.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Returns `true` when `key` is stored. Does not count as a use.
    pub fn contains(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    /// Returns a reference to the value stored for `key`. Does not change the
    /// eviction order.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        self.map.get(key)
    }

    /// Returns a reference to the value stored for `key` without changing the
    /// cache.
    pub fn peek(&self, key: &K) -> Option<&V> {
        self.map.get(key)
    }

    /// Inserts `value` for `key`.
    ///
    /// Updating an existing key replaces the value in place and keeps the
    /// original insertion position, returning the old value. A new key on a
    /// full cache evicts the oldest inserted entry and returns `None`.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if let Some(slot) = self.map.get_mut(&key) {
            return Some(std::mem::replace(slot, value));
        }
        if self.maxsize > 0 && self.map.len() >= self.maxsize {
            if let Some(oldest) = self.order.pop_front() {
                self.map.remove(&oldest);
            }
        }
        self.order.push_back(key.clone());
        self.map.insert(key, value);
        None
    }

    /// Removes `key` and returns its value, if present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let removed = self.map.remove(key);
        if removed.is_some() {
            self.order.retain(|stored| stored != key);
        }
        removed
    }

    /// Removes all entries.
    pub fn clear(&mut self) {
        self.map.clear();
        self.order.clear();
    }

    /// Returns the stored keys from oldest to newest insertion.
    pub fn keys(&self) -> Vec<K> {
        self.order.iter().cloned().collect()
    }
}

#[derive(Debug, Clone)]
struct RecencyNode<K, V> {
    key: K,
    value: V,
    prev: Option<usize>,
    next: Option<usize>,
}

#[derive(Debug, Clone)]
struct RecencyStore<K, V> {
    map: HashMap<K, usize>,
    nodes: Vec<Option<RecencyNode<K, V>>>,
    free: Vec<usize>,
    head: Option<usize>,
    tail: Option<usize>,
}

impl<K: Eq + Hash + Clone, V> RecencyStore<K, V> {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
            nodes: Vec::new(),
            free: Vec::new(),
            head: None,
            tail: None,
        }
    }

    fn len(&self) -> usize {
        self.map.len()
    }

    fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    fn contains(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    fn detach(&mut self, index: usize) -> RecencyNode<K, V> {
        let node = self.nodes[index].take().expect("cache node must exist");
        match node.prev {
            Some(prev) => {
                self.nodes[prev].as_mut().expect("previous cache node").next = node.next;
            }
            None => self.head = node.next,
        }
        match node.next {
            Some(next) => {
                self.nodes[next].as_mut().expect("next cache node").prev = node.prev;
            }
            None => self.tail = node.prev,
        }
        node
    }

    fn attach_tail(&mut self, index: usize, mut node: RecencyNode<K, V>) {
        node.prev = self.tail;
        node.next = None;
        if let Some(tail) = self.tail {
            self.nodes[tail].as_mut().expect("tail cache node").next = Some(index);
        } else {
            self.head = Some(index);
        }
        self.tail = Some(index);
        self.nodes[index] = Some(node);
    }

    fn move_to_tail(&mut self, index: usize) {
        if self.tail == Some(index) {
            return;
        }
        let node = self.detach(index);
        self.attach_tail(index, node);
    }

    fn get(&mut self, key: &K) -> Option<&V> {
        let &index = self.map.get(key)?;
        self.move_to_tail(index);
        self.nodes[index].as_ref().map(|node| &node.value)
    }

    fn peek(&self, key: &K) -> Option<&V> {
        let index = *self.map.get(key)?;
        self.nodes[index].as_ref().map(|node| &node.value)
    }

    fn remove_node(&mut self, index: usize) -> RecencyNode<K, V> {
        let node = self.detach(index);
        self.free.push(index);
        node
    }

    fn evict(&mut self, from_tail: bool) {
        let victim = if from_tail {
            self.tail.or(self.head)
        } else {
            self.head.or(self.tail)
        };
        if let Some(index) = victim {
            let node = self.remove_node(index);
            self.map.remove(&node.key);
        }
    }

    fn insert(&mut self, key: K, value: V, maxsize: usize, evict_most_recent: bool) -> Option<V> {
        if let Some(&index) = self.map.get(&key) {
            self.move_to_tail(index);
            let node = self.nodes[index].as_mut().expect("cache node must exist");
            return Some(std::mem::replace(&mut node.value, value));
        }
        if maxsize > 0 && self.map.len() >= maxsize {
            self.evict(evict_most_recent);
        }
        let index = self.free.pop().unwrap_or(self.nodes.len());
        if index == self.nodes.len() {
            self.nodes.push(None);
        }
        self.map.insert(key.clone(), index);
        self.attach_tail(
            index,
            RecencyNode {
                key,
                value,
                prev: None,
                next: None,
            },
        );
        None
    }

    fn remove(&mut self, key: &K) -> Option<V> {
        let index = self.map.remove(key)?;
        Some(self.remove_node(index).value)
    }

    fn clear(&mut self) {
        self.map.clear();
        self.nodes.clear();
        self.free.clear();
        self.head = None;
        self.tail = None;
    }

    fn keys(&self) -> Vec<K> {
        let mut keys = Vec::with_capacity(self.map.len());
        let mut next = self.head;
        while let Some(index) = next {
            let node = self.nodes[index].as_ref().expect("cache node must exist");
            keys.push(node.key.clone());
            next = node.next;
        }
        keys
    }
}

/// A least-recently-used cache. When full, the least recently used key is
/// evicted.
///
/// `get`, `insert` of an existing key, and `insert` of a new key all count as
/// uses; `peek` and `contains` do not. [`keys`](LruCache::keys) returns keys
/// from least recently used (the next victim) to most recently used.
///
/// ```
/// use cachetools::LruCache;
///
/// let mut cache = LruCache::new(2);
/// assert_eq!(cache.insert("a", 1), None);
/// assert_eq!(cache.insert("b", 2), None);
/// assert_eq!(cache.get(&"a"), Some(&1));
/// assert_eq!(cache.insert("c", 3), None); // evicts "b"
/// assert_eq!(cache.get(&"b"), None);
/// assert_eq!(cache.keys(), vec!["a", "c"]);
/// ```
#[derive(Debug, Clone)]
pub struct LruCache<K, V> {
    maxsize: usize,
    store: RecencyStore<K, V>,
}

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    /// Creates an empty cache that holds at most `maxsize` entries (`0` means
    /// unbounded).
    pub fn new(maxsize: usize) -> LruCache<K, V> {
        LruCache {
            maxsize,
            store: RecencyStore::new(),
        }
    }

    /// Returns the configured capacity (`0` means unbounded).
    pub fn maxsize(&self) -> usize {
        self.maxsize
    }

    /// Returns the number of stored entries.
    pub fn len(&self) -> usize {
        self.store.len()
    }

    /// Returns `true` when the cache holds no entries.
    pub fn is_empty(&self) -> bool {
        self.store.is_empty()
    }

    /// Returns `true` when `key` is stored. Does not count as a use.
    pub fn contains(&self, key: &K) -> bool {
        self.store.contains(key)
    }

    /// Returns a reference to the value stored for `key` and marks `key` as
    /// most recently used.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        self.store.get(key)
    }

    /// Returns a reference to the value stored for `key` without marking it as
    /// used.
    pub fn peek(&self, key: &K) -> Option<&V> {
        self.store.peek(key)
    }

    /// Inserts `value` for `key` and marks it as most recently used.
    ///
    /// Updating an existing key replaces the value and returns the old value.
    /// A new key on a full cache evicts the least recently used entry and
    /// returns `None`.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.store.insert(key, value, self.maxsize, false)
    }

    /// Removes `key` and returns its value, if present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.store.remove(key)
    }

    /// Removes all entries.
    pub fn clear(&mut self) {
        self.store.clear();
    }

    /// Returns the stored keys from least recently used (the next victim) to
    /// most recently used.
    pub fn keys(&self) -> Vec<K> {
        self.store.keys()
    }
}

/// A most-recently-used cache. When full, the most recently used key is
/// evicted.
///
/// `get`, `insert` of an existing key, and `insert` of a new key all count as
/// uses; `peek` and `contains` do not. [`keys`](MruCache::keys) returns keys
/// from least recently used to most recently used, so the next victim is the
/// last element.
///
/// ```
/// use cachetools::MruCache;
///
/// let mut cache = MruCache::new(2);
/// assert_eq!(cache.insert("a", 1), None);
/// assert_eq!(cache.insert("b", 2), None);
/// assert_eq!(cache.get(&"a"), Some(&1)); // "a" is now the most recently used
/// assert_eq!(cache.insert("c", 3), None); // evicts "a", not "b"
/// assert_eq!(cache.get(&"a"), None);
/// assert_eq!(cache.keys(), vec!["b", "c"]);
/// ```
#[derive(Debug, Clone)]
pub struct MruCache<K, V> {
    maxsize: usize,
    store: RecencyStore<K, V>,
}

impl<K: Eq + Hash + Clone, V> MruCache<K, V> {
    /// Creates an empty cache that holds at most `maxsize` entries (`0` means
    /// unbounded).
    pub fn new(maxsize: usize) -> MruCache<K, V> {
        MruCache {
            maxsize,
            store: RecencyStore::new(),
        }
    }

    /// Returns the configured capacity (`0` means unbounded).
    pub fn maxsize(&self) -> usize {
        self.maxsize
    }

    /// Returns the number of stored entries.
    pub fn len(&self) -> usize {
        self.store.len()
    }

    /// Returns `true` when the cache holds no entries.
    pub fn is_empty(&self) -> bool {
        self.store.is_empty()
    }

    /// Returns `true` when `key` is stored. Does not count as a use.
    pub fn contains(&self, key: &K) -> bool {
        self.store.contains(key)
    }

    /// Returns a reference to the value stored for `key` and marks `key` as
    /// most recently used.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        self.store.get(key)
    }

    /// Returns a reference to the value stored for `key` without marking it as
    /// used.
    pub fn peek(&self, key: &K) -> Option<&V> {
        self.store.peek(key)
    }

    /// Inserts `value` for `key` and marks it as most recently used.
    ///
    /// Updating an existing key replaces the value and returns the old value.
    /// A new key on a full cache evicts the most recently used entry and
    /// returns `None`.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.store.insert(key, value, self.maxsize, true)
    }

    /// Removes `key` and returns its value, if present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.store.remove(key)
    }

    /// Removes all entries.
    pub fn clear(&mut self) {
        self.store.clear();
    }

    /// Returns the stored keys from least recently used to most recently used
    /// (the next victim is the last key).
    pub fn keys(&self) -> Vec<K> {
        self.store.keys()
    }
}

#[derive(Debug, Clone)]
struct LfuEntry<V> {
    value: V,
    uses: u64,
    last_used: u64,
}

/// A least-frequently-used cache. When full, the key with the lowest use count
/// is evicted; ties go to the least recently used key.
///
/// Every new insert starts with a use count of 1. `get` and `insert` of an
/// existing key add one use; `peek` and `contains` do not. Use counts
/// saturate at `u64::MAX`. [`keys`](LfuCache::keys) returns keys in eviction
/// priority order: lowest use count first, ties least recently used first.
///
/// ```
/// use cachetools::LfuCache;
///
/// let mut cache = LfuCache::new(2);
/// assert_eq!(cache.insert("a", 1), None);
/// assert_eq!(cache.insert("b", 2), None);
/// assert_eq!(cache.get(&"a"), Some(&1)); // "a" has 2 uses, "b" has 1
/// assert_eq!(cache.insert("c", 3), None); // evicts "b"
/// assert_eq!(cache.get(&"b"), None);
/// assert_eq!(cache.keys(), vec!["c", "a"]);
/// ```
#[derive(Debug, Clone)]
pub struct LfuCache<K, V> {
    maxsize: usize,
    map: HashMap<K, LfuEntry<V>>,
    tick: u64,
}

impl<K: Eq + Hash + Clone, V> LfuCache<K, V> {
    /// Creates an empty cache that holds at most `maxsize` entries (`0` means
    /// unbounded).
    pub fn new(maxsize: usize) -> LfuCache<K, V> {
        LfuCache {
            maxsize,
            map: HashMap::new(),
            tick: 0,
        }
    }

    fn next_tick(&mut self) -> u64 {
        let tick = self.tick;
        self.tick = self.tick.wrapping_add(1);
        tick
    }

    /// Returns the configured capacity (`0` means unbounded).
    pub fn maxsize(&self) -> usize {
        self.maxsize
    }

    /// Returns the number of stored entries.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Returns `true` when the cache holds no entries.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Returns `true` when `key` is stored. Does not count as a use.
    pub fn contains(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    /// Returns a reference to the value stored for `key` and adds one use.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let tick = self.next_tick();
        match self.map.get_mut(key) {
            Some(entry) => {
                entry.uses = entry.uses.saturating_add(1);
                entry.last_used = tick;
                Some(&entry.value)
            }
            None => None,
        }
    }

    /// Returns a reference to the value stored for `key` without adding a use.
    pub fn peek(&self, key: &K) -> Option<&V> {
        self.map.get(key).map(|entry| &entry.value)
    }

    /// Inserts `value` for `key`.
    ///
    /// Updating an existing key replaces the value, adds one use and returns
    /// the old value. A new key starts with one use; on a full cache it evicts
    /// the entry with the lowest use count (ties: least recently used) and
    /// returns `None`.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let tick = self.next_tick();
        if let Some(entry) = self.map.get_mut(&key) {
            entry.uses = entry.uses.saturating_add(1);
            entry.last_used = tick;
            return Some(std::mem::replace(&mut entry.value, value));
        }
        if self.maxsize > 0 && self.map.len() >= self.maxsize {
            if let Some(victim) = self
                .map
                .iter()
                .min_by_key(|(_, entry)| (entry.uses, entry.last_used))
                .map(|(stored, _)| stored.clone())
            {
                self.map.remove(&victim);
            }
        }
        self.map.insert(
            key,
            LfuEntry {
                value,
                uses: 1,
                last_used: tick,
            },
        );
        None
    }

    /// Removes `key` and returns its value, if present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.map.remove(key).map(|entry| entry.value)
    }

    /// Removes all entries.
    pub fn clear(&mut self) {
        self.map.clear();
    }

    /// Returns the stored keys in eviction priority order (next victim first):
    /// lowest use count first, ties least recently used first.
    pub fn keys(&self) -> Vec<K> {
        let mut entries: Vec<(&K, &LfuEntry<V>)> = self.map.iter().collect();
        entries.sort_by_key(|(_, entry)| (entry.uses, entry.last_used));
        entries.into_iter().map(|(key, _)| key.clone()).collect()
    }
}

/// Seed used by [`RrCache::new`]: `0x9E3779B97F4A7C15`.
pub const DEFAULT_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// A random-replacement cache. When full, a pseudo-random existing key is
/// evicted and the new key is appended to the ring.
///
/// Randomness comes from a deterministic SplitMix64 generator owned by the
/// cache (no OS entropy): starting from `state = seed`, each draw adds the
/// constant `0x9E3779B97F4A7C15` with wrapping arithmetic, then applies the
/// SplitMix64 mixing steps
/// `z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9`,
/// `z = (z ^ (z >> 27)) * 0x94D049BB133111EB`,
/// `z = z ^ (z >> 31)` (all multiplications wrap modulo 2^64). The victim is
/// at index `draw % len` of the ring. A seed of `0` is valid.
///
/// `get`, `peek`, `contains` and updates of an existing key never draw a
/// random number. [`keys`](RrCache::keys) returns the ring in insertion order
/// (oldest first).
///
/// ```
/// use cachetools::RrCache;
///
/// let mut cache_a = RrCache::with_seed(3, 42);
/// let mut cache_b = RrCache::with_seed(3, 42);
/// for cache in [&mut cache_a, &mut cache_b] {
///     assert_eq!(cache.insert("a", 1), None);
///     assert_eq!(cache.insert("b", 2), None);
///     assert_eq!(cache.insert("c", 3), None);
///     assert_eq!(cache.insert("d", 4), None); // same seed, same victim: "b"
/// }
/// assert_eq!(cache_a.keys(), vec!["a", "c", "d"]);
/// assert_eq!(cache_a.keys(), cache_b.keys());
/// ```
#[derive(Debug, Clone)]
pub struct RrCache<K, V> {
    maxsize: usize,
    map: HashMap<K, V>,
    order: Vec<K>,
    state: u64,
}

impl<K: Eq + Hash + Clone, V> RrCache<K, V> {
    /// Creates an empty cache with capacity `maxsize` (`0` means unbounded)
    /// and the generator seeded with [`DEFAULT_SEED`].
    pub fn new(maxsize: usize) -> RrCache<K, V> {
        RrCache::with_seed(maxsize, DEFAULT_SEED)
    }

    /// Creates an empty cache with capacity `maxsize` (`0` means unbounded)
    /// and the generator seeded with `seed`.
    pub fn with_seed(maxsize: usize, seed: u64) -> RrCache<K, V> {
        RrCache {
            maxsize,
            map: HashMap::new(),
            order: Vec::new(),
            state: seed,
        }
    }

    fn next_random(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Returns the configured capacity (`0` means unbounded).
    pub fn maxsize(&self) -> usize {
        self.maxsize
    }

    /// Returns the number of stored entries.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Returns `true` when the cache holds no entries.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Returns `true` when `key` is stored. Does not draw a random number.
    pub fn contains(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    /// Returns a reference to the value stored for `key`. Does not change the
    /// ring or the generator state.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        self.map.get(key)
    }

    /// Returns a reference to the value stored for `key` without changing the
    /// cache.
    pub fn peek(&self, key: &K) -> Option<&V> {
        self.map.get(key)
    }

    /// Inserts `value` for `key`.
    ///
    /// Updating an existing key replaces the value in place and keeps its ring
    /// position, returning the old value. A new key on a full cache evicts one
    /// pseudo-random existing key and returns `None`.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if let Some(slot) = self.map.get_mut(&key) {
            return Some(std::mem::replace(slot, value));
        }
        if self.maxsize > 0 && self.map.len() >= self.maxsize {
            let len = self.order.len();
            if len > 0 {
                let draw = self.next_random();
                let index = (draw % len as u64) as usize;
                let victim = self.order.remove(index);
                self.map.remove(&victim);
            }
        }
        self.order.push(key.clone());
        self.map.insert(key, value);
        None
    }

    /// Removes `key` and returns its value, if present. Does not draw a random
    /// number.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let removed = self.map.remove(key);
        if removed.is_some() {
            self.order.retain(|stored| stored != key);
        }
        removed
    }

    /// Removes all entries. The generator state is kept as it is.
    pub fn clear(&mut self) {
        self.map.clear();
        self.order.clear();
    }

    /// Returns the stored keys in ring (insertion) order, oldest first.
    pub fn keys(&self) -> Vec<K> {
        self.order.clone()
    }
}

#[derive(Debug, Clone)]
struct TtlEntry<V> {
    value: V,
    inserted_at: Instant,
}

/// A first-in, first-out cache with a time-to-live per entry, shaped like
/// `cachetools.TTLCache`.
///
/// An entry expires when `now.saturating_duration_since(inserted_at) >= ttl`
/// (exactly `ttl` is expired). Expired entries are removed lazily by lookups
/// (`get`, `get_at`, `peek`, `peek_at`, `contains`, `contains_at`) and by
/// [`remove_expired`](TtlCache::remove_expired). When a new insert would
/// overflow the cache, all expired entries are dropped first and only then, if
/// the cache is still full, is the oldest inserted live entry evicted.
///
/// Updating an existing key replaces the value, resets its insertion time to
/// the new `now` (so its TTL starts again), keeps its original queue position
/// and returns the old value. [`len`](TtlCache::len), [`is_empty`](TtlCache::is_empty)
/// and [`keys`](TtlCache::keys) report stored entries, including expired ones
/// that no lookup has purged yet. A `maxsize` of `0` means unbounded. A `ttl`
/// of [`Duration::ZERO`] expires every entry immediately.
///
/// ```
/// use cachetools::TtlCache;
/// use std::time::{Duration, Instant};
///
/// let t0 = Instant::now();
/// let mut cache = TtlCache::new(2, Duration::from_secs(10));
/// assert_eq!(cache.insert_at("a", 1, t0), None);
/// assert_eq!(cache.get_at(&"a", t0 + Duration::from_secs(9)), Some(&1));
/// assert_eq!(cache.get_at(&"a", t0 + Duration::from_secs(10)), None); // expired
/// assert!(cache.is_empty());
/// ```
#[derive(Debug, Clone)]
pub struct TtlCache<K, V> {
    maxsize: usize,
    ttl: Duration,
    map: HashMap<K, TtlEntry<V>>,
    order: VecDeque<K>,
}

impl<K: Eq + Hash + Clone, V> TtlCache<K, V> {
    /// Creates an empty cache that holds at most `maxsize` entries (`0` means
    /// unbounded) and expires entries after `ttl`.
    pub fn new(maxsize: usize, ttl: Duration) -> TtlCache<K, V> {
        TtlCache {
            maxsize,
            ttl,
            map: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    fn is_expired_at(inserted_at: Instant, ttl: Duration, now: Instant) -> bool {
        now.saturating_duration_since(inserted_at) >= ttl
    }

    /// Returns the configured capacity (`0` means unbounded).
    pub fn maxsize(&self) -> usize {
        self.maxsize
    }

    /// Returns the configured time-to-live.
    pub fn ttl(&self) -> Duration {
        self.ttl
    }

    /// Returns the number of stored entries (including expired entries that
    /// have not been purged yet).
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Returns `true` when the cache holds no stored entries.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Returns `true` when `key` is stored and not expired at `now`. Does not
    /// remove the entry.
    pub fn contains_at(&self, key: &K, now: Instant) -> bool {
        self.peek_at(key, now).is_some()
    }

    /// Returns `true` when `key` is stored and not expired at
    /// `Instant::now()`. Does not remove the entry.
    pub fn contains(&self, key: &K) -> bool {
        self.contains_at(key, Instant::now())
    }

    /// Returns a reference to the value stored for `key` at `now`. An expired
    /// entry is removed and `None` is returned.
    pub fn get_at(&mut self, key: &K, now: Instant) -> Option<&V> {
        let expired = {
            let entry = self.map.get(key)?;
            Self::is_expired_at(entry.inserted_at, self.ttl, now)
        };
        if expired {
            self.map.remove(key);
            self.order.retain(|stored| stored != key);
            return None;
        }
        self.map.get(key).map(|entry| &entry.value)
    }

    /// Returns a reference to the value stored for `key` at
    /// `Instant::now()`. An expired entry is removed and `None` is returned.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        self.get_at(key, Instant::now())
    }

    /// Returns a reference to the value stored for `key` at `now`, or `None`
    /// when the entry is missing or expired. Does not remove anything.
    pub fn peek_at(&self, key: &K, now: Instant) -> Option<&V> {
        self.map
            .get(key)
            .filter(|entry| !Self::is_expired_at(entry.inserted_at, self.ttl, now))
            .map(|entry| &entry.value)
    }

    /// Returns a reference to the value stored for `key` at
    /// `Instant::now()`, or `None` when the entry is missing or expired. Does
    /// not remove anything.
    pub fn peek(&self, key: &K) -> Option<&V> {
        self.peek_at(key, Instant::now())
    }

    /// Inserts `value` for `key` with `now` as its insertion time.
    ///
    /// An existing key (even an expired one) has its value replaced, its TTL
    /// restarted from `now`, and its queue position kept; the old value is
    /// returned. For a new key on a full cache, expired entries are purged
    /// first, then the oldest inserted live entry is evicted if the cache is
    /// still full. Returns `None` for a new key.
    pub fn insert_at(&mut self, key: K, value: V, now: Instant) -> Option<V> {
        if let Some(entry) = self.map.get_mut(&key) {
            entry.inserted_at = now;
            return Some(std::mem::replace(&mut entry.value, value));
        }
        if self.maxsize > 0 && self.map.len() >= self.maxsize {
            self.remove_expired(now);
            if self.map.len() >= self.maxsize {
                while let Some(oldest) = self.order.pop_front() {
                    if self.map.remove(&oldest).is_some() {
                        break;
                    }
                }
            }
        }
        self.order.push_back(key.clone());
        self.map.insert(
            key,
            TtlEntry {
                value,
                inserted_at: now,
            },
        );
        None
    }

    /// Inserts `value` for `key` with `Instant::now()` as its insertion time.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.insert_at(key, value, Instant::now())
    }

    /// Removes `key` and returns its value, if present, even when expired.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let removed = self.map.remove(key);
        if removed.is_some() {
            self.order.retain(|stored| stored != key);
        }
        removed.map(|entry| entry.value)
    }

    /// Removes every entry expired at `now` and returns how many were removed.
    pub fn remove_expired(&mut self, now: Instant) -> usize {
        let before = self.map.len();
        let ttl = self.ttl;
        self.map
            .retain(|_, entry| !Self::is_expired_at(entry.inserted_at, ttl, now));
        let removed = before - self.map.len();
        if removed > 0 {
            let map = &self.map;
            self.order.retain(|stored| map.contains_key(stored));
        }
        removed
    }

    /// Removes all entries, expired or not.
    pub fn clear(&mut self) {
        self.map.clear();
        self.order.clear();
    }

    /// Returns the stored keys from oldest to newest insertion (including
    /// expired entries that have not been purged yet).
    pub fn keys(&self) -> Vec<K> {
        self.order.iter().cloned().collect()
    }
}
