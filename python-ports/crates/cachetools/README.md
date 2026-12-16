# cachetools

Bounded in-memory caches with pluggable eviction policies, shaped like the
Python `cachetools` package.

**Ports:** cachetools (PyPI: `cachetools`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
cachetools = { path = "../python-ports/crates/cachetools" }
```

Dependencies: none.

## Quick start

```rust
use cachetools::{FifoCache, LfuCache, LruCache, MruCache, RrCache, TtlCache};
use std::time::{Duration, Instant};

fn main() {
    let mut fifo = FifoCache::new(2);
    assert_eq!(fifo.insert("a", 1), None);
    assert_eq!(fifo.insert("b", 2), None);
    assert_eq!(fifo.insert("c", 3), None); // evicts "a"
    assert_eq!(fifo.keys(), vec!["b", "c"]);

    let mut lru = LruCache::new(2);
    assert_eq!(lru.insert("a", 1), None);
    assert_eq!(lru.insert("b", 2), None);
    assert_eq!(lru.get(&"a"), Some(&1)); // "a" is now most recently used
    assert_eq!(lru.insert("c", 3), None); // evicts "b"
    assert_eq!(lru.keys(), vec!["a", "c"]);

    let mut lfu = LfuCache::new(2);
    assert_eq!(lfu.insert("a", 1), None);
    assert_eq!(lfu.insert("b", 2), None);
    assert_eq!(lfu.get(&"a"), Some(&1)); // "a" has 2 uses, "b" has 1
    assert_eq!(lfu.insert("c", 3), None); // evicts "b"

    let mut mru = MruCache::new(2);
    assert_eq!(mru.insert("a", 1), None);
    assert_eq!(mru.insert("b", 2), None);
    assert_eq!(mru.get(&"a"), Some(&1)); // "a" is now most recently used
    assert_eq!(mru.insert("c", 3), None); // evicts "a", not "b"
    assert_eq!(mru.keys(), vec!["b", "c"]);

    let mut rr = RrCache::with_seed(3, 42);
    assert_eq!(rr.insert("a", 1), None);
    assert_eq!(rr.insert("b", 2), None);
    assert_eq!(rr.insert("c", 3), None);
    assert_eq!(rr.insert("d", 4), None); // seed 42 evicts "b"
    assert_eq!(rr.keys(), vec!["a", "c", "d"]);

    let mut ttl = TtlCache::new(2, Duration::from_secs(30));
    let now = Instant::now();
    assert_eq!(ttl.insert_at("session", 42, now), None);
    assert_eq!(
        ttl.get_at(&"session", now + Duration::from_secs(29)),
        Some(&42)
    );
    assert_eq!(ttl.get_at(&"session", now + Duration::from_secs(30)), None);
}
```

## API

Every cache type (`FifoCache`, `LruCache`, `LfuCache`, `MruCache`, `RrCache`,
`TtlCache`) exposes the same inherent API for `K: Eq + Hash + Clone`:

| Item | Description |
|---|---|
| `new(maxsize: usize)` | Empty cache with capacity `maxsize`; `0` means unbounded. |
| `maxsize(&self) -> usize` | Configured capacity (`0` = unbounded). |
| `len(&self) -> usize` | Number of stored entries. |
| `is_empty(&self) -> bool` | `true` when no entries are stored. |
| `contains(&self, key: &K) -> bool` | Whether `key` is stored; never counts as a use. |
| `get(&mut self, key: &K) -> Option<&V>` | Reference to the value; counts as a use for LRU, LFU and MRU. |
| `peek(&self, key: &K) -> Option<&V>` | Reference to the value without changing the cache. |
| `insert(&mut self, key: K, value: V) -> Option<V>` | Insert or update; returns the old value for an existing key. |
| `remove(&mut self, key: &K) -> Option<V>` | Remove a key and return its value. |
| `clear(&mut self)` | Remove all entries. |
| `keys(&self) -> Vec<K>` | Stored keys in a deterministic order (see below). |

Additional items:

| Type | Item | Description |
|---|---|---|
| `RrCache` | `with_seed(maxsize: usize, seed: u64) -> RrCache` | Deterministic random-replacement cache. |
| `RrCache` | `DEFAULT_SEED: u64` | Seed used by `RrCache::new` (`0x9E3779B97F4A7C15`). |
| `TtlCache` | `new(maxsize: usize, ttl: Duration)` | FIFO cache whose entries expire after `ttl`. |
| `TtlCache` | `ttl(&self) -> Duration` | Configured time-to-live. |
| `TtlCache` | `insert_at(&mut self, key, value, now: Instant) -> Option<V>` | Insert with an explicit clock reading. |
| `TtlCache` | `get_at(&mut self, key, now: Instant) -> Option<&V>` | Lookup at `now`; purges the entry if expired. |
| `TtlCache` | `peek_at(&self, key, now: Instant) -> Option<&V>` | Lookup at `now` without purging. |
| `TtlCache` | `contains_at(&self, key, now: Instant) -> bool` | Presence check at `now`. |
| `TtlCache` | `remove_expired(&mut self, now: Instant) -> usize` | Purge every expired entry, return the count. |

The plain `insert`, `get`, `peek` and `contains` of `TtlCache` delegate with
`Instant::now()`.

## Behaviour

### Common rules

- `maxsize == 0` means unbounded: nothing is evicted. Otherwise, inserting a
  **new** key into a full cache evicts entries according to the policy before
  the new entry is stored; the result is still `None` (no old value for that
  key).
- Inserting an **existing** key replaces the value in place and returns the
  old value. For `LruCache`, `LfuCache` and `MruCache` the update counts as a
  use. For `FifoCache` and `RrCache` the key keeps its position. For
  `TtlCache` the entry keeps its queue position and its TTL restarts from the
  new insertion time.
- `peek` and `contains` never count as a use and never draw a random number.

### Policies and `keys()` order

| Cache | Evicted key | `keys()` order |
|---|---|---|
| `FifoCache` | Oldest inserted | Oldest → newest insertion |
| `LruCache` | Least recently used | Least → most recently used (next victim first) |
| `LfuCache` | Lowest use count; ties: least recently used | Lowest use count first, ties least recently used first (next victim first) |
| `MruCache` | Most recently used | Least → most recently used (next victim is **last**) |
| `RrCache` | Pseudo-random existing key | Ring/insertion order, oldest first |
| `TtlCache` | Expired entries first, then oldest inserted | Oldest → newest insertion |

- **Use counts (`LfuCache`).** A new key starts with 1 use. `get` and
  `insert` of an existing key add 1 use (saturating at `u64::MAX`). Recency is
  tracked with a monotonically increasing tick; `peek`/`contains` do not
  change it.
- **Random replacement (`RrCache`).** The generator is SplitMix64 owned by the
  cache (no OS entropy): from `state = seed`, each draw computes
  `state = state.wrapping_add(0x9E3779B97F4A7C15)`, then
  `z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9`,
  `z = (z ^ (z >> 27)) * 0x94D049BB133111EB`, `z = z ^ (z >> 31)` (wrapping
  multiplies), and evicts `order[draw % len]`. `RrCache::new(maxsize)` uses
  `DEFAULT_SEED = 0x9E3779B97F4A7C15`; `with_seed(maxsize, seed)` accepts any
  seed including `0`. `clear()` keeps the generator state. The tests pin exact
  victim sequences for seeds 42, 0 and the default seed.
- **TTL (`TtlCache`).** An entry expires when
  `now.saturating_duration_since(inserted_at) >= ttl`: exactly `ttl` is
  expired, and a `ttl` of `Duration::ZERO` expires entries immediately.
  - Expired entries are removed lazily by `get`, `get_at`, `peek`, `peek_at`,
    `contains` and `contains_at` (the lookup returns `None`/`false`); `peek*`
    and `contains*` only report, `get*` also purges the entry.
  - `insert_at` on a full cache for a new key first drops **all** expired
    entries at `now`; only if the cache is still full does it evict the oldest
    inserted live entry.
  - `len()`, `is_empty()` and `keys()` report stored entries, including
    expired entries that no lookup or `remove_expired` has purged yet.
  - Re-inserting a key that is stored but already expired replaces the stored
    entry, restarts its TTL, keeps its queue position and returns the old
    (expired) value.
  - `remove` returns the stored value even when the entry has expired.
  - `duration` arithmetic uses `Instant::saturating_duration_since`, so a
    `now` earlier than the insertion time counts as zero elapsed.

## Divergences from the Python package

- No function decorators (`@cached`, `@cachedmethod`), no `LRUCache`-style
  `Cache` base class or trait objects, and no `count`/`timer` statistics hooks.
  The six cache types are independent generic structs with inherent methods.
- Python's mapping API (`cache[key]`, `key in cache`, `.pop`, `.popitem`,
  `.update`, `.get(key, default)`) is replaced by the explicit methods above.
  `get` returns `Option<&V>` and needs `&mut self` on LRU, LFU and MRU because
  it records a use.
- Python's `RRCache` uses `random.choice` over a set/dict; this port uses a
  deterministic SplitMix64 generator so eviction is reproducible and testable.
- Python's `TTLCache` stores timestamps with `time.monotonic` and has a
  `timer` hook; this port uses `std::time::Instant` and explicit `*_at` methods
  instead of a configurable timer. Python's `expire()` is `remove_expired(now)`
  here.
- Python's LFU tie-breaking depends on `Counter`/heap ordering details; this
  port defines ties deterministically as least recently used.

## Limits

- Keys must be `Eq + Hash + Clone`; values need no trait bounds.
- `keys()` allocates a new `Vec<K>` on every call.
- LRU and MRU recency updates use a slab-backed doubly linked list, so
  lookup, insert and eviction are `O(1)` expected time. LFU eviction scans
  entries for the smallest use count (`O(n)`), and FIFO/TTL key removal
  shifts the queue (`O(n)` per removal).
- Recency ticks and LFU counters are 64-bit; ticks wrap after `2^64`
  operations and use counts saturate at `u64::MAX` (not reachable in
  practice).
- `contains` on `TtlCache` uses `Instant::now()`, so it can report `false` for
  an entry that has just expired without removing it.
- Caches are not internally synchronized. Share them behind a `Mutex`/`RwLock`
  when several threads need access.

## Examples

```rust
use cachetools::{RrCache, TtlCache};
use std::time::{Duration, Instant};

let mut rr = RrCache::with_seed(2, 42);
rr.insert("a", 1);
rr.insert("b", 2);
rr.clear(); // generator state is kept
assert!(rr.is_empty());

let t0 = Instant::now();
let mut ttl = TtlCache::new(2, Duration::from_secs(10));
ttl.insert_at("k", "v", t0);
assert_eq!(ttl.get_at(&"k", t0 + Duration::from_secs(9)), Some(&"v"));
assert_eq!(ttl.get_at(&"k", t0 + Duration::from_secs(10)), None);
```

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/cachetools cargo test -p cachetools --all-features --locked --offline
```

The suite covers every policy's eviction order, updates and returns, `peek` /
`contains` non-use semantics, unbounded caches, `keys()` order, pinned
SplitMix64 victim sequences (seeds 42 and 0), TTL boundary at exactly `ttl`,
lazy cleanup, purge-before-evict on overflow, TTL refresh on update, zero TTL,
zero capacity, the plain delegating methods, `RrCache::clear` preserving the
generator state, slab slot reuse after removals and model-based mixed
operation checks for LRU and MRU.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/cachetools
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/cachetools
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/cachetools-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
