use egui::{Color32, FontDefinitions, Vec2};

#[test]
fn pinned_family_types_and_default_font_bytes_share_identity() {
    let color: ecolor::Color32 = Color32::from_rgb(12, 34, 56);
    let vector: emath::Vec2 = Vec2::new(1.0, 2.0);
    let font: epaint::text::FontDefinitions = FontDefinitions::default();
    let expected_font = epaint::text::FontData::from_static(epaint_default_fonts::HACK_REGULAR);

    assert_eq!(color, ecolor::Color32::from_rgb(12, 34, 56));
    assert_eq!(vector, emath::Vec2::new(1.0, 2.0));
    assert!(
        font.font_data
            .values()
            .any(|data| { data.as_ref() == &expected_font })
    );
}
