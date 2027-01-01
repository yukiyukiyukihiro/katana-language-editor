use super::{HEIGHT, MAX_ROWS, paint_style, raster_style};
use katana_ui_core::atom::{TextArea, TextAreaWrapPolicy};
use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceAutomaticGutterPresentation, TextSurfaceFrameRecord,
    TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};
use paint_contract::{assert_selection_paint_contract, render_frame};
use std::error::Error;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

const WIDTH: u32 = 144;

mod clipping;
mod observation;
mod paint_contract;

#[test]
fn long_ascii_paragraph_wraps_and_preserves_source_gutter_rows() -> TestResult {
    verify_case(
        "long-ascii-paragraph",
        "alpha bravo charlie delta echo foxtrot golf hotel india juliet kilo lima mike november oscar papa",
    )
}

#[test]
fn two_ascii_paragraphs_wrap_without_changing_source_rows() -> TestResult {
    verify_case(
        "two-ascii-paragraphs",
        "first paragraph has enough words to wrap several times at this narrow viewport\nsecond paragraph also wraps several times with distinct source text",
    )
}

#[test]
fn unicode_vs16_selection_wraps_and_preserves_source_gutter_rows() -> TestResult {
    verify_case(
        "unicode-vs16-mixed",
        "日本語の長い文章と⭐️を含むASCII words mixed together to wrap at a narrow viewport 日本語の続きと⭐️ emoji",
    )
}

fn verify_case(name: &str, source: &str) -> TestResult {
    let source_rows = source.split('\n').count();
    let mut surface = wrapped_surface(name, source);
    let frame = render_frame(&mut surface)?;
    let y_bands = selection_y_bands(&frame.record);
    observation::print_report(name, source, source_rows, &frame.record, &y_bands);

    assert!(
        frame.record.viewport_bounds.width > 0 && frame.record.viewport_bounds.width <= WIDTH,
        "{name}: rendered viewport width outside (0, {WIDTH}]"
    );
    assert_selection_paint_contract(name, &frame)?;
    if name == "two-ascii-paragraphs" {
        clipping::assert_right_edge_clipping(name, &mut surface, &frame)?;
    }
    assert!(
        y_bands.len() > source_rows,
        "{name}: selected visual y bands do not prove soft wrapping"
    );
    assert_source_text(name, source, &surface)?;
    assert_visible_rows(name, source_rows, &frame.record)?;
    assert_gutter_rows(name, source_rows, &frame.record)?;
    Ok(())
}
fn wrapped_surface(name: &str, source: &str) -> TextSurface {
    let text_area = TextArea::new(format!("wrapped-gutter-{name}"))
        .value(source)
        .max_rows(MAX_ROWS)
        .wrap_policy(TextAreaWrapPolicy::Soft);
    let props = TextSurfaceProps::new(
        text_area,
        Vec::new(),
        TextSurfaceViewport::new(0, 0, WIDTH, HEIGHT as u32),
    );
    let mut surface = TextSurface::new(props.clone());
    let mut presentation = TextSurfacePresentation::from_props(&props);
    presentation.selection_start = 0;
    presentation.selection_end = source.len();
    presentation.automatic_gutter = Some(TextSurfaceAutomaticGutterPresentation::new());
    surface.synchronize_presentation(presentation);
    surface
}
fn selection_y_bands(frame: &TextSurfaceFrameRecord) -> Vec<i32> {
    let mut bands = frame
        .selection
        .rects
        .iter()
        .map(|rect| rect.y)
        .collect::<Vec<_>>();
    bands.sort_unstable();
    bands.dedup();
    bands
}
fn assert_source_text(name: &str, source: &str, surface: &TextSurface) -> TestResult {
    if surface.state().text_area.value != source {
        return Err(format!("{name}: source text changed").into());
    }
    Ok(())
}

fn assert_visible_rows(
    name: &str,
    source_rows: usize,
    frame: &TextSurfaceFrameRecord,
) -> TestResult {
    let expected = (0..source_rows).collect::<Vec<_>>();
    if frame.visible_logical_rows != expected {
        return Err(format!("{name}: visible logical rows differ from source rows").into());
    }
    Ok(())
}

fn assert_gutter_rows(
    name: &str,
    source_rows: usize,
    frame: &TextSurfaceFrameRecord,
) -> TestResult {
    let expected_rows = (0..source_rows).collect::<Vec<_>>();
    let actual_rows = frame
        .gutter
        .iter()
        .map(|row| row.logical_row)
        .collect::<Vec<_>>();
    if actual_rows != expected_rows {
        return Err(format!("{name}: gutter logical rows differ from source rows").into());
    }
    assert_gutter_labels(name, source_rows, frame)
}

fn assert_gutter_labels(
    name: &str,
    source_rows: usize,
    frame: &TextSurfaceFrameRecord,
) -> TestResult {
    let expected = (1..=source_rows)
        .map(|line| line.to_string())
        .collect::<Vec<_>>();
    let actual = frame
        .gutter
        .iter()
        .map(|row| row.display_label.as_str())
        .collect::<Vec<_>>();
    if actual != expected.iter().map(String::as_str).collect::<Vec<_>>() {
        return Err(format!("{name}: gutter labels differ from source rows").into());
    }
    Ok(())
}
