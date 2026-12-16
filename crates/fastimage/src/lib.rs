//! Image format, dimensions and animation detection from bytes, shaped like
//! the Ruby `fastimage` gem.
//!
//! The crate reads only the header bytes it needs; nothing is decoded into
//! pixels. It never panics on short or malformed input.
//!
//! ```
//! use fastimage::{FastImage, ImageFormat};
//!
//! // A minimal PNG: signature, IHDR chunk (13 bytes), CRC.
//! let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
//! png.extend_from_slice(&13u32.to_be_bytes());
//! png.extend_from_slice(b"IHDR");
//! png.extend_from_slice(&120u32.to_be_bytes());
//! png.extend_from_slice(&80u32.to_be_bytes());
//! png.extend_from_slice(&[8, 6, 0, 0, 0]);
//! png.extend_from_slice(&[0; 4]);
//!
//! let info = FastImage::from_bytes(&png).unwrap();
//! assert_eq!(info.format, ImageFormat::Png);
//! assert_eq!((info.width, info.height), (120, 80));
//! assert!(!info.animated);
//! ```
//!
//! # Limits
//!
//! - Dimensions come from headers; corrupt pixel data after the header is not
//!   detected.
//! - SVG support reads `width`/`height` (unitless or `px`) and `viewBox`; other
//!   CSS units (%, em, pt) are not resolved.
//! - JPEG EXIF orientation comes from IFD0 tag `0x0112` in an APP1 `Exif\0\0`
//!   segment.
//! - AVIF reads the first `ispe` box under `meta`/`iprp`/`ipco`.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;
use std::path::Path;

use thiserror::Error;

/// Image container formats understood by [`FastImage`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImageFormat {
    /// Portable Network Graphics (PNG).
    Png,
    /// Graphics Interchange Format (GIF).
    Gif,
    /// JPEG image.
    Jpeg,
    /// WebP image.
    Webp,
    /// Windows bitmap (BMP).
    Bmp,
    /// Tagged Image File Format (TIFF).
    Tiff,
    /// Windows icon or cursor (ICO).
    Ico,
    /// Scalable Vector Graphics (SVG).
    Svg,
    /// Adobe Photoshop document (PSD).
    Psd,
    /// AV1 Image File Format (AVIF).
    Avif,
}

impl ImageFormat {
    /// Lowercase format name, matching the gem's symbol names.
    pub fn as_str(self) -> &'static str {
        match self {
            ImageFormat::Png => "png",
            ImageFormat::Gif => "gif",
            ImageFormat::Jpeg => "jpeg",
            ImageFormat::Webp => "webp",
            ImageFormat::Bmp => "bmp",
            ImageFormat::Tiff => "tiff",
            ImageFormat::Ico => "ico",
            ImageFormat::Svg => "svg",
            ImageFormat::Psd => "psd",
            ImageFormat::Avif => "avif",
        }
    }
}

impl fmt::Display for ImageFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What [`FastImage`] found in the header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageInfo {
    /// Detected container format.
    pub format: ImageFormat,
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// True when the header reports more than one frame or an animation marker.
    pub animated: bool,
    /// JPEG EXIF orientation (1..=8), when present.
    pub orientation: Option<u8>,
}

