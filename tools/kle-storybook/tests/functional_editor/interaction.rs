use katana_ui_core::egui::text_command_surface::{
    KucInteractionActionClass, KucInteractionSelector, KucOpaqueClickContinuation,
};

use super::support::{Session, input};

impl Session {
    pub(super) fn click(
        &mut self,
        id: &str,
        class: KucInteractionActionClass,
    ) -> Result<(), String> {
        self.last_click_trace.clear();
        let mut step = Some(self.locate_click(id, class)?);
        for _ in 0..4 {
            let Some(current) = step.take() else {
                return Ok(());
            };
            step = self.advance_click(current, id)?;
        }
        match step {
            None => Ok(()),
            Some(_) => Err("KUC click continuation exceeded four frames".into()),
        }
    }

    fn locate_click(
        &mut self,
        id: &str,
        class: KucInteractionActionClass,
    ) -> Result<KucOpaqueClickContinuation, String> {
        let mut result = None;
        self.frame(input(Vec::new()), |locator| {
            result = Some(locator.begin_click(KucInteractionSelector::new(id, class)));
        })?;
        self.record_click_frame("locate", id, "[]");
        result
            .ok_or("KUC click locator was not observed")?
            .map_err(|error| format!("click {id:?}: {error}"))
    }

    fn advance_click(
        &mut self,
        mut current: KucOpaqueClickContinuation,
        id: &str,
    ) -> Result<Option<KucOpaqueClickContinuation>, String> {
        let mut raw = input(Vec::new());
        current
            .apply_to_raw_input_once(&mut raw)
            .map_err(|error| error.to_string())?;
        let input_events = format!("{:?}", raw.events);
        let mut result = None;
        self.frame(raw, |locator| result = Some(current.advance(locator)))?;
        self.record_click_frame("continue", id, &input_events);
        result
            .ok_or("KUC click continuation was not observed")?
            .map_err(|error| error.to_string())
    }

    fn record_click_frame(&mut self, phase: &str, id: &str, input_events: &str) {
        let label = match id {
            "bold" => "Bold",
            "undo" => "Undo",
            "redo" => "Redo",
            "search" => "Search",
            "kle.search:replace-one" => "Replace current match",
            "kle.search:replace-all" => "Replace all matches",
            "kle.search:close" => "Close search",
            _ => id,
        };
        self.last_click_trace.push(format!(
            "{phase}: passes={}, input={input_events}, events={:?}; {}",
            self.last_frame_passes(),
            self.forwarder.last_frame,
            self.geometry.target(label)
        ));
    }
}
