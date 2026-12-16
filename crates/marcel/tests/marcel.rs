use marcel::Marcel;

// ---------------------------------------------------------------------------
// Magic bytes
// ---------------------------------------------------------------------------

#[test]
fn image_magic() {
    assert_eq!(
        Marcel::from_bytes(b"\x89PNG\r\n\x1a\n").mime_type(),
        "image/png"
    );
    assert_eq!(
        Marcel::from_bytes(&[0xFF, 0xD8, 0xFF, 0xE0]).mime_type(),
        "image/jpeg"
    );
    assert_eq!(Marcel::from_bytes(b"GIF87a").mime_type(), "image/gif");
    assert_eq!(Marcel::from_bytes(b"GIF89a").mime_type(), "image/gif");
    assert_eq!(
        Marcel::from_bytes(b"RIFF\x00\x00\x00\x00WEBP").mime_type(),
        "image/webp"
    );
    assert_eq!(Marcel::from_bytes(b"BM\x00\x00").mime_type(), "image/bmp");
    assert_eq!(
        Marcel::from_bytes(b"II*\0\x08\x00\x00\x00").mime_type(),
        "image/tiff"
    );
    assert_eq!(
        Marcel::from_bytes(b"MM\0*\x00\x00\x00\x08").mime_type(),
        "image/tiff"
    );
    assert_eq!(
        Marcel::from_bytes(&[0, 0, 1, 0]).mime_type(),
        "image/vnd.microsoft.icon"
    );
}

#[test]
fn document_and_archive_magic() {
    assert_eq!(
        Marcel::from_bytes(b"%PDF-1.4\n").mime_type(),
        "application/pdf"
    );
    assert_eq!(
        Marcel::from_bytes(b"PK\x03\x04rest").mime_type(),
        "application/zip"
    );
    assert_eq!(
        Marcel::from_bytes(b"PK\x05\x06").mime_type(),
        "application/zip"
    );
    assert_eq!(
        Marcel::from_bytes(b"PK\x07\x08").mime_type(),
        "application/zip"
    );
    assert_eq!(
        Marcel::from_bytes(&[0x1F, 0x8B, 0x08]).mime_type(),
        "application/gzip"
    );
    assert_eq!(
        Marcel::from_bytes(b"BZh9").mime_type(),
        "application/x-bzip2"
    );
    assert_eq!(
        Marcel::from_bytes(&[0xFD, 0x37, 0x7A, 0x58, 0x5A, 0x00]).mime_type(),
        "application/x-xz"
    );
    assert_eq!(
        Marcel::from_bytes(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]).mime_type(),
        "application/x-7z-compressed"
    );
    assert_eq!(
        Marcel::from_bytes(b"Rar!\x1a\x07\x00").mime_type(),
        "application/vnd.rar"
    );
    assert_eq!(
        Marcel::from_bytes(b"Rar!\x1a\x07\x01\x00").mime_type(),
        "application/vnd.rar"
    );

    let mut tar = vec![0u8; 512];
    tar[257..262].copy_from_slice(b"ustar");
    assert_eq!(Marcel::from_bytes(&tar).mime_type(), "application/x-tar");
}

