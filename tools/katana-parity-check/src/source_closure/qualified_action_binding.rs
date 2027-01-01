use std::collections::BTreeMap;

use super::fingerprint::sha256_hex;
use super::qualified_action_resolution;
use super::scan_state::{ActionConstruction, ActionDefinition, ScanState};

const UI_SOURCE: &str = "crates/katana-ui/src/";
const UI_ROOT: &str = "crates/katana-ui/src/lib.rs";

pub(super) fn resolve(
    state: &mut ScanState,
    mut authenticated_bytes: impl FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<(), String> {
    if !state.action_constructions.iter().any(is_qualified) {
        return Ok(());
    }
    let sources = authenticated_top_level_sources(state, &mut authenticated_bytes)?;
    let definitions = &state.action_definitions;
    for construction in state
        .action_constructions
        .iter_mut()
        .filter(|site| is_qualified(site))
    {
        if let Some(path) =
            qualified_action_resolution::resolve(&sources, UI_ROOT, &construction.syntax_path)
            && matches_indexed_definition(definitions, construction, &path)
        {
            construction.unresolved_reason = None;
        }
    }
    Ok(())
}

fn authenticated_top_level_sources(
    state: &ScanState,
    authenticated_bytes: &mut impl FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<BTreeMap<String, syn::File>, String> {
    let mut sources = BTreeMap::new();
    let root_bytes = authenticated_bytes(UI_ROOT)?;
    if state
        .files
        .get(UI_ROOT)
        .is_some_and(|record| sha256_hex(&root_bytes) != record.sha256)
    {
        return Err(format!(
            "qualified action root differs from scanned bytes: {UI_ROOT}"
        ));
    }
    sources.insert(UI_ROOT.to_owned(), decode(UI_ROOT, root_bytes)?);
    for (path, record) in &state.files {
        if path == UI_ROOT || !is_top_level_source(path) {
            continue;
        }
        let bytes = authenticated_bytes(path)?;
        if sha256_hex(&bytes) != record.sha256 {
            return Err(format!(
                "qualified action source differs from scanned bytes: {path}"
            ));
        }
        sources.insert(path.clone(), decode(path, bytes)?);
    }
    Ok(sources)
}

fn is_qualified(site: &ActionConstruction) -> bool {
    site.file.starts_with(UI_SOURCE)
        && site.syntax_path.starts_with("crate::")
        && site.style != "macro"
        && site
            .unresolved_reason
            .as_deref()
            .is_some_and(|reason| reason.starts_with("qualified AppAction construction path `"))
}

fn is_top_level_source(path: &str) -> bool {
    path.strip_prefix(UI_SOURCE)
        .is_some_and(|name| name.ends_with(".rs") && !name.contains('/'))
}

fn matches_indexed_definition(
    definitions: &[ActionDefinition],
    site: &ActionConstruction,
    path: &str,
) -> bool {
    let Some(variant) = site.variant.as_deref() else {
        return false;
    };
    let mut matches = definitions
        .iter()
        .filter(|definition| definition.variant == variant);
    matches
        .next()
        .is_some_and(|definition| definition.file == path)
        && matches.next().is_none()
}

fn decode(path: &str, bytes: Vec<u8>) -> Result<syn::File, String> {
    let text = String::from_utf8(bytes)
        .map_err(|error| format!("qualified action source is not UTF-8 ({path}): {error}"))?;
    syn::parse_file(&text)
        .map_err(|error| format!("invalid qualified action source ({path}): {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qualified_resolution_requires_unchanged_indexed_source_and_skips_macros()
    -> Result<(), String> {
        let root = "pub mod state;";
        let source = "pub enum AppAction { CreateTabGroup }";
        let mut state = indexed_action_fixture(source);
        assert!(
            resolve(&mut state, |requested| Ok(if requested == UI_ROOT {
                root
            } else {
                "modified"
            }
            .as_bytes()
            .to_vec()))
            .is_err()
        );
        assert!(
            state
                .action_constructions
                .iter()
                .all(|site| site.unresolved_reason.is_some())
        );
        resolve(&mut state, |requested| {
            Ok(if requested == UI_ROOT { root } else { source }
                .as_bytes()
                .to_vec())
        })?;
        assert!(state.action_constructions[0].unresolved_reason.is_none());
        assert!(state.action_constructions[1].unresolved_reason.is_some());
        Ok(())
    }

    fn indexed_action_fixture(source: &str) -> ScanState {
        let path = format!("{UI_SOURCE}state.rs");
        let mut state = ScanState::default();
        state.record_file(path.clone(), sha256_hex(source.as_bytes()));
        state.record_action_definition(
            &path,
            "state",
            "enum".into(),
            "CreateTabGroup".into(),
            "variant".into(),
        );
        let site = ActionConstruction {
            file: format!("{UI_SOURCE}tree.rs"),
            symbol: "tree".into(),
            span: "construction".into(),
            syntax_path: "crate::state::AppAction::CreateTabGroup".into(),
            enum_name: "AppAction".into(),
            variant: Some("CreateTabGroup".into()),
            style: "call".into(),
            unresolved_reason: Some(
                "qualified AppAction construction path `fixture` is unresolved".into(),
            ),
            input_origin_candidates: Vec::new(),
        };
        state.record_action_construction(site.clone());
        state.record_action_construction(ActionConstruction {
            style: "macro".into(),
            ..site
        });
        state
    }
}
