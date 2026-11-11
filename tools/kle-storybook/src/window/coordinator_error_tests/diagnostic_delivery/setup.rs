#![cfg(test)]

use crate::diagnostic_pointer::header_center;
use crate::functional_run::FunctionalRunState;
use crate::window::StorybookWindowApp;
use std::error::Error;

pub(super) fn first_group(
    app: &mut StorybookWindowApp,
    source: &std::path::Path,
) -> Result<String, Box<dyn Error>> {
    let workspace = app.host.workspace.as_ref().ok_or("workspace")?;
    let first = workspace.owner.try_borrow_mut()?.create_group_and_open(
        "first".into(),
        "#445566".into(),
        vec![source.to_owned()],
    )?;
    first.binding_epoch?;
    first.outcome.dispatch.save_before_open?;
    Ok(first.outcome.group_id)
}

pub(super) fn prime(
    app: &mut StorybookWindowApp,
    context: &egui::Context,
) -> Result<egui::Pos2, Box<dyn Error>> {
    let initial = context.run_ui(FunctionalRunState::input(), |ui| {
        app.advance_native(ui.ctx());
        app.render_interactive(ui);
    });
    let update = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing accessibility update")?;
    let target = header_center(update)?;
    initial.drop_without_applying_deltas();
    let _hidden = context.run_logic(&FunctionalRunState::input(), |ctx| app.advance_native(ctx));
    assert!(
        app.lifecycle_error
            .lock()
            .map_err(|_| "lifecycle error slot")?
            .is_none()
    );
    Ok(target)
}
