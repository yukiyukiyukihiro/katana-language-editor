pub(super) fn header_center(
    update: &egui::accesskit::TreeUpdate,
) -> Result<egui::Pos2, Box<dyn std::error::Error>> {
    use egui::accesskit::{Action, TreeId};
    assert_eq!(update.tree_id, TreeId::ROOT);
    let headers: Vec<_> = update
        .nodes
        .iter()
        .filter(|(_, node)| node.label() == Some("first") && node.supports_action(Action::Click))
        .collect();
    let [(_, header)] = headers.as_slice() else {
        return Err(format!("expected one first group header, got {}", headers.len()).into());
    };
    let bounds = header.bounds().ok_or("group header has no bounds")?;
    let point = egui::pos2(
        bounds.x0.midpoint(bounds.x1) as f32,
        bounds.y0.midpoint(bounds.y1) as f32,
    );
    if !point.x.is_finite() || !point.y.is_finite() {
        return Err("non-finite group header center".into());
    }
    Ok(point)
}

pub(super) fn primary_click(point: egui::Pos2) -> Vec<egui::Event> {
    let mut events = vec![egui::Event::PointerMoved(point)];
    events.extend([true, false].map(|pressed| egui::Event::PointerButton {
        pos: point,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    }));
    events
}
