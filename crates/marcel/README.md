# marcel

MIME type detection by magic bytes and filename extension.

**Ports:** the Ruby [`marcel`](https://github.com/rails/marcel) gem.

Part of [`rails-ports`](../../README.md) (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
marcel = { path = "crates/marcel" }
```

## Quick start

```rust
use marcel::Marcel;

let by_bytes = Marcel::from_bytes(b"%PDF-1.7\n");
assert_eq!(by_bytes.mime_type(), "application/pdf");
assert_eq!(by_bytes.media_type(), "application");

let by_name = Marcel::from_name("photo.JPG");
assert_eq!(by_name.mime_type(), "image/jpeg");

// Magic bytes win over a misleading name.
let both = Marcel::from_bytes_and_name(b"\x89PNG\r\n\x1a\n", "notes.txt");
assert_eq!(both.mime_type(), "image/png");
```

## API

| Item | Behaviour |
|---|---|
| `Marcel::from_bytes(&[u8]) -> Marcel` | Magic-byte detection only. |
| `Marcel::from_name(&str) -> Marcel` | Extension detection only, case-insensitive, path-aware (`a/b.JPG`, `C:\x.JPG`). |
| `Marcel::from_bytes_and_name(&[u8], &str) -> Marcel` | Magic first, extension fallback; known ZIP-document extensions refine generic ZIP magic. |
| `Marcel::mime_type(&self) -> &'static str` | Full MIME type, default `application/octet-stream`. |
| `Marcel::media_type(&self) -> &'static str` | Part before `/` (`image`, `audio`, `video`, `text`, `application`, ...). |
| `DEFAULT_MIME_TYPE` | `"application/octet-stream"`. |

## Magic families

- **Images:** PNG, JPEG, GIF87a/89a, WebP (`RIFF` + `WEBP`), BMP, TIFF (II/MM),
  ICO, HEIC/HEIF brands, AVIF brands.
- **Documents and archives:** PDF, ZIP (local header, empty archive, spanned),
  GZIP, BZIP2, XZ, 7z, RAR (v4 and v5 signatures), TAR (`ustar` at offset 257).
- **Executables and data:** ELF, Mach-O (32/64, both byte orders, fat), PE
  (`MZ` with a valid `PE\0\0` pointer at `e_lfanew`), SQLite, WebAssembly.
- **Audio and video:** MP3 (`ID3` or frame sync), OGG, FLAC, WAV (`RIFF`+`WAVE`),
  AVI (`RIFF`+`AVI `), WebM/Matroska (EBML; `webm` in the first 64 bytes selects
  WebM, otherwise Matroska), MP4 family brands (`isom`, `mp42`, `M4A `, `qt  `,
  `3gp*`, `heic`, `avif`, ...).
- **Text:** after a UTF-8 BOM and whitespace, `<!doctype html`/`<html` ->
  `text/html`; `<svg` or XML containing `<svg` in the first 1024 bytes ->
  `image/svg+xml`; `<?xml` without SVG -> `application/xml`. Binary magic is
  checked first, so a PNG that happens to contain `<svg` stays `image/png`.

## Extension table

Extension fallback covers 90+ common extensions: images (`jpg`, `jpeg`, `jpe`,
`png`, `gif`, `webp`, `svg`, `svgz`, `ico`, `bmp`, `tif`, `tiff`, `avif`,
`heic`, `heif`), text/markup (`txt`, `text`, `log`, `md`, `csv`, `tsv`, `html`,
`htm`, `css`, `js`, `mjs`, `json`, `xml`, `yaml`, `yml`, `toml`), archives
(`zip`, `gz`, `gzip`, `tar`, `7z`, `rar`, `bz2`, `xz`), audio/video (`mp3`,
`wav`, `ogg`, `oga`, `opus`, `flac`, `m4a`, `mp4`, `m4v`, `mov`, `webm`, `mkv`,
`avi`, `mpeg`, `mpg`), documents (`pdf`, `doc`, `docx`, `xls`, `xlsx`, `ppt`,
`pptx`, `odt`, `ods`, `odp`, `ics`, `vcf`, `eml`, `rtf`, `epub`, `sql`, `sh`),
and fonts (`ttf`, `otf`, `woff`, `woff2`). Unknown or missing extensions return
`application/octet-stream`.

## Behaviour notes and divergences

- Leading UTF-8 BOM and whitespace are ignored for HTML, SVG and XML
  detection, including `<?xml` prologs, and an XML document containing `<svg`
  in its first 1024 bytes reports `image/svg+xml`.
- The gem reads through `MimeType.for(io, name:)` and inspects ZIP/Office
  contents; this crate never decompresses. `from_bytes_and_name` therefore
  reports an Office/OpenDocument/EPUB/JAR MIME type only when the filename
  carries that extension; otherwise a ZIP is `application/zip`.
- The gem recognises several hundred extensions via its MIME database; the
  table here is a curated, tested subset documented above.
- Some MIME choices are the common IANA-style names (`image/vnd.microsoft.icon`,
  `application/vnd.sqlite3`, `application/x-mach-binary`,
  `video/x-matroska`), not necessarily the exact strings from the gem's
  database.
- `from_bytes_and_name` prefers magic over name except for ZIP-based document
  extensions, where the extension is more specific than `application/zip`.

## Limits

- No text-encoding detection beyond HTML/SVG/XML starts; GBK/UTF-16 text is not
  recognised without an extension.
- No content validation: any input with a matching prefix reports the type.
- Not every brand/signature in the wild is listed; unknown signatures fall
  through to extension or default.

## Tests

```sh
cargo test -p marcel --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/marcel
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/marcel
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/marcel-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
