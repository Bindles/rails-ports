#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Cross-process file locking with timeout and polling, shaped like the Python
//! `filelock` package.
//!
//! [`FileLock`] takes an exclusive advisory lock on a file using the standard
//! library's file locking (`File::lock`, `File::try_lock`, `File::unlock`).
//! Parent directories are created on demand, the lock file stays on disk after
//! release, and the lock is released when the handle is dropped.
//!
//! ```
//! use filelock::FileLock;
//! use std::time::Duration;
//!
//! let dir = std::env::temp_dir().join(format!("filelock-doc-{}", std::process::id()));
//! let path = dir.join("demo.lock");
//!
//! let mut lock = FileLock::new(&path)
//!     .timeout(Some(Duration::from_millis(200)))
//!     .poll_interval(Duration::from_millis(5));
//! lock.acquire().unwrap();
//! assert!(lock.is_locked());
//! lock.release().unwrap();
//! assert!(!lock.is_locked());
//!
//! let _ = std::fs::remove_dir_all(&dir);
//! ```
//!
//! # Behaviour
//!
//! - `timeout(None)` (the default) blocks in the operating system until the
//!   lock is free. `timeout(Some(d))` polls with `try_lock` every
//!   `poll_interval` (default 50 ms, clamped to at least 1 ms) and returns
//!   [`FileLockError::Timeout`] once `d` has elapsed.
//! - `acquire` on a handle that already holds the lock succeeds immediately
//!   (re-entrant). One `release` (or dropping the handle) releases the lock.
//! - `is_locked` reports whether this handle holds the lock; it does not probe
//!   whether another handle holds it.
//! - Two handles for the same lock file conflict, even inside one process;
//!   handles for different paths are independent.
//!
//! # Limits
//!
//! - Locks are advisory operating-system locks. Other programs must use the
//!   same locking API for exclusion; this is not a security boundary.
//! - No shared (read) locks, no soft lock files, no lock-file deletion and no
//!   PID bookkeeping. Python's `FileLock` instances are thread-local by
//!   default; this port only keeps state on the handle.
//! - `FileLock` is not `Clone`; blocking `acquire` with `timeout(None)` can
//!   wait indefinitely if another holder never releases.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use thiserror::Error;

/// Default sleep between `try_lock` attempts: 50 milliseconds.
const DEFAULT_POLL_INTERVAL: Duration = Duration::from_millis(50);
/// Smallest allowed poll interval: 1 millisecond.
const MIN_POLL_INTERVAL: Duration = Duration::from_millis(1);

/// Errors returned when a [`FileLock`] cannot be acquired or released.
#[derive(Debug, Error)]
pub enum FileLockError {
    /// The timeout elapsed while another handle still held the lock.
    #[error("timed out after {timeout:?} waiting for lock file {path}")]
    Timeout {
        /// Path of the lock file.
        path: PathBuf,
        /// Timeout that elapsed.
        timeout: Duration,
    },
    /// Creating parent directories, opening the lock file, locking or
    /// unlocking it failed.
    #[error("I/O error on lock file {path}: {source}")]
    Io {
        /// Path of the lock file.
        path: PathBuf,
        /// Underlying operating-system error.
        #[source]
        source: std::io::Error,
    },
}

/// An exclusive advisory lock on a file.
///
/// The handle owns the open file description while the lock is held. Dropping
/// the handle releases the lock on a best-effort basis; call
/// [`release`](FileLock::release) to observe unlock errors.
#[derive(Debug)]
pub struct FileLock {
    path: PathBuf,
    timeout: Option<Duration>,
    poll_interval: Duration,
    file: Option<File>,
}

impl FileLock {
    /// Creates a lock handle for `path`.
    ///
    /// The default timeout is `None` (wait without a deadline), the default
    /// poll interval is 50 ms and no file is opened until `acquire` is called.
    pub fn new(path: impl Into<PathBuf>) -> FileLock {
        FileLock {
            path: path.into(),
            timeout: None,
            poll_interval: DEFAULT_POLL_INTERVAL,
            file: None,
        }
    }

