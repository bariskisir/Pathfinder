use crate::foundation::ColorRgba;
use pretty_assertions::assert_eq;

#[test]
fn hex_parsing_and_formatting_preserve_channels_and_alpha() {
    let opaque = ColorRgba::rgb(0x12, 0x34, 0x56);
    assert_eq!(opaque.to_hex(), "#123456");
    assert_eq!(ColorRgba::from_hex_u32(0x123456), opaque);

    let translucent = ColorRgba::rgba(0xAB, 0xCD, 0xEF, 0x80);
    assert_eq!(translucent.to_hex(), "#ABCDEF80");
    assert_eq!(ColorRgba::from_hex_rgba_u32(0xABCDEF80), translucent);
}

#[test]
fn wcag_luminance_and_contrast_match_reference_extremes() {
    let black = ColorRgba::rgb(0, 0, 0);
    let white = ColorRgba::rgb(255, 255, 255);

    assert!(black.relative_luminance().abs() < f64::EPSILON);
    assert!((white.relative_luminance() - 1.0).abs() < 1e-12);
    assert!((black.contrast_ratio(white) - 21.0).abs() < 1e-9);
    assert!((white.contrast_ratio(white) - 1.0).abs() < 1e-12);
}
