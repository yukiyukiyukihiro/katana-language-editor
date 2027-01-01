use crate::{
    FunctionalEditorHost, commands::CommandCatalog, event_batch::EventBatch,
    projection::LeaseFactory,
};
use katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent as Toolbar;
use std::{error::Error, fs, path::PathBuf};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

const AUTHORING: [&str; 31] = [
    "bold",
    "italic",
    "strikethrough",
    "inline_code",
    "heading1",
    "heading2",
    "heading3",
    "bullet_list",
    "numbered_list",
    "blockquote",
    "code_block",
    "horizontal_rule",
    "insert_link",
    "insert_table",
    "code_text",
    "code_markdown",
    "code_bash",
    "code_zsh",
    "code_mermaid",
    "code_drawio",
    "code_plantuml",
    "code_json",
    "code_yaml",
    "code_toml",
    "code_rust",
    "code_typescript",
    "code_javascript",
    "code_python",
    "code_html",
    "code_css",
    "code_sql",
];

struct Fixture {
    host: FunctionalEditorHost,
    path: PathBuf,
    _directory: tempfile::TempDir,
}

impl Fixture {
    fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("reference.md");
        fs::write(&path, "reference text")?;
        Ok(Self {
            host: FunctionalEditorHost::with_file(&path, true)?,
            path,
            _directory: directory,
        })
    }

    fn notice(&self) {
        *self.host.effect_error_slot().borrow_mut() = Some("existing notice".into());
    }

    fn consume(&self, batch: EventBatch) -> TestResult {
        let shared = self.host.shared();
        let (revision, projection) = {
            let state = shared.borrow();
            (state.snapshot.revision(), state.latest_projection_revision)
        };
        LeaseFactory::batch_effect(
            shared,
            self.host.effect_error_slot(),
            revision,
            projection,
            batch,
        )
        .consume_once()
        .map_err(|error| format!("{error:?}"))?;
        Ok(())
    }

    fn commands(ids: &[&str]) -> EventBatch {
        EventBatch {
            text: Vec::new(),
            toolbar: ids
                .iter()
                .map(|id| Toolbar::CommandActivated {
                    action_id: (*id).into(),
                })
                .collect(),
            search: Vec::new(),
        }
    }

    fn assert_unchanged(&self, before: &crate::DocumentState) -> TestResult {
        assert_eq!(&self.host.state(), before);
        assert_eq!(fs::read(&self.path)?, b"reference text");
        Ok(())
    }
}

#[test]
fn readonly_catalog_commands_preserve_notice_and_file_through_opaque_effect() -> TestResult {
    let fixture = Fixture::new()?;
    let mut actual: Vec<_> = CommandCatalog::operations()
        .iter()
        .chain(CommandCatalog::code_operations())
        .map(|command| command.id)
        .collect();
    let mut expected = AUTHORING.to_vec();
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
    fixture.notice();
    let before = fixture.host.state();

    fixture.consume(Fixture::commands(&AUTHORING))?;

    assert_eq!(
        fixture.host.last_effect_error().as_deref(),
        Some("existing notice")
    );
    fixture.assert_unchanged(&before)
}

#[test]
fn readonly_code_dropdown_uses_dispatcher_operations_as_noops() -> TestResult {
    let fixture = Fixture::new()?;
    fixture.notice();
    let before = fixture.host.state();
    for item in ["code_rust", "bold"] {
        fixture.consume(dropdown("code_block", item))?;
    }
    assert_eq!(
        fixture.host.last_effect_error().as_deref(),
        Some("existing notice")
    );
    fixture.assert_unchanged(&before)
}

#[test]
fn readonly_unknown_dropdown_and_command_are_rejected() -> TestResult {
    let fixture = Fixture::new()?;
    fixture.notice();
    let before = fixture.host.state();
    for batch in [
        dropdown("code_block", "unknown-item"),
        dropdown("unknown-action", "code_rust"),
        Fixture::commands(&["unknown-command"]),
    ] {
        assert!(fixture.consume(batch).is_err());
    }
    assert_ne!(
        fixture.host.last_effect_error().as_deref(),
        Some("existing notice")
    );
    fixture.assert_unchanged(&before)
}

#[test]
fn readonly_noop_with_clean_save_preserves_notice_but_search_clears_it() -> TestResult {
    let fixture = Fixture::new()?;
    fixture.notice();
    let before = fixture.host.state();
    fixture.consume(Fixture::commands(&["bold", "save"]))?;
    assert_eq!(
        fixture.host.last_effect_error().as_deref(),
        Some("existing notice")
    );
    fixture.assert_unchanged(&before)?;

    fixture.notice();
    fixture.consume(Fixture::commands(&["italic", "search"]))?;
    assert_eq!(fixture.host.last_effect_error(), None);
    fixture.assert_unchanged(&before)
}

fn dropdown(action: &str, item: &str) -> EventBatch {
    EventBatch {
        text: Vec::new(),
        toolbar: vec![Toolbar::DropdownItemActivated {
            action_id: action.into(),
            item_id: item.into(),
        }],
        search: Vec::new(),
    }
}
