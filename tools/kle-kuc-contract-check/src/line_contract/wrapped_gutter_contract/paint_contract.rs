use egui::{Context, RawInput};
use katana_ui_core::egui::text_surface::EguiTextSurfaceAdapter;
use katana_ui_core::egui::text_surface::{EguiTextSurfaceDrawLayer, TextSurfacePaintOperationKind};
use katana_ui_core::render_model::UiRect;
use katana_ui_core::text_surface::TextSurfaceFrameRecord;
use std::error::Error;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
const RGBA_CHANNELS: usize = 4;
type SelectionFill = (UiRect, UiRect, [u8; RGBA_CHANNELS]);

pub(super) struct RenderedFrame {
    pub(super) record: TextSurfaceFrameRecord,
    selection_fills: Vec<SelectionFill>,
    egui_shapes: Vec<egui::epaint::ClippedShape>,
}

pub(super) fn render_frame(
    surface: &mut katana_ui_core::text_surface::TextSurface,
) -> TestResult<RenderedFrame> {
    let mut adapter = EguiTextSurfaceAdapter::default();
    let raster = super::raster_style();
    let paint = super::paint_style();
    let context = Context::default();
    let mut output = None;
    let mut egui_output = context.run_ui(raw_input(), |ui| {
        output = Some(adapter.show(ui, surface, &raster, &paint));
    });
    egui_output.textures_delta.clear();
    let output = output.ok_or("KUC adapter frame was not produced")??;
    let selection_fills = selection_fills(&output.artifact.paint_plan.operations);
    Ok(RenderedFrame {
        record: output.record.frame,
        selection_fills,
        egui_shapes: egui_output.shapes,
    })
}

fn raw_input() -> RawInput {
    RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(super::WIDTH as f32, super::HEIGHT),
        )),
        ..RawInput::default()
    }
}

fn selection_fills(
    operations: &[katana_ui_core::egui::text_surface::TextSurfacePaintOperation],
) -> Vec<SelectionFill> {
    operations
        .iter()
        .filter(|operation| operation.layer == EguiTextSurfaceDrawLayer::Selection)
        .filter_map(|operation| match &operation.kind {
            TextSurfacePaintOperationKind::Fill { bounds, color_rgba } => {
                Some((*bounds, operation.clip_bounds, *color_rgba))
            }
            TextSurfacePaintOperationKind::Texture { .. } => None,
        })
        .collect()
}

pub(super) fn assert_selection_paint_contract(name: &str, frame: &RenderedFrame) -> TestResult {
    let raw_rects = &frame.record.selection.rects;
    if raw_rects.is_empty() || frame.selection_fills.len() != raw_rects.len() {
        return Err(format!(
            "{name}: expected one nonempty selection fill per raw rectangle, got {} fills for {} rectangles",
            frame.selection_fills.len(),
            raw_rects.len()
        )
        .into());
    }
    for (index, (raw, fill)) in raw_rects.iter().zip(&frame.selection_fills).enumerate() {
        assert_one_selection_fill(name, index, *raw, *fill, frame)?;
    }
    Ok(())
}

fn assert_one_selection_fill(
    name: &str,
    index: usize,
    raw: UiRect,
    fill: SelectionFill,
    frame: &RenderedFrame,
) -> TestResult {
    let viewport = frame.record.viewport_bounds;
    let expected = visible_intersection(name, index, raw, viewport)?;
    if fill.0 != expected || fill.1 != viewport {
        return Err(format!(
            "{name}: selection fill {index} differs from clipped geometry or viewport clip"
        )
        .into());
    }
    assert_emitted_selection_shape(name, index, expected, viewport, fill.2, frame)
}

fn visible_intersection(
    name: &str,
    index: usize,
    raw: UiRect,
    viewport: UiRect,
) -> TestResult<UiRect> {
    let right = i64::from(viewport.x) + i64::from(viewport.width);
    let bottom = i64::from(viewport.y) + i64::from(viewport.height);
    let left = raw.x.max(viewport.x);
    let top = raw.y.max(viewport.y);
    let clipped_right = (i64::from(raw.x) + i64::from(raw.width)).min(right);
    let clipped_bottom = (i64::from(raw.y) + i64::from(raw.height)).min(bottom);
    if clipped_right <= i64::from(left) || clipped_bottom <= i64::from(top) {
        return Err(format!("{name}: raw selection rectangle {index} has no visible area").into());
    }
    Ok(UiRect::new(
        left,
        top,
        u32::try_from(clipped_right - i64::from(left))?,
        u32::try_from(clipped_bottom - i64::from(top))?,
    ))
}

fn assert_emitted_selection_shape(
    name: &str,
    index: usize,
    bounds: UiRect,
    viewport: UiRect,
    [red, green, blue, alpha]: [u8; RGBA_CHANNELS],
    frame: &RenderedFrame,
) -> TestResult {
    let color = egui::Color32::from_rgba_unmultiplied(red, green, blue, alpha);
    if selection_shape_count(frame, color) != frame.selection_fills.len()
        || !has_emitted_shape(frame, bounds, viewport, color)
    {
        return Err(format!(
            "{name}: emitted selection shape {index} differs from clipped fill or viewport clip"
        )
        .into());
    }
    Ok(())
}

fn selection_shape_count(frame: &RenderedFrame, color: egui::Color32) -> usize {
    frame
        .egui_shapes
        .iter()
        .filter(|clipped| matches!(&clipped.shape, egui::epaint::Shape::Rect(rect) if rect.fill == color))
        .count()
}

fn has_emitted_shape(
    frame: &RenderedFrame,
    bounds: UiRect,
    viewport: UiRect,
    color: egui::Color32,
) -> bool {
    let rect = egui::Rect::from_min_max(
        egui::pos2(bounds.x as f32, bounds.y as f32),
        egui::pos2(
            (i64::from(bounds.x) + i64::from(bounds.width)) as f32,
            (i64::from(bounds.y) + i64::from(bounds.height)) as f32,
        ),
    );
    let clip = egui::Rect::from_min_max(
        egui::pos2(viewport.x as f32, viewport.y as f32),
        egui::pos2(
            (i64::from(viewport.x) + i64::from(viewport.width)) as f32,
            (i64::from(viewport.y) + i64::from(viewport.height)) as f32,
        ),
    );
    frame.egui_shapes.iter().any(|clipped| {
        clipped.shape
            == egui::epaint::Shape::Rect(egui::epaint::RectShape::filled(rect, 0.0, color))
            && clipped.clip_rect == clip
    })
}

pub(super) fn assert_right_edge_clipping(name: &str, frame: &RenderedFrame) -> TestResult {
    let viewport = frame.record.viewport_bounds;
    let right = i64::from(viewport.x) + i64::from(viewport.width);
    if !frame
        .record
        .selection
        .rects
        .iter()
        .any(|rect| i64::from(rect.x) + i64::from(rect.width) > right)
    {
        return Err(format!("{name}: fixture did not exercise raw selection overflow").into());
    }
    if frame
        .selection_fills
        .iter()
        .any(|(bounds, _, _)| i64::from(bounds.x) + i64::from(bounds.width) > right)
    {
        return Err(format!("{name}: clipped selection fill exceeds viewport").into());
    }
    Ok(())
}
