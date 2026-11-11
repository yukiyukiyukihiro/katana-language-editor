use super::super::fault::assert_no_further_work;
use super::super::requests::select_all_input;
use super::super::shared_file_writer::SharedFileWriter;
use super::{AppCase, FailureResultExt, FrameEvidence, INITIAL, StorybookRootError, TestResult};
use std::{cell::RefCell, fs::File, rc::Rc};

pub(super) struct IoCase {
    pub(super) case: AppCase,
    file: Rc<RefCell<File>>,
}

impl IoCase {
    pub(super) fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        std::fs::write(directory.path().join("document.md"), INITIAL)?;
        let workspace = crate::host_types_runtime::WorkspaceLifecycle::demo(directory.path())?;
        let writer = File::create(directory.path().join("diagnostics.log"))?;
        let probe = writer.try_clone()?;
        let file = Rc::new(RefCell::new(writer));
        let adapter = SharedFileWriter(Rc::clone(&file));
        let case = AppCase::with_diagnostic_writer(directory, workspace, Box::new(adapter), probe)?;
        assert!(case.host.diagnostics.delivered_count() > 0);
        assert!(!std::fs::read(case.sink())?.is_empty());
        let mut fixture = Self { case, file };
        fixture.prepare()?;
        Ok(fixture)
    }

    fn prepare(&mut self) -> TestResult {
        super::focus::prepare(&mut self.case)?;
        let state = self.case.active_state()?;
        assert_eq!(state.text, INITIAL);
        assert_eq!(state.selection.anchor, state.selection.focus);
        assert!(!state.dirty);
        assert_eq!(state.undo_len, 0);
        assert_eq!(state.redo_len, 0);
        assert_eq!(std::fs::read_to_string(self.case.document())?, INITIAL);
        assert!(self.case.host.diagnostics.ensure_active().is_ok());
        assert_eq!(self.case.host.diagnostics.pending_len(), 0);
        Ok(())
    }

    pub(super) fn fail_selection(&mut self) -> TestResult<(StorybookRootError, u64)> {
        let context = self.case.context.clone();
        let mut result = None;
        let output = context.run_ui(select_all_input(), |ui| {
            if result.is_none() {
                result = Some(self.poll_swap_and_show(ui));
            }
        });
        let _evidence = FrameEvidence::take(output)?;
        result.ok_or("readonly selection show not reached")?
    }

    fn poll_swap_and_show(&mut self, ui: &mut egui::Ui) -> TestResult<(StorybookRootError, u64)> {
        let claimed = self.workspace()?.reports.claimed_count;
        self.case.host.begin_workspace_update(ui.ctx())?;
        assert_eq!(self.workspace()?.reports.claimed_count, claimed + 1);
        assert!(self.workspace()?.effects.drain().is_empty());
        let readonly = File::open(self.case.sink())?;
        self.case.sink_probe = readonly.try_clone()?;
        *self.file.try_borrow_mut()? = readonly;
        let frame = ui.ctx().cumulative_frame_nr();
        let error = self
            .case
            .host
            .show_interactive(ui)
            .require_failure("real readonly diagnostic write must fail")?;
        Ok((error, frame))
    }

    pub(super) fn assert_terminal_and_drop(mut self, error: &StorybookRootError) -> TestResult {
        let owner = Rc::downgrade(&self.workspace()?.owner);
        let file = Rc::downgrade(&self.file);
        let state = self.case.active_state()?;
        /* WHY: 再配送をbytes不変だけで見逃さないよう、終端後のwriter借用も実際に封じる。 */
        let borrowed = self.file.try_borrow_mut()?;
        assert_no_further_work(&mut self.case, error)?;
        drop(borrowed);
        assert_eq!(self.case.active_state()?, state);
        drop(self);
        assert!(owner.upgrade().is_none());
        assert!(file.upgrade().is_none());
        Ok(())
    }

    fn workspace(&self) -> TestResult<&crate::host_types_runtime::WorkspaceLifecycle> {
        Ok(self.case.host.workspace.as_ref().ok_or("workspace")?)
    }
}
