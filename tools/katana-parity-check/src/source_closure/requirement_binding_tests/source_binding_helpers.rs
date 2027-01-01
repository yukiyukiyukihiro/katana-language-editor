use std::collections::{BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

use super::super::super::artifact_model::{
    BranchCatalogArtifact, BranchRecord, SourceClosureArtifact,
};
use super::super::super::ast_scan::SourceClosureVisitor;
use super::super::super::fingerprint::sha256_hex;
use super::super::super::requirement_binding::RequirementBindingResult;
use super::super::super::scan_state::ScanState;
use super::support::{entry, root, source};
use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;

const LIB_SOURCE: &str = "mod extra;\nfn run(value: bool) { if value { } }\n";
const EXTRA_SOURCE: &str = "fn extra(value: bool) { if value { } }\n";

pub(super) fn assert_parsed_fixture_binding() -> Result<(), Box<dyn std::error::Error>> {
    let (_fixture, root) = create_fixture_root()?;
    write_fixture_sources(&root)?;
    let root = root.canonicalize()?;
    let state = scan_fixture_sources(&root)?;
    let (source, catalog) = fixture_artifacts(&root, &state)?;
    assert_parsed_binding(&source, &catalog)
}

fn create_fixture_root() -> Result<
    (
        crate::capability_manifest::capability_manifest_test_fixtures::FixtureDirectory,
        PathBuf,
    ),
    Box<dyn std::error::Error>,
> {
    let fixture = FixtureBuilder::root().map_err(std::io::Error::other)?;
    let root = fixture.path().canonicalize()?;
    Ok((fixture, root))
}

fn write_fixture_sources(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let source_root = root.join("crates/katana-ui/src");
    fs::create_dir_all(&source_root)?;
    fs::write(source_root.join("lib.rs"), LIB_SOURCE)?;
    fs::write(source_root.join("extra.rs"), EXTRA_SOURCE)?;
    Ok(())
}

fn scan_fixture_sources(root: &Path) -> Result<ScanState, Box<dyn std::error::Error>> {
    let mut state = ScanState::default();
    let mut pending = VecDeque::from([root.join("crates/katana-ui/src/lib.rs")]);
    let mut seen = BTreeSet::new();
    while let Some(path) = pending.pop_front() {
        scan_fixture_path(root, path, &mut pending, &mut seen, &mut state)?;
    }
    Ok(state)
}

fn scan_fixture_path(
    root: &Path,
    path: PathBuf,
    pending: &mut VecDeque<PathBuf>,
    seen: &mut BTreeSet<PathBuf>,
    state: &mut ScanState,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = path.canonicalize()?;
    if !seen.insert(path.clone()) {
        return Ok(());
    }
    let relative = path
        .strip_prefix(root)?
        .to_string_lossy()
        .replace(std::path::MAIN_SEPARATOR, "/");
    let contents = fs::read_to_string(&path)?;
    let parsed = syn::parse_file(&contents)?;
    let mut discovered = Vec::new();
    SourceClosureVisitor::new(root, &path, &relative, state, &mut discovered).scan_file(&parsed);
    pending.extend(discovered);
    Ok(())
}

fn fixture_artifacts(
    root_path: &Path,
    state: &ScanState,
) -> Result<(SourceClosureArtifact, BranchCatalogArtifact), Box<dyn std::error::Error>> {
    let manifest_root = root("revision");
    let catalog = crate::source_closure::branch_catalog::materialize_branch_catalog(
        manifest_root.clone(),
        state,
        &[],
        root_path,
    )
    .map_err(std::io::Error::other)?;
    let source = source(
        &manifest_root,
        &[
            (
                "crates/katana-ui/src/lib.rs",
                &sha256_hex(LIB_SOURCE.as_bytes()),
            ),
            (
                "crates/katana-ui/src/extra.rs",
                &sha256_hex(EXTRA_SOURCE.as_bytes()),
            ),
        ],
    );
    Ok((source, catalog))
}

fn assert_parsed_binding(
    source: &SourceClosureArtifact,
    catalog: &BranchCatalogArtifact,
) -> Result<(), Box<dyn std::error::Error>> {
    let result = RequirementBindingResult::build(
        &[entry("editor.one", "crates/katana-ui/src/lib.rs")],
        source,
        catalog,
    )?;
    let binding = result
        .bindings
        .first()
        .ok_or("parsed fixture did not produce a binding")?;
    let parsed = branch_for(catalog, "crates/katana-ui/src/lib.rs")?;
    assert_eq!(binding.branch_id, parsed.branch_id);
    assert!(binding.branch_id.starts_with("branch:sha256:"));
    assert_eq!(binding.span_start_line, parsed.span.start_line);
    assert_eq!(binding.span_end_line, parsed.span.end_line);
    assert_eq!(binding.source_sha256, sha256_hex(LIB_SOURCE.as_bytes()));
    assert_eq!(binding.source_excerpt_sha256, parsed.source_excerpt_sha256);
    let extra = branch_for(catalog, "crates/katana-ui/src/extra.rs")?;
    assert!(
        result
            .unbound_branches
            .iter()
            .any(|item| item.branch_id == extra.branch_id)
    );
    Ok(())
}

fn branch_for<'a>(
    catalog: &'a BranchCatalogArtifact,
    file: &str,
) -> Result<&'a BranchRecord, Box<dyn std::error::Error>> {
    catalog
        .branches
        .iter()
        .find(|branch| branch.file == file)
        .ok_or_else(|| format!("parsed fixture branch missing: {file}").into())
}
