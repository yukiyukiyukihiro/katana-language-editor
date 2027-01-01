#![cfg(test)]

use super::super::test_support;
use super::{assertions, fixture::Case};

pub(super) fn markers(case: &Case<'_>) -> Result<(), String> {
    let source = case.reference.branch_links.checked.file_current_source()?;
    test_support::derive(source).map_err(|error| error.to_string())?;
    let changes = [
        ("#[cfg(test)]", "#[cfg(any(test))]", 1, "cfg(test) owner"),
        (
            "assert!(extensions.iter().any(|value| value == extension));",
            "assert!(extensions.iter().any(|value| value != extension));",
            1,
            "extension loop differs",
        ),
        (
            r#"for extension in ["pdf", "docx", "xlsx", "pptx"]"#,
            r#"for extension in ["pdf", "docx", "xlsx"]"#,
            1,
            "extension loop differs",
        ),
        (
            "#[test]\n    fn supported_extensions_include_html_and_binary_documents",
            "fn supported_extensions_include_html_and_binary_documents",
            1,
            "registration",
        ),
        (
            "FileOpenOps::supported_extensions(&app)",
            "ForeignOps::supported_extensions(&app)",
            1,
            "call populations",
        ),
    ];
    for (from, to, population, expected) in changes {
        test_support::derive(source).map_err(|error| error.to_string())?;
        let changed = replace(source, from, to, population)?;
        assertions::error(
            test_support::derive(&changed).map_err(|error| error.to_string()),
            expected,
        )?;
    }
    Ok(())
}

pub(super) fn replace(
    source: &str,
    from: &str,
    to: &str,
    population: usize,
) -> Result<String, String> {
    assert_ne!(from, to);
    assert_eq!(
        source.matches(from).count(),
        population,
        "exact declared mutation population"
    );
    let changed = source.replace(from, to);
    assert_ne!(changed, source, "non-noop mutation");
    Ok(changed)
}
