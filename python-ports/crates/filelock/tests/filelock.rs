use filelock::{FileLock, FileLockError};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

/// Unique temporary directory that is removed when the test ends.
struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> TempDir {
        let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "py-filelock-test-{}-{}-{}",
            std::process::id(),
            tag,
            id
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp dir");
        TempDir { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn acquire_release_and_reacquire() {
    let dir = TempDir::new("basic");
    let path = dir.path.join("simple.lock");
    let mut lock = FileLock::new(&path);
    assert_eq!(lock.path(), path.as_path());
    assert!(!lock.is_locked());
    assert!(!path.exists());

    lock.acquire().expect("first acquire");
    assert!(lock.is_locked());
    assert!(path.is_file());

    lock.release().expect("release");
    assert!(!lock.is_locked());
    assert!(path.is_file(), "the lock file stays on disk after release");

    lock.acquire().expect("second acquire");
    assert!(lock.is_locked());
    lock.release().expect("second release");
    assert!(!lock.is_locked());
}

#[test]
fn release_when_unlocked_is_ok() {
    let dir = TempDir::new("release-unlocked");
    let mut lock = FileLock::new(dir.path.join("never.lock"));
    assert!(lock.release().is_ok());
    assert!(lock.release().is_ok());
    assert!(!lock.is_locked());
}

#[test]
fn reentrant_acquire_succeeds() {
    let dir = TempDir::new("reentrant");
    let path = dir.path.join("reentrant.lock");
    let mut holder = FileLock::new(&path).timeout(Some(Duration::ZERO));
    holder.acquire().expect("acquire");
    assert!(holder.is_locked());

    // A second acquire on the same handle returns Ok immediately without
    // touching the timeout path.
    holder.acquire().expect("re-entrant acquire");
    holder
        .acquire_timeout(Some(Duration::ZERO))
        .expect("re-entrant acquire_timeout");
    assert!(holder.is_locked());

    // A different handle still conflicts while the lock is held.
    let mut contender = FileLock::new(&path).timeout(Some(Duration::from_millis(60)));
    let err = contender.acquire().expect_err("must time out");
    assert!(matches!(err, FileLockError::Timeout { .. }));
    assert!(!contender.is_locked());

    // A single release drops the lock entirely.
    holder.release().expect("release");
    assert!(!holder.is_locked());
    contender
        .acquire()
        .expect("contender acquires after release");
    assert!(contender.is_locked());
}

#[test]
fn second_lock_times_out_with_path_and_timeout() {
    let dir = TempDir::new("timeout");
    let path = dir.path.join("held.lock");
    let mut holder = FileLock::new(&path);
    holder.acquire().expect("holder acquire");

    let timeout = Duration::from_millis(120);
    let mut contender = FileLock::new(&path)
        .timeout(Some(timeout))
        .poll_interval(Duration::from_millis(10));
    let start = Instant::now();
    let err = contender.acquire().expect_err("must time out");
    let elapsed = start.elapsed();

    match err {
        FileLockError::Timeout {
            path: error_path,
            timeout: error_timeout,
        } => {
            assert_eq!(error_path, path);
            assert_eq!(error_timeout, timeout);
        }
        other => panic!("expected Timeout, got {other:?}"),
    }
    assert!(
        elapsed >= timeout,
        "returned before the timeout elapsed: {elapsed:?}"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "timed acquire took far too long: {elapsed:?}"
    );
    assert!(!contender.is_locked());
    assert!(holder.is_locked());

    // The error message names the path and the timeout.
    let message = FileLockError::Timeout {
        path: path.clone(),
        timeout,
    }
    .to_string();
    assert!(message.contains("timed out"));
    assert!(message.contains("held.lock"));

    // Once the holder releases, the same contender (with its configured
    // timeout) can acquire the lock.
    holder.release().expect("holder release");
    contender
        .acquire()
        .expect("contender acquire after release");
    assert!(contender.is_locked());
}

#[test]
fn zero_timeout_returns_immediately_when_held() {
    let dir = TempDir::new("zero-timeout");
    let path = dir.path.join("zero.lock");
    let mut holder = FileLock::new(&path);
    holder.acquire().expect("holder acquire");

    let mut contender = FileLock::new(&path).timeout(Some(Duration::ZERO));
    let start = Instant::now();
    let err = contender.acquire().expect_err("must time out at once");
    match err {
        FileLockError::Timeout {
            path: error_path,
            timeout,
        } => {
            assert_eq!(error_path, path);
            assert_eq!(timeout, Duration::ZERO);
        }
        other => panic!("expected Timeout, got {other:?}"),
    }
    assert!(start.elapsed() < Duration::from_secs(1));
    assert!(!contender.is_locked());
}

#[test]
fn drop_releases_the_lock() {
    let dir = TempDir::new("drop");
    let path = dir.path.join("drop.lock");
    let mut first = FileLock::new(&path).timeout(Some(Duration::ZERO));
    first.acquire().expect("first acquire");
    assert!(first.is_locked());

    let mut second = FileLock::new(&path).timeout(Some(Duration::ZERO));
    let err = second.acquire().expect_err("conflict while first is held");
    assert!(matches!(err, FileLockError::Timeout { .. }));

    drop(first);
    second
        .acquire_timeout(Some(Duration::from_millis(100)))
        .expect("acquire after the holder was dropped");
    assert!(second.is_locked());
    drop(second);

    let mut third = FileLock::new(&path).timeout(Some(Duration::from_millis(100)));
    third.acquire().expect("acquire after second was dropped");
    assert!(third.is_locked());
}

#[test]
fn independent_paths_do_not_block_each_other() {
    let dir = TempDir::new("independent");
    let path_a = dir.path.join("a.lock");
    let path_b = dir.path.join("b.lock");
    let mut lock_a = FileLock::new(&path_a).timeout(Some(Duration::from_millis(50)));
    let mut lock_b = FileLock::new(&path_b).timeout(Some(Duration::from_millis(50)));

    lock_a.acquire().expect("acquire a");
    lock_b.acquire().expect("acquire b while a is held");
    assert!(lock_a.is_locked());
    assert!(lock_b.is_locked());
    lock_b.release().expect("release b");
    assert!(lock_a.is_locked(), "releasing b must not affect a");
    assert!(!lock_b.is_locked());
    lock_a.release().expect("release a");
    assert!(!lock_a.is_locked());
}

#[test]
fn nested_parent_directories_are_created() {
    let dir = TempDir::new("nested");
    let path = dir.path.join("a").join("b").join("c").join("nested.lock");
    assert!(!dir.path.join("a").exists());

    let mut lock = FileLock::new(&path).timeout(Some(Duration::from_millis(100)));
    lock.acquire().expect("acquire creates parents");
    assert!(path.is_file());
    assert!(dir.path.join("a").join("b").join("c").is_dir());
    assert!(lock.is_locked());
    lock.release().expect("release");
}

#[test]
fn builder_configuration_and_poll_interval_clamp() {
    let dir = TempDir::new("config");
    let path = dir.path.join("cfg.lock");

    let default_lock = FileLock::new(&path);
    assert_eq!(default_lock.path(), path.as_path());
    assert_eq!(default_lock.timeout_duration(), None);
    assert_eq!(
        default_lock.poll_interval_duration(),
        Duration::from_millis(50)
    );

    let lock = FileLock::new(&path)
        .timeout(Some(Duration::from_millis(250)))
        .poll_interval(Duration::ZERO);
    assert_eq!(lock.timeout_duration(), Some(Duration::from_millis(250)));
    assert_eq!(lock.poll_interval_duration(), Duration::from_millis(1));

    let lock = FileLock::new(&path)
        .timeout(None)
        .poll_interval(Duration::from_nanos(999_999));
    assert_eq!(lock.timeout_duration(), None);
    assert_eq!(lock.poll_interval_duration(), Duration::from_millis(1));

    let lock = FileLock::new(&path).poll_interval(Duration::from_millis(7));
    assert_eq!(lock.poll_interval_duration(), Duration::from_millis(7));
}

#[test]
fn acquire_timeout_overrides_configured_timeout() {
    let dir = TempDir::new("override");
    let path = dir.path.join("override.lock");
    let mut holder = FileLock::new(&path);
    holder.acquire().expect("holder acquire");

    let mut contender = FileLock::new(&path)
        .timeout(Some(Duration::from_secs(30)))
        .poll_interval(Duration::from_millis(5));
    let short = Duration::from_millis(40);
    let start = Instant::now();
    let err = contender
        .acquire_timeout(Some(short))
        .expect_err("short override must time out");
    let elapsed = start.elapsed();
    match err {
        FileLockError::Timeout { timeout, .. } => assert_eq!(timeout, short),
        other => panic!("expected Timeout, got {other:?}"),
    }
    assert!(elapsed >= short);
    assert!(elapsed < Duration::from_secs(5));
    assert!(!contender.is_locked());

    // acquire_timeout(None) on a free path takes the blocking branch and
    // succeeds; the configured 30 s timeout is untouched.
    let free_path = dir.path.join("free.lock");
    let mut free = FileLock::new(&free_path).timeout(Some(Duration::from_secs(30)));
    free.acquire_timeout(None)
        .expect("blocking acquire on free path");
    assert!(free.is_locked());
    assert_eq!(free.timeout_duration(), Some(Duration::from_secs(30)));
    free.release().expect("release");
}

#[test]
fn blocking_acquire_waits_for_release() {
    let dir = TempDir::new("blocking");
    let path = dir.path.join("blocking.lock");
    let mut holder = FileLock::new(&path);
    holder.acquire().expect("holder acquire");

    let thread_path = path.clone();
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let mut waiter = FileLock::new(thread_path);
        assert_eq!(waiter.timeout_duration(), None);
        let result = waiter.acquire();
        let locked = waiter.is_locked();
        let sent = tx.send((result.is_ok(), locked));
        let _ = sent;
        let release_result = waiter.release();
        assert!(release_result.is_ok());
    });

    // While the holder keeps the lock, the blocking waiter cannot finish.
    assert!(
        rx.recv_timeout(Duration::from_millis(80)).is_err(),
        "waiter acquired the lock while it was held"
    );

    holder.release().expect("holder release");
    let (ok, locked) = rx
        .recv_timeout(Duration::from_secs(5))
        .expect("waiter did not acquire after release");
    assert!(ok, "blocking acquire failed");
    assert!(locked, "waiter is_locked() must be true after acquire");
    handle.join().expect("waiter thread panicked");

    // The waiter released the lock when its thread ended.
    let mut after = FileLock::new(&path).timeout(Some(Duration::from_millis(100)));
    after.acquire().expect("acquire after waiter finished");
    assert!(after.is_locked());
}

