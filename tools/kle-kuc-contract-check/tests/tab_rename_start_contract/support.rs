use std::sync::{Arc, Mutex};

use katana_ui_core::atom::TextArea;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootFactory, TabStripCorrelation, TabStripGroupCapabilities,
    TabStripGroupDescriptor, TabStripGroupPopupPresentation, TabStripGroupTarget,
    TabStripInlineRenameStarted, TabStripProjection, TabStripProjectionLease, TabStripProposal,
    TabStripProposalOperation, TabStripProposalPort, TabStripProposalPortError,
    TabStripRenamePolicy, TabStripText, TextCommandSurfaceStyle,
};
use katana_ui_core::render_model::{UiStateId, UiTextSpan};
use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

pub(super) type StartTrace = Arc<Mutex<Vec<(TabStripGroupTarget, TabStripCorrelation)>>>;
pub(super) type RenameTrace = Arc<Mutex<Vec<(TabStripGroupTarget, String)>>>;

#[derive(Clone)]
pub(super) struct RecordingPort {
    pub(super) starts: StartTrace,
    pub(super) renames: RenameTrace,
}

impl TabStripProposalPort for RecordingPort {
    fn inline_rename_started(
        &mut self,
        receipt: TabStripInlineRenameStarted,
    ) -> Result<(), TabStripProposalPortError> {
        self.starts
            .lock()
            .map_err(|_| TabStripProposalPortError::Rejected)?
            .push((receipt.group(), receipt.correlation()));
        Ok(())
    }

    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        if let TabStripProposalOperation::RenameGroup { group, name } = proposal.into_operation() {
            self.renames
                .lock()
                .map_err(|_| TabStripProposalPortError::Rejected)?
                .push((group, name.as_str().to_owned()));
        }
        Ok(())
    }
}

const VIEWPORT: egui::Vec2 = egui::Vec2::new(1280.0, 720.0);
const GROUP_ID: &[u8] = b"g";
const CORRELATION: &[u8] = b"tab-rename-start-diagnostic";

pub(super) fn root(port: RecordingPort) -> Result<EguiTextCommandSurfaceHostRoot, String> {
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, port)?)
        .map_err(|error| format!("retain diagnostic root: {error:?}"))
}

pub(super) fn lease(
    revision: u64,
    port: RecordingPort,
) -> Result<EguiTextCommandSurfaceHostProjectionLease, String> {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("tab-rename-start-diagnostic").value("editor"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, VIEWPORT.x as u32, VIEWPORT.y as u32),
    ));
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: Some(UiStateId::new("tab-rename-start-diagnostic-editor")),
        text: TextSurfacePresentation::from_props(surface.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"tab-rename-start-diagnostic-host",
        presentation,
        TextCommandSurfaceStyle::standard().map_err(|error| format!("style: {error:?}"))?,
    )
    .map_err(|error| format!("presentation token: {error:?}"))?;
    Ok(
        EguiTextCommandSurfaceHostProjectionLease::new(token, |_| Ok(None)).with_tab_strip(
            TabStripProjectionLease::new(projection(revision)).with_proposal_port(port),
        ),
    )
}

fn projection(revision: u64) -> TabStripProjection {
    TabStripProjection::new(
        revision,
        TabStripCorrelation::from_opaque_bytes(CORRELATION),
    )
    .group(
        TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(GROUP_ID),
            TabStripText::new("Group"),
        )
        .capabilities(TabStripGroupCapabilities::new().renamable(true))
        .popup(
            TabStripGroupPopupPresentation::new()
                .rename_placeholder(TabStripText::new("Group name"))
                .request_inline_rename(true)
                .rename_policy(TabStripRenamePolicy::OnChange),
        ),
    )
}

pub(super) fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> Result<egui::FullOutput, String> {
    let mut shown = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
            events,
            ..egui::RawInput::default()
        },
        |ui| shown = Some(root.show(ui)),
    );
    output.textures_delta.clear();
    shown
        .ok_or_else(|| "diagnostic frame did not invoke the root".to_owned())?
        .map_err(|error| format!("diagnostic root frame: {error:?}"))?;
    Ok(output)
}

pub(super) fn editor_value(output: &egui::FullOutput) -> Option<String> {
    let update = output.platform_output.accesskit_update.as_ref()?;
    let (_, node) = update.nodes.iter().find(|(id, node)| {
        *id == update.focus
            && node.role() == egui::accesskit::Role::TextInput
            && node.label() == Some("Group name")
            && !node.is_disabled()
    })?;
    node.value().map(str::to_owned)
}
