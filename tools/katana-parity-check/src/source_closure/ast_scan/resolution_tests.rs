use std::collections::BTreeSet;
use std::path::Path;

use super::super::state::SourceClosureVisitor;
use crate::source_closure::scan_state::ScanState;

const CFG_FIXTURE: &str = r#"
#[cfg(unix)]
fn free() {}
#[cfg(windows)]
enum Kind {}
#[cfg(target_os = "macos")]
impl Kind {
    #[cfg(target_os = "linux")]
    fn method(&self) {}
}
mod inline {
    #[cfg(target_os = "windows")]
    fn nested() {}
}
"#;

#[test]
fn parsed_visitor_records_each_cfg_attribute_once_across_item_kinds() -> Result<(), String> {
    let state = scan_cfg_fixture()?;
    let cfg_edges = state
        .edges
        .iter()
        .filter(|edge| edge.kind == "cfg")
        .collect::<Vec<_>>();
    assert_eq!(cfg_edges.len(), 5);
    let spans = cfg_edges
        .iter()
        .map(|edge| edge.span.as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(spans.len(), cfg_edges.len());
    assert!(cfg_edges.iter().any(|edge| edge.from_symbol == "free"));
    assert!(cfg_edges.iter().any(|edge| edge.from_symbol == "Kind"));
    assert!(
        cfg_edges
            .iter()
            .any(|edge| edge.from_symbol.ends_with("method"))
    );
    assert!(
        cfg_edges
            .iter()
            .any(|edge| edge.from_symbol.ends_with("nested"))
    );
    Ok(())
}

fn scan_cfg_fixture() -> Result<ScanState, String> {
    let file = syn::parse_file(CFG_FIXTURE).map_err(|error| error.to_string())?;
    let root = Path::new(".");
    let current_path = root.join("src/lib.rs");
    let mut state = ScanState::default();
    let mut discovered = Vec::new();
    SourceClosureVisitor::new(
        root,
        &current_path,
        "src/lib.rs",
        &mut state,
        &mut discovered,
    )
    .scan_file(&file);
    Ok(state)
}
