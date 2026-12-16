use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use fastimage::{FastImage, FastImageError, ImageFormat};

// ---------------------------------------------------------------------------
// Fixture builders
// ---------------------------------------------------------------------------

fn png(width: u32, height: u32, apng: bool) -> Vec<u8> {
    let mut b = b"\x89PNG\r\n\x1a\n".to_vec();
    // IHDR chunk
    b.extend_from_slice(&13u32.to_be_bytes());
    b.extend_from_slice(b"IHDR");
    b.extend_from_slice(&width.to_be_bytes());
    b.extend_from_slice(&height.to_be_bytes());
    b.extend_from_slice(&[8, 6, 0, 0, 0]);
    b.extend_from_slice(&[0; 4]); // CRC (not checked)
    if apng {
        // acTL chunk: num_frames=2, num_plays=0
        b.extend_from_slice(&8u32.to_be_bytes());
        b.extend_from_slice(b"acTL");
        b.extend_from_slice(&2u32.to_be_bytes());
        b.extend_from_slice(&0u32.to_be_bytes());
        b.extend_from_slice(&[0; 4]);
    }
    // IDAT chunk (empty) so the chunk walker stops
    b.extend_from_slice(&0u32.to_be_bytes());
    b.extend_from_slice(b"IDAT");
    b.extend_from_slice(&[0; 4]);
    b
}

fn gif(width: u16, height: u16, frames: usize, loop_ext: bool) -> Vec<u8> {
    let mut b = b"GIF89a".to_vec();
    b.extend_from_slice(&width.to_le_bytes());
    b.extend_from_slice(&height.to_le_bytes());
    b.extend_from_slice(&[0x00, 0x00, 0x00]); // no global color table
    if loop_ext {
        b.extend_from_slice(&[0x21, 0xFF, 0x0B]);
        b.extend_from_slice(b"NETSCAPE2.0");
        b.extend_from_slice(&[0x03, 0x01, 0x00, 0x00, 0x00]);
    }
    for _ in 0..frames {
        b.extend_from_slice(&[0x2C, 0, 0, 0, 0, 1, 0, 1, 0, 0x00]);
        // LZW minimum code size 2, one 2-byte sub-block, terminator
        b.extend_from_slice(&[0x02, 0x02, 0x4C, 0x01, 0x00]);
    }
    b.push(0x3B);
    b
}

fn exif_app1_le(orientation: u16) -> Vec<u8> {
    let mut tiff = Vec::new();
    tiff.extend_from_slice(b"II*\0");
    tiff.extend_from_slice(&8u32.to_le_bytes());
    tiff.extend_from_slice(&1u16.to_le_bytes());
    tiff.extend_from_slice(&0x0112u16.to_le_bytes());
    tiff.extend_from_slice(&3u16.to_le_bytes());
    tiff.extend_from_slice(&1u32.to_le_bytes());
    tiff.extend_from_slice(&orientation.to_le_bytes());
    tiff.extend_from_slice(&[0, 0]);
    tiff.extend_from_slice(&0u32.to_le_bytes());
    let mut payload = b"Exif\0\0".to_vec();
    payload.extend_from_slice(&tiff);
    payload
}

fn exif_app1_be(orientation: u16) -> Vec<u8> {
    let mut tiff = Vec::new();
    tiff.extend_from_slice(b"MM\0*");
    tiff.extend_from_slice(&8u32.to_be_bytes());
    tiff.extend_from_slice(&1u16.to_be_bytes());
    tiff.extend_from_slice(&0x0112u16.to_be_bytes());
    tiff.extend_from_slice(&3u16.to_be_bytes());
    tiff.extend_from_slice(&1u32.to_be_bytes());
    tiff.extend_from_slice(&orientation.to_be_bytes());
    tiff.extend_from_slice(&[0, 0]);
    tiff.extend_from_slice(&0u32.to_be_bytes());
    let mut payload = b"Exif\0\0".to_vec();
    payload.extend_from_slice(&tiff);
    payload
}

fn jpeg(width: u16, height: u16, app1: Option<Vec<u8>>) -> Vec<u8> {
    let mut b = vec![0xFF, 0xD8];
    if let Some(p) = app1 {
        b.extend_from_slice(&[0xFF, 0xE1]);
        b.extend_from_slice(&((p.len() + 2) as u16).to_be_bytes());
        b.extend_from_slice(&p);
    }
    let payload = [
        8,
        (height >> 8) as u8,
        height as u8,
        (width >> 8) as u8,
        width as u8,
        1,
    ];
    b.extend_from_slice(&[0xFF, 0xC0]);
    b.extend_from_slice(&((payload.len() + 2) as u16).to_be_bytes());
    b.extend_from_slice(&payload);
    b.extend_from_slice(&[0xFF, 0xD9]);
    b
}

