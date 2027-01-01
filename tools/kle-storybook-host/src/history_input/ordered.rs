use crate::{
    FunctionalEditorHost, HistoryBinding, HostError, host_history::HistoryOwner,
    projection::LeaseFactory,
};
use katana_language_editor_egui::StageOrigin;
use katana_ui_core::{
    egui::text_command_surface::{
        EguiTextCommandSurfaceHostProjectionLease as Lease, KucOrderedHistoryPort,
        KucOrderedHistoryPortError as PortError, KucOrderedHistoryRequest as Request,
        KucOrderedHistoryResponse as Response, KucUiSelectionSnapshot as Snapshot,
    },
    text_surface::TextSurfaceEvent,
};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

mod plan;
pub(crate) use plan::OrderedPlan;

pub(crate) struct OrderedStage {
    origin: Option<StageOrigin>,
    pending: RefCell<Option<Result<OrderedPlan, HostError>>>,
}

struct Port {
    stage: Weak<OrderedStage>,
    host: FunctionalEditorHost,
    binding: HistoryBinding,
    projection: u64,
}

impl OrderedStage {
    pub(crate) fn new(origin: Option<StageOrigin>) -> Rc<Self> {
        Rc::new(Self {
            origin,
            pending: RefCell::new(None),
        })
    }

    pub(crate) fn attach(
        self: &Rc<Self>,
        lease: Lease,
        host: &FunctionalEditorHost,
        binding: HistoryBinding,
        projection: u64,
    ) -> Result<Lease, HostError> {
        if self.origin.is_none() {
            return Ok(lease);
        }
        let source = host.shared();
        let state = source
            .try_borrow()
            .map_err(|_| HostError::StateBorrowConflict)?;
        if state.snapshot.is_read_only() || !matches!(state.history, HistoryOwner::Observed(_)) {
            return Ok(lease);
        }
        Ok(lease.with_ordered_history_port(Box::new(Port {
            stage: Rc::downgrade(self),
            host: host.clone(),
            binding,
            projection,
        })))
    }

    fn start(&self, request: Request) -> Result<(f64, Snapshot), HostError> {
        let (origin_frame, time, before) = self
            .origin
            .as_ref()
            .and_then(StageOrigin::first_pass)
            .ok_or(HostError::InvalidHistoryObservation)?;
        if request.delivery().frame() != origin_frame {
            return Err(HostError::InvalidHistoryObservation);
        }
        let snapshot = before
            .snapshot()
            .ok_or(HostError::InvalidHistoryObservation)?;
        Ok((time, snapshot.clone()))
    }

    pub(crate) fn take(&self) -> Result<Option<OrderedPlan>, HostError> {
        self.pending
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?
            .take()
            .transpose()
    }
}

impl Port {
    fn resolve_step(
        &self,
        stage: &OrderedStage,
        request: Request,
        events: &[TextSurfaceEvent],
        selection: Option<&Snapshot>,
    ) -> Result<(OrderedPlan, Response), HostError> {
        let source = self.host.shared();
        let state = source
            .try_borrow()
            .map_err(|_| HostError::StateBorrowConflict)?;
        if state.latest_projection_revision != self.projection {
            return Err(HostError::StaleProjection);
        }
        let mut plan = match stage.take()? {
            Some(plan) => plan,
            None => {
                let (time, before) = stage.start(request)?;
                OrderedPlan::begin(&state, time, self.binding, before)?
            }
        };
        let snapshot = selection.ok_or(HostError::InvalidHistoryObservation)?;
        let target = plan.advance(request, events, snapshot)?;
        let presentation = LeaseFactory::new(&self.host).history_text(plan.preview())?;
        Ok((plan, Response::new(presentation, target.restore_request())))
    }
}

impl KucOrderedHistoryPort for Port {
    fn resolve(&mut self, _: Request) -> Result<Option<Response>, PortError> {
        Err(PortError::StaleRequest)
    }

    fn resolve_at_boundary(
        &mut self,
        request: Request,
        events: &[TextSurfaceEvent],
        selection: Option<&Snapshot>,
    ) -> Result<Option<Response>, PortError> {
        let stage = self.stage.upgrade().ok_or(PortError::StaleRequest)?;
        let result = self.resolve_step(&stage, request, events, selection);
        let mut pending = stage
            .pending
            .try_borrow_mut()
            .map_err(|_| PortError::StaleRequest)?;
        match result {
            Ok((plan, response)) => {
                *pending = Some(Ok(plan));
                Ok(Some(response))
            }
            Err(error) => {
                *pending = Some(Err(error));
                Err(PortError::StaleRequest)
            }
        }
    }
}
