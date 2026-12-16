#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! File uploader core shaped like the carrierwave gem.
//!
//! ```
//! use carrierwave::{MemoryStorage, Storage, UploadedFile, Uploader};
//!
//! let uploader = Uploader::new("avatars");
//! let mut storage = MemoryStorage::default();
//! let file = UploadedFile::new("My Photo.PNG", vec![1, 2, 3]);
//! let stored = uploader.store(&mut storage, &file).unwrap();
//! assert_eq!(stored.filename, "My_Photo.PNG");
//! assert_eq!(stored.url, "/uploads/avatars/My_Photo.PNG");
//! assert_eq!(storage.retrieve("avatars/My_Photo.PNG"), Some(&[1, 2, 3][..]));
//! ```
use std::collections::HashMap;

/// A file supplied by a caller before it is stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadedFile {
    /// Original filename supplied by the caller.
    pub filename: String,
    /// Raw bytes of the uploaded file.
    pub data: Vec<u8>,
    /// Optional MIME content type supplied by the caller.
    pub content_type: Option<String>,
}

impl UploadedFile {
    /// Create a file with a filename and raw bytes; the content type starts as `None`.
    pub fn new(filename: &str, data: impl Into<Vec<u8>>) -> Self {
        Self {
            filename: filename.to_string(),
            data: data.into(),
            content_type: None,
        }
    }

    /// Set the optional MIME content type for this file.
    pub fn with_content_type(mut self, content_type: &str) -> Self {
        self.content_type = Some(content_type.to_string());
        self
    }
}

/// Image transform recorded for a version. The core stores bytes unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transform {
    /// Resize to the given width and height in pixels.
    Resize(u32, u32),
    /// Crop to the given width and height in pixels.
    Crop(u32, u32),
    /// Rotate clockwise by the given degrees.
    Rotate(u32),
}

/// Result of storing one file or version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredFile {
    /// Final filename used in storage.
    pub filename: String,
    /// Relative storage path, including the store directory.
    pub path: String,
    /// Public URL returned by the storage backend.
    pub url: String,
    /// Image transform recorded for this version, if any.
    pub transform: Option<Transform>,
}

/// Errors returned by uploader operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploaderError {
    /// The filename is empty.
    EmptyFilename,
    /// The filename contains a path separator, traversal segment or unsafe value.
    InvalidFilename,
    /// The uploaded file contains no bytes.
    EmptyFile,
}

impl std::fmt::Display for UploaderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyFilename => f.write_str("filename is empty"),
            Self::InvalidFilename => f.write_str("filename is not safe"),
            Self::EmptyFile => f.write_str("file has no bytes"),
        }
    }
}

impl std::error::Error for UploaderError {}

/// Pluggable storage backend, keyed by relative path such as `avatars/a.png`.
pub trait Storage {
    /// Store bytes at `path` and return the public URL.
    fn store(&mut self, path: &str, data: &[u8]) -> Result<String, UploaderError>;
    /// Return the stored bytes for `path`, or `None` when absent.
    fn retrieve(&self, path: &str) -> Option<&[u8]>;
    /// Delete the file at `path` and return whether it existed.
    fn delete(&mut self, path: &str) -> bool;
    /// Build the public URL for `path`.
    fn url(&self, path: &str) -> String;
}

/// In-memory storage for tests and small tools.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MemoryStorage {
    files: HashMap<String, Vec<u8>>,
}

impl Storage for MemoryStorage {
    fn store(&mut self, path: &str, data: &[u8]) -> Result<String, UploaderError> {
        self.files.insert(path.to_string(), data.to_vec());
        Ok(self.url(path))
    }

    fn retrieve(&self, path: &str) -> Option<&[u8]> {
        self.files.get(path).map(Vec::as_slice)
    }

    fn delete(&mut self, path: &str) -> bool {
        self.files.remove(path).is_some()
    }

    fn url(&self, path: &str) -> String {
        format!("/uploads/{path}")
    }
}

/// Uploader with a store directory, filename rules and named versions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uploader {
    /// Directory prefix used for stored files.
    pub store_dir: String,
}

impl Uploader {
    /// Create an uploader that stores files under `store_dir`.
    pub fn new(store_dir: impl Into<String>) -> Self {
        Self {
            store_dir: store_dir.into(),
        }
    }