/// Errors returned by [`FastImage`].
#[derive(Debug, Error)]
pub enum FastImageError {
    /// The bytes do not match a supported image signature.
    #[error("unknown image format")]
    UnknownFormat,
    /// The input ended before the required header fields were complete.
    #[error("truncated image data")]
    Truncated,
    /// The header parsed but contained an invalid value, such as a zero dimension.
    #[error("invalid image data: {0}")]
    Invalid(&'static str),
    /// Reading from a path failed.
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
}

/// Entry point for image sniffing.
pub struct FastImage;

impl FastImage {
    /// Read format, dimensions, animation and orientation from `bytes`.
    pub fn from_bytes(bytes: &[u8]) -> Result<ImageInfo, FastImageError> {
        if bytes.is_empty() {
            return Err(FastImageError::UnknownFormat);
        }

        if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            return parse_png(bytes);
        }
        if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
            return parse_gif(bytes);
        }
        if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            return parse_jpeg(bytes);
        }
        if bytes.starts_with(b"RIFF") {
            if bytes.len() < 12 {
                return Err(FastImageError::Truncated);
            }
            if &bytes[8..12] == b"WEBP" {
                return parse_webp(bytes);
            }
            return Err(FastImageError::UnknownFormat);
        }
        if bytes.starts_with(b"BM") {
            return parse_bmp(bytes);
        }
        if bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*") {
            return parse_tiff(bytes);
        }
        if bytes.starts_with(&[0, 0, 1, 0]) {
            return parse_ico(bytes);
        }
        if bytes.starts_with(b"8BPS") {
            return parse_psd(bytes);
        }
        if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
            let brand = &bytes[8..12];
            if brand == b"avif" || brand == b"avis" {
                return parse_avif(bytes, brand == b"avis");
            }
        }
        if looks_like_svg(bytes) {
            return parse_svg(bytes);
        }

        Err(FastImageError::UnknownFormat)
    }

    /// Read a file from disk and sniff its image header.
    pub fn from_path(path: impl AsRef<Path>) -> Result<ImageInfo, FastImageError> {
        let bytes = std::fs::read(path)?;
        Self::from_bytes(&bytes)
    }
}

fn info(
    format: ImageFormat,
    width: u32,
    height: u32,
    animated: bool,
    orientation: Option<u8>,
) -> Result<ImageInfo, FastImageError> {
    if width == 0 || height == 0 {
        return Err(FastImageError::Invalid("zero image dimension"));
    }
    Ok(ImageInfo {
        format,
        width,
        height,
        animated,
        orientation,
    })
}

fn u16_be(b: &[u8], off: usize) -> Option<u16> {
    let end = off.checked_add(2)?;
    let s = b.get(off..end)?;
    Some(u16::from_be_bytes([s[0], s[1]]))
}

