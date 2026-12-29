use super::*;

pub(super) fn scan_tab_group_menu() -> Result<ScanState, Box<dyn std::error::Error>> {
    let sdk = SdkSourceRoot::open_default()?;
    let source = sdk.read(TAB_GROUP_MENU_SOURCE_PATH)?;
    let source_text = std::str::from_utf8(&source)?;
    let file = syn::parse_file(source_text)?;
    let current_path = Path::new(TAB_GROUP_MENU_SOURCE_PATH);
    let mut state = ScanState::default();
    let mut discovered = Vec::new();

    SourceClosureVisitor::new(
        Path::new("."),
        current_path,
        TAB_GROUP_MENU_SOURCE_PATH,
        &mut state,
        &mut discovered,
    )
    .scan_file(&file);
    Ok(state)
}
pub(super) fn assert_tab_group_menu_actions(
    state: &ScanState,
) -> Result<(), Box<dyn std::error::Error>> {
    assert_tab_group_candidate_count(state);
    const EXPECTED: &[(&str, &str, usize)] = &[
        ("CreateTabGroupMany", "impl::handle_create_group_click", 55),
        ("CreateTabGroup", "impl::handle_create_group_click", 63),
        ("AddTabsToGroup", "impl::handle_add_to_group_click", 85),
        ("AddTabToGroup", "impl::handle_add_to_group_click", 92),
    ];
    for &(variant, symbol, line) in EXPECTED {
        let candidate = state
            .action_constructions
            .iter()
            .find(|candidate| candidate.variant.as_deref() == Some(variant))
            .ok_or_else(|| format!("missing action candidate {variant}"))?;
        assert_eq!(candidate.file, TAB_GROUP_MENU_SOURCE_PATH);
        assert_eq!(candidate.symbol, symbol);
        assert!(
            candidate
                .span
                .starts_with(&format!("katana:{TAB_GROUP_MENU_SOURCE_PATH}:{line}:")),
            "candidate {variant} has unexpected span {}",
            candidate.span
        );
    }
    Ok(())
}
pub(super) fn assert_tab_group_candidate_count(state: &ScanState) {
    let candidates = state
        .action_constructions
        .iter()
        .map(|candidate| {
            (
                candidate.file.as_str(),
                candidate.variant.as_deref(),
                candidate.symbol.as_str(),
                candidate.span.as_str(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        candidates.len(),
        4,
        "unexpected action candidate set: {candidates:?}"
    );
}
pub(super) fn assert_sources_are_documented_and_sdk_authenticated(
    paths: &[&str],
    requirement_marker: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let manifest: serde_json::Value = serde_json::from_str(ROOT_MANIFEST)?;
    let roots = manifest["file_roots"]
        .as_array()
        .ok_or("source-root manifest file_roots is missing")?;
    let sdk = SdkSourceRoot::open_default()?;

    if let Some(marker) = requirement_marker {
        assert!(REQUIREMENTS.contains(marker));
    }
    for &path in paths {
        assert!(REQUIREMENTS.contains(path), "requirements omit {path}");
        assert!(
            SOURCE_UNIVERSE.contains(path),
            "source universe omits {path}"
        );
        assert!(
            roots.iter().any(|root| root.as_str() == Some(path)),
            "file_roots omits exact path {path}"
        );
        let bytes = sdk.read(path)?;
        syn::parse_file(std::str::from_utf8(&bytes)?)?;
    }
    Ok(())
}
pub(super) fn assert_each_source_omission_is_rejected(
    paths: &[&str],
) -> Result<(), Box<dyn std::error::Error>> {
    let fixture = FixtureBuilder::root()?;
    let resolved = paths
        .iter()
        .copied()
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    write_group_handler_fixtures(fixture.path(), &resolved)?;
    validate_documented_paths(SOURCE_UNIVERSE.as_bytes(), fixture.path(), &resolved)?;

    for missing in &resolved {
        let mut incomplete = resolved.clone();
        assert!(incomplete.remove(missing));
        assert!(
            matches!(
                validate_documented_paths(
                    SOURCE_UNIVERSE.as_bytes(), fixture.path(), &incomplete
                ),
                Err(error) if error.contains(missing)
            ),
            "validator did not identify omitted path {missing}"
        );
    }
    Ok(())
}
pub(super) fn write_group_handler_fixtures(
    root: &std::path::Path,
    paths: &BTreeSet<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    for path in paths {
        let file = root.join(path);
        fs::create_dir_all(file.parent().ok_or("group source has no parent")?)?;
        fs::write(&file, "pub struct GroupHandlerFixture;\n")?;
        assert!(file.is_file(), "fixture source is not a file: {path}");
    }
    Ok(())
}