fn riff_webp(chunks: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let mut body = b"WEBP".to_vec();
    for (fourcc, data) in chunks {
        body.extend_from_slice(*fourcc);
        body.extend_from_slice(&(data.len() as u32).to_le_bytes());
        body.extend_from_slice(data);
        if data.len() % 2 == 1 {
            body.push(0);
        }
    }
    let mut out = b"RIFF".to_vec();
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(&body);
    out
}

fn vp8_data(w: u16, h: u16) -> Vec<u8> {
    let mut d = vec![0x10, 0x00, 0x00, 0x9D, 0x01, 0x2A];
    d.extend_from_slice(&(w & 0x3FFF).to_le_bytes());
    d.extend_from_slice(&(h & 0x3FFF).to_le_bytes());
    d
}

fn vp8l_data(w: u32, h: u32) -> Vec<u8> {
    let bits = (w - 1) | ((h - 1) << 14);
    let mut d = vec![0x2F];
    d.extend_from_slice(&bits.to_le_bytes());
    d
}

fn vp8x_data(w: u32, h: u32, animated: bool) -> Vec<u8> {
    let mut d = vec![if animated { 0x02 } else { 0x00 }, 0, 0, 0];
    let wm = w - 1;
    let hm = h - 1;
    d.extend_from_slice(&[wm as u8, (wm >> 8) as u8, (wm >> 16) as u8]);
    d.extend_from_slice(&[hm as u8, (hm >> 8) as u8, (hm >> 16) as u8]);
    d
}

fn bmp(width: i32, height: i32) -> Vec<u8> {
    let mut b = b"BM".to_vec();
    b.extend_from_slice(&54u32.to_le_bytes());
    b.extend_from_slice(&[0; 4]);
    b.extend_from_slice(&54u32.to_le_bytes());
    b.extend_from_slice(&40u32.to_le_bytes());
    b.extend_from_slice(&width.to_le_bytes());
    b.extend_from_slice(&height.to_le_bytes());
    b.extend_from_slice(&[0; 24]); // rest of the DIB header
    b
}

fn tiff(width: u32, height: u32, little: bool) -> Vec<u8> {
    let mut b = Vec::new();
    if little {
        b.extend_from_slice(b"II*\0");
    } else {
        b.extend_from_slice(b"MM\0*");
    }
    let push_u16 = |b: &mut Vec<u8>, v: u16| {
        if little {
            b.extend_from_slice(&v.to_le_bytes());
        } else {
            b.extend_from_slice(&v.to_be_bytes());
        }
    };
    let push_u32 = |b: &mut Vec<u8>, v: u32| {
        if little {
            b.extend_from_slice(&v.to_le_bytes());
        } else {
            b.extend_from_slice(&v.to_be_bytes());
        }
    };
    push_u32(&mut b, 8); // IFD offset
    push_u16(&mut b, 2); // entry count
                         // ImageWidth: LONG
    push_u16(&mut b, 256);
    push_u16(&mut b, 4);
    push_u32(&mut b, 1);
    push_u32(&mut b, width);
    // ImageLength: SHORT
    push_u16(&mut b, 257);
    push_u16(&mut b, 3);
    push_u32(&mut b, 1);
    push_u16(&mut b, height as u16);
    b.extend_from_slice(&[0, 0]);
    push_u32(&mut b, 0); // next IFD
    b
}

fn ico(width: u8, height: u8) -> Vec<u8> {
    let mut b = vec![0, 0, 1, 0, 1, 0];
    b.extend_from_slice(&[width, height, 0, 0, 1, 0, 32, 0]);
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&22u32.to_le_bytes());
    b
}

fn psd(width: u32, height: u32) -> Vec<u8> {
    let mut b = b"8BPS".to_vec();
    b.extend_from_slice(&1u16.to_be_bytes());
    b.extend_from_slice(&[0; 6]);
    b.extend_from_slice(&3u16.to_be_bytes());
    b.extend_from_slice(&height.to_be_bytes());
    b.extend_from_slice(&width.to_be_bytes());
    b.extend_from_slice(&8u16.to_be_bytes());
    b.extend_from_slice(&3u16.to_be_bytes());
    b
}