#[test]
fn executable_and_data_magic() {
    assert_eq!(
        Marcel::from_bytes(b"\x7fELF\x02\x01\x01").mime_type(),
        "application/x-elf"
    );
    assert_eq!(
        Marcel::from_bytes(&[0xCF, 0xFA, 0xED, 0xFE]).mime_type(),
        "application/x-mach-binary"
    );
    assert_eq!(
        Marcel::from_bytes(&[0xCA, 0xFE, 0xBA, 0xBE]).mime_type(),
        "application/x-mach-binary"
    );

    // PE: MZ header with e_lfanew pointing at "PE\0\0".
    let mut pe = vec![0u8; 128];
    pe[0..2].copy_from_slice(b"MZ");
    pe[0x3C..0x40].copy_from_slice(&64u32.to_le_bytes());
    pe[64..68].copy_from_slice(b"PE\0\0");
    assert_eq!(
        Marcel::from_bytes(&pe).mime_type(),
        "application/vnd.microsoft.portable-executable"
    );
    // MZ without a PE signature is not detected by magic.
    assert_eq!(
        Marcel::from_bytes(b"MZ\x90\x00").mime_type(),
        "application/octet-stream"
    );

    assert_eq!(
        Marcel::from_bytes(b"SQLite format 3\0rest").mime_type(),
        "application/vnd.sqlite3"
    );
    assert_eq!(
        Marcel::from_bytes(b"\0asm\x01\x00\x00\x00").mime_type(),
        "application/wasm"
    );
}

#[test]
fn audio_and_video_magic() {
    assert_eq!(Marcel::from_bytes(b"ID3\x04").mime_type(), "audio/mpeg");
    assert_eq!(
        Marcel::from_bytes(&[0xFF, 0xFB, 0x90, 0x00]).mime_type(),
        "audio/mpeg"
    );
    assert_eq!(Marcel::from_bytes(b"OggS\x00").mime_type(), "audio/ogg");
    assert_eq!(Marcel::from_bytes(b"fLaC\x00").mime_type(), "audio/flac");
    assert_eq!(
        Marcel::from_bytes(b"RIFF\x00\x00\x00\x00WAVEfmt ").mime_type(),
        "audio/wav"
    );
    assert_eq!(
        Marcel::from_bytes(b"RIFF\x00\x00\x00\x00AVI LIST").mime_type(),
        "video/x-msvideo"
    );
}

#[test]
fn ebml_webm_and_matroska() {
    let mut webm = vec![0x1A, 0x45, 0xDF, 0xA3];
    webm.extend_from_slice(b"\x9F\x42\x86\x81\x01\x42\x82\x84webm");
    webm.extend_from_slice(&[0u8; 40]);
    assert_eq!(Marcel::from_bytes(&webm).mime_type(), "video/webm");

    let mut mkv = vec![0x1A, 0x45, 0xDF, 0xA3];
    mkv.extend_from_slice(b"\x42\x82\x88matroska");
    assert_eq!(Marcel::from_bytes(&mkv).mime_type(), "video/x-matroska");
}

#[test]
fn mp4_family_brands() {
    let ftyp = |brand: &[u8; 4]| {
        let mut b = vec![0, 0, 0, 20];
        b.extend_from_slice(b"ftyp");
        b.extend_from_slice(brand);
        b.extend_from_slice(&[0; 8]);
        b
    };
    assert_eq!(Marcel::from_bytes(&ftyp(b"isom")).mime_type(), "video/mp4");
    assert_eq!(Marcel::from_bytes(&ftyp(b"mp42")).mime_type(), "video/mp4");
    assert_eq!(Marcel::from_bytes(&ftyp(b"M4A ")).mime_type(), "audio/mp4");
    assert_eq!(
        Marcel::from_bytes(&ftyp(b"qt  ")).mime_type(),
        "video/quicktime"
    );
    assert_eq!(Marcel::from_bytes(&ftyp(b"3gp4")).mime_type(), "video/3gpp");
    assert_eq!(Marcel::from_bytes(&ftyp(b"heic")).mime_type(), "image/heic");
    assert_eq!(Marcel::from_bytes(&ftyp(b"avif")).mime_type(), "image/avif");
    assert_eq!(Marcel::from_bytes(&ftyp(b"avis")).mime_type(), "image/avif");
    // Unknown brand falls back to the name-based path (or default).
    assert_eq!(
        Marcel::from_bytes_and_name(&ftyp(b"zzzz"), "movie.mp4").mime_type(),
        "video/mp4"
    );
}

