use crate::search::workspace_content::WorkspaceContentOptions;

#[test]
fn constructor_default_and_all_builders_are_available() {
    const CONSTRUCTED: WorkspaceContentOptions = WorkspaceContentOptions::new();
    let default = WorkspaceContentOptions::default();
    assert_eq!(CONSTRUCTED, default);
    assert!(!default.case_sensitive);
    assert!(!default.whole_word);
    assert!(!default.regex);

    const CONFIGURED: WorkspaceContentOptions = WorkspaceContentOptions::new()
        .with_case_sensitive(true)
        .with_whole_word(true)
        .with_regex(true);
    let configured = CONFIGURED;
    assert!(configured.case_sensitive);
    assert!(configured.whole_word);
    assert!(configured.regex);
    assert_eq!(
        CONFIGURED
            .with_case_sensitive(false)
            .with_whole_word(false)
            .with_regex(false),
        default
    );
}