fn u32_be(b: &[u8], off: usize) -> Option<u32> {
    let end = off.checked_add(4)?;
    let s = b.get(off..end)?;
    Some(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

fn u32_le(b: &[u8], off: usize) -> Option<u32> {
    let end = off.checked_add(4)?;
    let s = b.get(off..end)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn read_u16(b: &[u8], off: usize, little: bool) -> Option<u16> {
    let end = off.checked_add(2)?;
    let s = b.get(off..end)?;
    Some(if little {
        u16::from_le_bytes([s[0], s[1]])
    } else {
        u16::from_be_bytes([s[0], s[1]])
    })
}

fn read_u32(b: &[u8], off: usize, little: bool) -> Option<u32> {
    let end = off.checked_add(4)?;
    let s = b.get(off..end)?;
    Some(if little {
        u32::from_le_bytes([s[0], s[1], s[2], s[3]])
    } else {
        u32::from_be_bytes([s[0], s[1], s[2], s[3]])
    })
}

// ---------------------------------------------------------------------------
// PNG
// ---------------------------------------------------------------------------

fn parse_png(bytes: &[u8]) -> Result<ImageInfo, FastImageError> {
    // signature (8) + chunk length (4) + type (4) + IHDR data (13) + CRC (4)
    if bytes.len() < 33 {
        return Err(FastImageError::Truncated);
    }
    if &bytes[12..16] != b"IHDR" {
        return Err(FastImageError::Invalid("png: missing IHDR chunk"));
    }
    let width = u32_be(bytes, 16).ok_or(FastImageError::Truncated)?;
    let height = u32_be(bytes, 20).ok_or(FastImageError::Truncated)?;

    let mut animated = false;
    let mut pos = 8usize;
    while pos + 8 <= bytes.len() {
        let len = u32_be(bytes, pos).ok_or(FastImageError::Truncated)? as usize;
        let ctype = &bytes[pos + 4..pos + 8];
        if ctype == b"acTL" {
            animated = true;
        }
        if ctype == b"IDAT" || ctype == b"IEND" {
            break;
        }
        let Some(next) = pos.checked_add(12).and_then(|p| p.checked_add(len)) else {
            break;
        };
        if next > bytes.len() {
            break;
        }
        pos = next;
    }

    info(ImageFormat::Png, width, height, animated, None)
}

// ---------------------------------------------------------------------------
// GIF
// ---------------------------------------------------------------------------

fn parse_gif(bytes: &[u8]) -> Result<ImageInfo, FastImageError> {
    if bytes.len() < 13 {
        return Err(FastImageError::Truncated);
    }
    let width = u16::from_le_bytes([bytes[6], bytes[7]]) as u32;
    let height = u16::from_le_bytes([bytes[8], bytes[9]]) as u32;
    let packed = bytes[10];

    let mut pos = 13usize;
    if packed & 0x80 != 0 {
        let entries = 1usize << ((packed & 0x07) + 1);
        let Some(table_len) = entries.checked_mul(3) else {
            return info(ImageFormat::Gif, width, height, false, None);
        };
        pos = pos.saturating_add(table_len);
    }

    let mut image_count = 0usize;
    let mut loop_extension = false;

    while pos < bytes.len() {
        match bytes[pos] {
            0x2C => {
                // Image descriptor: 1 marker + 9 bytes + optional local color table.
                image_count += 1;
                let Some(desc_end) = pos.checked_add(10) else {
                    break;
                };
                if desc_end > bytes.len() {
                    break;
                }
                let lpacked = bytes[pos + 9];
                let mut p = desc_end;
                if lpacked & 0x80 != 0 {
                    let entries = 1usize << ((lpacked & 0x07) + 1);
                    p = match entries.checked_mul(3).and_then(|n| p.checked_add(n)) {
                        Some(next) => next,
                        None => break,
                    };
                }
                // LZW minimum code size, then data sub-blocks.
                let Some(mut p) = p.checked_add(1) else { break };
                if p > bytes.len() {
                    break;
                }
                loop {
                    let Some(&size) = bytes.get(p) else {
                        p = usize::MAX;
                        break;
                    };
                    p = match (p + 1).checked_add(size as usize) {
                        Some(next) if next <= bytes.len() => next,
                        _ => {
                            p = usize::MAX;
                            break;
                        }
                    };
                    if size == 0 {
                        break;
                    }
                }
                if p == usize::MAX {
                    break;
                }
                pos = p;
            }
            0x21 => {
                // Extension: label byte then sub-blocks.
                let Some(&label) = bytes.get(pos + 1) else {
                    break;
                };
                let mut p = pos + 2;
                let mut first_block = true;
                loop {
                    let Some(&size) = bytes.get(p) else {
                        p = usize::MAX;
                        break;
                    };
                    p += 1;
                    if size == 0 {
                        break;
                    }
                    let end = match p.checked_add(size as usize) {
                        Some(e) if e <= bytes.len() => e,
                        _ => {
                            p = usize::MAX;
                            break;
                        }
                    };
                    if label == 0xFF && first_block && size >= 7 {
                        let block = &bytes[p..end];
                        if block.starts_with(b"NETSCAPE") || block.starts_with(b"ANIMEXTS") {
                            loop_extension = true;
                        }
                    }
                    first_block = false;
                    p = end;
                }
                if p == usize::MAX {
                    break;
                }
                pos = p;
            }
            0x3B => break,
            _ => break,
        }
    }

    let animated = image_count > 1 || loop_extension;
    info(ImageFormat::Gif, width, height, animated, None)
}

// ---------------------------------------------------------------------------
// JPEG
// ---------------------------------------------------------------------------

fn is_sof(marker: u8) -> bool {
    matches!(
        marker,
        0xC0 | 0xC1 | 0xC2 | 0xC3 | 0xC5 | 0xC6 | 0xC7 | 0xC9 | 0xCA | 0xCB | 0xCD | 0xCE | 0xCF
    )
}

fn parse_jpeg(bytes: &[u8]) -> Result<ImageInfo, FastImageError> {
    let mut pos = 2usize;
    let mut dims: Option<(u32, u32)> = None;
    let mut orientation: Option<u8> = None;

    while pos < bytes.len() {
        if bytes[pos] != 0xFF {
            return Err(FastImageError::Invalid("jpeg: expected marker prefix"));
        }
        while pos < bytes.len() && bytes[pos] == 0xFF {
            pos += 1;
        }
        let Some(&marker) = bytes.get(pos) else {
            break;
        };
        pos += 1;

        match marker {
            0x00 => return Err(FastImageError::Invalid("jpeg: stuffed byte outside scan")),
            0xD8 | 0x01 | 0xD0..=0xD7 => continue,
            0xD9 | 0xDA => break, // EOI or SOS
            _ => {}
        }

        let Some(len16) = u16_be(bytes, pos) else {
            break;
        };
        if len16 < 2 {
            return Err(FastImageError::Invalid("jpeg: bad segment length"));
        }
        let seg_end = match pos.checked_add(len16 as usize) {
            Some(e) if e <= bytes.len() => e,
            _ => return Err(FastImageError::Truncated),
        };
        let payload = &bytes[pos + 2..seg_end];

        if is_sof(marker) {
            if payload.len() < 5 {
                return Err(FastImageError::Truncated);
            }
            let height = u16::from_be_bytes([payload[1], payload[2]]) as u32;
            let width = u16::from_be_bytes([payload[3], payload[4]]) as u32;
            if width == 0 || height == 0 {
                return Err(FastImageError::Invalid("jpeg: zero dimension"));
            }
            dims = Some((width, height));
        } else if marker == 0xE1 {
            if let Some(o) = parse_exif_orientation(payload) {
                orientation = Some(o);
            }
        }

        pos = seg_end;
    }

    match dims {
        Some((width, height)) => info(ImageFormat::Jpeg, width, height, false, orientation),
        None => {
            if bytes.len() < 4 {
                Err(FastImageError::Truncated)
            } else {
                Err(FastImageError::Invalid("jpeg: no SOF marker"))
            }
        }
    }
}

fn parse_exif_orientation(payload: &[u8]) -> Option<u8> {
    if payload.len() < 14 || &payload[0..6] != b"Exif\0\0" {
        return None;
    }
    let tiff = &payload[6..];
    let little = if tiff.starts_with(b"II*\0") {
        true
    } else if tiff.starts_with(b"MM\0*") {
        false
    } else {
        return None;
    };
    let ifd_off = read_u32(tiff, 4, little)? as usize;
    let count = read_u16(tiff, ifd_off, little)? as usize;
    let entries_start = ifd_off.checked_add(2)?;
    for i in 0..count {
        let entry = entries_start.checked_add(i.checked_mul(12)?)?;
        if entry.checked_add(12)? > tiff.len() {
            return None;
        }
        let tag = read_u16(tiff, entry, little)?;
        if tag == 0x0112 {
            let typ = read_u16(tiff, entry + 2, little)?;
            let cnt = read_u32(tiff, entry + 4, little)?;
            if cnt < 1 {
                return None;
            }
            let value = match typ {
                3 => read_u16(tiff, entry + 8, little)? as u32,
                4 => read_u32(tiff, entry + 8, little)?,
                _ => return None,
            };
            if (1..=8).contains(&value) {
                return Some(value as u8);
            }
            return None;
        }
    }
    None
}

// ---------------------------------------------------------------------------
// WebP
// ---------------------------------------------------------------------------

fn parse_webp(bytes: &[u8]) -> Result<ImageInfo, FastImageError> {
    let mut pos = 12usize;
    let mut dims: Option<(u32, u32)> = None;
    let mut vp8x: Option<(u32, u32)> = None;
    let mut animated = false;

    while pos + 8 <= bytes.len() {
        let fourcc = &bytes[pos..pos + 4];
        let size = u32_le(bytes, pos + 4).ok_or(FastImageError::Truncated)? as usize;
        let data_start = pos + 8;
        let Some(data_end) = data_start.checked_add(size) else {
            break;
        };
        if data_end > bytes.len() {
            break;
        }
        let data = &bytes[data_start..data_end];

        match fourcc {
            b"VP8X" if data.len() >= 10 => {
                let flags = data[0];
                let width = 1 + u32::from_le_bytes([data[4], data[5], data[6], 0]);
                let height = 1 + u32::from_le_bytes([data[7], data[8], data[9], 0]);
                if flags & 0x02 != 0 {
                    animated = true;
                }
                vp8x = Some((width, height));
            }
            b"ANIM" => animated = true,
            b"VP8 " if data.len() >= 10 && data[3..6] == [0x9D, 0x01, 0x2A] => {
                let width = (u16::from_le_bytes([data[6], data[7]]) & 0x3FFF) as u32;
                let height = (u16::from_le_bytes([data[8], data[9]]) & 0x3FFF) as u32;
                if width > 0 && height > 0 {
                    dims.get_or_insert((width, height));
                }
            }
            b"VP8L" if data.len() >= 5 && data[0] == 0x2F => {
                let bits = u32::from_le_bytes([data[1], data[2], data[3], data[4]]);
                let width = (bits & 0x3FFF) + 1;
                let height = ((bits >> 14) & 0x3FFF) + 1;
                dims.get_or_insert((width, height));
            }
            _ => {}
        }

        let next = data_end + (size & 1);
        if next <= pos {
            break;
        }
        pos = next;
    }

    let Some((width, height)) = vp8x.or(dims) else {
        return if pos <= 12 {
            Err(FastImageError::Truncated)
        } else {
            Err(FastImageError::Invalid("webp: missing image dimensions"))
        };
    };

    info(ImageFormat::Webp, width, height, animated, None)
}

// ---------------------------------------------------------------------------
// BMP
// ---------------------------------------------------------------------------

fn parse_bmp(bytes: &[u8]) -> Result<ImageInfo, FastImageError> {
    if bytes.len() < 18 {
        return Err(FastImageError::Truncated);
    }
    let dib_size = u32_le(bytes, 14).ok_or(FastImageError::Truncated)?;
    let (width, height) = if dib_size == 12 {
        // BITMAPCOREHEADER
        if bytes.len() < 22 {
            return Err(FastImageError::Truncated);
        }
        let w = u16::from_le_bytes([bytes[18], bytes[19]]) as u32;
        let h = u16::from_le_bytes([bytes[20], bytes[21]]) as u32;
        (w, h)
    } else if dib_size >= 40 {
        if bytes.len() < 26 {
            return Err(FastImageError::Truncated);
        }
        let w = i32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]);
        let h = i32::from_le_bytes([bytes[22], bytes[23], bytes[24], bytes[25]]);
        if w <= 0 {
            return Err(FastImageError::Invalid("bmp: non-positive width"));
        }
        if h == 0 {
            return Err(FastImageError::Invalid("bmp: zero height"));
        }
        (w as u32, h.unsigned_abs())
    } else {
        return Err(FastImageError::Invalid("bmp: unsupported DIB header"));
    };
    info(ImageFormat::Bmp, width, height, false, None)
}

// ---------------------------------------------------------------------------
// TIFF
// ---------------------------------------------------------------------------

fn parse_tiff(bytes: &[u8]) -> Result<ImageInfo, FastImageError> {
    if bytes.len() < 8 {
        return Err(FastImageError::Truncated);
    }
    let little = bytes.starts_with(b"II*\0");
    let ifd_off = read_u32(bytes, 4, little).ok_or(FastImageError::Truncated)? as usize;
    let count = read_u16(bytes, ifd_off, little).ok_or(FastImageError::Truncated)? as usize;
    let entries_start = ifd_off
        .checked_add(2)
        .ok_or(FastImageError::Invalid("tiff: bad IFD offset"))?;

    let mut width: Option<u32> = None;
    let mut height: Option<u32> = None;

    for i in 0..count {
        let entry = entries_start
            .checked_add(i.checked_mul(12).ok_or(FastImageError::Truncated)?)
            .ok_or(FastImageError::Truncated)?;
        let end = entry.checked_add(12).ok_or(FastImageError::Truncated)?;
        if end > bytes.len() {
            return Err(FastImageError::Truncated);
        }
        let tag = read_u16(bytes, entry, little).ok_or(FastImageError::Truncated)?;
        if tag != 256 && tag != 257 {
            continue;
        }
        let typ = read_u16(bytes, entry + 2, little).ok_or(FastImageError::Truncated)?;
        let cnt = read_u32(bytes, entry + 4, little).ok_or(FastImageError::Truncated)?;
        if cnt < 1 {
            continue;
        }
        let value = match typ {
            3 => u32::from(read_u16(bytes, entry + 8, little).ok_or(FastImageError::Truncated)?),
            4 => read_u32(bytes, entry + 8, little).ok_or(FastImageError::Truncated)?,
            _ => continue,
        };
        if tag == 256 {
            width = Some(value);
        } else {
            height = Some(value);
        }
        if width.is_some() && height.is_some() {
            break;
        }
    }

    match (width, height) {
        (Some(w), Some(h)) => info(ImageFormat::Tiff, w, h, false, None),
        _ => Err(FastImageError::Invalid("tiff: missing dimensions")),
    }
}

// ---------------------------------------------------------------------------
// ICO
// ---------------------------------------------------------------------------

fn parse_ico(bytes: &[u8]) -> Result<ImageInfo, FastImageError> {
    if bytes.len() < 6 {
        return Err(FastImageError::Truncated);
    }
    let kind = u16::from_le_bytes([bytes[2], bytes[3]]);
    let count = u16::from_le_bytes([bytes[4], bytes[5]]);
    if kind != 1 || count == 0 {
        return Err(FastImageError::Invalid("ico: not an icon file"));
    }
    if bytes.len() < 22 {
        return Err(FastImageError::Truncated);
    }
    let width = if bytes[6] == 0 { 256 } else { bytes[6] as u32 };
    let height = if bytes[7] == 0 { 256 } else { bytes[7] as u32 };
    info(ImageFormat::Ico, width, height, false, None)
}

// ---------------------------------------------------------------------------
// SVG
// ---------------------------------------------------------------------------

fn looks_like_svg(bytes: &[u8]) -> bool {
    let trimmed = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let first = trimmed.iter().find(|b| !b.is_ascii_whitespace()).copied();
    if first != Some(b'<') {
        return false;
    }
    let limit = trimmed.len().min(8192);
    let lower: Vec<u8> = trimmed[..limit].to_ascii_lowercase();
    find_subslice(&lower, b"<svg")
        .map(|i| {
            matches!(
                lower.get(i + 4),
                Some(b' ' | b'\t' | b'\r' | b'\n' | b'>' | b'/')
            )
        })
        .unwrap_or(false)
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn parse_svg(bytes: &[u8]) -> Result<ImageInfo, FastImageError> {
    let text = String::from_utf8_lossy(bytes);
    let lower = text.to_ascii_lowercase();
    let start = find_subslice(lower.as_bytes(), b"<svg").ok_or(FastImageError::UnknownFormat)?;
    let Some(rel_end) = text[start..].find('>') else {
        return Err(FastImageError::Truncated);
    };
    let tag = &text[start..start + rel_end + 1];

    let width = svg_attr(tag, "width").and_then(|v| parse_svg_length(&v));
    let height = svg_attr(tag, "height").and_then(|v| parse_svg_length(&v));

    if let (Some(w), Some(h)) = (width, height) {
        return info(ImageFormat::Svg, w, h, false, None);
    }

    if let Some(view_box) = svg_attr(tag, "viewbox") {
        let nums: Vec<f64> = view_box
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse::<f64>().ok())
            .collect();
        if nums.len() >= 4 {
            let w = nums[2];
            let h = nums[3];
            if w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0 {
                let w = w.round();
                let h = h.round();
                if w >= 1.0 && h >= 1.0 && w <= u32::MAX as f64 && h <= u32::MAX as f64 {
                    return info(ImageFormat::Svg, w as u32, h as u32, false, None);
                }
            }
        }
    }

    Err(FastImageError::Invalid("svg: missing dimensions"))
}

fn parse_svg_length(raw: &str) -> Option<u32> {
    let value = raw.trim();
    let lower = value.to_ascii_lowercase();
    let number = if let Some(stripped) = lower.strip_suffix("px") {
        stripped.trim()
    } else if lower
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '.' | '+' | '-' | 'e' | 'E'))
    {
        lower.as_str()
    } else {
        return None;
    };
    let parsed = number.parse::<f64>().ok()?;
    if !parsed.is_finite() || parsed <= 0.0 {
        return None;
    }
    let rounded = parsed.round();
    if rounded < 1.0 || rounded > u32::MAX as f64 {
        return None;
    }
    Some(rounded as u32)
}

