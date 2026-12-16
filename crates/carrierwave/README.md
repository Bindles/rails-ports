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

- `Uploader::new(store_dir)`, `sanitize_filename`, `filename`, `path`, `store`, `store_version`, `retrieve`, `remove`, `url`.
- `UploadedFile { filename, data, content_type }` with `new` and `with_content_type`.
- `Storage` trait: `store`, `retrieve`, `delete`, `url`; `MemoryStorage` implements it in memory.
- `Transform`: `Resize`, `Crop`, `Rotate` recorded on `StoredFile` versions.
- `UploaderError`: `EmptyFilename`, `InvalidFilename`, `EmptyFile`.

## Behaviour notes

- Filenames keep ASCII letters, digits, `.`, `_` and `-`; other characters become `_`.
- Names with `/`, `\`, `..`, `.` or empty names are rejected with `InvalidFilename` or `EmptyFilename`.
- Empty files are rejected with `EmptyFile`. Versions add `_<version>` before the extension.
- `MemoryStorage` serves files at `/uploads/<path>`.

## Divergences and limits

- No image processing: transforms are metadata only and bytes are stored unchanged.
- No background processing, ORM mounting, fog/S3 adapters or content-type sniffing. Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p carrierwave --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/carrierwave
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/carrierwave
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/carrierwave-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
