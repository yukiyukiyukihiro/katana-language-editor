use egui::{Context, RawInput};
use katana_ui_core::atom::{TextArea, TextAreaWrapPolicy};
use katana_ui_core::egui::text_surface::{
    EguiTextSurfaceAdapter, TextSurfacePaintStyle, TextSurfaceRasterStyle,
};
use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceAutomaticGutterPresentation, TextSurfacePresentation, TextSurfaceProps,
    TextSurfaceViewport,
};
use katana_ui_core::theme::{FontFamily, FontToken};
use std::error::Error;
mod cases;
#[cfg(test)]
mod texture_limit_contract;
#[cfg(test)]
mod wrapped_gutter_contract;
use cases::{CASES, Case};
const WIDTH: f32 = 1600.0;
const HEIGHT: f32 = 900.0;
const FONT_SIZE: f32 = 18.0;
const LINE_HEIGHT: f32 = 24.0;
const MAX_ROWS: u16 = 32;
const FONT_WEIGHT: u16 = 400;
const GUTTER_WIDTH_ALLOWANCE: u32 = 100;
const TEXT_COLOR: [u8; 4] = [255, 255, 255, 255];
const GUTTER_BACKGROUND_COLOR: [u8; 4] = [240, 240, 240, 255];
const SELECTION_COLOR: [u8; 4] = [40, 100, 200, 100];
const CARET_COLOR: [u8; 4] = [0, 0, 0, 255];
pub(super) struct LineContract;
impl LineContract {
    pub(super) fn run() -> Result<(), Box<dyn Error>> {
        let raster_style = raster_style();
        let paint_style = paint_style();
        let mut all_passed = true;
        for case in CASES {
            match render_case(&case, &raster_style, &paint_style) {
                Ok(passed) => all_passed &= passed,
                Err(error) => {
                    all_passed = false;
                    println!("{}: ERROR: {error}", case.name);
                }
            }
        }
        if all_passed {
            Ok(())
        } else {
            Err("KUC blank-line presentation mismatch".into())
        }
    }
}
fn raster_style() -> TextSurfaceRasterStyle {
    TextSurfaceRasterStyle::new(
        FontToken {
            name: "contract-monospace".into(),
            family: FontFamily::Monospace,
            size: FONT_SIZE,
            weight: FONT_WEIGHT,
        },
        TEXT_COLOR,
        LINE_HEIGHT,
    )
}
fn paint_style() -> TextSurfacePaintStyle {
    TextSurfacePaintStyle {
        background_rgba: TEXT_COLOR,
        gutter_background_rgba: GUTTER_BACKGROUND_COLOR,
        gutter_paints: Vec::new(),
        selection_rgba: SELECTION_COLOR,
        preedit_rgba: CARET_COLOR,
        caret_rgba: CARET_COLOR,
        annotation_paints: Vec::new(),
    }
}
fn render_case(
    case: &Case,
    raster_style: &TextSurfaceRasterStyle,
    paint_style: &TextSurfacePaintStyle,
) -> Result<bool, Box<dyn Error>> {
    let text_area = TextArea::new(format!("line-contract-{}", case.name))
        .value(case.source)
        .max_rows(MAX_ROWS)
        .wrap_policy(TextAreaWrapPolicy::None);
    let props = TextSurfaceProps::new(
        text_area,
        Vec::new(),
        TextSurfaceViewport::new(0, 0, WIDTH as u32, HEIGHT as u32),
    );
    let mut surface = TextSurface::new(props.clone());
    let mut presentation = TextSurfacePresentation::from_props(&props);
    presentation.automatic_gutter = Some(TextSurfaceAutomaticGutterPresentation::new());
    surface.synchronize_presentation(presentation);

    let output = adapter_frame(&mut surface, raster_style, paint_style)?;
    Ok(report_frame(case, &surface, &output.record.frame))
}
fn adapter_frame(
    surface: &mut TextSurface,
    raster_style: &TextSurfaceRasterStyle,
    paint_style: &TextSurfacePaintStyle,
) -> Result<katana_ui_core::egui::text_surface::EguiTextSurfaceOutput, Box<dyn Error>> {
    let context = Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut output = None;
    let input = RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(WIDTH, HEIGHT),
        )),
        ..RawInput::default()
    };
    let mut egui_output = context.run_ui(input, |ui| {
        output = Some(adapter.show(ui, surface, raster_style, paint_style));
    });
    egui_output.textures_delta.clear();
    Ok(output.ok_or("KUC adapter frame was not produced")??)
}
fn report_frame(
    case: &Case,
    surface: &TextSurface,
    frame: &katana_ui_core::text_surface::TextSurfaceFrameRecord,
) -> bool {
    let source_lines = case.source.split('\n').count();
    let source_literal_preserved = surface.state().text_area.value == case.source;
    let passed = frame_matches_source(frame, source_lines, source_literal_preserved);
    print_frame(case, frame, source_lines, source_literal_preserved, passed);
    passed
}
fn frame_matches_source(
    frame: &katana_ui_core::text_surface::TextSurfaceFrameRecord,
    source_lines: usize,
    source_literal_preserved: bool,
) -> bool {
    let visible = &frame.visible_logical_rows;
    let gutter_rows = frame
        .gutter
        .iter()
        .map(|row| row.logical_row)
        .collect::<Vec<_>>();
    let complete_viewport =
        frame.viewport_bounds.height >= (source_lines as u32 * LINE_HEIGHT as u32);
    let no_horizontal_clip = frame.viewport_bounds.width >= WIDTH as u32 - GUTTER_WIDTH_ALLOWANCE;
    let row_count_matches = visible.len() == source_lines;
    let gutter_matches = gutter_rows.len() == source_lines;
    let rows_are_contiguous = visible.iter().copied().eq(0..source_lines)
        && gutter_rows.iter().copied().eq(0..source_lines);
    complete_viewport
        && no_horizontal_clip
        && row_count_matches
        && gutter_matches
        && rows_are_contiguous
        && source_literal_preserved
}
fn print_frame(
    case: &Case,
    frame: &katana_ui_core::text_surface::TextSurfaceFrameRecord,
    source_lines: usize,
    source_literal_preserved: bool,
    passed: bool,
) {
    let visible = &frame.visible_logical_rows;
    let gutter_rows = frame
        .gutter
        .iter()
        .map(|row| row.logical_row)
        .collect::<Vec<_>>();
    println!(
        "{}: source_bytes={} LF={} source_physical_lines={} visible_logical_rows={:?} gutter_logical_rows={:?} gutter_labels={:?} viewport={}x{} source_literal_preserved={} layout_lines=NOT_EXPOSED_BY_PUBLIC_OUTPUT result={}",
        case.name,
        case.source.len(),
        case.source.bytes().filter(|byte| *byte == b'\n').count(),
        source_lines,
        visible,
        gutter_rows,
        gutter_labels(frame),
        frame.viewport_bounds.width,
        frame.viewport_bounds.height,
        source_literal_preserved,
        if passed { "PASS" } else { "MISMATCH" },
    );
}

fn gutter_labels(frame: &katana_ui_core::text_surface::TextSurfaceFrameRecord) -> Vec<&str> {
    frame
        .gutter
        .iter()
        .map(|row| row.display_label.as_str())
        .collect()
}