/// Find an attribute value in an opening SVG tag (ASCII attribute names).
fn svg_attr(tag: &str, name: &str) -> Option<String> {
    let bytes = tag.as_bytes();
    let mut i = 4usize; // after "<svg"
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b'/') {
            i += 1;
        }
        let name_start = i;
        while i < bytes.len()
            && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'-' | b'_' | b':'))
        {
            i += 1;
        }
        if i == name_start {
            i += 1;
            continue;
        }
        let attr_name = &tag[name_start..i];
        let mut j = i;
        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        if j >= bytes.len() || bytes[j] != b'=' {
            i = j;
            continue;
        }
        j += 1;
        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        if j >= bytes.len() {
            return None;
        }
        let quote = bytes[j];
        let value: &str;
        if quote == b'"' || quote == b'\'' {
            j += 1;
            let vstart = j;
            while j < bytes.len() && bytes[j] != quote {
                j += 1;
            }
            value = &tag[vstart..j];
            if j < bytes.len() {
                j += 1;
            }
        } else {
            let vstart = j;
            while j < bytes.len()
                && !bytes[j].is_ascii_whitespace()
                && bytes[j] != b'>'
                && bytes[j] != b'/'
            {
                j += 1;
            }
            value = &tag[vstart..j];
        }
        if attr_name.eq_ignore_ascii_case(name) {
            return Some(value.to_string());
        }
        i = j;
    }
    None
}

