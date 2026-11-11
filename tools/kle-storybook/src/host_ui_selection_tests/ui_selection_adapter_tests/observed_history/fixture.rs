use super::*;

pub(super) struct Fixture {
    pub(super) host: FunctionalEditorHost,
    pub(super) editor: Box<EguiTextCommandSurfaceEditor<LeaseProvider>>,
    pub(super) context: egui::Context,
    pub(super) history: ObservedDocumentHistory,
    pub(super) binding: HistoryBinding,
    pub(super) initial: DocumentSnapshot,
    pub(super) initial_ui: KucUiSelectionSnapshot,
}

impl Fixture {
    pub(super) fn new() -> TestResult<Self> {
        let (host, editor, context) = capture::fixture()?;
        /* WHY: 大きいrootをfixture間で値渡しせず、通常のtest stack枠で検証する。 */
        let mut editor = Box::new(editor);
        let (initial, initial_ui) = initial_observation(&host, &mut editor, &context)?;
        let binding = binding()?;
        let mut history = ObservedDocumentHistory::from_direct(
            DirectDocumentHistory::new(),
            &initial,
            binding,
            initial_ui.clone(),
        )?;
        history.observe_before(START, &initial, binding, initial_ui.clone())?;
        Ok(Self {
            host,
            editor,
            context,
            history,
            binding,
            initial,
            initial_ui,
        })
    }

    pub(super) fn step(
        &mut self,
        time: f64,
        events: Vec<egui::Event>,
    ) -> TestResult<capture::Pass> {
        let mut passes = capture::observe(
            &self.context,
            &mut self.editor,
            &self.host,
            capture::input(time, events),
            false,
        )?;
        assert_eq!(
            passes.len(),
            1,
            "component scenario requires a committed single pass"
        );
        let pass = passes.pop().ok_or("input pass missing")?;
        self.feed(time, &pass)?;
        Ok(pass)
    }

    pub(super) fn feed(&mut self, time: f64, pass: &capture::Pass) -> TestResult {
        let before = pass.before.snapshot().cloned().ok_or("before UI missing")?;
        let after = pass
            .after
            .snapshot()
            .cloned()
            .ok_or("committed after UI missing")?;
        self.history
            .observe_before(time, &pass.before_document, self.binding, before)?;
        let transaction = EditTransaction::new(
            &pass.before_document,
            pass.after_document.text(),
            pass.after_document.selection(),
        )?;
        let applied = self
            .history
            .apply(&pass.before_document, self.binding, transaction)?;
        assert_eq!(
            applied, pass.after_document,
            "actual input revision chain differs"
        );
        self.history.observe_after(
            time,
            &pass.input_document,
            &pass.after_document,
            self.binding,
            after,
        )?;
        Ok(())
    }
}

fn initial_observation(
    host: &FunctionalEditorHost,
    editor: &mut EguiTextCommandSurfaceEditor<LeaseProvider>,
    context: &egui::Context,
) -> TestResult<(DocumentSnapshot, KucUiSelectionSnapshot)> {
    let mut passes = capture::observe(
        context,
        editor,
        host,
        capture::input(START, Vec::new()),
        false,
    )?;
    assert_eq!(
        passes.len(),
        1,
        "initial observation needs a committed pass"
    );
    let pass = passes.pop().ok_or("initial input pass missing")?;
    let ui = pass
        .after
        .snapshot()
        .cloned()
        .ok_or("focused initial UI missing")?;
    assert_eq!(pass.input_document.text(), pass.after_document.text());
    assert_eq!(
        pass.input_document.selection(),
        pass.after_document.selection()
    );
    Ok((pass.after_document, ui))
}
