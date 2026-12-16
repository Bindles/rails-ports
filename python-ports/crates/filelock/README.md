# filelock

Cross-process file locking with timeout and polling, shaped like the Python
`filelock` package.

**Ports:** filelock (PyPI: `filelock`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
filelock = { path = "../python-ports/crates/filelock" }
```

Dependencies: `thiserror`. Locking uses the standard library's file locking
methods (`File::lock`, `File::try_lock`, `File::unlock`, stable since Rust
1.89).

## Quick start

```rust
use filelock::{FileLock, FileLockError};
use std::time::Duration;

fn main() -> Result<(), FileLockError> {
    let mut lock = FileLock::new("/tmp/demo.lock")
        .timeout(Some(Duration::from_millis(200)))
        .poll_interval(Duration::from_millis(10));

    lock.acquire()?;
    assert!(lock.is_locked());
    // ... work that must not run in two processes at once ...
    lock.release()?;
    assert!(!lock.is_locked());
    Ok(())
}
```

## API

| Item | Description |
|---|---|
| `FileLock::new(path)` | Lock handle for `path` (anything into `PathBuf`). Default timeout `None`, poll interval 50 ms, no file opened yet. |
| `.timeout(Option<Duration>)` | Set the timeout used by `acquire`: `None` waits without a deadline, `Some(d)` gives up after `d`. |
| `.poll_interval(Duration)` | Sleep between `try_lock` attempts for timed acquires. Clamped to at least 1 ms; default 50 ms. |
| `.path() -> &Path` | The lock file path. |
| `.timeout_duration() -> Option<Duration>` | The configured timeout. |
| `.poll_interval_duration() -> Duration` | The effective poll interval. |
| `.acquire() -> Result<(), FileLockError>` | Acquire the lock using the configured timeout. |
| `.acquire_timeout(Option<Duration>) -> Result<(), FileLockError>` | Acquire with a timeout that overrides the configured one for this call. |
| `.release() -> Result<(), FileLockError>` | Unlock and drop the open file. `Ok(())` when not locked. |
| `.is_locked() -> bool` | Whether this handle currently holds the lock. |
| `FileLockError::Timeout { path, timeout }` | A timed acquire elapsed without getting the lock. |
| `FileLockError::Io { path, source }` | Creating parents, opening, locking or unlocking the file failed. |

`FileLock` implements `Drop`: dropping a locked handle unlocks the file on a
best-effort basis.

## Behaviour

- **Acquire.** `acquire` creates missing parent directories
  (`create_dir_all`), opens the lock file with read+write+create (never
  truncating existing content), and takes an exclusive advisory lock.
  - `timeout == None`: blocks in `File::lock()` until the lock is free.
  - `timeout == Some(d)`: polls `File::try_lock()` and sleeps for
    `poll_interval` (capped at the remaining time) between attempts. Once `d`
    has elapsed without success it returns `FileLockError::Timeout { path,
    timeout: d }`. `Some(Duration::ZERO)` makes one attempt: it acquires a
    free lock immediately and returns `Timeout` at once on conflict.
  - `acquire_timeout(Some(d))` overrides the configured timeout for that call
    only; `acquire_timeout(None)` blocks.
- **Re-entrancy.** Calling `acquire` or `acquire_timeout` on a handle that
  already holds the lock returns `Ok(())` immediately. A single `release` or
  drop releases the lock.
- **Release and drop.** `release` unlocks the file and closes the handle; the
  file stays on disk. Calling `release` when unlocked returns `Ok(())`.
  Dropping a locked handle unlocks (ignoring unlock errors) and closes the
  file.
- **Conflicts.** Two `FileLock` handles for the same path conflict, including
  two handles in the same process (each opens its own file description, so
  the operating system treats them as separate lock owners). Different paths
  are independent. Locks are released by the operating system if the process
  exits or crashes.
- **`is_locked`.** Reports only whether this handle holds the lock. It is not
  a probe of whether some other process holds the lock.
- **Errors.** Failure to create a parent directory, open the file (for example
  a directory at the lock path), lock or unlock is reported as
  `FileLockError::Io` with the lock file path and the underlying
  `std::io::Error`. Timeouts report the path and the timeout value.

## Divergences from the Python package

- Python's `FileLock(path)` accepts `timeout=-1` and a `mode`; this port uses
  `Option<Duration>` (`None` = wait forever, matching Python's default
  timeout of `-1`) and always opens the file read+write+create without
  truncation.
- Python's `filelock` keeps one `FileLock` instance per path per thread and
  uses a thread-local context; this port has no hidden global registry. Each
  `FileLock` value owns its own handle; clone the path, not the lock.
- Python raises `Timeout` and `OSError`; this port returns
  `FileLockError::Timeout` and `FileLockError::Io`.
- `acquire_timeout(timeout)` is an extra convenience for a one-off timeout; in
  Python you construct a new `FileLock` or pass `timeout` to `acquire`.
- No `SoftFileLock` (lock-file existence only), no `SQLiteFileLock`, no
  shared/read locks, no lock counter exposed, and no `FileLockContext`
  helpers.

## Limits

- Locks are advisory operating-system file locks. Other programs must use the
  same locking API (for example `filelock`, `flock(2)`, or Rust's
  `File::lock`) for mutual exclusion. They do not stop arbitrary reads or
  writes and are not a security boundary.
- The lock file is never deleted automatically. Delete it yourself only when
  no process may be locking it; deleting a lock file that others hold open
  breaks mutual exclusion between old and new openers.
- Timed acquires sleep in `poll_interval` steps, so they return shortly after
  the deadline, not before it. Blocking acquires (`None`) can wait forever.
- `FileLock` is not `Clone` and does not lend the lock to another handle.
  Sharing one handle across threads requires external synchronisation.
- Lock behaviour depends on the platform implementation of
  `std::fs::File::lock` (advisory locks on Unix-like systems, `LockFileEx` on
  Windows). Network file systems can have weaker lock semantics.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/filelock cargo test -p filelock --all-features --locked --offline
```

The tests use unique temporary directories and cover acquire/release/
re-acquire, re-entrant acquire, timeout errors with path and timeout, zero
timeout on both free and held locks, release on drop, independent paths,
nested parent creation, builder configuration and the 1 ms poll clamp, timeout
override, blocking acquire with a background thread, unlock-when-unlocked,
error cases with preserved I/O error sources, and preservation of existing
file content.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/filelock
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/filelock
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/filelock-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
