# fastimage

Image format, dimensions, animation and EXIF orientation detection from bytes.

**Ports:** the Ruby [`fastimage`](https://github.com/sds/fastimage) gem.

Part of [`rails-ports`](../../README.md) (0.1.0, path dependency only).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
fastimage = { path = "crates/fastimage" }
```

## Quick start

```rust
use fastimage::{FastImage, ImageFormat};

let info = FastImage::from_path("photo.png").unwrap();
println!("{} {}x{} animated={}", info.format, info.width, info.height, info.animated);
if info.format == ImageFormat::Jpeg {
    println!("orientation: {:?}", info.orientation);
}
```

For in-memory data use `FastImage::from_bytes(&bytes).unwrap()` instead of
`from_path`.

## API

| Item | Behaviour |
|---|---|
| `FastImage::from_bytes(&[u8]) -> Result<ImageInfo, FastImageError>` | Sniff the header from memory. |
| `FastImage::from_path(path) -> Result<ImageInfo, FastImageError>` | Read a file (`Io` error on failure) and sniff it. |
| `ImageInfo { format, width, height, animated, orientation }` | Parsed header fields. |
| `ImageFormat::{Png, Gif, Jpeg, Webp, Bmp, Tiff, Ico, Svg, Psd, Avif}` | `as_str()` / `Display` return lowercase names (`"png"`, `"jpeg"`, ...). |
| `FastImageError::{UnknownFormat, Truncated, Invalid(&'static str), Io(std::io::Error)}` | Typed errors; no panics on short or malformed input. |

## Formats read

| Format | Size source | Animated | Orientation |
|---|---|---|---|
| PNG | IHDR width/height (big-endian) | `acTL` chunk before `IDAT` (APNG) | — |
| GIF | Logical screen descriptor | More than one image descriptor or a `NETSCAPE2.0` / `ANIMEXTS` application extension | — |
| JPEG | SOF0/1/2/3/5/6/7/9/10/11/13/14/15 markers | false | EXIF APP1 IFD0 tag `0x0112` (1..=8), little or big endian TIFF |
| WebP | `VP8 `, `VP8L`, or `VP8X` canvas | `ANIM` chunk or `VP8X` animation flag | — |
| BMP | DIB header (core 12-byte or ≥ 40-byte info header; negative height = top-down) | false | — |
| TIFF | IFD0 tags 256 (width), 257 (height), SHORT or LONG, II/MM byte order | false | — |
| ICO | First directory entry; 0 means 256 | false | — |
| SVG | Opening `<svg>` `width`/`height` (unitless or `px`) or `viewBox` | false | — |
| PSD | Header height then width (big-endian) | false | — |
| AVIF | First `ispe` box under `meta`/`iprp`/`ipco` | `avis` major brand | — |

## Behaviour notes and divergences

- The gem raises on unreadable or unrecognised images; this crate returns
  `Err(FastImageError::...)`.
- `from_bytes` never reads pixel data beyond headers and never panics; tests
  feed every truncated prefix of each fixture.
- SVG sizes with non-pixel CSS units (`%`, `em`, `pt`) are ignored and fall
  back to `viewBox`; fractional pixel sizes are rounded to the nearest whole
  number.
- ICO embedded PNG/bitmap payloads are not inspected; dimensions come from the
  directory entry.
- GIF animation detection scans blocks after the logical screen descriptor; a
  truncated block list ends the scan without failing once dimensions are known.

## Limits

- No WebP chunk CRC validation, no JPEG entropy-data validation, no PNG CRC
  validation: only headers and container structure are checked.
- EXIF parsing reads IFD0 only (no GPS, no extended EXIF) and only for JPEG.
- TIFF reads IFD0 only (no BigTIFF, no EXIF sub-IFDs).
- AVIF support covers the `meta -> iprp -> ipco -> ispe` path used by still and
  animated AVIF images; HEIC is not part of this crate (use `marcel` for MIME).

## Tests

```sh
cargo test -p fastimage --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/fastimage
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/fastimage
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/fastimage-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