// ---------------------------------------------------------------------------
// PSD
// ---------------------------------------------------------------------------

fn parse_psd(bytes: &[u8]) -> Result<ImageInfo, FastImageError> {
    if bytes.len() < 26 {
        return Err(FastImageError::Truncated);
    }
    let version = u16::from_be_bytes([bytes[4], bytes[5]]);
    if version != 1 {
        return Err(FastImageError::Invalid("psd: unsupported version"));
    }
    let height = u32_be(bytes, 14).ok_or(FastImageError::Truncated)?;
    let width = u32_be(bytes, 18).ok_or(FastImageError::Truncated)?;
    info(ImageFormat::Psd, width, height, false, None)
}

// ---------------------------------------------------------------------------
// AVIF
// ---------------------------------------------------------------------------

fn parse_avif(bytes: &[u8], animated: bool) -> Result<ImageInfo, FastImageError> {
    match find_ispe(bytes) {
        Some((width, height)) => info(ImageFormat::Avif, width, height, animated, None),
        None => Err(FastImageError::Invalid("avif: no ispe box found")),
    }
}

fn find_ispe(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut pos = 0usize;
    while pos + 8 <= bytes.len() {
        let size32 =
            u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]]) as u64;
        let kind = &bytes[pos + 4..pos + 8];
        let (header, size) = if size32 == 1 {
            if pos + 16 > bytes.len() {
                return None;
            }
            let mut arr = [0u8; 8];
            arr.copy_from_slice(&bytes[pos + 8..pos + 16]);
            (16usize, u64::from_be_bytes(arr))
        } else if size32 == 0 {
            (8usize, (bytes.len() - pos) as u64)
        } else {
            (8usize, size32)
        };
        if size < header as u64 {
            return None;
        }
        let end = match (pos as u64).checked_add(size) {
            Some(e) if e <= bytes.len() as u64 => e as usize,
            _ => return None,
        };
        let payload = &bytes[pos + header..end];
        match kind {
            b"ispe" => {
                if payload.len() >= 12 {
                    let width =
                        u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]);
                    let height =
                        u32::from_be_bytes([payload[8], payload[9], payload[10], payload[11]]);
                    if width > 0 && height > 0 {
                        return Some((width, height));
                    }
                }
                return None;
            }
            b"meta" => {
                let inner = payload.get(4..)?;
                if let Some(dims) = find_ispe(inner) {
                    return Some(dims);
                }
            }
            b"iprp" | b"ipco" => {
                if let Some(dims) = find_ispe(payload) {
                    return Some(dims);
                }
            }
            _ => {}
        }
        pos = end;
    }
    None
}