fn bx(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut v = ((payload.len() + 8) as u32).to_be_bytes().to_vec();
    v.extend_from_slice(kind);
    v.extend_from_slice(payload);
    v
}

fn avif(width: u32, height: u32, animated: bool) -> Vec<u8> {
    let brand: &[u8; 4] = if animated { b"avis" } else { b"avif" };
    let mut ftyp_payload = brand.to_vec();
    ftyp_payload.extend_from_slice(&0u32.to_be_bytes());
    ftyp_payload.extend_from_slice(b"mif1avif");
    let ftyp = bx(b"ftyp", &ftyp_payload);

    let mut ispe = vec![0u8; 4];
    ispe.extend_from_slice(&width.to_be_bytes());
    ispe.extend_from_slice(&height.to_be_bytes());
    let ispe = bx(b"ispe", &ispe);
    let ipco = bx(b"ipco", &ispe);
    let iprp = bx(b"iprp", &ipco);
    let mut meta_payload = vec![0u8; 4];
    meta_payload.extend_from_slice(&iprp);
    let meta = bx(b"meta", &meta_payload);

    let mut out = ftyp;
    out.extend_from_slice(&meta);
    out
}

// ---------------------------------------------------------------------------
// PNG
// ---------------------------------------------------------------------------

#[test]
fn png_static() {
    let info = FastImage::from_bytes(&png(640, 480, false)).unwrap();
    assert_eq!(info.format, ImageFormat::Png);
    assert_eq!(info.format.as_str(), "png");
    assert_eq!(info.format.to_string(), "png");
    assert_eq!((info.width, info.height), (640, 480));
    assert!(!info.animated);
    assert_eq!(info.orientation, None);
}

#[test]
fn png_apng_is_animated() {
    let info = FastImage::from_bytes(&png(1, 1, true)).unwrap();
    assert!(info.animated);
    assert_eq!((info.width, info.height), (1, 1));
}

#[test]
fn png_truncated_and_bad() {
    let full = png(10, 10, false);
    for cut in [8usize, 16, 24, 32] {
        assert!(matches!(
            FastImage::from_bytes(&full[..cut]),
            Err(FastImageError::Truncated)
        ));
    }
    let mut bad = full.clone();
    bad[12..16].copy_from_slice(b"ABCD");
    assert!(matches!(
        FastImage::from_bytes(&bad),
        Err(FastImageError::Invalid(_))
    ));
}

// ---------------------------------------------------------------------------
// GIF
// ---------------------------------------------------------------------------

#[test]
fn gif_static() {
    let info = FastImage::from_bytes(&gif(320, 240, 1, false)).unwrap();
    assert_eq!(info.format, ImageFormat::Gif);
    assert_eq!((info.width, info.height), (320, 240));
    assert!(!info.animated);
}

#[test]
fn gif_animated_by_frame_count() {
    let info = FastImage::from_bytes(&gif(10, 20, 2, false)).unwrap();
    assert!(info.animated);
    assert_eq!((info.width, info.height), (10, 20));
}

#[test]
fn gif_animated_by_netscape_loop() {
    let info = FastImage::from_bytes(&gif(10, 20, 1, true)).unwrap();
    assert!(info.animated);
}

#[test]
fn gif_truncated() {
    for cut in [0usize, 3, 6, 10, 12] {
        let full = gif(10, 10, 1, false);
        assert!(matches!(
            FastImage::from_bytes(&full[..cut]),
            Err(FastImageError::UnknownFormat) | Err(FastImageError::Truncated)
        ));
    }
    let full = gif(10, 10, 1, false);
    assert!(matches!(
        FastImage::from_bytes(&full[..12]),
        Err(FastImageError::Truncated)
    ));
}

// ---------------------------------------------------------------------------
// JPEG
// ---------------------------------------------------------------------------

#[test]
fn jpeg_basic() {
    let info = FastImage::from_bytes(&jpeg(800, 600, None)).unwrap();
    assert_eq!(info.format, ImageFormat::Jpeg);
    assert_eq!((info.width, info.height), (800, 600));
    assert!(!info.animated);
    assert_eq!(info.orientation, None);
}

#[test]
fn jpeg_exif_orientation_little_endian() {
    let info = FastImage::from_bytes(&jpeg(300, 200, Some(exif_app1_le(6)))).unwrap();
    assert_eq!((info.width, info.height), (300, 200));
    assert_eq!(info.orientation, Some(6));
}

