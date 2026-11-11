use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::super::operational_input::SourceClosureInput;
use super::operational_fixture_root::{fixed_reference_root, make_root};
use super::operational_test_support::{TestResult, string_result};

pub(in crate::source_closure) const DEFAULT_SEED_PATH: &str =
    "crates/katana-ui/src/widgets/toggle/mod.rs";
pub(super) const DEFAULT_TREE_PATHS: &[&str] = &[
    DEFAULT_SEED_PATH,
    "crates/katana-ui/src/widgets/toggle/types.rs",
    "crates/katana-ui/src/widgets/toggle/ui.rs",
];

pub(in crate::source_closure) struct Fixture {
    pub(in crate::source_closure) root: PathBuf,
    pub(in crate::source_closure) input_json: PathBuf,
    pub(in crate::source_closure) katana_root: PathBuf,
}

pub(in crate::source_closure) fn fixture(name: &str) -> TestResult<Fixture> {
    let root = fixture_root(name)?;
    let katana_root = string_result(fixed_reference_root())?.to_path_buf();
    let input_dir = root.join("input");
    let profiles = make_profiles(&input_dir, &katana_root)?;
    let input = SourceClosureInput {
        input_schema_version: "1".into(),
        katana_seed_paths: vec![DEFAULT_SEED_PATH.into()],
        root: string_result(make_root(
            &input_dir,
            &profiles,
            &katana_root,
            DEFAULT_SEED_PATH,
            DEFAULT_TREE_PATHS,
        ))?,
        profile_probes: profiles,
    };
    let input_json = input_dir.join("source-closure-input.json");
    write_json(&input_json, &input)?;
    Ok(Fixture {
        root,
        input_json,
        katana_root,
    })
}

fn fixture_root(name: &str) -> TestResult<PathBuf> {
    let root = std::env::temp_dir().join(format!(
        "kpc-operational-input-{name}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| format!("fixture clock failed: {error}"))?
            .as_nanos()
    ));
    fs::create_dir_all(root.join("input/profiles"))?;
    Ok(root)
}

fn write_json<T: serde::Serialize>(path: &Path, value: &T) -> TestResult {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    fs::write(path, bytes)?;
    Ok(())
}

#[path = "operational_fixture_profiles.rs"]
mod profiles;
use profiles::make_profiles;
