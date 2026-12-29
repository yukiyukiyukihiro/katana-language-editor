use super::EguiTextCommandSurfaceEditor as Editor;
use crate::{
    ForwardedObservedKucFrame, HostProjectionProvider, KucRootBindingError, UnforwardedKucFrame,
};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease as Lease, KucRootEventBatchForwarder,
    KucUiSelectionObservation, SelectionDialogProjectionError, SelectionDialogProjectionLease,
};
use std::{convert::Infallible, marker::PhantomData, rc::Rc};

#[path = "input_stage/forwarded.rs"]
mod forwarded;
#[path = "input_stage/session.rs"]
mod session;
pub use forwarded::{ForwardedInput, RestoredInputBefore, StageRestoreError};
pub use session::BoundInputSession;

pub type StageAttachments = (Option<SelectionDialogProjectionLease>, Lease);

pub trait InputStageProvider: HostProjectionProvider<Lease = Lease> + Clone {
    type Grant;
    fn open_grant(grant: Self::Grant) -> StageAttachments;
}

#[derive(Default)]
struct Association {
    origin: std::cell::OnceCell<FirstPass>,
}

struct FirstPass {
    context: egui::Context,
    viewport: egui::ViewportId,
    frame: u64,
    time: f64,
    raw_time: Option<u64>,
    before: KucUiSelectionObservation,
}

/// 同じ同期キーを持つ実ルートの描画開始時にだけ確定する、読み取り専用の入力起点。
pub struct StageOrigin(Rc<Association>);

impl StageOrigin {
    pub fn first_pass(&self) -> Option<(u64, f64, &KucUiSelectionObservation)> {
        self.0
            .origin
            .get()
            .map(|first| (first.frame, first.time, &first.before))
    }
}
type Tag<P> = PhantomData<fn(P) -> P>;

/// 同期前に実エディターが一度だけ発行するキー。
///
/// ```compile_fail
/// use katana_language_editor_egui::InputStageKey;
/// fn clone_key<P>(key: InputStageKey<P>) { let _ = key.clone(); }
/// ```
///
/// ```compile_fail
/// use katana_language_editor_egui::{InputStageKey, InputStageProvider};
/// fn twice<P: InputStageProvider>(key: InputStageKey<P>, a: P::Grant, b: P::Grant) {
///     let _ = key.seal(a);
///     let _ = key.seal(b);
/// }
/// ```
pub struct InputStageKey<P> {
    id: Rc<Association>,
    provider: P,
}
pub struct StageProjection<P> {
    id: Rc<Association>,
    parts: StageAttachments,
    tag: Tag<P>,
}
pub struct StageAuthority<P> {
    id: Rc<Association>,
    tag: Tag<P>,
}

impl<P: InputStageProvider> InputStageKey<P> {
    pub fn origin(&self) -> StageOrigin {
        StageOrigin(Rc::clone(&self.id))
    }

    pub fn provider(&self) -> &P {
        &self.provider
    }

    pub fn seal(self, grant: P::Grant) -> (StageProjection<P>, StageAuthority<P>) {
        let projection = StageProjection {
            id: Rc::clone(&self.id),
            parts: P::open_grant(grant),
            tag: PhantomData,
        };
        (
            projection,
            StageAuthority {
                id: self.id,
                tag: PhantomData,
            },
        )
    }
}

/// ステージ同期後の描画だけが発行できる未配送フレーム。
///
/// ```compile_fail
/// use katana_language_editor_egui::{StageUnforwardedInput, UnforwardedKucFrame};
/// fn rewrap<P>(raw: UnforwardedKucFrame) -> StageUnforwardedInput<P> { raw.into() }
/// ```
pub struct StageUnforwardedInput<P> {
    id: Rc<Association>,
    raw: UnforwardedKucFrame,
    time: f64,
    first_before: Option<KucUiSelectionObservation>,
    tag: Tag<P>,
}
pub struct BoundStageInput<'r, 'd, P, F> {
    editor: &'r mut Editor<P>,
    pending: StageUnforwardedInput<P>,
    dispatch: &'d mut F,
}

#[derive(Debug)]
pub enum StageError {
    Phase,
    Mismatch,
    Root(KucRootBindingError<Infallible>),
    Dialog(SelectionDialogProjectionError),
}

#[derive(Debug)]
pub enum StageForwardError<E> {
    Mismatch,
    Root(KucRootBindingError<E>),
}

impl<P: InputStageProvider> StageAuthority<P> {
    pub fn matches<F>(&self, input: &BoundStageInput<'_, '_, P, F>) -> bool {
        Rc::ptr_eq(&self.id, &input.pending.id)
    }

    pub fn forward<'r, F: KucRootEventBatchForwarder>(
        self,
        input: BoundStageInput<'r, '_, P, F>,
    ) -> Result<ForwardedInput<'r, P>, StageForwardError<F::Error>> {
        if !self.matches(&input) {
            return Err(StageForwardError::Mismatch);
        }
        let BoundStageInput {
            editor,
            pending,
            dispatch,
        } = input;
        let observed = editor
            .binding
            .retained_root()
            .forward_observed_unforwarded(pending.raw, dispatch)
            .map_err(StageForwardError::Root)?;
        Ok(ForwardedInput::new(
            editor,
            observed,
            pending.time,
            pending.first_before,
        ))
    }
}

impl<P> StageUnforwardedInput<P> {
    pub fn before_input_observation(&self) -> &KucUiSelectionObservation {
        self.raw.before_input_observation()
    }

    pub fn after_input_observation(&self) -> &KucUiSelectionObservation {
        self.raw.after_input_observation()
    }

    #[cfg(feature = "storybook-artifacts")]
    pub fn write_artifact(
        &self,
        dir: &std::path::Path,
        stage: &str,
    ) -> Result<
        katana_ui_core::egui::OpaqueRootArtifactReceipt,
        katana_ui_core::egui::OpaqueRootArtifactReceiptError,
    > {
        self.raw.write_artifact(dir, stage)
    }
}
