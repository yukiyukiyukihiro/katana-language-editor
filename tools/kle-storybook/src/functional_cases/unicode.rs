use super::{ExpectedDocument as Doc, InputFailure, ORIGINAL, StorybookHost};
use crate::functional_run::FunctionalRunState;
use egui::{Event, ImeEvent, Key};
use std::path::Path;

const STAR: (usize, usize) = (9, 15);
const CONTROL: (usize, usize) = (18, 21);
const COMMIT: (usize, usize) = (22, 31);
const FINAL_TEXT: &str = "日x本x\n⭐️ / ☆\n日本語";
const FINAL_DOCUMENT: Doc = Doc::new(FINAL_TEXT, (COMMIT.1, COMMIT.1), 2, (1, 0), true);

impl StorybookHost {
    pub(crate) fn check_unicode_observation(&mut self, root: &Path) -> Result<(), InputFailure> {
        self.commit_synthetic_unicode(root)?;
        let observed = self.input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
        let (frame, crop, hashes) = observed.unicode_observations(self, STAR, CONTROL, COMMIT)?;
        if frame.final_text != FINAL_TEXT
            || frame.committed_text != "日本語"
            || !crop.has_colored_pixels
            || crop.rgba_sha256 == crop.control_rgba_sha256
            || frame.root_id != hashes.root_id
            || frame.frame_id != hashes.frame_id
        {
            return Err(InputFailure::Observation(
                "same-root Unicode observation mismatch",
            ));
        }
        self.expect_document("synthetic Unicode settled", root, FINAL_DOCUMENT)?;
        self.expect_case_disk(root, ORIGINAL)
    }

    fn commit_synthetic_unicode(&mut self, root: &Path) -> Result<(), InputFailure> {
        self.prepare_input_case(root)?;
        self.input_focus_text()?;
        self.input_events(FunctionalRunState::select_all())?;
        self.expect_document(
            "synthetic Unicode full selection",
            root,
            Doc::new(ORIGINAL, (0, ORIGINAL.len()), 1, (0, 0), false),
        )?;
        self.input_events(FunctionalRunState::key(
            Key::ArrowRight,
            egui::Modifiers::NONE,
        ))?;
        self.expect_document("synthetic Unicode focus", root, Doc::INITIAL)?;
        self.input_events(vec![Event::Ime(ImeEvent::Preedit {
            text: "にほんご".into(),
            active_range_chars: None,
        })])?;
        self.input_events(vec![Event::Ime(ImeEvent::Commit("日本語".into()))])?;
        self.expect_document("synthetic Unicode commit", root, FINAL_DOCUMENT)
    }
}