#[test]
fn io_error_when_parent_cannot_be_created() {
    let dir = TempDir::new("io-parent");
    let blocker = dir.path.join("blocker");
    fs::write(&blocker, b"not a directory").expect("write blocker file");
    let bad_path = blocker.join("child.lock");

    let mut lock = FileLock::new(&bad_path).timeout(Some(Duration::from_millis(10)));
    let err = lock.acquire().expect_err("parent creation must fail");
    match err {
        FileLockError::Io { path, source } => {
            assert_eq!(path, bad_path);
            assert!(!source.to_string().is_empty());
        }
        other => panic!("expected Io, got {other:?}"),
    }
    assert!(!lock.is_locked());

    let message = FileLockError::Io {
        path: bad_path.clone(),
        source: std::io::Error::other("boom"),
    }
    .to_string();
    assert!(message.contains("I/O error"));
    assert!(message.contains("child.lock"));
}

#[test]
fn io_error_when_lock_path_is_a_directory() {
    let dir = TempDir::new("io-dir");
    let dir_path = dir.path.join("is-a-directory.lock");
    fs::create_dir(&dir_path).expect("create directory at lock path");

    let mut lock = FileLock::new(&dir_path).timeout(Some(Duration::from_millis(10)));
    let err = lock.acquire().expect_err("opening a directory must fail");
    match err {
        FileLockError::Io { path, .. } => assert_eq!(path, dir_path),
        other => panic!("expected Io, got {other:?}"),
    }
    assert!(!lock.is_locked());
}

