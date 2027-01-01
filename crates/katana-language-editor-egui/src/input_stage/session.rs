use super::{
    Association, BoundStageInput, Editor, FirstPass, InputStageKey, InputStageProvider, StageError,
    StageProjection, StageUnforwardedInput,
};
use katana_ui_core::egui::text_command_surface::{
    KucRootEventBatchForwarder, KucUiSelectionObservation,
};
use std::{marker::PhantomData, rc::Rc};

enum Phase {
    Idle,
    Issued(Rc<Association>),
    Synced(Rc<Association>),
}

impl FirstPass {
    fn matches(&self, context: &egui::Context, raw_time: Option<u64>) -> bool {
        context == &self.context
            && context.viewport_id() == self.viewport
            && context.cumulative_frame_nr() == self.frame
            && raw_time == self.raw_time
    }
}

impl Association {
    fn observe<P: InputStageProvider>(
        &self,
        editor: &Editor<P>,
        context: &egui::Context,
    ) -> Result<(f64, Option<KucUiSelectionObservation>), StageError> {
        let (time, raw_time) =
            context.input(|input| (input.time, input.raw.time.map(f64::to_bits)));
        /* WHY: 時刻未指定のときeguiは再描画でも推定時刻を進める。履歴の起点は最初のpassに固定する。 */
        if let Some(first) = self.origin.get() {
            if !first.matches(context, raw_time) {
                return Err(StageError::Mismatch);
            }
            return Ok((first.time, Some(first.before.clone())));
        }
        self.origin
            .set(FirstPass {
                context: context.clone(),
                viewport: context.viewport_id(),
                frame: context.cumulative_frame_nr(),
                time,
                raw_time,
                before: editor.ui_selection_before_input(),
            })
            .map_err(|_| StageError::Phase)?;
        Ok((time, None))
    }
}

pub struct BoundInputSession<P> {
    editor: Editor<P>,
    phase: Phase,
}
impl<P: InputStageProvider> BoundInputSession<P> {
    pub fn retained(editor: Editor<P>) -> Self {
        Self {
            editor,
            phase: Phase::Idle,
        }
    }

    pub fn begin_session(&mut self) -> Result<InputStageKey<P>, StageError> {
        if !matches!(self.phase, Phase::Idle) {
            return Err(StageError::Phase);
        }
        let id = Rc::new(Association::default());
        self.phase = Phase::Issued(Rc::clone(&id));
        Ok(InputStageKey {
            id,
            provider: self.editor.projection_provider().clone(),
        })
    }

    pub fn synchronize_stage(&mut self, projection: StageProjection<P>) -> Result<(), StageError> {
        let Phase::Issued(id) = &self.phase else {
            return Err(StageError::Phase);
        };
        if !Rc::ptr_eq(id, &projection.id) {
            return Err(StageError::Mismatch);
        }
        self.cancel();
        let (dialog, lease) = projection.parts;
        if let Some(dialog) = dialog {
            self.editor
                .synchronize_selection_dialog(dialog)
                .map_err(StageError::Dialog)?;
        }
        self.editor
            .binding
            .retained_root()
            .synchronize_projection(lease)
            .map_err(StageError::Root)?;
        self.phase = Phase::Synced(projection.id);
        Ok(())
    }

    pub fn show_current_unforwarded(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<StageUnforwardedInput<P>, StageError> {
        let Phase::Synced(id) = &self.phase else {
            return Err(StageError::Phase);
        };
        let (time, first_before) = id.observe(&self.editor, ui.ctx())?;
        let raw = self
            .editor
            .binding
            .retained_root()
            .show_current_unforwarded(ui)
            .map_err(StageError::Root)?;
        Ok(StageUnforwardedInput {
            id: Rc::clone(id),
            raw,
            time,
            first_before,
            tag: PhantomData,
        })
    }

    pub fn bind<'r, 'd, F: KucRootEventBatchForwarder>(
        &'r mut self,
        pending: StageUnforwardedInput<P>,
        dispatch: &'d mut F,
    ) -> Result<BoundStageInput<'r, 'd, P, F>, StageError> {
        let Phase::Synced(id) = &self.phase else {
            return Err(StageError::Phase);
        };
        if !Rc::ptr_eq(id, &pending.id) {
            return Err(StageError::Mismatch);
        }
        self.cancel();
        Ok(BoundStageInput {
            editor: &mut self.editor,
            pending,
            dispatch,
        })
    }

    pub fn cancel(&mut self) {
        self.phase = Phase::Idle;
    }

    pub fn ui_selection_before_input(&self) -> KucUiSelectionObservation {
        self.editor.ui_selection_before_input()
    }
}
