use katana_ui_core::egui::text_command_surface::TabStripSwatchTarget;
use katana_ui_core::molecule::RgbaColor;

const PALETTE: [(&str, u8, u8, u8); 7] = [
    ("#4A90D9", 74, 144, 217),
    ("#D94A4A", 217, 74, 74),
    ("#4AD97A", 74, 217, 122),
    ("#D9A04A", 217, 160, 74),
    ("#9B59B6", 155, 89, 182),
    ("#F1C40F", 241, 196, 15),
    ("#1ABC9C", 26, 188, 156),
];

pub(super) struct PaletteChoice {
    pub(super) target: TabStripSwatchTarget,
    pub(super) hex: &'static str,
    pub(super) color: RgbaColor,
}

impl PaletteChoice {
    pub(super) fn all() -> Vec<Self> {
        PALETTE
            .into_iter()
            .map(|(hex, red, green, blue)| Self {
                target: TabStripSwatchTarget::from_opaque_bytes(hex.as_bytes()),
                hex,
                color: RgbaColor::new(red, green, blue, u8::MAX),
            })
            .collect()
    }
}
