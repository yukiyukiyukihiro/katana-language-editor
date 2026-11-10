use objc2_foundation::NSData;

use super::decode_ns_data;

const HEIC_FIXTURE: &[u8] = include_bytes!("fixtures/native-only.heic");
const FIXTURE_WIDTH: u32 = 64;
const FIXTURE_HEIGHT: u32 = 64;
const RGB_CHANNELS: usize = 3;
const ALPHA_CHANNEL: usize = 3;
const RGB_ROUNDING_BOUND: u8 = 2;
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const IMAGE_IO_PROBES: &[(u32, u32, [u8; 4])] = &[
    (16, 16, [253, 1, 0, 255]),
    (48, 16, [0, 255, 2, 255]),
    (16, 48, [0, 1, 253, 255]),
    (48, 48, [255, 255, 255, 255]),
];

#[test]
fn heic_data_decodes_through_appkit_without_clipboard() -> Result<(), Box<dyn std::error::Error>> {
    objc2::rc::autoreleasepool(|_| {
        let data = NSData::with_bytes(HEIC_FIXTURE);
        let payload = decode_ns_data(&data)?;
        assert_eq!(payload.extension, "png");
        assert!(!payload.bytes.is_empty());
        assert!(payload.bytes.starts_with(PNG_SIGNATURE));
        let decoded = image::load_from_memory_with_format(&payload.bytes, image::ImageFormat::Png)?;
        assert_eq!(decoded.width(), FIXTURE_WIDTH);
        assert_eq!(decoded.height(), FIXTURE_HEIGHT);
        assert_image_io_probes(&decoded.into_rgba8());
        Ok(())
    })
}

fn assert_image_io_probes(rgba: &image::RgbaImage) {
    /* WHY: 独立ImageIO decodeの固定probeに対するRGB丸め2だけを許し、alphaは完全一致にする。 */
    for &(x, y, expected) in IMAGE_IO_PROBES {
        let actual = rgba.get_pixel(x, y).0;
        assert_eq!(
            actual[ALPHA_CHANNEL], expected[ALPHA_CHANNEL],
            "alpha at {x},{y}"
        );
        for (channel, (&actual, expected)) in
            actual.iter().zip(expected).take(RGB_CHANNELS).enumerate()
        {
            assert!(
                actual.abs_diff(expected) <= RGB_ROUNDING_BOUND,
                "probe {x},{y}, channel {channel}: {actual} != {expected}"
            );
        }
    }
}
