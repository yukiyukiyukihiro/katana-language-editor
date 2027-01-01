use super::super::WorkspaceEffectScope;
use super::notice_fixture::NoticeCase;
use super::replacement::TestResult;
use crate::{WorkspaceEffectOutcome, event_batch::EventBatch};
use katana_ui_core::{
    atom::TextAreaEvent, egui::text_command_surface::KucOpaqueHostEffectBatch,
    molecule::command_chrome::CommandChromeToolbarEvent, text_surface::TextSurfaceEvent,
};

impl NoticeCase {
    pub fn effect(&self, batch: EventBatch) -> TestResult<KucOpaqueHostEffectBatch> {
        self.effect_at(batch, self.host.state().revision)
    }

    pub fn effect_at(
        &self,
        batch: EventBatch,
        edit_revision: u64,
    ) -> TestResult<KucOpaqueHostEffectBatch> {
        let mut owner = self.owner.try_borrow_mut()?;
        let projection = owner.allocate_workspace_projection()?;
        let scope = WorkspaceEffectScope::new(
            &self.owner,
            owner.binding_stamp()?,
            projection,
            self.log.clone(),
        );
        Ok(scope.effect(edit_revision, batch))
    }

    pub fn dispatch(&self, batch: EventBatch) -> TestResult {
        consume(self.effect(batch)?)?;
        assert!(matches!(
            self.log.take(),
            Some(WorkspaceEffectOutcome::Applied)
        ));
        assert!(self.log.take().is_none());
        Ok(())
    }
}

pub(super) fn consume(effect: KucOpaqueHostEffectBatch) -> TestResult {
    effect
        .consume_once()
        .map_err(|error| format!("{error:?}"))?;
    Ok(())
}

pub(super) fn command(id: &str) -> EventBatch {
    EventBatch {
        text: Vec::new(),
        toolbar: vec![CommandChromeToolbarEvent::CommandActivated {
            action_id: id.into(),
        }],
        search: Vec::new(),
    }
}

pub(super) fn selection() -> EventBatch {
    EventBatch {
        text: vec![TextSurfaceEvent::SelectionChanged {
            selection_start: 1,
            selection_end: 2,
        }],
        toolbar: Vec::new(),
        search: Vec::new(),
    }
}

pub(super) fn edit(text: &str) -> EventBatch {
    let mut batch = selection();
    batch.text.insert(
        0,
        TextSurfaceEvent::TextArea(TextAreaEvent::Change(text.into())),
    );
    batch
}