    /// Sets the timeout used by [`acquire`](FileLock::acquire).
    ///
    /// `None` waits until the lock is free; `Some(duration)` gives up with
    /// [`FileLockError::Timeout`] after `duration`.
    pub fn timeout(mut self, timeout: Option<Duration>) -> FileLock {
        self.timeout = timeout;
        self
    }

    /// Sets the sleep between `try_lock` attempts for timed acquires. Values
    /// below 1 ms are clamped to 1 ms. The default is 50 ms.
    pub fn poll_interval(mut self, interval: Duration) -> FileLock {
        self.poll_interval = interval.max(MIN_POLL_INTERVAL);
        self
    }

    /// Returns the lock file path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns the configured timeout (`None` means wait without a deadline).
    pub fn timeout_duration(&self) -> Option<Duration> {
        self.timeout
    }

    /// Returns the effective poll interval (at least 1 ms).
    pub fn poll_interval_duration(&self) -> Duration {
        self.poll_interval
    }

    /// Acquires the lock using the configured timeout.
    ///
    /// Missing parent directories are created and the lock file is opened or
    /// created. If this handle already holds the lock, this returns `Ok(())`
    /// immediately.
    ///
    /// # Errors
    ///
    /// Returns [`FileLockError::Timeout`] when a configured timeout elapses
    /// while another holder keeps the lock, and [`FileLockError::Io`] when
    /// creating directories, opening the file, or locking fails.
    pub fn acquire(&mut self) -> Result<(), FileLockError> {
        let timeout = self.timeout;
        self.acquire_timeout(timeout)
    }

    /// Acquires the lock with an explicit timeout, overriding the configured
    /// one for this call only.
    ///
    /// `timeout` is `None` to block until the lock is free, or
    /// `Some(duration)` to poll until the deadline. `Some(Duration::ZERO)`
    /// makes one attempt and succeeds immediately when the lock is free.
    ///
    /// # Errors
    ///
    /// Returns [`FileLockError::Timeout`] when the timeout elapses while
    /// another holder keeps the lock, and [`FileLockError::Io`] when creating
    /// directories, opening the file, or locking fails.
    pub fn acquire_timeout(&mut self, timeout: Option<Duration>) -> Result<(), FileLockError> {
        if self.file.is_some() {
            return Ok(());
        }

        if let Some(parent) = self.path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
            fs::create_dir_all(parent).map_err(|source| FileLockError::Io {
                path: self.path.clone(),
                source,
            })?;
        }

        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&self.path)
            .map_err(|source| FileLockError::Io {
                path: self.path.clone(),
                source,
            })?;

        match timeout {
            None => {
                file.lock().map_err(|source| FileLockError::Io {
                    path: self.path.clone(),
                    source,
                })?;
                self.file = Some(file);
                Ok(())
            }
            Some(limit) => {
                let start = Instant::now();
                loop {
                    match file.try_lock() {
                        Ok(()) => {
                            self.file = Some(file);
                            return Ok(());
                        }
                        Err(TryLockError::WouldBlock) => {
                            let elapsed = start.elapsed();
                            if elapsed >= limit {
                                return Err(FileLockError::Timeout {
                                    path: self.path.clone(),
                                    timeout: limit,
                                });
                            }
                            let remaining = limit - elapsed;
                            thread::sleep(self.poll_interval.min(remaining));
                        }
                        Err(TryLockError::Error(source)) => {
                            return Err(FileLockError::Io {
                                path: self.path.clone(),
                                source,
                            });
                        }
                    }
                }
            }
        }
    }

    /// Releases the lock and closes the lock file.
    ///
    /// Calling `release` when the handle is not locked returns `Ok(())`.
    ///
    /// # Errors
    ///
    /// Returns [`FileLockError::Io`] when the operating system rejects the
    /// unlock call. The file handle is closed in any case.
    pub fn release(&mut self) -> Result<(), FileLockError> {
        match self.file.take() {
            Some(file) => file.unlock().map_err(|source| FileLockError::Io {
                path: self.path.clone(),
                source,
            }),
            None => Ok(()),
        }
    }

    /// Returns `true` when this handle currently holds the lock.
    pub fn is_locked(&self) -> bool {
        self.file.is_some()
    }
}

impl Drop for FileLock {
    fn drop(&mut self) {
        if let Some(file) = self.file.take() {
            let _ = file.unlock();
        }
    }
}
