use egui::{Context, RawInput};
use katana_ui_core::atom::{TextArea, TextAreaWrapPolicy};
use katana_ui_core::egui::text_command_surface::TextCommandSurfaceStyle;
use katana_ui_core::egui::text_surface::EguiTextSurfaceAdapter;
use katana_ui_core::text_surface::{TextSurface, TextSurfaceProps, TextSurfaceViewport};

const LINE_COUNT: usize = 240;
const WIDTH: u32 = 960;
const HEIGHT: u32 = 720;
const SMALL_BACKEND_SIDE: usize = 2048;
const LARGE_BACKEND_SIDE: usize = 4096;
type TestResult = Result<(), Box<dyn std::error::Error>>;

struct TextureLimitFixture;

impl TextureLimitFixture {
    fn run(maximum_side: usize) -> TestResult {
        let source = (1..=LINE_COUNT)
            .map(|line| format!("KUC texture limit row {line:03}\n"))
            .collect::<String>();
        let text = TextArea::new("kuc-texture-limit")
            .value(source.clone())
            .wrap_policy(TextAreaWrapPolicy::None);
        let props = TextSurfaceProps::new(
            text,
            Vec::new(),
            TextSurfaceViewport::new(0, 0, WIDTH, HEIGHT),
        );
        let mut surface = TextSurface::new(props);
        Self::render(&mut surface, maximum_side)?;
        assert_eq!(surface.state().text_area.value, source);
        Ok(())
    }

    fn render(surface: &mut TextSurface, maximum_side: usize) -> TestResult {
        let style = TextCommandSurfaceStyle::standard()?;
        let context = Context::default();
        let mut adapter = EguiTextSurfaceAdapter::default();
        let mut frame = None;
        let input = RawInput {
            max_texture_side: Some(maximum_side),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(WIDTH as f32, HEIGHT as f32),
            )),
            ..RawInput::default()
        };
        let mut output = context.run_ui(input, |ui| {
            frame = Some(adapter.show(ui, surface, &style.text_raster, &style.text_paint));
        });
        let bounded = Self::textures_fit(&output, maximum_side);
        output.textures_delta.clear();
        assert!(bounded, "KUC emitted an oversized backend texture");
        let _frame = frame.ok_or("KUC adapter did not render")??;
        Ok(())
    }

    fn textures_fit(output: &egui::FullOutput, maximum_side: usize) -> bool {
        output.textures_delta.set.iter().all(|(_, deltas)| {
            deltas.iter().all(|delta| {
                delta.image.width() <= maximum_side && delta.image.height() <= maximum_side
            })
        })
    }
}

#[test]
fn public_text_surface_long_document_respects_small_backend_texture_limit() -> TestResult {
    TextureLimitFixture::run(SMALL_BACKEND_SIDE)
}

#[test]
fn public_text_surface_long_document_respects_larger_backend_texture_limit() -> TestResult {
    TextureLimitFixture::run(LARGE_BACKEND_SIDE)
}
