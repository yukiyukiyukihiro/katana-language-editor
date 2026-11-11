use egui::{Rect, accesskit::Role};

use super::accessibility::Accessibility;

#[derive(Default)]
pub(super) struct Geometry {
    accessibility: Accessibility,
    clip: Option<Rect>,
    panel: Option<Rect>,
}

impl Geometry {
    pub(super) fn update(
        &mut self,
        output: &egui::FullOutput,
        clip: Rect,
        panel: Rect,
    ) -> Result<(), String> {
        self.clip = Some(clip);
        self.panel = Some(panel);
        self.accessibility.update(output)
    }

    pub(super) fn focused(&self) -> Option<(Role, Option<&str>)> {
        self.accessibility.focused()
    }

    pub(super) fn accessibility(&self) -> &Accessibility {
        &self.accessibility
    }

    pub(super) fn target(&self, label: &str) -> String {
        let targets: Vec<_> = self
            .accessibility
            .live_nodes()
            .into_iter()
            .filter(|(_, node)| node.label() == Some(label))
            .map(|(id, node)| format!("{id:?} {:?}: {}", node.role(), self.bounds(node.bounds())))
            .collect();
        format!("{label:?}: {targets:?}")
    }

    fn bounds(&self, bounds: Option<egui::accesskit::Rect>) -> String {
        let Some(bounds) = bounds else {
            return "no AX bounds".into();
        };
        let target = Rect::from_min_max(
            egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
            egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
        );
        let clip = self.clip;
        let panel = self.panel;
        format!(
            "bounds={target:?} center={:?} panel={panel:?} clip={clip:?} intersects_clip={}",
            target.center(),
            clip.is_some_and(|area| area.intersects(target))
        )
    }
}
