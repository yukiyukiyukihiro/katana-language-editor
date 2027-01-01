use super::ROOT_FILES;
use crate::rules::{file_length::FileLengthRule, function_length::FunctionLengthRule};
use crate::workspace::WorkspaceModel;
use std::io;
use syn::visit::Visit;

#[path = "storybook_host_guard_driver_quality_sources.rs"]
mod sources;
use sources::LINTER_SOURCES;

fn length_findings(files: &[(&str, &str)]) -> io::Result<Vec<crate::diagnostics::Violation>> {
    let fixture = super::super::Fixture::new()?;
    for (name, source) in files {
        fixture.write(&format!("src/{name}"), source)?;
    }
    let workspace =
        WorkspaceModel::load(&fixture.root).map_err(|error| io::Error::other(error.to_string()))?;
    assert_eq!(workspace.rust_files().len(), files.len());
    let mut findings = FunctionLengthRule::check(&workspace)
        .map_err(|error| io::Error::other(error.to_string()))?;
    findings.extend(
        FileLengthRule::check(&workspace).map_err(|error| io::Error::other(error.to_string()))?,
    );
    Ok(findings)
}

#[test]
fn p2_all_payload_sources_obey_fn30_and_file200() -> io::Result<()> {
    for files in [ROOT_FILES, LINTER_SOURCES] {
        let findings = length_findings(files)?;
        assert!(findings.is_empty(), "payload length findings: {findings:?}");
    }
    Ok(())
}

#[test]
fn p2_fn30_file200_negative_controls_remain_detected() -> io::Result<()> {
    let long_function = format!("fn oversized() {{\n{}}}\n", "    consume();\n".repeat(31));
    let long_file = "// file length control\n".repeat(201);
    let findings = length_findings(&[("function.rs", &long_function), ("file.rs", &long_file)])?;
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "function-length")
    );
    assert!(findings.iter().any(|finding| finding.rule == "file-length"));
    Ok(())
}

#[derive(Default)]
struct DuplicateTests(usize);

impl<'ast> Visit<'ast> for DuplicateTests {
    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        if item
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("test"))
            .count()
            > 1
        {
            self.0 += 1;
        }
        syn::visit::visit_item_fn(self, item);
    }
}

fn duplicate_test_attributes(source: &str) -> syn::Result<usize> {
    let syntax = syn::parse_file(source)?;
    let mut visitor = DuplicateTests::default();
    visitor.visit_file(&syntax);
    Ok(visitor.0)
}

#[test]
fn p2_existing_and_added_tests_have_single_test_attributes() -> syn::Result<()> {
    for (_, source) in ROOT_FILES.iter().chain(LINTER_SOURCES) {
        assert_eq!(duplicate_test_attributes(source)?, 0);
    }
    assert_eq!(
        duplicate_test_attributes("#[test]\n#[test]\nfn duplicate() {}")?,
        1
    );
    Ok(())
}
