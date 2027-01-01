use super::{
    ActiveDiagnostics, ConsumerState, DELIVERED_TAIL_LIMIT, DeliveryFailure, DeliveryPhase,
    DiagnosticSample, Disposition, WorkspaceDiagnosticConsumer,
};
use std::{io::Write, sync::Arc};

impl WorkspaceDiagnosticConsumer {
    pub(super) fn deliver(&mut self) -> Option<DeliveryFailure> {
        let ConsumerState::Active(active) = &mut self.state else {
            return None;
        };
        loop {
            let boundary = &active.pending;
            let sample = Arc::clone(boundary.samples.get(boundary.acked_prefix)?);
            if let Err(error) = write_sample(self.writer.as_mut(), &sample) {
                return Some(error);
            }
            active.pending.acked_prefix += 1;
            retain_delivery(active, sample);
        }
    }
}

fn write_sample(
    writer: &mut dyn Write,
    sample: &Arc<DiagnosticSample>,
) -> Result<(), DeliveryFailure> {
    let bytes = format!("{sample:?}\n");
    writer
        .write_all(bytes.as_bytes())
        .map_err(|source| DeliveryFailure {
            sample: Arc::clone(sample),
            phase: DeliveryPhase::Write,
            source,
        })?;
    writer.flush().map_err(|source| DeliveryFailure {
        sample: Arc::clone(sample),
        phase: DeliveryPhase::Flush,
        source,
    })
}

fn retain_delivery(active: &mut ActiveDiagnostics, sample: Arc<DiagnosticSample>) {
    active.delivered_count = active.delivered_count.saturating_add(1);
    if sample.disposition == Disposition::KnownFailure {
        active.latest_operation_failure = Some(Arc::clone(&sample));
    }
    active.delivered_tail.push_back(sample);
    if active.delivered_tail.len() > DELIVERED_TAIL_LIMIT {
        active.delivered_tail.pop_front();
    }
}
