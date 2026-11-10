use super::*;

pub(super) struct RootCase {
    pub(super) case: NoticeCase,
    provider: WorkspaceLeaseProvider,
    root: EguiTextCommandSurfaceHostRoot,
    bytes: Vec<u8>,
}

impl RootCase {
    pub(super) fn new(read_only: bool) -> TestResult<Self> {
        let case = NoticeCase::new(read_only)?;
        let bytes = std::fs::read(case.directory.path().join("a.md"))?;
        let mut provider = WorkspaceLeaseProvider::new(case.owner.clone());
        let lease = provider
            .retain_lease()
            .map_err(|error| format!("{error:?}"))?;
        let root =
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootFactory::new()
                .retain_with_lease(lease)
                .map_err(|error| format!("{error:?}"))?;
        Ok(Self {
            case,
            provider,
            root,
            bytes,
        })
    }

    pub(super) fn host(&self) -> TestResult<FunctionalEditorHost> {
        self.case
            .owner
            .try_borrow()?
            .coordinator
            .active_host()
            .cloned()
            .ok_or("no active host".into())
    }

    pub(super) fn pending(&self) -> TestResult<TextSurfaceScrollRequest> {
        self.host()?
            .shared()
            .borrow()
            .search_navigation
            .pending()
            .ok_or("no pending".into())
    }

    pub(super) fn sync(&mut self) -> TestResult {
        let lease = self
            .provider
            .synchronize_lease()
            .map_err(|error| format!("{error:?}"))?;
        self.root
            .synchronize_with_lease(lease)
            .map_err(|error| format!("{error:?}"))?;
        Ok(())
    }

    pub(super) fn effect(&self, batch: EventBatch) -> TestResult<KucOpaqueHostEffectBatch> {
        let owner = self.case.owner.try_borrow()?;
        let scope = WorkspaceEffectScope::new(
            &self.case.owner,
            owner.binding_stamp()?,
            owner.projection.revision,
            self.case.log.clone(),
        );
        let host = owner.coordinator.active_host().ok_or("no host")?;
        let delivery = host.shared().borrow().search_navigation.delivery_view();
        Ok(scope.effect_with_delivery(host.state().revision, batch, &delivery))
    }

    pub(super) fn send(&self, batch: EventBatch) -> TestResult {
        self.effect(batch)?
            .consume_once()
            .map_err(|error| format!("{error:?}"))?;
        Ok(())
    }

    pub(super) fn assert_file_unchanged(&self) -> TestResult {
        assert_eq!(
            std::fs::read(self.case.directory.path().join("a.md"))?,
            self.bytes
        );
        Ok(())
    }

    pub(super) fn ack(token: TextSurfaceScrollRequestToken) -> TextSurfaceEvent {
        TextSurfaceEvent::ScrollRequestAcknowledged(TextSurfaceScrollRequestAcknowledgement {
            token,
            target_bounds: None,
            scroll_x: 0,
            scroll_y: 0,
        })
    }
}