    /// Replace unsafe characters with `_` and reject path traversal.
    ///
    /// An empty input returns [`UploaderError::EmptyFilename`]. Names equal to
    /// `.`, or containing `/`, `\\` or any `..` substring, return
    /// [`UploaderError::InvalidFilename`]. Every other non-ASCII character and
    /// every other ASCII character outside letters, digits, `.`, `_` and `-`
    /// is replaced with `_`.
    pub fn sanitize_filename(filename: &str) -> Result<String, UploaderError> {
        if filename.is_empty() {
            return Err(UploaderError::EmptyFilename);
        }
        if filename == "."
            || filename.contains('/')
            || filename.contains('\\')
            || filename.contains("..")
        {
            return Err(UploaderError::InvalidFilename);
        }
        let mut cleaned = String::with_capacity(filename.len());
        for ch in filename.chars() {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-') {
                cleaned.push(ch);
            } else {
                cleaned.push('_');
            }
        }
        if cleaned == "." || cleaned == ".." {
            return Err(UploaderError::InvalidFilename);
        }
        Ok(cleaned)
    }

    /// Sanitize an original filename using the default filename rules.
    pub fn filename(&self, original: &str) -> Result<String, UploaderError> {
        Self::sanitize_filename(original)
    }

    /// Relative storage path for a safe filename.
    ///
    /// Leading and trailing `/` characters are trimmed from `store_dir`. When
    /// the directory is empty or contains only `/` characters, the path is
    /// just `filename`.
    pub fn path(&self, filename: &str) -> String {
        let directory = self.store_dir.trim_matches('/');
        if directory.is_empty() {
            filename.to_string()
        } else {
            format!("{directory}/{filename}")
        }
    }

    /// Sanitize and store a file, rejecting empty files or unsafe names.
    pub fn store<S: Storage>(
        &self,
        storage: &mut S,
        file: &UploadedFile,
    ) -> Result<StoredFile, UploaderError> {
        if file.data.is_empty() {
            return Err(UploaderError::EmptyFile);
        }
        let filename = Self::sanitize_filename(&file.filename)?;
        self.store_named(storage, &filename, &file.data, None)
    }

    /// Store a transformed version under a filename derived from `version`.
    /// Rejects empty files, unsafe filenames and invalid version names.
    pub fn store_version<S: Storage>(
        &self,
        storage: &mut S,
        file: &UploadedFile,
        version: &str,
        transform: Transform,
    ) -> Result<StoredFile, UploaderError> {
        if file.data.is_empty() {
            return Err(UploaderError::EmptyFile);
        }
        if version.trim().is_empty()
            || version == "."
            || version.contains('/')
            || version.contains('\\')
            || version.contains("..")
            || version.chars().any(char::is_control)
        {
            return Err(UploaderError::InvalidFilename);
        }
        let base = Self::sanitize_filename(&file.filename)?;
        let versioned = version_filename(&base, version);
        self.store_named(storage, &versioned, &file.data, Some(transform))
    }

    /// Validate `original` and return its stored bytes, if present.
    ///
    /// The original filename is sanitized with the same rules as [`Self::store`],
    /// so a lookup works with the name before sanitizing as well as after.
    pub fn retrieve<'a, S: Storage>(
        &self,
        storage: &'a S,
        original: &str,
    ) -> Result<Option<&'a [u8]>, UploaderError> {
        let filename = Self::sanitize_filename(original)?;
        Ok(storage.retrieve(&self.path(&filename)))
    }

    /// Validate `original`, delete its stored file and report whether it existed.
    pub fn remove<S: Storage>(
        &self,
        storage: &mut S,
        original: &str,
    ) -> Result<bool, UploaderError> {
        let filename = Self::sanitize_filename(original)?;
        Ok(storage.delete(&self.path(&filename)))
    }

    /// Validate `original` and return its public storage URL.
    pub fn url<S: Storage>(&self, storage: &S, original: &str) -> Result<String, UploaderError> {
        let filename = Self::sanitize_filename(original)?;
        Ok(storage.url(&self.path(&filename)))
    }

    fn store_named<S: Storage>(
        &self,
        storage: &mut S,
        filename: &str,
        data: &[u8],
        transform: Option<Transform>,
    ) -> Result<StoredFile, UploaderError> {
        let path = self.path(filename);
        let url = storage.store(&path, data)?;
        Ok(StoredFile {
            filename: filename.to_string(),
            path,
            url,
            transform,
        })
    }
}

fn version_filename(filename: &str, version: &str) -> String {
    match filename.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => format!("{stem}_{version}.{extension}"),
        _ => format!("{filename}_{version}"),
    }
}
