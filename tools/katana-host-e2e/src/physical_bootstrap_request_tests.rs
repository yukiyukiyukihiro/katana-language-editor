use super::{CONFIG_DIR_NAME, TARGET_DIR_NAME};
use crate::physical_bootstrap_types::WorkspaceConfigError;
use crate::{LaunchRequest, RequestValidationError};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEST_ID: AtomicU64 = AtomicU64::new(0);

struct Fixture {
    root: PathBuf,
    fixed: PathBuf,
    sandbox: PathBuf,
    workspace: PathBuf,
}

impl Fixture {
    fn new(with_markdown: bool) -> Self {
        let id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("katana-host-e2e-{id}"));
        let fixed = root.join("fixed");
        let sandbox = root.join("sandbox");
        let workspace = root.join("workspace");
        fs::create_dir_all(&fixed).expect("fixed root");
        fs::create_dir_all(&workspace).expect("workspace");
        fs::write(fixed.join("Cargo.toml"), "[workspace]\n").expect("manifest");
        if with_markdown {
            fs::write(workspace.join("fixture.md"), "# fixture\n").expect("markdown");
        }
        Self {
            root,
            fixed,
            sandbox,
            workspace,
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn request_creates_isolated_sandbox_and_accepts_markdown_fixture() {
    let fixture = Fixture::new(true);
    let request = LaunchRequest::new(&fixture.fixed, &fixture.sandbox, &fixture.workspace)
        .expect("valid request");
    assert!(request.execution_sandbox().is_absolute());
    assert!(request.execution_sandbox().join(TARGET_DIR_NAME).is_dir());
    assert!(request.execution_sandbox().join(CONFIG_DIR_NAME).is_dir());
    assert!(request.workspace_fixture().join("fixture.md").is_file());
}

#[test]
fn invalid_workspace_without_markdown_fails_closed() {
    let fixture = Fixture::new(false);
    assert_eq!(
        LaunchRequest::new(&fixture.fixed, &fixture.sandbox, &fixture.workspace),
        Err(RequestValidationError::MarkdownFixtureMissing)
    );
}

#[test]
fn nonexistent_workspace_fails_closed() {
    let fixture = Fixture::new(true);
    let missing = fixture.root.join("missing-workspace");
    assert_eq!(
        LaunchRequest::new(&fixture.fixed, &fixture.sandbox, missing),
        Err(RequestValidationError::PathNotFound("workspace_fixture"))
    );
}

#[test]
fn workspace_fixture_io_failure_returns_typed_error() {
    let fixture = Fixture::new(false);
    assert_eq!(super::contains_markdown_file(&fixture.workspace), Ok(false));
    let file = fixture.fixed.join("Cargo.toml");
    assert_eq!(
        super::contains_markdown_file(&file),
        Err(RequestValidationError::Io("workspace_fixture"))
    );
}

#[test]
fn workspace_path_traversal_is_rejected_before_filesystem_observation() {
    let fixture = Fixture::new(true);
    let traversal = fixture.workspace.join("..").join("workspace");
    assert_eq!(
        LaunchRequest::new(&fixture.fixed, &fixture.sandbox, traversal),
        Err(RequestValidationError::WorkspacePathTraversal)
    );
}

#[test]
fn workspace_config_uses_the_canonical_workspace_identity_for_every_state_field() {
    let fixture = Fixture::new(true);
    let request = LaunchRequest::new(&fixture.fixed, &fixture.sandbox, &fixture.workspace)
        .expect("valid request");
    request
        .prepare_workspace_config()
        .expect("workspace config");
    let contents = fs::read_to_string(request.workspace_config_path()).expect("config");
    let value: serde_json::Value = serde_json::from_str(&contents).expect("JSON");
    let workspace = request.workspace_fixture().to_str().expect("UTF-8 path");
    assert_eq!(value["persisted"], serde_json::json!([workspace]));
    assert_eq!(value["histories"], serde_json::json!([workspace]));
    assert_eq!(value["open_workspace_tabs"], serde_json::json!([workspace]));
    assert_eq!(value["active_workspace"], serde_json::json!(workspace));
}

#[test]
fn workspace_config_write_failure_is_typed_and_fail_closed() {
    let fixture = Fixture::new(true);
    let mut request = LaunchRequest::new(&fixture.fixed, &fixture.sandbox, &fixture.workspace)
        .expect("valid request");
    fs::write(request.config_dir.join("config-file"), "not a directory").expect("fixture");
    request.config_dir = request.config_dir.join("config-file");
    assert_eq!(
        request.prepare_workspace_config(),
        Err(WorkspaceConfigError::Write)
    );
}
