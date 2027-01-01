use super::TestResult;

#[path = "evidence/cleanup_tests.rs"]
mod cleanup_tests;

pub(super) struct FrameEvidence {
    nodes: Vec<egui::accesskit::Node>,
}

impl FrameEvidence {
    pub(super) fn take(mut output: egui::FullOutput) -> TestResult<Self> {
        output.textures_delta.clear();
        let tree = output
            .platform_output
            .accesskit_update
            .take()
            .ok_or("AccessKit update missing")?;
        let nodes = tree.nodes.into_iter().map(|(_, node)| node).collect();
        output.drop_without_applying_deltas();
        Ok(Self { nodes })
    }

    pub(super) fn assert_status(&self, message: &str) {
        let label = format!("Status message: {message}");
        assert_eq!(
            self.nodes
                .iter()
                .filter(|node| node.label() == Some(label.as_str()))
                .count(),
            1
        );
    }

    pub(super) fn assert_no_status(&self, message: &str) {
        let label = format!("Status message: {message}");
        assert!(
            !self
                .nodes
                .iter()
                .any(|node| node.label() == Some(label.as_str()))
        );
    }

    pub(super) fn gutter_point(&self) -> TestResult<egui::Pos2> {
        let bounds = self.gutter_bounds()?;
        /* WHY: KUCが実描画したAX boundsだけを使い、余白や行高の推測を持ち込まない。 */
        const HALF: f64 = 0.5;
        let point = egui::pos2(
            ((bounds.x0 + bounds.x1) * HALF) as f32,
            ((bounds.y0 + bounds.y1) * HALF) as f32,
        );
        assert!(point.x.is_finite() && point.y.is_finite());
        Ok(point)
    }

    fn gutter_bounds(&self) -> TestResult<egui::accesskit::Rect> {
        let mut nodes = self.nodes.iter().filter(|node| {
            node.role() == egui::accesskit::Role::Button && node.label() == Some("1")
        });
        let bounds = nodes
            .next()
            .ok_or("first gutter row missing")?
            .bounds()
            .ok_or("first gutter row bounds missing")?;
        assert!(nodes.next().is_none());
        assert!(bounds.x1 > bounds.x0 && bounds.y1 > bounds.y0);
        Ok(bounds)
    }
}
