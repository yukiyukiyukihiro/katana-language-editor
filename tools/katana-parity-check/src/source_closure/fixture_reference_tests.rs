#[path = "fixture_reference_tests_support.rs"]
mod support;
use super::*;
use support::*;

use super::super::operational_fixture::Fixture;

#[path = "fixture_reference_capture_tests.rs"]
mod capture;

#[test]
fn fixtures_share_one_canonical_fixed_reference_root() -> TestResult {
    let first = fixture("cache-first")?;
    let second = fixture("cache-second")?;
    assert_eq!(first.katana_root, second.katana_root);
    assert_eq!(
        first.katana_root,
        string_result(fixed_reference_root())?.canonicalize()?
    );
    cleanup_dir(first.root)?;
    cleanup_dir(second.root)?;
    Ok(())
}

#[test]
fn fixed_reference_cache_is_detached_at_fixed_revision_and_matches_source_bytes() -> TestResult {
    let fixture = fixture("cache-integrity")?;
    let root = string_result(fixed_reference_root())?;
    assert_fixed_reference_revision_and_cleanliness(root)?;
    assert_cached_source_bytes(&fixture, root)?;
    cleanup_dir(fixture.root)?;
    assert!(root.is_dir(), "fixture cleanup removed fixed cache");
    Ok(())
}

#[test]
fn fixture_cleanup_does_not_modify_fixed_reference_cache() -> TestResult {
    let root = string_result(fixed_reference_root())?.to_path_buf();
    let relative = DEFAULT_TREE_PATHS[0];
    let before = fs::read(root.join(relative))?;
    let fixture = fixture("cache-cleanup")?;
    cleanup_dir(fixture.root)?;
    assert_eq!(fs::read(root.join(relative))?, before);
    assert!(
        root.join(".git").is_dir(),
        "fixed cache git metadata removed"
    );
    Ok(())
}

#[test]
fn actual_ast_records_resolved_call_edge() -> TestResult {
    let root = string_result(fixed_reference_root())?;
    let relative = "crates/katana-ui/src/shell_ui/shell_ui_frame/main_panels.rs";
    let source_path = root.join(relative);
    let source = fs::read_to_string(&source_path)?;
    let file = syn::parse_file(&source)?;
    let mut state = crate::source_closure::scan_state::ScanState::default();
    let mut discovered = Vec::new();
    crate::source_closure::ast_scan::SourceClosureVisitor::new(
        root,
        &source_path,
        relative,
        &mut state,
        &mut discovered,
    )
    .scan_file(&file);
    assert!(state.edges.iter().any(|edge| {
        edge.kind == "call"
            && edge.to_path.as_deref() == Some("crates/katana-ui/src/views/modals/terms.rs")
    }));
    Ok(())
}

#[test]
fn actual_reference_rejects_foreign_non_git_root_and_wrong_revision() -> TestResult {
    let fixture = fixture("actual-root-rejections")?;
    let verified = string_result(SourceClosureInputLoaderVerifier::load(&fixture.input_json))?;
    match ActualReferenceVerifier::bind(&verified, &fixture.root) {
        Ok(_) => return Err(test_error("non-git root must be rejected")),
        Err(error) => assert!(!error.is_empty(), "{error}"),
    }

    let kle_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .ok_or_else(|| test_error("KLE repository root missing"))?;
    match ActualReferenceVerifier::bind(&verified, kle_root) {
        Ok(_) => return Err(test_error("wrong revision must be rejected")),
        Err(error) => assert!(!error.is_empty(), "{error}"),
    }
    cleanup_dir(fixture.root)?;
    Ok(())
}

#[test]
fn actual_reference_rejects_modified_captured_source() -> TestResult {
    let fixture = fixture("actual-root-modified-source")?;
    mutate_input(&fixture, |value| {
        let evidence_path = option_result(
            value["root"]["evidence"]["katana_tree"][0]["path"]
                .as_str()
                .map(str::to_string),
            "tree evidence path missing",
        )?;
        let changed = b"captured bytes changed\n";
        fs::write(fixture.root.join("input").join(evidence_path), changed)?;
        value["root"]["evidence"]["katana_tree"][0]["sha256"] =
            serde_json::json!(sha256_hex(changed));
        update_tree_fingerprint(value)
    })?;
    let result = SourceClosureInputLoaderVerifier::load(&fixture.input_json);
    cleanup_dir(&fixture.root)?;
    match result {
        Ok(_) => Err(test_error("modified source capture must be rejected")),
        Err(error) => {
            assert!(!error.is_empty(), "{error}");
            Ok(())
        }
    }
}

#[test]
fn materializer_rejects_missing_discovered_module_capture() -> TestResult {
    let fixture = fixture("actual-root-missing-module")?;
    mutate_input(&fixture, |value| {
        let tree = option_result(
            value["root"]["evidence"]["katana_tree"].as_array_mut(),
            "tree evidence missing",
        )?;
        tree.remove(1);
        update_tree_fingerprint(value)
    })?;
    let result = SourceClosureInputLoaderVerifier::load(&fixture.input_json);
    cleanup_dir(&fixture.root)?;
    match result {
        Ok(_) => Err(test_error("missing discovered module capture must reject")),
        Err(error) => {
            assert!(!error.is_empty(), "{error}");
            Ok(())
        }
    }
}
