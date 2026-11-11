use super::{
    BranchCatalogArtifact, BranchPin, BranchRecord, FileIdentity, FileLineRangeIdentity, RoutePin,
    SearchBranch, SnippetPin, SourceSnippet, Sources, Span, SyntaxEvidence, line_ranges,
    sha256_hex,
};

pub(super) fn capture_branches(
    pin: &RoutePin,
    catalog: &BranchCatalogArtifact,
    range: &FileLineRangeIdentity,
    source: &str,
) -> Result<Option<Vec<SearchBranch>>, String> {
    let mut branches = Vec::new();
    for expected in pin.branches {
        let Some(branch) = exact_branch(catalog, &range.file.path, expected)? else {
            return Ok(None);
        };
        let lines = line_ranges::capture(&range.file, source, expected.first, expected.last)
            .ok_or("reviewed search branch lines outside source")?;
        if lines.excerpt.sha256 != expected.lines_sha256
            || branch.source_excerpt_sha256 != expected.condition_sha256
            || sha256_hex(branch.condition.as_bytes()) != expected.condition_sha256
        {
            return Err(format!(
                "reviewed search branch source differs: {}",
                branch.branch_id
            ));
        }
        branches.push(SearchBranch {
            branch_id: branch.branch_id.clone(),
            kind: branch.kind.clone(),
            condition_sha256: branch.source_excerpt_sha256.clone(),
            lines,
        });
    }
    Ok(Some(branches))
}

fn exact_branch<'a>(
    catalog: &'a BranchCatalogArtifact,
    path: &str,
    pin: &BranchPin,
) -> Result<Option<&'a BranchRecord>, String> {
    let mut matches = catalog.branches.iter().filter(|branch| {
        branch.file == path
            && branch.kind == pin.kind
            && branch.span.start_line == pin.first
            && branch.span.end_line == pin.last
    });
    let found = matches.next();
    if matches.next().is_some() {
        return Err(format!(
            "duplicate reviewed search branch: {path}:{}-{}",
            pin.first, pin.last
        ));
    }
    Ok(found)
}

pub(super) fn snippet(pin: &SnippetPin, sources: &Sources<'_>) -> Result<SourceSnippet, String> {
    let source = find_source(sources, pin.path, pin.file_sha256)?;
    let raw = source
        .get(pin.start..pin.end)
        .ok_or("reviewed search action span outside source")?;
    let sha256 = sha256_hex(raw.as_bytes());
    if sha256 != pin.sha256 {
        return Err(format!(
            "reviewed search action source differs: {}",
            pin.path
        ));
    }
    Ok(SourceSnippet {
        file: FileIdentity {
            path: pin.path.into(),
            sha256: pin.file_sha256.into(),
        },
        syntax: SyntaxEvidence {
            raw: raw.into(),
            sha256,
            span: Span {
                start: pin.start,
                end: pin.end,
            },
        },
    })
}

pub(super) fn find_source<'a>(
    sources: &Sources<'a>,
    path: &str,
    expected_sha256: &str,
) -> Result<&'a str, String> {
    let (_, hash, source) = sources
        .iter()
        .find(|(candidate, _, _)| *candidate == path)
        .ok_or_else(|| format!("reviewed search source missing: {path}"))?;
    if *hash != expected_sha256 {
        return Err(format!("reviewed search source hash differs: {path}"));
    }
    Ok(source)
}

pub(super) fn verify_construction(
    range: &FileLineRangeIdentity,
    branches: &[SearchBranch],
    construction: &SourceSnippet,
) -> Result<(), String> {
    if range.file != construction.file
        || !contains(&range.excerpt.span, &construction.syntax.span)
        || !branches
            .iter()
            .all(|branch| contains(&branch.lines.excerpt.span, &construction.syntax.span))
    {
        return Err("reviewed search action construction leaves its reference or branch".into());
    }
    Ok(())
}

fn contains(outer: &Span, inner: &Span) -> bool {
    outer.start <= inner.start && inner.start < inner.end && inner.end <= outer.end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_action_source_rejects_modified_excerpt_and_mismatched_file() -> Result<(), String> {
        const TEXT: &str = "xAppAction::SelectDocument()y";
        let pin = SnippetPin {
            path: "src/search.rs",
            file_sha256: "fixed-file",
            start: 1,
            end: TEXT.len() - 1,
            sha256: "sha256:e5193a590105ea50170e965eeca7ba7a86e64d196d5edaa7536dd12880646a82",
        };
        let captured = snippet(&pin, &[("src/search.rs", "fixed-file", TEXT)])?;
        assert_eq!(captured.syntax.raw, "AppAction::SelectDocument()");
        assert!(snippet(&pin, &[("src/search.rs", "wrong-file", TEXT)]).is_err());
        assert!(
            snippet(
                &pin,
                &[(
                    "src/search.rs",
                    "fixed-file",
                    "xAppAction::SelectDocumenx()y"
                )]
            )
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn action_range_must_include_both_endpoints_and_nonempty_bytes() {
        let branch = Span { start: 10, end: 30 };
        assert!(contains(&branch, &Span { start: 10, end: 30 }));
        assert!(!contains(&branch, &Span { start: 9, end: 30 }));
        assert!(!contains(&branch, &Span { start: 10, end: 31 }));
        assert!(!contains(&branch, &Span { start: 10, end: 10 }));
    }
}