#[test]
fn html_svg_xml_text_detection() {
    assert_eq!(
        Marcel::from_bytes(b"<!DOCTYPE html><html></html>").mime_type(),
        "text/html"
    );
    assert_eq!(
        Marcel::from_bytes(b"  \n<HTML lang=\"en\">").mime_type(),
        "text/html"
    );
    assert_eq!(
        Marcel::from_bytes(b"\xEF\xBB\xBF<html>").mime_type(),
        "text/html"
    );
    assert_eq!(
        Marcel::from_bytes(b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>").mime_type(),
        "image/svg+xml"
    );
    assert_eq!(
        Marcel::from_bytes(b"<?xml version=\"1.0\"?><svg></svg>").mime_type(),
        "image/svg+xml"
    );
    assert_eq!(
        Marcel::from_bytes(b"<?xml version=\"1.0\"?><root/>").mime_type(),
        "application/xml"
    );
    // Binary magic must not be misclassified as text.
    assert_eq!(
        Marcel::from_bytes(b"\x89PNG\r\n\x1a\n<svg></svg>").mime_type(),
        "image/png"
    );
}

#[test]
fn empty_and_tiny_inputs_are_safe() {
    assert_eq!(
        Marcel::from_bytes(b"").mime_type(),
        "application/octet-stream"
    );
    assert_eq!(
        Marcel::from_bytes(b"x").mime_type(),
        "application/octet-stream"
    );
    assert_eq!(
        Marcel::from_bytes(b"RIFF").mime_type(),
        "application/octet-stream"
    );
    assert_eq!(
        Marcel::from_bytes(b"M").mime_type(),
        "application/octet-stream"
    );
    assert!(Marcel::from_bytes(&[0x1A, 0x45]).mime_type() == "application/octet-stream");
}

// ---------------------------------------------------------------------------
// Extensions
// ---------------------------------------------------------------------------

#[test]
fn extension_lookup_is_case_insensitive_and_path_aware() {
    assert_eq!(Marcel::from_name("photo.JPG").mime_type(), "image/jpeg");
    assert_eq!(Marcel::from_name("photo.jpeg").mime_type(), "image/jpeg");
    assert_eq!(
        Marcel::from_name("a/b/c/Photo.PnG").mime_type(),
        "image/png"
    );
    assert_eq!(
        Marcel::from_name("C:\\Users\\me\\report.PDF").mime_type(),
        "application/pdf"
    );
    assert_eq!(
        Marcel::from_name("archive.tar.gz").mime_type(),
        "application/gzip"
    );
    assert_eq!(Marcel::from_name("readme.md").mime_type(), "text/markdown");
    assert_eq!(
        Marcel::from_name("data.json").mime_type(),
        "application/json"
    );
    assert_eq!(Marcel::from_name("clip.WebM").mime_type(), "video/webm");
    assert_eq!(Marcel::from_name("notes.txt").mime_type(), "text/plain");
}

#[test]
fn extension_table_covers_contract_formats() {
    let cases = [
        ("a.jpg", "image/jpeg"),
        ("a.jpe", "image/jpeg"),
        ("a.png", "image/png"),
        ("a.gif", "image/gif"),
        ("a.webp", "image/webp"),
        ("a.svg", "image/svg+xml"),
        ("a.svgz", "image/svg+xml"),
        ("a.ico", "image/vnd.microsoft.icon"),
        ("a.bmp", "image/bmp"),
        ("a.tif", "image/tiff"),
        ("a.tiff", "image/tiff"),
        ("a.avif", "image/avif"),
        ("a.heic", "image/heic"),
        ("a.heif", "image/heic"),
        ("a.txt", "text/plain"),
        ("a.text", "text/plain"),
        ("a.log", "text/plain"),
        ("a.csv", "text/csv"),
        ("a.tsv", "text/tab-separated-values"),
        ("a.html", "text/html"),
        ("a.htm", "text/html"),
        ("a.css", "text/css"),
        ("a.js", "text/javascript"),
        ("a.mjs", "text/javascript"),
        ("a.xml", "application/xml"),
        ("a.yaml", "application/yaml"),
        ("a.yml", "application/yaml"),
        ("a.toml", "application/toml"),
        ("a.wasm", "application/wasm"),
        ("a.zip", "application/zip"),
        ("a.gz", "application/gzip"),
        ("a.gzip", "application/gzip"),
        ("a.tar", "application/x-tar"),
        ("a.7z", "application/x-7z-compressed"),
        ("a.rar", "application/vnd.rar"),
        ("a.bz2", "application/x-bzip2"),
        ("a.xz", "application/x-xz"),
        ("a.mp3", "audio/mpeg"),
        ("a.wav", "audio/wav"),
        ("a.ogg", "audio/ogg"),
        ("a.oga", "audio/ogg"),
        ("a.opus", "audio/opus"),
        ("a.flac", "audio/flac"),
        ("a.m4a", "audio/mp4"),
        ("a.mp4", "video/mp4"),
        ("a.m4v", "video/mp4"),
        ("a.mov", "video/quicktime"),
        ("a.webm", "video/webm"),
        ("a.mkv", "video/x-matroska"),
        ("a.avi", "video/x-msvideo"),
        ("a.mpeg", "video/mpeg"),
        ("a.mpg", "video/mpeg"),
        ("a.doc", "application/msword"),
        (
            "a.docx",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        ),
        ("a.xls", "application/vnd.ms-excel"),
        (
            "a.xlsx",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ),
        ("a.ppt", "application/vnd.ms-powerpoint"),
        (
            "a.pptx",
            "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        ),
        ("a.odt", "application/vnd.oasis.opendocument.text"),
        ("a.ods", "application/vnd.oasis.opendocument.spreadsheet"),
        ("a.odp", "application/vnd.oasis.opendocument.presentation"),
        ("a.ics", "text/calendar"),
        ("a.vcf", "text/vcard"),
        ("a.eml", "message/rfc822"),
        ("a.rtf", "application/rtf"),
        ("a.epub", "application/epub+zip"),
        ("a.sql", "application/sql"),
        ("a.sh", "application/x-sh"),
    ];
    for (name, expected) in cases {
        assert_eq!(
            Marcel::from_name(name).mime_type(),
            expected,
            "name: {name}"
        );
    }
}

#[test]
fn unknown_and_missing_extension_is_octet_stream() {
    assert_eq!(
        Marcel::from_name("file.unknownext").mime_type(),
        "application/octet-stream"
    );
    assert_eq!(
        Marcel::from_name("Makefile").mime_type(),
        "application/octet-stream"
    );
    assert_eq!(
        Marcel::from_name("trailing.").mime_type(),
        "application/octet-stream"
    );
    assert_eq!(
        Marcel::from_name("").mime_type(),
        "application/octet-stream"
    );
}

// ---------------------------------------------------------------------------
// Combined detection
// ---------------------------------------------------------------------------

#[test]
fn bytes_win_over_name() {
    let both = Marcel::from_bytes_and_name(b"\x89PNG\r\n\x1a\n", "notes.txt");
    assert_eq!(both.mime_type(), "image/png");
    assert_eq!(both.media_type(), "image");

    let both = Marcel::from_bytes_and_name(b"%PDF-1.7", "photo.jpg");
    assert_eq!(both.mime_type(), "application/pdf");
}

#[test]
fn fallback_to_name_when_magic_unknown() {
    let both = Marcel::from_bytes_and_name(b"hello, world", "notes.txt");
    assert_eq!(both.mime_type(), "text/plain");

    // ZIP-based document names refine the generic ZIP magic.
    let both = Marcel::from_bytes_and_name(b"PK\x03\x04", "report.docx");
    assert_eq!(
        both.mime_type(),
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
    );
    let both = Marcel::from_bytes_and_name(b"PK\x03\x04", "notes.txt");
    assert_eq!(both.mime_type(), "application/zip");

    let both = Marcel::from_bytes_and_name(b"plain bytes", "unknown.xyz");
    assert_eq!(both.mime_type(), "application/octet-stream");
}

#[test]
fn media_type_and_default() {
    assert_eq!(Marcel::from_name("a.png").media_type(), "image");
    assert_eq!(Marcel::from_name("a.mp3").media_type(), "audio");
    assert_eq!(Marcel::from_name("a.mp4").media_type(), "video");
    assert_eq!(Marcel::from_name("a.pdf").media_type(), "application");
    assert_eq!(Marcel::default().mime_type(), "application/octet-stream");
    assert_eq!(Marcel::default().media_type(), "application");
}

#[test]
fn every_truncated_prefix_of_sample_inputs_never_panics() {
    let inputs: Vec<Vec<u8>> = vec![
        b"\x89PNG\r\n\x1a\nrest".to_vec(),
        b"\xFF\xD8\xFF\xE0rest".to_vec(),
        b"GIF89arest".to_vec(),
        b"RIFF\x10\x00\x00\x00WEBPVP8 rest".to_vec(),
        b"II*\0\x08\x00\x00\x00".to_vec(),
        b"%PDF-1.7".to_vec(),
        b"PK\x03\x04rest".to_vec(),
        b"Rar!\x1a\x07\x01\x00".to_vec(),
        b"SQLite format 3\0rest".to_vec(),
        b"\x1A\x45\xDF\xA3\x42\x82\x84webm".to_vec(),
        b"<!DOCTYPE html><html><svg></svg></html>".to_vec(),
        b"<?xml version=\"1.0\"?><svg></svg>".to_vec(),
    ];
    for input in inputs {
        for cut in 0..=input.len() {
            let bytes = &input[..cut];
            let _ = Marcel::from_bytes(bytes).mime_type();
            let _ = Marcel::from_bytes_and_name(bytes, "x.png").mime_type();
        }
    }
}

#[test]
fn xml_and_svg_detection_ignores_bom_and_leading_whitespace() {
    assert_eq!(
        Marcel::from_bytes(b"\xEF\xBB\xBF<?xml version=\"1.0\"?><root/>").mime_type(),
        "application/xml"
    );
    assert_eq!(
        Marcel::from_bytes(b"  \n\t<?xml version=\"1.0\"?><root/>").mime_type(),
        "application/xml"
    );
    assert_eq!(
        Marcel::from_bytes(b"\xEF\xBB\xBF  <?xml version=\"1.0\"?><root/>").mime_type(),
        "application/xml"
    );
    assert_eq!(
        Marcel::from_bytes(b"  \n<?xml version=\"1.0\"?><svg></svg>").mime_type(),
        "image/svg+xml"
    );
    assert_eq!(
        Marcel::from_bytes(b"\xEF\xBB\xBF<svg></svg>").mime_type(),
        "image/svg+xml"
    );
    assert_eq!(
        Marcel::from_bytes_and_name(b"  <?xml version=\"1.0\"?><root/>", "notes.txt").mime_type(),
        "application/xml"
    );
}

#[test]
fn zip_document_extensions_refine_zip_magic() {
    let cases = [
        ("book.epub", "application/epub+zip"),
        ("app.jar", "application/java-archive"),
        ("doc.odt", "application/vnd.oasis.opendocument.text"),
        (
            "sheet.ods",
            "application/vnd.oasis.opendocument.spreadsheet",
        ),
        (
            "slides.odp",
            "application/vnd.oasis.opendocument.presentation",
        ),
        (
            "sheet.xlsx",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ),
        (
            "slides.pptx",
            "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        ),
    ];
    for (name, expected) in cases {
        assert_eq!(
            Marcel::from_bytes_and_name(b"PK\x03\x04rest", name).mime_type(),
            expected,
            "name: {name}"
        );
    }
}
