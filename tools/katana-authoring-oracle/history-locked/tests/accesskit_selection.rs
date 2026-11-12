use egui::{
    Context, Event, FullOutput, Id, RawInput, Rect, TextEdit,
    accesskit::{
        Action, ActionData, ActionRequest, NodeId, Role, TextPosition, TextSelection, TreeId, Uuid,
    },
    pos2,
    widgets::text_edit::TextEditState,
};

const WIDTH: f32 = 4096.0;
const EDITOR_WIDTH: f32 = 3900.0;

struct SelectionProbe {
    context: Context,
    id: Id,
    initial: String,
    text: String,
}

impl SelectionProbe {
    fn new() -> Self {
        let context = Context::default();
        context.enable_accesskit();
        let initial = format!("{}日⭐\u{fe0f}👩\u{200d}💻tail\n日本語", "x".repeat(253));
        let mut probe = Self {
            context,
            id: Id::new("fixed-egui-ax-selection"),
            text: initial.clone(),
            initial,
        };
        probe.render(None);
        probe
            .context
            .memory_mut(|memory| memory.request_focus(probe.id));
        probe
    }

    fn render(&mut self, event: Option<Event>) -> FullOutput {
        let mut changed = false;
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_max(pos2(0.0, 0.0), pos2(WIDTH, 480.0))),
                events: event.into_iter().collect(),
                ..RawInput::default()
            },
            |ui| {
                changed = ui
                    .add(
                        TextEdit::multiline(&mut self.text)
                            .id(self.id)
                            .desired_width(EDITOR_WIDTH),
                    )
                    .changed();
            },
        );
        output.textures_delta.clear();
        assert_eq!(self.text, self.initial);
        assert!(!changed);
        output
    }

    fn position(&self, row: usize, chunk: usize, character_index: usize) -> TextPosition {
        TextPosition {
            node: self.id.with(row).with(chunk).accesskit_id(),
            character_index,
        }
    }

    fn select(
        &mut self,
        tree: TreeId,
        target: NodeId,
        anchor: TextPosition,
        focus: TextPosition,
        expected: (usize, usize),
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.render(Some(Event::AccessKitActionRequest(ActionRequest {
            action: Action::SetTextSelection,
            target_tree: tree,
            target_node: target,
            data: Some(ActionData::SetTextSelection(TextSelection {
                anchor,
                focus,
            })),
        })));
        let state = TextEditState::load(&self.context, self.id).ok_or("text edit state missing")?;
        let cursor = state
            .cursor
            .char_range()
            .ok_or("cursor selection missing")?;
        assert_eq!((cursor.primary.index.0, cursor.secondary.index.0), expected);
        assert_eq!(cursor.h_pos, None);
        Ok(())
    }
}

#[test]
fn accesskit_selection_crosses_unicode_chunks_and_rows() -> Result<(), Box<dyn std::error::Error>> {
    let mut probe = SelectionProbe::new();
    let output = probe.render(None);
    let tree = output
        .platform_output
        .accesskit_update
        .ok_or("accessibility tree missing")?;
    let anchor = probe.position(0, 0, 254);
    let focus = probe.position(0, 1, 3);
    let next_row = probe.position(1, 0, 1);
    for (position, len) in [(anchor, 255), (focus, 9), (next_row, 3)] {
        let (_, node) = tree
            .nodes
            .iter()
            .find(|(id, _)| *id == position.node)
            .ok_or("text run missing")?;
        assert_eq!(node.role(), Role::TextRun);
        assert_eq!(node.character_lengths().len(), len);
    }
    let target = probe.id.accesskit_id();
    probe.select(TreeId::ROOT, target, anchor, focus, (258, 254))?;
    probe.select(TreeId::ROOT, target, focus, next_row, (265, 258))
}

#[test]
fn accesskit_selection_rejects_wrong_target_tree_and_unknown_endpoints()
-> Result<(), Box<dyn std::error::Error>> {
    let mut probe = SelectionProbe::new();
    let anchor = probe.position(0, 0, 254);
    let focus = probe.position(0, 1, 3);
    let target = probe.id.accesskit_id();
    let foreign = Id::new("unmounted-egui-ax-selection").accesskit_id();
    let missing = TextPosition {
        node: foreign,
        character_index: 0,
    };
    let selection = (258, 254);
    probe.select(TreeId::ROOT, target, anchor, focus, selection)?;
    probe.select(TreeId(Uuid::from_u128(1)), target, focus, anchor, selection)?;
    probe.select(TreeId::ROOT, foreign, focus, anchor, selection)?;
    probe.select(TreeId::ROOT, target, anchor, missing, selection)?;
    probe.select(TreeId::ROOT, target, missing, focus, selection)
}