#[test]
fn jpeg_exif_orientation_big_endian() {
    let info = FastImage::from_bytes(&jpeg(300, 200, Some(exif_app1_be(8)))).unwrap();
    assert_eq!(info.orientation, Some(8));
}

#[test]
fn jpeg_truncated_and_no_sof() {
    assert!(matches!(
        FastImage::from_bytes(&[0xFF, 0xD8, 0xFF]),
        Err(FastImageError::Truncated)
    ));
    // SOI + EOI only: no SOF marker
    assert!(matches!(
        FastImage::from_bytes(&[0xFF, 0xD8, 0xFF, 0xD9, 0x00]),
        Err(FastImageError::Invalid(_))
    ));
    let full = jpeg(100, 100, None);
    assert!(matches!(
        FastImage::from_bytes(&full[..10]),
        Err(FastImageError::Truncated)
    ));
}

// ---------------------------------------------------------------------------
// WebP
// ---------------------------------------------------------------------------

#[test]
fn webp_lossy_vp8() {
    let data = riff_webp(&[(b"VP8 ", vp8_data(320, 240))]);
    let info = FastImage::from_bytes(&data).unwrap();
    assert_eq!(info.format, ImageFormat::Webp);
    assert_eq!((info.width, info.height), (320, 240));
    assert!(!info.animated);
}

#[test]
fn webp_lossless_vp8l() {
    let data = riff_webp(&[(b"VP8L", vp8l_data(100, 50))]);
    let info = FastImage::from_bytes(&data).unwrap();
    assert_eq!((info.width, info.height), (100, 50));
    assert!(!info.animated);
}

#[test]
fn webp_extended_static() {
    let data = riff_webp(&[
        (b"VP8X", vp8x_data(1024, 768, false)),
        (b"VP8 ", vp8_data(1024, 768)),
    ]);
    let info = FastImage::from_bytes(&data).unwrap();
    assert_eq!((info.width, info.height), (1024, 768));
    assert!(!info.animated);
}

#[test]
fn webp_extended_animated() {
    let data = riff_webp(&[(b"VP8X", vp8x_data(512, 256, true)), (b"ANIM", vec![0; 6])]);
    let info = FastImage::from_bytes(&data).unwrap();
    assert_eq!((info.width, info.height), (512, 256));
    assert!(info.animated);
}

#[test]
fn webp_truncated_and_empty_chunks() {
    assert!(matches!(
        FastImage::from_bytes(b"RIFF"),
        Err(FastImageError::Truncated)
    ));
    assert!(matches!(
        FastImage::from_bytes(b"RIFF\x00\x00\x00\x00WEB"),
        Err(FastImageError::Truncated)
    ));
    let header_only = b"RIFF\x04\x00\x00\x00WEBP".to_vec();
    assert!(matches!(
        FastImage::from_bytes(&header_only),
        Err(FastImageError::Truncated)
    ));
    let mut cut = riff_webp(&[(b"VP8 ", vp8_data(320, 240))]);
    cut.truncate(24);
    assert!(matches!(
        FastImage::from_bytes(&cut),
        Err(FastImageError::Truncated) | Err(FastImageError::Invalid(_))
    ));
}

// ---------------------------------------------------------------------------
// BMP
// ---------------------------------------------------------------------------

#[test]
fn bmp_positive_and_top_down() {
    let info = FastImage::from_bytes(&bmp(640, 480)).unwrap();
    assert_eq!(info.format, ImageFormat::Bmp);
    assert_eq!((info.width, info.height), (640, 480));

    let info = FastImage::from_bytes(&bmp(640, -480)).unwrap();
    assert_eq!((info.width, info.height), (640, 480));

    assert!(matches!(
        FastImage::from_bytes(&bmp(0, 10)),
        Err(FastImageError::Invalid(_))
    ));
    assert!(matches!(
        FastImage::from_bytes(&bmp(10, 0)),
        Err(FastImageError::Invalid(_))
    ));
    assert!(matches!(
        FastImage::from_bytes(b"BM"),
        Err(FastImageError::Truncated)
    ));
}

// ---------------------------------------------------------------------------
// TIFF
// ---------------------------------------------------------------------------

#[test]
fn tiff_little_endian() {
    let info = FastImage::from_bytes(&tiff(1920, 1080, true)).unwrap();
    assert_eq!(info.format, ImageFormat::Tiff);
    assert_eq!((info.width, info.height), (1920, 1080));
}

