# carrierwave

File uploader core for Rust, shaped like the `carrierwave` gem: filename sanitizing, store directories, paths, URLs, named versions and a `Storage` trait.

**Ports:** the `carrierwave` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
carrierwave = { path = "crates/carrierwave" }
```

## Quick start

```rust
use carrierwave::{MemoryStorage, Storage, UploadedFile, Uploader};

let uploader = Uploader::new("avatars");
let mut storage = MemoryStorage::default();
let file = UploadedFile::new("My Photo.PNG", vec![1, 2, 3]);
let stored = uploader.store(&mut storage, &file).unwrap();
assert_eq!(stored.filename, "My_Photo.PNG");
assert_eq!(stored.url, "/uploads/avatars/My_Photo.PNG");
assert_eq!(storage.retrieve("avatars/My_Photo.PNG"), Some(&[1, 2, 3][..]));
```

## API

| Item | Kind | Description |
|---|---|---|
| `UploadedFile::new(filename, data)` | constructor | Create an uploaded file from a filename and bytes. `data` accepts `Vec<u8>` or anything convertible into it. `content_type` starts as `None`. |
| `UploadedFile::with_content_type(self, type)` | builder | Set the optional MIME content type and return the file. |
| `UploadedFile` | struct | Public fields `filename: String`, `data: Vec<u8>` and `content_type: Option<String>`. |
| `Transform` | enum | `Resize(u32, u32)`, `Crop(u32, u32)` and `Rotate(u32)`. Recorded on stored versions; bytes are never changed. |
| `StoredFile` | struct | Public fields `filename`, `path`, `url` and `transform: Option<Transform>`. |
| `Uploader::new(store_dir)` | constructor | Create an uploader with a directory prefix. Accepts `&str` or `String`. |
| `Uploader::sanitize_filename(name)` | associated function | Validate and clean one filename. |
| `Uploader::filename(&self, original)` | method | Sanitize an original filename with the default rules. |
| `Uploader::path(&self, filename)` | method | Build the relative path from `store_dir` and a filename. |
| `Uploader::store(&self, storage, file)` | method | Sanitize and store a file without a transform. Rejects empty files and unsafe names. |
| `Uploader::store_version(&self, storage, file, version, transform)` | method | Store a named version with a recorded transform. |
| `Uploader::retrieve(&self, storage, original)` | method | Validate `original` and return stored bytes, if present. |
| `Uploader::remove(&self, storage, original)` | method | Validate `original`, delete its file and return whether it existed. |
| `Uploader::url(&self, storage, original)` | method | Validate `original` and build its public URL. |
| `Storage` | trait | Backend methods `store`, `retrieve`, `delete` and `url`. |
| `MemoryStorage` | struct | In-memory `Storage` implementation. Derives `Default`, `Clone`, `Debug`, `PartialEq` and `Eq`. |
| `UploaderError` | enum | `EmptyFilename`, `InvalidFilename` and `EmptyFile`. |

## Behaviour notes

- `sanitize_filename` rejects an empty string with `EmptyFilename`. It rejects `.` and any name containing `/`, `\` or the substring `..` with `InvalidFilename`; this includes names such as `photo..png`.
- Every other character outside ASCII letters, digits, `.`, `_` and `-` becomes `_`. This applies to spaces, punctuation and non-ASCII characters, so `résumé.pdf` becomes `r_sum_.pdf` and hidden files such as `.gitignore` remain valid.
- Sanitization is deterministic and does not trim trailing dots or spaces because those characters are already mapped to `_`.
- `Uploader::new` accepts any directory string. `path` trims leading and trailing `/` from `store_dir`. An empty directory, `/` or `///` produces just the filename; `/avatars/` and `avatars//` both produce `avatars/<filename>`. The caller must supply a safe directory if it comes from untrusted input.
- `store` checks for an empty byte vector first (`EmptyFile`), then sanitizes the filename, then stores the bytes. Storing the same path again overwrites the previous bytes.
- `store_version` checks the file bytes first (`EmptyFile`), then checks the version name, then sanitizes the original filename. A version is rejected with `InvalidFilename` when it is blank, equals `.`, contains `/`, `\`, `..` or a control character.
- A version name is inserted before the final extension: `photo.png` plus `thumb` becomes `photo_thumb.png`, and `archive.tar.gz` becomes `archive.tar_thumb.gz`. Names without an extension, or with an empty stem such as `.profile`, append `_<version>` instead (`avatar_small`, `.profile_thumb`).
- `store` and `store_version` return `StoredFile` with the final filename, relative path, backend URL and optional transform. The transform is metadata only; bytes are stored unchanged.
- `retrieve`, `remove` and `url` sanitize the supplied original name with the same rules as `store`. A lookup works with both the original name and the safe stored name, and unsafe names return the same errors as storing.
- `MemoryStorage` serves files at `/uploads/<path>` and implements overwrite, retrieve and delete semantics on a `HashMap`.

## Errors and edge cases

`UploaderError` implements `Display` and `std::error::Error`:

| Variant | Message | When it occurs |
|---|---|---|
| `EmptyFilename` | `filename is empty` | The filename is an empty string. |
| `InvalidFilename` | `filename is not safe` | The filename is `.`, contains `/`, `\` or `..`; or a version is blank, `.`, has a path separator, `..` or a control character. |
| `EmptyFile` | `file has no bytes` | `store` or `store_version` receives `data` with length 0. |

Validation runs before anything is written, so a failed store leaves storage unchanged. An uploader with a slash-only store directory stores at the root of the backend. Removing or retrieving an absent file is not an error: `retrieve` returns `Ok(None)` and `remove` returns `Ok(false)`.

## Examples

Store versions with transforms:

```rust
use carrierwave::{MemoryStorage, Transform, UploadedFile, Uploader};

