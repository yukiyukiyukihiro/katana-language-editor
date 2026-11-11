use super::{InputFailure, MISSING, PROBE, capture};
use std::sync::Arc;

pub(super) fn observe_passes(context: &egui::Context, discard: bool) -> Result<(), InputFailure> {
    if discard {
        let passes = std::num::NonZeroUsize::new(2)
            .ok_or(InputFailure::Observation("invalid pass limit"))?;
        context.options_mut(|options| options.max_passes = passes);
    }
    context.on_begin_pass(
        "two-stage observation",
        Arc::new(move |ui| {
            observe();
            if discard && ui.ctx().current_pass_index() == 0 {
                ui.ctx().request_discard("two-stage regression");
            }
        }),
    );
    context.on_end_pass("two-stage observation end", Arc::new(|_| observe()));
    Ok(())
}

fn observe() {
    /* WHY: 描画 callback の失敗を握りつぶさず、Context 終了後にまとめて回収する。 */
    PROBE.with(|slot| {
        if let Some(probe) = slot.borrow_mut().as_mut() {
            probe.results.push(capture(&probe.owner, &probe.root));
        } else {
            MISSING.with(|missing| {
                missing
                    .borrow_mut()
                    .push("observation without probe".into())
            });
        }
    });
}
