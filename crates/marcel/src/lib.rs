//! MIME type detection by magic bytes and filename extension, shaped like the
//! Ruby `marcel` gem.
//!
//! ```
//! use marcel::Marcel;
//!
//! let by_bytes = Marcel::from_bytes(b"%PDF-1.7\n");
//! assert_eq!(by_bytes.mime_type(), "application/pdf");
//! assert_eq!(by_bytes.media_type(), "application");
//!
//! let by_name = Marcel::from_name("photo.JPG");
//! assert_eq!(by_name.mime_type(), "image/jpeg");
//!
//! // Magic bytes win over a misleading name.
//! let both = Marcel::from_bytes_and_name(b"\x89PNG\r\n\x1a\n", "notes.txt");
//! assert_eq!(both.mime_type(), "image/png");
//! ```
//!
//! # Limits
//!
//! - Magic detection is a prefix table, not a full file validator. A truncated
//!   or corrupt file with a matching prefix still reports the type.
//! - Container formats that need deeper inspection (Office Open XML, EPUB) are
//!   recognised by extension only; a ZIP with an unknown name is
//!   `application/zip`.
//! - Text detection understands HTML, SVG and generic XML at the start of the
//!   data. Plain text without a known extension is `application/octet-stream`.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// Default MIME type when nothing matches.
pub const DEFAULT_MIME_TYPE: &str = "application/octet-stream";

/// A detected MIME type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marcel {
    mime: &'static str,
}

impl Default for Marcel {
    fn default() -> Self {
        Marcel {
            mime: DEFAULT_MIME_TYPE,
        }
    }
}

impl Marcel {
    /// Detect the MIME type from magic bytes only.
    pub fn from_bytes(bytes: &[u8]) -> Marcel {
        Marcel {
            mime: detect_magic(bytes).unwrap_or(DEFAULT_MIME_TYPE),
        }
    }

    /// Detect the MIME type from the filename extension only (case-insensitive).
    pub fn from_name(name: &str) -> Marcel {
        Marcel {
            mime: detect_extension(name).unwrap_or(DEFAULT_MIME_TYPE),
        }
    }

    /// Detect from magic bytes first and fall back to the filename extension.
    ///
    /// ZIP-based document formats (Office Open XML, OpenDocument, EPUB, JAR)
    /// are the one exception: their magic is plain `application/zip`, so a
    /// known document extension is preferred over the generic ZIP type.
    pub fn from_bytes_and_name(bytes: &[u8], name: &str) -> Marcel {
        let magic = detect_magic(bytes);
        let extension = detect_extension(name);
        let mime = match (magic, extension) {
            (Some("application/zip"), Some(ext_mime)) if is_zip_document(ext_mime) => {
                Some(ext_mime)
            }
            (Some(magic_mime), _) => Some(magic_mime),
            (None, extension_mime) => extension_mime,
        };
        Marcel {
            mime: mime.unwrap_or(DEFAULT_MIME_TYPE),
        }
    }

    /// The detected MIME type, e.g. `"image/png"`.
    pub fn mime_type(&self) -> &'static str {
        self.mime
    }

    /// The top-level media type, e.g. `"image"`.
    pub fn media_type(&self) -> &'static str {
        self.mime.split('/').next().unwrap_or("application")
    }
}

fn is_zip_document(mime: &str) -> bool {
    mime == "application/epub+zip"
        || mime == "application/java-archive"
        || mime.starts_with("application/vnd.openxmlformats-officedocument.")
        || mime.starts_with("application/vnd.oasis.opendocument.")
}

// ---------------------------------------------------------------------------
// Magic bytes
// ---------------------------------------------------------------------------

