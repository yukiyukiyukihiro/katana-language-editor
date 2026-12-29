use super::*;
use katana_ui_core::{
    atom::TextAreaEvent,
    egui::text_command_surface::{
        KucOrderedHistoryPortError, KucOrderedHistoryResponse, KucUiSelectionSnapshot,
    },
    text_surface::TextSurfaceEvent,
};

struct Boundary {
    target: Option<KucOrderedHistoryResponse>,
    observed: Rc<RefCell<Vec<Observation>>>,
}

#[derive(Debug)]
struct Observation {
    request: KucOrderedHistoryRequest,
    text: Vec<String>,
    selection: Vec<(usize, usize)>,
    has_snapshot: bool,
}

impl KucOrderedHistoryPort for Boundary {
    fn resolve(
        &mut self,
        _: KucOrderedHistoryRequest,
    ) -> Result<Option<KucOrderedHistoryResponse>, KucOrderedHistoryPortError> {
        Err(KucOrderedHistoryPortError::StaleRequest)
    }

    fn resolve_at_boundary(
        &mut self,
        request: KucOrderedHistoryRequest,
        preceding: &[TextSurfaceEvent],
        snapshot: Option<&KucUiSelectionSnapshot>,
    ) -> Result<Option<KucOrderedHistoryResponse>, KucOrderedHistoryPortError> {
        let mut item = Observation {
            request,
            text: Vec::new(),
            selection: Vec::new(),
            has_snapshot: snapshot.is_some(),
        };
        for event in preceding {
            match event {
                TextSurfaceEvent::TextArea(TextAreaEvent::Change(value)) => {
                    item.text.push(value.clone());
                }
                TextSurfaceEvent::SelectionChanged {
                    selection_start,
                    selection_end,
                } => item.selection.push((*selection_start, *selection_end)),
                _ => {}
            }
        }
        self.observed.borrow_mut().push(item);
        self.target
            .take()
            .map(Some)
            .ok_or(KucOrderedHistoryPortError::ResponseReused)
    }
}

fn run(prefix: &str, operation: TextSurfaceHistoryOperation) -> Result<(), String> {
    let context = Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(projection_lease(1, None)?)
        .map_err(|error| format!("initial root: {error:?}"))?;
    frame(&context, &mut root, Vec::new())?;
    let initial = frame(&context, &mut root, Vec::new())?;
    assert_eq!(accesskit_text(&initial)?, INITIAL);
    let captured = root.ui_selection_before_input();
    let snapshot = captured.snapshot().ok_or("missing original selection")?;
    let observed = Rc::new(RefCell::new(Vec::new()));
    let port = Boundary {
        target: Some(KucOrderedHistoryResponse::new(
            presentation().text,
            snapshot.restore_request(),
        )),
        observed: Rc::clone(&observed),
    };
    let lease = projection_lease(2, None)?.with_ordered_history_port(Box::new(port));
    root.synchronize_with_lease(lease)
        .map_err(|error| format!("history lease: {error:?}"))?;

    let mut shortcut = primary_z();
    if let Event::Key { modifiers, .. } = &mut shortcut {
        modifiers.shift = operation == TextSurfaceHistoryOperation::Redo;
    }
    let mut passes = 0;
    let mut errors = Vec::new();
    let mut full = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
            events: vec![
                Event::Text(prefix.into()),
                shortcut,
                Event::Text(SUFFIX.into()),
            ],
            ..RawInput::default()
        },
        |ui| {
            if let Err(error) = root.show(ui) {
                errors.push(format!("{error:?}"));
            }
            if passes == 0 {
                ui.ctx().request_discard("ordered history replay");
            }
            passes += 1;
        },
    );
    full.textures_delta.clear();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(passes, 2);
    assert_eq!(accesskit_text(&full)?, format!("{SUFFIX}{INITIAL}"));
    let log = observed.borrow();
    let [entry] = log.as_slice() else {
        return Err(format!("expected one boundary: {log:?}"));
    };
    assert_eq!(entry.request.operation(), operation);
    assert_eq!(entry.request.delivery().event_index(), 1);
    assert_eq!(entry.text, [format!("{prefix}{INITIAL}")]);
    assert!(entry.has_snapshot);
    let cursor = prefix.len();
    assert_eq!(entry.selection.last(), Some(&(cursor, cursor)));
    Ok(())
}

#[test]
fn prefix_and_snapshot_are_delivered_once_before_resuming_input() -> Result<(), String> {
    for operation in [
        TextSurfaceHistoryOperation::Undo,
        TextSurfaceHistoryOperation::Redo,
    ] {
        for prefix in ["b", "β"] {
            run(prefix, operation)?;
        }
    }
    Ok(())
}
