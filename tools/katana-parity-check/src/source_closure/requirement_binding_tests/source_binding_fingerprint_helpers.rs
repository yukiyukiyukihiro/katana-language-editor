use super::super::super::artifact_model::{
    BranchCatalogArtifact, BranchRecord, InactiveProfilePredicate, SourceClosureArtifact,
};
use super::super::super::requirement_binding::RequirementBindingResult;
use super::support::{branch, entry, root, source};

pub(super) fn assert_fingerprint_changes() -> Result<(), Box<dyn std::error::Error>> {
    let (manifest_root, entries, source, catalog) = fingerprint_fixture();
    let first = fingerprint(&entries, &source, &catalog)?;
    assert_source_change(&manifest_root, &entries, &catalog, &first)?;
    assert_branch_changes(&entries, &source, &catalog, &first)?;
    assert_root_change(&manifest_root, &entries, &first)?;
    Ok(())
}

fn fingerprint_fixture() -> (
    super::super::super::root_model::ManifestRoot,
    [super::super::super::source_requirement_alias_ledger::AliasEntry; 1],
    SourceClosureArtifact,
    BranchCatalogArtifact,
) {
    let manifest_root = root("revision");
    let entries = [entry("editor.one", "crates/katana-ui/src/editor.rs")];
    let source = source(
        &manifest_root,
        &[("crates/katana-ui/src/editor.rs", "sha256:file")],
    );
    let catalog = branch(
        &manifest_root,
        "crates/katana-ui/src/editor.rs",
        "branch:one",
    );
    (manifest_root, entries, source, catalog)
}

fn fingerprint(
    entries: &[super::super::super::source_requirement_alias_ledger::AliasEntry],
    source: &SourceClosureArtifact,
    catalog: &BranchCatalogArtifact,
) -> Result<String, Box<dyn std::error::Error>> {
    Ok(RequirementBindingResult::build(entries, source, catalog)?.fingerprint)
}

fn assert_source_change(
    root: &super::super::super::root_model::ManifestRoot,
    entries: &[super::super::super::source_requirement_alias_ledger::AliasEntry],
    catalog: &BranchCatalogArtifact,
    first: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let changed = source(
        root,
        &[("crates/katana-ui/src/editor.rs", "sha256:changed")],
    );
    assert_ne!(first, fingerprint(entries, &changed, catalog)?);
    Ok(())
}

fn assert_branch_changes(
    entries: &[super::super::super::source_requirement_alias_ledger::AliasEntry],
    source: &SourceClosureArtifact,
    catalog: &BranchCatalogArtifact,
    first: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut changed = catalog.clone();
    changed.branches[0].branch_id = "branch:changed".into();
    assert_ne!(first, fingerprint(entries, source, &changed)?);
    for change in [
        change_span_start as fn(&mut BranchCatalogArtifact),
        change_span_end,
        change_excerpt,
    ] {
        let mut changed = catalog.clone();
        change(&mut changed);
        assert_ne!(first, fingerprint(entries, source, &changed)?);
    }
    Ok(())
}

fn assert_root_change(
    root: &super::super::super::root_model::ManifestRoot,
    entries: &[super::super::super::source_requirement_alias_ledger::AliasEntry],
    first: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut later_root = root.clone();
    later_root.generated_at_utc = "2026-09-05T00:00:01Z".into();
    let source = source(
        &later_root,
        &[("crates/katana-ui/src/editor.rs", "sha256:file")],
    );
    let catalog = branch(&later_root, "crates/katana-ui/src/editor.rs", "branch:one");
    assert_ne!(first, fingerprint(entries, &source, &catalog)?);
    Ok(())
}

fn change_span_start(catalog: &mut BranchCatalogArtifact) {
    catalog.branches[0].span.start_line += 1;
}

fn change_span_end(catalog: &mut BranchCatalogArtifact) {
    catalog.branches[0].span.end_line += 1;
}

fn change_excerpt(catalog: &mut BranchCatalogArtifact) {
    catalog.branches[0].source_excerpt_sha256 = "sha256:changed-excerpt".into();
}

pub(super) fn assert_unbound_branch_fingerprint_changes() -> Result<(), Box<dyn std::error::Error>>
{
    let (source_artifact, base) = unbound_branch_fixture();
    let first = RequirementBindingResult::build(&[], &source_artifact, &base)?.fingerprint;
    assert_unbound_mutations(&source_artifact, &base, &first)?;
    Ok(())
}

fn unbound_branch_fixture() -> (SourceClosureArtifact, BranchCatalogArtifact) {
    let manifest_root = root("revision");
    let source_artifact = source(&manifest_root, &[]);
    let mut base = branch(
        &manifest_root,
        "crates/katana-ui/src/other.rs",
        "branch:one",
    );
    base.branches[0].symbol = "run".into();
    base.branches[0].kind = "cfg".into();
    base.branches[0].condition = "unix".into();
    base.branches[0].active_profile_ids = vec!["macos".into()];
    base.branches[0].inactive_profile_predicates = vec![InactiveProfilePredicate {
        profile_id: "windows".into(),
        predicate: "target_os = windows".into(),
    }];
    base.branches[0].incoming_edges = vec!["edge:one".into()];
    (source_artifact, base)
}

fn assert_unbound_mutations(
    source_artifact: &SourceClosureArtifact,
    base: &BranchCatalogArtifact,
    first: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    for mutate in [
        change_unbound_symbol as fn(&mut BranchRecord),
        change_unbound_kind,
        change_unbound_condition,
        change_unbound_profiles,
        change_unbound_predicates,
        change_unbound_edges,
    ] {
        let mut changed = base.clone();
        mutate(&mut changed.branches[0]);
        let fingerprint =
            RequirementBindingResult::build(&[], source_artifact, &changed)?.fingerprint;
        assert_ne!(first, fingerprint);
    }
    Ok(())
}

fn change_unbound_symbol(branch: &mut BranchRecord) {
    branch.symbol.push_str("-changed");
}
fn change_unbound_kind(branch: &mut BranchRecord) {
    branch.kind.push_str("-changed");
}
fn change_unbound_condition(branch: &mut BranchRecord) {
    branch.condition.push_str("-changed");
}
fn change_unbound_profiles(branch: &mut BranchRecord) {
    branch.active_profile_ids.push("linux".into());
}
fn change_unbound_predicates(branch: &mut BranchRecord) {
    branch.inactive_profile_predicates[0]
        .predicate
        .push_str("-changed");
}
fn change_unbound_edges(branch: &mut BranchRecord) {
    branch.incoming_edges.push("edge:changed".into());
}