fn detect_magic(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }
    if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("image/jpeg");
    }
    if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") {
        return Some("image/gif");
    }
    if b.len() >= 12 && &b[0..4] == b"RIFF" {
        match &b[8..12] {
            b"WEBP" => return Some("image/webp"),
            b"WAVE" => return Some("audio/wav"),
            b"AVI " => return Some("video/x-msvideo"),
            _ => {}
        }
    }
    if b.starts_with(b"BM") {
        return Some("image/bmp");
    }
    if b.starts_with(b"II*\0") || b.starts_with(b"MM\0*") {
        return Some("image/tiff");
    }
    if b.starts_with(&[0, 0, 1, 0]) {
        return Some("image/vnd.microsoft.icon");
    }
    if b.starts_with(b"%PDF-") {
        return Some("application/pdf");
    }
    if b.starts_with(b"PK\x03\x04") || b.starts_with(b"PK\x05\x06") || b.starts_with(b"PK\x07\x08")
    {
        return Some("application/zip");
    }
    if b.starts_with(&[0x1F, 0x8B]) {
        return Some("application/gzip");
    }
    if b.starts_with(b"BZh") {
        return Some("application/x-bzip2");
    }
    if b.starts_with(&[0xFD, 0x37, 0x7A, 0x58, 0x5A, 0x00]) {
        return Some("application/x-xz");
    }
    if b.starts_with(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]) {
        return Some("application/x-7z-compressed");
    }
    if b.starts_with(b"Rar!\x1a\x07") {
        return Some("application/vnd.rar");
    }
    if b.len() >= 262 && &b[257..262] == b"ustar" {
        return Some("application/x-tar");
    }
    if b.starts_with(b"\x7fELF") {
        return Some("application/x-elf");
    }
    if b.len() >= 4
        && matches!(
            &b[0..4],
            b"\xFE\xED\xFA\xCE"
                | b"\xFE\xED\xFA\xCF"
                | b"\xCE\xFA\xED\xFE"
                | b"\xCF\xFA\xED\xFE"
                | b"\xCA\xFE\xBA\xBE"
                | b"\xBE\xBA\xFE\xCA"
        )
    {
        return Some("application/x-mach-binary");
    }
    if b.starts_with(b"MZ") {
        if let Some(off_bytes) = b.get(0x3C..0x40) {
            let off = u32::from_le_bytes([off_bytes[0], off_bytes[1], off_bytes[2], off_bytes[3]])
                as usize;
            if let Some(sig) = b.get(off..off.saturating_add(4)) {
                if sig == b"PE\0\0" {
                    return Some("application/vnd.microsoft.portable-executable");
                }
            }
        }
    }
    if b.starts_with(b"SQLite format 3\0") {
        return Some("application/vnd.sqlite3");
    }
    if b.starts_with(b"\0asm") {
        return Some("application/wasm");
    }
    if b.starts_with(b"ID3") {
        return Some("audio/mpeg");
    }
    if b.len() >= 2 && b[0] == 0xFF && (b[1] & 0xE0) == 0xE0 && (b[1] & 0x06) != 0 {
        return Some("audio/mpeg");
    }
    if b.starts_with(b"OggS") {
        return Some("audio/ogg");
    }
    if b.starts_with(b"fLaC") {
        return Some("audio/flac");
    }
    if b.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        let head = &b[..b.len().min(64)];
        if contains_ignore_ascii_case(head, b"webm") {
            return Some("video/webm");
        }
        return Some("video/x-matroska");
    }
    if b.len() >= 12 && &b[4..8] == b"ftyp" {
        let brand = &b[8..12];
        return match brand {
            b"M4A " | b"M4B " => Some("audio/mp4"),
            b"qt  " => Some("video/quicktime"),
            b"3gp4" | b"3gp5" | b"3gp6" | b"3g2a" => Some("video/3gpp"),
            b"heic" | b"heix" | b"hevc" | b"hevx" => Some("image/heic"),
            b"avif" | b"avis" => Some("image/avif"),
            b"isom" | b"iso2" | b"mp41" | b"mp42" | b"avc1" | b"dash" | b"M4V " => {
                Some("video/mp4")
            }
            _ => None,
        };
    }
    if b.starts_with(b"<?xml") {
        let limit = b.len().min(1024);
        let lower: Vec<u8> = b[..limit].to_ascii_lowercase();
        if contains_subslice(&lower, b"<svg") {
            return Some("image/svg+xml");
        }
        return Some("application/xml");
    }

    text_magic(b)
}

fn text_magic(b: &[u8]) -> Option<&'static str> {
    let trimmed = b.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(b);
    let first = trimmed.iter().find(|c| !c.is_ascii_whitespace())?;
    if *first != b'<' {
        return None;
    }
    let limit = trimmed.len().min(1024);
    let lower: Vec<u8> = trimmed[..limit].to_ascii_lowercase();
    let start = lower
        .iter()
        .position(|c| !c.is_ascii_whitespace())
        .unwrap_or(0);
    let head = &lower[start..];
    if head.starts_with(b"<!doctype html") || head.starts_with(b"<html") {
        return Some("text/html");
    }
    if head.starts_with(b"<svg") {
        return Some("image/svg+xml");
    }
    if contains_subslice(&lower, b"<svg") {
        return Some("image/svg+xml");
    }
    None
}

fn contains_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || haystack.len() < needle.len() {
        return false;
    }
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn contains_ignore_ascii_case(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || haystack.len() < needle.len() {
        return false;
    }
    haystack
        .windows(needle.len())
        .any(|w| w.eq_ignore_ascii_case(needle))
}

