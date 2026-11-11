use super::{InputFailure, frame::ObservedFrame};
use crate::{functional_run::FunctionalRunState, host_types::StorybookHost};
use egui::accesskit::{Action, ActionRequest, NodeId, Role, TreeId, TreeUpdate};

fn target(update: &TreeUpdate, label: &'static str) -> Result<NodeId, InputFailure> {
    let targets: Vec<_> = update
        .nodes
        .iter()
        .filter(|(_, node)| {
            matches!(node.role(), Role::TextInput | Role::MultilineTextInput)
                && node.label() == Some(label)
                && node.supports_action(Action::Focus)
                && !node.is_disabled()
                && !node.is_hidden()
        })
        .map(|(id, _)| *id)
        .collect();
    match targets.as_slice() {
        [target] if update.tree_id == TreeId::ROOT => Ok(*target),
        _ => Err(InputFailure::AccessKitTarget {
            label,
            matches: targets.len(),
        }),
    }
}

fn expect_focus(
    frame: ObservedFrame<()>,
    id: NodeId,
    label: &'static str,
) -> Result<(), InputFailure> {
    let update = frame
        .accesskit
        .ok_or(InputFailure::Observation("missing AccessKit update"))?;
    if update.tree_id != TreeId::ROOT || update.focus != id {
        return Err(InputFailure::AccessKitFocus { label });
    }
    Ok(())
}

fn root_update(frame: ObservedFrame<()>) -> Result<TreeUpdate, InputFailure> {
    let update = frame
        .accesskit
        .ok_or(InputFailure::Observation("missing AccessKit update"))?;
    if update.tree_id != TreeId::ROOT {
        return Err(InputFailure::Observation("Tab probe left AccessKit root"));
    }
    Ok(update)
}

fn record_tab_focus(observed: &mut Vec<NodeId>, focus: NodeId) -> Result<(), InputFailure> {
    let repeated = observed.contains(&focus);
    observed.push(focus);
    if repeated {
        return Err(InputFailure::TabFocusCycle {
            label: "Replace with",
            observed: observed.clone(),
        });
    }
    Ok(())
}

impl StorybookHost {
    pub(crate) fn input_focus_accesskit(
        &mut self,
        label: &'static str,
    ) -> Result<(), InputFailure> {
        let frame = self.input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
        let update = frame
            .accesskit
            .ok_or(InputFailure::Observation("missing AccessKit update"))?;
        let id = target(&update, label)?;
        let mut input = FunctionalRunState::input();
        input
            .events
            .push(egui::Event::AccessKitActionRequest(ActionRequest {
                action: Action::Focus,
                target_node: id,
                target_tree: TreeId::ROOT,
                data: None,
            }));
        expect_focus(self.input_observed_frame(input, |_| Ok(()))?, id, label)
    }

    pub(crate) fn input_replacement_tab(&mut self) -> Result<(), InputFailure> {
        self.input_click(
            "kle.search:query",
            katana_ui_core::egui::text_command_surface::KucInteractionActionClass::TextInput,
        )?;
        let frame = self.input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
        let update = root_update(frame)?;
        if update.focus != target(&update, "Find")? {
            return Err(InputFailure::AccessKitFocus { label: "Find" });
        }
        let replacement = target(&update, "Replace with")?;
        let mut observed = vec![update.focus];
        loop {
            let mut input = FunctionalRunState::input();
            input.events = FunctionalRunState::tab();
            let update = root_update(self.input_observed_frame(input, |_| Ok(()))?)?;
            if update.focus == replacement {
                return Ok(());
            }
            /* WHY: 固定の順序や回数を仮定せず、実際のfocus再出現を不達として残す。 */
            record_tab_focus(&mut observed, update.focus)?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{InputFailure, NodeId, record_tab_focus};

    #[test]
    fn tab_trace_does_not_impose_a_one_tab_order() -> Result<(), InputFailure> {
        let mut observed = vec![NodeId(11)];
        record_tab_focus(&mut observed, NodeId(23))?;
        record_tab_focus(&mut observed, NodeId(37))?;
        assert_eq!(observed, vec![NodeId(11), NodeId(23), NodeId(37)]);
        Ok(())
    }

    #[test]
    fn tab_trace_self_cycle_is_typed_failure_not_success() {
        let mut observed = vec![NodeId(11)];
        assert!(matches!(
            record_tab_focus(&mut observed, NodeId(11)),
            Err(InputFailure::TabFocusCycle { label: "Replace with", observed })
                if observed == vec![NodeId(11), NodeId(11)]
        ));
    }

    #[test]
    fn tab_trace_cycle_can_close_at_an_intermediate_focus() -> Result<(), InputFailure> {
        let mut observed = vec![NodeId(11)];
        record_tab_focus(&mut observed, NodeId(23))?;
        record_tab_focus(&mut observed, NodeId(37))?;
        assert!(matches!(
            record_tab_focus(&mut observed, NodeId(23)),
            Err(InputFailure::TabFocusCycle { label: "Replace with", observed })
                if observed == vec![NodeId(11), NodeId(23), NodeId(37), NodeId(23)]
        ));
        Ok(())
    }
}
