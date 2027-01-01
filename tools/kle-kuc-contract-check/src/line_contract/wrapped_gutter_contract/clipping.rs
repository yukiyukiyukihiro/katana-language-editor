use super::TestResult;
use super::paint_contract::{
    RenderedFrame, assert_selection_paint_contract, render_frame, visible_intersection,
};
use katana_ui_core::render_model::UiRect;
use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceAnnotation, TextSurfaceAnnotationStyle,
    TextSurfaceAutomaticGutterPresentation, TextSurfaceFrameRecord, TextSurfacePresentation,
};

const PROBE: &str = "selection-range";

pub(super) fn assert_right_edge_clipping(
    name: &str,
    surface: &mut TextSurface,
    original: &RenderedFrame,
) -> TestResult {
    let record = &original.record;
    present_selection_probe(surface, record);
    let probe = render_frame(surface)?;
    assert_eq!(probe.record.layout_identity, record.layout_identity);
    assert_eq!(probe.record.viewport_bounds, record.viewport_bounds);
    assert_eq!(probe.record.selection, record.selection);
    let [annotation] = probe.record.annotations.as_slice() else {
        return Err("expected exactly one selection range annotation".into());
    };
    assert_eq!(annotation.id, PROBE);
    assert_clipped(
        name,
        record.viewport_bounds,
        &annotation.rects,
        &probe.record.selection.rects,
    )?;
    assert_selection_paint_contract(name, &probe)
}

fn present_selection_probe(surface: &mut TextSurface, record: &TextSurfaceFrameRecord) {
    /* WHY: 公開選択矩形は既にクリップ済み。同じ範囲の注釈から同一レイアウトの切り取り前を得る。 */
    let mut presentation = TextSurfacePresentation::from_props(surface.props());
    presentation.automatic_gutter = Some(TextSurfaceAutomaticGutterPresentation::new());
    presentation.selection_start = record.selection_start;
    presentation.selection_end = record.selection_end;
    presentation.annotations.push(TextSurfaceAnnotation::new(
        PROBE,
        record.selection.range,
        PROBE,
        TextSurfaceAnnotationStyle::Underline,
    ));
    surface.synchronize_presentation(presentation);
}

fn right_edge(bounds: UiRect) -> i64 {
    i64::from(bounds.x) + i64::from(bounds.width)
}

fn assert_clipped(name: &str, viewport: UiRect, raw: &[UiRect], visible: &[UiRect]) -> TestResult {
    let right = right_edge(viewport);
    let mut overflows = 0;
    let mut expected = Vec::new();
    for (index, &rect) in raw.iter().enumerate() {
        let clipped = visible_intersection(name, index, rect, viewport)?;
        if right_edge(rect) > right {
            assert_eq!(right_edge(clipped), right);
            assert!(clipped.width < rect.width);
            overflows += 1;
        }
        expected.push(clipped);
    }
    println!(
        "{name}: raw={} visible={} right={right} overflows={overflows}",
        raw.len(),
        visible.len()
    );
    if overflows == 0 {
        return Err(format!("{name}: fixture did not exercise raw selection overflow").into());
    }
    if expected != visible {
        return Err(
            format!("{name}: selection differs from raw layout clipped to viewport").into(),
        );
    }
    Ok(())
}

#[test]
fn rejects_missing_overflow_and_uncut_or_misplaced_selection() {
    let viewport = UiRect::new(52, 0, 92, 900);
    let raw = UiRect::new(139, 0, 11, 24);
    let clipped = UiRect::new(139, 0, 5, 24);
    let shifted = UiRect::new(138, 0, 5, 24);
    assert!(assert_clipped("valid", viewport, &[raw], &[clipped]).is_ok());
    assert!(assert_clipped("no overflow", viewport, &[clipped], &[clipped]).is_err());
    assert!(assert_clipped("unclipped", viewport, &[raw], &[raw]).is_err());
    assert!(assert_clipped("shifted", viewport, &[raw], &[shifted]).is_err());
    assert!(assert_clipped("missing", viewport, &[raw], &[]).is_err());
}