#[test]
fn existing_file_content_is_preserved() {
    let dir = TempDir::new("content");
    let path = dir.path.join("existing.lock");
    fs::write(&path, b"keep me intact").expect("write existing file");

    let mut lock = FileLock::new(&path).timeout(Some(Duration::from_millis(100)));
    lock.acquire().expect("acquire existing file");
    assert_eq!(fs::read(&path).expect("read lock file"), b"keep me intact");
    lock.release().expect("release");
    assert_eq!(fs::read(&path).expect("read lock file"), b"keep me intact");
}

#[test]
fn zero_timeout_acquires_free_lock_and_io_errors_keep_their_source() {
    let dir = TempDir::new("zero-free");
    let path = dir.path.join("free.lock");
    let mut lock = FileLock::new(&path)
        .timeout(Some(Duration::ZERO))
        .poll_interval(Duration::from_millis(5));
    lock.acquire()
        .expect("zero timeout must still acquire an unlocked file");
    assert!(lock.is_locked());
    lock.release().expect("release");

    // Io errors keep the underlying std::io::Error as their source.
    let bad_path = dir.path.join("dir-at-path");
    fs::create_dir(&bad_path).expect("create dir at lock path");
    let err = FileLock::new(&bad_path)
        .timeout(Some(Duration::ZERO))
        .acquire()
        .expect_err("directory at lock path must fail");
    match &err {
        FileLockError::Io { path, source } => {
            assert_eq!(path, &bad_path);
            assert!(!source.to_string().is_empty());
            assert!(std::error::Error::source(&err).is_some());
        }
        other => panic!("expected Io, got {other:?}"),
    }
    let text = err.to_string();
    assert!(text.contains("I/O error"));
    assert!(text.contains("dir-at-path"));
}