let uploader = Uploader::new("images");
let mut storage = MemoryStorage::default();
let file = UploadedFile::new("photo.png", vec![7, 8]);
let thumb = uploader
    .store_version(&mut storage, &file, "thumb", Transform::Resize(100, 100))
    .unwrap();
assert_eq!(thumb.filename, "photo_thumb.png");
assert_eq!(thumb.path, "images/photo_thumb.png");
assert_eq!(thumb.transform, Some(Transform::Resize(100, 100)));

let original = uploader.store(&mut storage, &file).unwrap();
assert_eq!(original.path, "images/photo.png");
assert_eq!(uploader.retrieve(&storage, "photo.png").unwrap(), Some(&[7, 8][..]));
assert!(uploader.remove(&mut storage, "photo.png").unwrap());
assert!(!uploader.remove(&mut storage, "photo.png").unwrap());
```

Reject unsafe input:

```rust
use carrierwave::{UploadedFile, Uploader, UploaderError};

assert_eq!(
    Uploader::sanitize_filename("../secret"),
    Err(UploaderError::InvalidFilename)
);
assert_eq!(
    Uploader::new("files").path("a.txt"),
    "files/a.txt"
);
assert_eq!(
    Uploader::new("/").path("a.txt"),
    "a.txt"
);
assert_eq!(
    Uploader::new("files").store(
        &mut carrierwave::MemoryStorage::default(),
        &UploadedFile::new("a.txt", Vec::new())
    ),
    Err(UploaderError::EmptyFile)
);
```

## Divergences and limits

- No image processing: `Transform` is metadata and bytes are stored unchanged.
- No background processing, ORM mounting, fog/S3 adapters, content-type sniffing, image dimensions or remote storage.
- No configurable filename rules or per-version uploaders.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p carrierwave --all-features
```

Tests cover filename sanitization, traversal rejection, slash-only and trimmed store directories, version naming for multi-dot and hidden files, every transform variant, empty files, invalid versions, overwrites, delete semantics, validation on retrieve/remove/url, arbitrary bytes, content types and error display.

## License

MIT.

[port-repo]: https://github.com/Bindles/carrierwave
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/carrierwave
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/carrierwave-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