#[test]
fn tiff_big_endian() {
    let info = FastImage::from_bytes(&tiff(640, 400, false)).unwrap();
    assert_eq!(info.format, ImageFormat::Tiff);
    assert_eq!((info.width, info.height), (640, 400));
}

#[test]
fn tiff_truncated() {
    assert!(matches!(
        FastImage::from_bytes(b"II*\0"),
        Err(FastImageError::Truncated)
    ));
    let full = tiff(10, 10, true);
    assert!(matches!(
        FastImage::from_bytes(&full[..20]),
        Err(FastImageError::Truncated)
    ));
}

// ---------------------------------------------------------------------------
// ICO
// ---------------------------------------------------------------------------

#[test]
fn ico_dimensions_and_zero_means_256() {
    let info = FastImage::from_bytes(&ico(32, 48)).unwrap();
    assert_eq!(info.format, ImageFormat::Ico);
    assert_eq!((info.width, info.height), (32, 48));

    let info = FastImage::from_bytes(&ico(0, 0)).unwrap();
    assert_eq!((info.width, info.height), (256, 256));

    assert!(matches!(
        FastImage::from_bytes(&[0, 0, 1, 0]),
        Err(FastImageError::Truncated)
    ));
    let bad_type = vec![
        0, 0, 2, 0, 1, 0, 16, 16, 0, 0, 1, 0, 32, 0, 0, 0, 0, 0, 22, 0, 0, 0,
    ];
    assert!(matches!(
        FastImage::from_bytes(&bad_type),
        Err(FastImageError::UnknownFormat)
    ));
    // A zero entry count is not a valid icon.
    let empty_ico = vec![0, 0, 1, 0, 0, 0];
    assert!(matches!(
        FastImage::from_bytes(&empty_ico),
        Err(FastImageError::Invalid(_))
    ));
}

// ---------------------------------------------------------------------------
// SVG
// ---------------------------------------------------------------------------

#[test]
fn svg_width_height_attributes() {
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="80"><rect/></svg>"#;
    let info = FastImage::from_bytes(svg).unwrap();
    assert_eq!(info.format, ImageFormat::Svg);
    assert_eq!((info.width, info.height), (120, 80));
    assert!(!info.animated);
}

#[test]
fn svg_px_units_single_quotes_and_xml_declaration() {
    let svg =
        b"<?xml version=\"1.0\"?>\n<svg viewBox=\"0 0 10 10\" width='100px' height='50px'></svg>";
    let info = FastImage::from_bytes(svg).unwrap();
    assert_eq!((info.width, info.height), (100, 50));
}

#[test]
fn svg_viewbox_fallback_and_stroke_width_is_not_width() {
    let svg = br#"<svg stroke-width="4" viewBox="0,0,320,240"></svg>"#;
    let info = FastImage::from_bytes(svg).unwrap();
    assert_eq!((info.width, info.height), (320, 240));

    let svg = b"<svg viewBox=\"0 0 64.4 32.2\"></svg>";
    let info = FastImage::from_bytes(svg).unwrap();
    assert_eq!((info.width, info.height), (64, 32));
}

#[test]
fn svg_without_dimensions_is_invalid() {
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>";
    assert!(matches!(
        FastImage::from_bytes(svg),
        Err(FastImageError::Invalid(_))
    ));
    let unterminated = b"<svg width=\"10\" height=\"10\"";
    assert!(matches!(
        FastImage::from_bytes(unterminated),
        Err(FastImageError::Truncated)
    ));
}

#[test]
fn svg_mixed_case_bom_whitespace_and_viewbox_tokens() {
    let svg = b"\xEF\xBB\xBF \n<SVG WIDTH='120PX' HEIGHT=\"80px\"></SVG>";
    let info = FastImage::from_bytes(svg).unwrap();
    assert_eq!(info.format, ImageFormat::Svg);
    assert_eq!((info.width, info.height), (120, 80));

    let svg = br#"<SVG VIEWBOX = "0, 0, 30, 40, 50, 60" stroke-width="2"></SVG>"#;
    let info = FastImage::from_bytes(svg).unwrap();
    assert_eq!((info.width, info.height), (30, 40));

    let svg = br#"<svg viewBox="x y 30 40"></svg>"#;
    assert!(matches!(
        FastImage::from_bytes(svg),
        Err(FastImageError::Invalid(_))
    ));

    let svg = b"<svgfoo width=\"10\" height=\"10\">";
    assert!(matches!(
        FastImage::from_bytes(svg),
        Err(FastImageError::UnknownFormat)
    ));
}

