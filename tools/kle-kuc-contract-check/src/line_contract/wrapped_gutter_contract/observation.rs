use katana_ui_core::text_surface::TextSurfaceFrameRecord;

pub(super) fn print_report(
    name: &str,
    source: &str,
    source_rows: usize,
    frame: &TextSurfaceFrameRecord,
    y_bands: &[i32],
) {
    println!(
        "{name}: source_bytes={} LF={} source_rows={source_rows} selection_rects={:?} selection_y_bands={y_bands:?} viewport={}x{} visible_logical_rows={:?} gutter_logical_rows={:?} gutter_labels={:?} wrap_proof=selection_y_bands status=OBSERVED",
        source.len(),
        source.bytes().filter(|byte| *byte == b'\n').count(),
        frame.selection.rects,
        frame.viewport_bounds.width,
        frame.viewport_bounds.height,
        frame.visible_logical_rows,
        frame
            .gutter
            .iter()
            .map(|row| row.logical_row)
            .collect::<Vec<_>>(),
        frame
            .gutter
            .iter()
            .map(|row| row.display_label.as_str())
            .collect::<Vec<_>>(),
    );
}