// ---------------------------------------------------------------------------
// Filename extensions
// ---------------------------------------------------------------------------

fn detect_extension(name: &str) -> Option<&'static str> {
    let file = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let (_, ext) = file.rsplit_once('.')?;
    if ext.is_empty() {
        return None;
    }
    let ext = ext.to_ascii_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" | "jpe" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        "svg" | "svgz" => Some("image/svg+xml"),
        "ico" => Some("image/vnd.microsoft.icon"),
        "bmp" | "dib" => Some("image/bmp"),
        "tif" | "tiff" => Some("image/tiff"),
        "avif" => Some("image/avif"),
        "heic" | "heif" => Some("image/heic"),
        "pdf" => Some("application/pdf"),
        "txt" | "text" | "log" => Some("text/plain"),
        "md" | "markdown" => Some("text/markdown"),
        "csv" => Some("text/csv"),
        "tsv" => Some("text/tab-separated-values"),
        "html" | "htm" => Some("text/html"),
        "xhtml" => Some("application/xhtml+xml"),
        "css" => Some("text/css"),
        "js" | "mjs" => Some("text/javascript"),
        "json" => Some("application/json"),
        "jsonl" | "ndjson" => Some("application/x-ndjson"),
        "xml" => Some("application/xml"),
        "rss" => Some("application/rss+xml"),
        "atom" => Some("application/atom+xml"),
        "yaml" | "yml" => Some("application/yaml"),
        "toml" => Some("application/toml"),
        "wasm" => Some("application/wasm"),
        "zip" => Some("application/zip"),
        "gz" | "gzip" => Some("application/gzip"),
        "tar" => Some("application/x-tar"),
        "7z" => Some("application/x-7z-compressed"),
        "rar" => Some("application/vnd.rar"),
        "bz2" => Some("application/x-bzip2"),
        "xz" => Some("application/x-xz"),
        "mp3" => Some("audio/mpeg"),
        "wav" => Some("audio/wav"),
        "ogg" | "oga" => Some("audio/ogg"),
        "opus" => Some("audio/opus"),
        "flac" => Some("audio/flac"),
        "m4a" => Some("audio/mp4"),
        "mp4" | "m4v" => Some("video/mp4"),
        "mov" => Some("video/quicktime"),
        "webm" => Some("video/webm"),
        "mkv" => Some("video/x-matroska"),
        "avi" => Some("video/x-msvideo"),
        "mpeg" | "mpg" => Some("video/mpeg"),
        "doc" => Some("application/msword"),
        "docx" => Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
        "xls" => Some("application/vnd.ms-excel"),
        "xlsx" => Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        "ppt" => Some("application/vnd.ms-powerpoint"),
        "pptx" => Some("application/vnd.openxmlformats-officedocument.presentationml.presentation"),
        "odt" => Some("application/vnd.oasis.opendocument.text"),
        "ods" => Some("application/vnd.oasis.opendocument.spreadsheet"),
        "odp" => Some("application/vnd.oasis.opendocument.presentation"),
        "ics" => Some("text/calendar"),
        "vcf" => Some("text/vcard"),
        "eml" => Some("message/rfc822"),
        "rtf" => Some("application/rtf"),
        "epub" => Some("application/epub+zip"),
        "sql" => Some("application/sql"),
        "sh" => Some("application/x-sh"),
        "ttf" => Some("font/ttf"),
        "otf" => Some("font/otf"),
        "woff" => Some("font/woff"),
        "woff2" => Some("font/woff2"),
        "exe" => Some("application/vnd.microsoft.portable-executable"),
        "dll" => Some("application/vnd.microsoft.portable-executable"),
        "apng" => Some("image/apng"),
        "mp2" | "mpa" => Some("audio/mpeg"),
        "weba" => Some("audio/webm"),
        "ogv" => Some("video/ogg"),
        "3gp" => Some("video/3gpp"),
        "3g2" => Some("video/3gpp2"),
        "mid" | "midi" => Some("audio/midi"),
        "aac" => Some("audio/aac"),
        "aiff" | "aif" => Some("audio/aiff"),
        "ps" => Some("application/postscript"),
        "eps" => Some("application/postscript"),
        "swf" => Some("application/x-shockwave-flash"),
        "jar" => Some("application/java-archive"),
        "class" => Some("application/java-vm"),
        "c" | "h" => Some("text/x-c"),
        "rs" => Some("text/x-rust"),
        "py" => Some("text/x-python"),
        "rb" => Some("text/x-ruby"),
        "go" => Some("text/x-go"),
        _ => None,
    }
}
