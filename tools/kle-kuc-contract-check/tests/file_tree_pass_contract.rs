use egui::{Context, Event, Key, PointerButton, Pos2, RawInput, Rect, Vec2};
use katana_ui_core::egui::context_menu::ContextMenuPresentationItem;
use katana_ui_core::egui::file_tree::{
    EguiFileTreeAdapter, EguiFileTreeContextMenuSelection, EguiFileTreeEvent, EguiFileTreeOptions,
    EguiFileTreeOutput,
};
use katana_ui_core::molecule::FileTreeItem;

const VIEWPORT: Vec2 = Vec2::new(480.0, 320.0);
const ROW_POINT: Pos2 = Pos2::new(40.0, 15.0);
const ROW_ID: &str = "opaque-directory";
const MENU_ITEM_ID: &str = "opaque-menu-item";

#[test]
fn file_tree_selection_from_raw_input_names_the_open_row() -> TestResult<()> {
    let passes = run_selection(false)?;
    assert_selection(&passes, 1);
    Ok(())
}

#[test]
fn file_tree_selection_is_available_in_the_final_pass_of_the_same_input() -> TestResult<()> {
    let passes = run_selection(true)?;
    assert_selection(&passes, 2);
    Ok(())
}

type TestResult<T> = Result<T, Box<dyn std::error::Error>>;

fn run_selection(discard_first: bool) -> TestResult<Vec<EguiFileTreeOutput>> {
    let context = Context::default();
    let mut adapter = EguiFileTreeAdapter::new("kle-file-tree-pass-contract")?;
    let options = options();
    for input in [secondary_click_input(), arrow_down_input()] {
        let passes = render(&context, &mut adapter, &options, input, false)?;
        assert_eq!(passes, [EguiFileTreeOutput::default()]);
    }
    let selected = render(
        &context,
        &mut adapter,
        &options,
        enter_input(),
        discard_first,
    )?;
    let settled = render(
        &context,
        &mut adapter,
        &options,
        base_input(Vec::new()),
        false,
    )?;
    assert_eq!(settled, [EguiFileTreeOutput::default()]);
    Ok(selected)
}

fn assert_selection(passes: &[EguiFileTreeOutput], expected_passes: usize) {
    assert_eq!(passes.len(), expected_passes, "pass trace: {passes:?}");
    let expected = EguiFileTreeOutput {
        events: vec![EguiFileTreeEvent::ContextMenuSelected(
            EguiFileTreeContextMenuSelection {
                row_id: ROW_ID.to_owned(),
                item_id: MENU_ITEM_ID.to_owned(),
            },
        )],
    };
    assert_eq!(passes.last(), Some(&expected), "pass trace: {passes:?}");
}

fn options() -> EguiFileTreeOptions {
    EguiFileTreeOptions::new(vec![FileTreeItem::new(
        "opaque-file-id",
        "opaque-directory/target.md",
    )])
    .context_menu_items(vec![ContextMenuPresentationItem::action(
        MENU_ITEM_ID,
        "Opaque menu action",
    )])
}

fn render(
    context: &Context,
    adapter: &mut EguiFileTreeAdapter,
    options: &EguiFileTreeOptions,
    input: RawInput,
    discard_first: bool,
) -> TestResult<Vec<EguiFileTreeOutput>> {
    let mut captured = Vec::new();
    let mut output = context.run_ui(input, |ui| {
        let result = egui::CentralPanel::default()
            .show(ui, |ui| adapter.show(ui, options))
            .inner;
        captured.push(result);
        if discard_first && ui.ctx().current_pass_index() == 0 {
            ui.ctx().request_discard("file tree pass contract");
        }
    });
    output.textures_delta.clear();
    Ok(captured.into_iter().collect::<Result<_, _>>()?)
}

fn base_input(events: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, VIEWPORT)),
        events,
        ..RawInput::default()
    }
}

fn secondary_click_input() -> RawInput {
    base_input(vec![
        Event::PointerMoved(ROW_POINT),
        Event::PointerButton {
            pos: ROW_POINT,
            button: PointerButton::Secondary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
    ])
}

fn arrow_down_input() -> RawInput {
    base_input(vec![key_event(Key::ArrowDown)])
}

fn enter_input() -> RawInput {
    base_input(vec![key_event(Key::Enter)])
}

fn key_event(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}
