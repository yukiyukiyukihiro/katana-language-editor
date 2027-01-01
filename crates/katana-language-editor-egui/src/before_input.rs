use std::convert::Infallible;

use crate::KucRootBindingReceipt;
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame;

/// 入力前観測を伴うframeと、一回使用したbindingのreceiptを返す結果型です。
pub type BeforeInputResult<FrameError, ObserverError> = Result<
    (EguiTextCommandSurfaceHostRootFrame, KucRootBindingReceipt),
    BeforeInputError<FrameError, ObserverError>,
>;

/// provider同期と入力前観測を区別するbinding層の結果型です。
pub type HostProjectionBeforeInputResult<ProviderError, ForwarderError, ObserverError> =
    BeforeInputResult<
        crate::HostProjectionBindingError<ProviderError, ForwarderError>,
        ObserverError,
    >;

/// editor公開入口で、frame処理と入力前観測の失敗を保持する結果型です。
pub type EditorBeforeInputResult<ProviderError, ForwarderError, ObserverError> = BeforeInputResult<
    crate::EguiTextCommandSurfaceEditorError<ProviderError, ForwarderError>,
    ObserverError,
>;

/// artifact出力を伴うclosed frameと両receiptを返す結果型です。
#[cfg(feature = "storybook-artifacts")]
pub type ArtifactBeforeInputResult<FrameError, ObserverError> = Result<
    (
        EguiTextCommandSurfaceHostRootFrame,
        katana_ui_core::egui::OpaqueRootArtifactReceipt,
        KucRootBindingReceipt,
    ),
    BeforeInputError<FrameError, ObserverError>,
>;

#[cfg(feature = "storybook-artifacts")]
pub type HostProjectionArtifactBeforeInputResult<ProviderError, ForwarderError, ObserverError> =
    ArtifactBeforeInputResult<
        crate::HostProjectionBindingError<ProviderError, ForwarderError>,
        ObserverError,
    >;

#[cfg(feature = "storybook-artifacts")]
pub type EditorArtifactBeforeInputResult<ProviderError, ForwarderError, ObserverError> =
    ArtifactBeforeInputResult<
        crate::EguiTextCommandSurfaceEditorError<ProviderError, ForwarderError>,
        ObserverError,
    >;

#[derive(Debug)]
pub enum BeforeInputError<FrameError, ObserverError> {
    Frame(FrameError),
    Observer(ObserverError),
}

impl<FrameError, ObserverError> BeforeInputError<FrameError, ObserverError> {
    pub(crate) fn map_frame<OtherFrameError>(
        self,
        map: impl FnOnce(FrameError) -> OtherFrameError,
    ) -> BeforeInputError<OtherFrameError, ObserverError> {
        match self {
            Self::Frame(error) => BeforeInputError::Frame(map(error)),
            Self::Observer(error) => BeforeInputError::Observer(error),
        }
    }
}

impl<FrameError> BeforeInputError<FrameError, Infallible> {
    pub(crate) fn into_frame(self) -> FrameError {
        match self {
            Self::Frame(error) => error,
            Self::Observer(never) => match never {},
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_alias_has_exact_frame_and_error_types() {
        type DirectResult = Result<
            (EguiTextCommandSurfaceHostRootFrame, KucRootBindingReceipt),
            BeforeInputError<u8, u16>,
        >;
        let original: DirectResult = Err(BeforeInputError::Observer(42));
        let aliased: BeforeInputResult<u8, u16> = original;
        let direct: DirectResult = aliased;
        assert!(matches!(direct, Err(BeforeInputError::Observer(42))));
    }

    #[cfg(feature = "storybook-artifacts")]
    #[test]
    fn artifact_alias_preserves_closed_frame_receipts_and_observer_error() {
        type DirectResult = Result<
            (
                EguiTextCommandSurfaceHostRootFrame,
                katana_ui_core::egui::OpaqueRootArtifactReceipt,
                KucRootBindingReceipt,
            ),
            BeforeInputError<u8, u16>,
        >;
        let original: DirectResult = Err(BeforeInputError::Observer(42));
        let aliased: ArtifactBeforeInputResult<u8, u16> = original;
        let direct: DirectResult = aliased;
        assert!(matches!(direct, Err(BeforeInputError::Observer(42))));
    }

    #[test]
    fn maps_only_frame_error() {
        let error = BeforeInputError::<_, &str>::Frame("frame");
        assert!(
            matches!(error.map_frame(str::len), BeforeInputError::Frame(length) if length == "frame".len())
        );
    }

    #[test]
    fn observer_error_keeps_its_type_and_does_not_call_frame_mapper() {
        let mut called = false;
        let error = BeforeInputError::<&str, _>::Observer("observer");
        let mapped = error.map_frame(|_| {
            called = true;
            "frame"
        });
        assert!(!called);
        assert!(matches!(mapped, BeforeInputError::Observer("observer")));
    }

    #[test]
    fn infallible_observer_wrapper_recovers_original_frame_error() {
        let error = BeforeInputError::<_, Infallible>::Frame("original");
        assert_eq!(error.into_frame(), "original");
    }
}