// ---------------------------------------------------------------------------
// PSD
// ---------------------------------------------------------------------------

#[test]
fn psd_dimensions() {
    let info = FastImage::from_bytes(&psd(1024, 512)).unwrap();
    assert_eq!(info.format, ImageFormat::Psd);
    assert_eq!((info.width, info.height), (1024, 512));
    assert!(matches!(
        FastImage::from_bytes(b"8BPS\x00\x01"),
        Err(FastImageError::Truncated)
    ));
    let mut bad = psd(10, 10);
    bad[4..6].copy_from_slice(&2u16.to_be_bytes());
    assert!(matches!(
        FastImage::from_bytes(&bad),
        Err(FastImageError::Invalid(_))
    ));
}

// ---------------------------------------------------------------------------
// AVIF
// ---------------------------------------------------------------------------

#[test]
fn avif_static_and_animated() {
    let info = FastImage::from_bytes(&avif(400, 300, false)).unwrap();
    assert_eq!(info.format, ImageFormat::Avif);
    assert_eq!((info.width, info.height), (400, 300));
    assert!(!info.animated);

    let info = FastImage::from_bytes(&avif(400, 300, true)).unwrap();
    assert_eq!((info.width, info.height), (400, 300));
    assert!(info.animated);
}

#[test]
fn avif_without_ispe_is_invalid() {
    let mut payload = b"avif".to_vec();
    payload.extend_from_slice(&0u32.to_be_bytes());
    payload.extend_from_slice(b"mif1");
    let data = bx(b"ftyp", &payload);
    assert!(matches!(
        FastImage::from_bytes(&data),
        Err(FastImageError::Invalid(_))
    ));
}

// ---------------------------------------------------------------------------
// General behaviour
// ---------------------------------------------------------------------------

#[test]
fn unknown_and_empty_inputs() {
    assert!(matches!(
        FastImage::from_bytes(&[]),
        Err(FastImageError::UnknownFormat)
    ));
    assert!(matches!(
        FastImage::from_bytes(b"hello world"),
        Err(FastImageError::UnknownFormat)
    ));
    assert!(matches!(
        FastImage::from_bytes(b"RIFF\x10\x00\x00\x00WAVEfmt "),
        Err(FastImageError::UnknownFormat)
    ));
    assert!(matches!(
        FastImage::from_bytes(b"<html><body>hi</body></html>"),
        Err(FastImageError::UnknownFormat)
    ));
}

#[test]
fn truncated_prefixes_never_panic() {
    let fixtures = vec![
        png(10, 10, true),
        gif(10, 10, 2, true),
        jpeg(10, 10, Some(exif_app1_le(6))),
        riff_webp(&[(b"VP8X", vp8x_data(10, 10, true))]),
        bmp(10, 10),
        tiff(10, 10, false),
        ico(10, 10),
        psd(10, 10),
        avif(10, 10, true),
    ];
    for fixture in fixtures {
        for cut in 0..fixture.len().min(40) {
            let _ = FastImage::from_bytes(&fixture[..cut]);
        }
    }
}

#[test]
fn from_path_reads_a_file_and_reports_io_errors() {
    let mut path = std::env::temp_dir();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    path.push(format!(
        "fastimage-test-{}-{}.png",
        std::process::id(),
        nonce
    ));
    fs::write(&path, png(77, 55, false)).unwrap();
    let info = FastImage::from_path(&path).unwrap();
    assert_eq!(info.format, ImageFormat::Png);
    assert_eq!((info.width, info.height), (77, 55));
    fs::remove_file(&path).unwrap();

    let err = FastImage::from_path(&path).unwrap_err();
    assert!(matches!(err, FastImageError::Io(_)));
}

#[test]
fn svg_non_pixel_units_fall_back_to_viewbox_or_fail() {
    let svg = br#"<svg width="100%" height="2em" viewBox="0 0 44 22"></svg>"#;
    let info = FastImage::from_bytes(svg).unwrap();
    assert_eq!(info.format, ImageFormat::Svg);
    assert_eq!((info.width, info.height), (44, 22));

    let only_percent = br#"<svg width="100%" height="50%"></svg>"#;
    assert!(matches!(
        FastImage::from_bytes(only_percent),
        Err(FastImageError::Invalid(_))
    ));
}
