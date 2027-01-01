#![cfg(test)]

use super::source_reference::{assert_rejected, assert_valid};
use super::*;
use serde_json::Value;

type EdgePath = (usize, usize);

pub(super) fn reject_edge_mutations(
    fixture: &OpenFixture,
    binding: &CanonicalLeafBindingEvidence,
    context: &ValidationContext,
) -> Result<(), String> {
    assert_valid(fixture, binding, &fixture.source_bytes, context)?;
    let original = serde_json::to_value(binding).map_err(|e| e.to_string())?;
    let paths = edge_paths(&original)?;
    assert_roles(&original, &paths)?;
    for &(record, edge) in &paths {
        let mut changed = original.clone();
        let edges = changed["reference_closure"]["captured"]["records"][record]["edges"]
            .as_array_mut()
            .ok_or("missing edges")?;
        let before = edges.len();
        edges.remove(edge);
        assert_eq!(edges.len() + 1, before);
        reject_changed(fixture, context, changed)?;
    }
    reject_foreign(fixture, context, &original, paths[0])?;
    reject_duplicate(fixture, context, &original, &paths)
}

fn edge_paths(wire: &Value) -> Result<Vec<EdgePath>, String> {
    let rows = wire["reference_closure"]["captured"]["records"]
        .as_array()
        .ok_or("missing records")?;
    let mut paths = Vec::new();
    for (record, row) in rows.iter().enumerate() {
        for edge in 0..row["edges"].as_array().ok_or("missing edges")?.len() {
            paths.push((record, edge));
        }
    }
    assert_eq!(paths.len(), 12);
    Ok(paths)
}

fn edge(wire: &Value, (row, index): EdgePath) -> &Value {
    &wire["reference_closure"]["captured"]["records"][row]["edges"][index]
}

fn assert_roles(wire: &Value, paths: &[EdgePath]) -> Result<(), String> {
    let mut counts = [0; 4];
    for &path in paths {
        let role = &edge(wire, path)["role"];
        let index = match role.as_str() {
            Some("declaration_test_support") => 0,
            Some("shared_host_transport") => 2,
            Some("static_command_family_origin") => {
                assert_file_commands_origin(wire, path);
                3
            }
            _ if role.get("route_candidate").is_some() => 1,
            _ => return Err("unexpected reference role".into()),
        };
        counts[index] += 1;
    }
    assert_eq!(counts, [6, 1, 4, 1]);
    Ok(())
}

fn assert_file_commands_origin(wire: &Value, path: EdgePath) {
    let row = &wire["reference_closure"]["captured"]["records"][path.0];
    let source = "crates/katana-ui/src/state/command_inventory/file_commands.rs";
    assert_eq!(
        row["key"]["requirement_id"],
        "shortcut.command-inventory-family"
    );
    assert_eq!(row["key"]["short_reference"], source);
    assert_eq!(row["key"]["source_path"], source);
    let origin = edge(wire, path);
    assert_eq!(origin["evidence_path"], source);
    assert_eq!(origin["symbol"], "FileCommands::get");
}

fn reject_changed(
    fixture: &OpenFixture,
    context: &ValidationContext,
    wire: Value,
) -> Result<(), String> {
    let changed: CanonicalLeafBindingEvidence =
        serde_json::from_value(wire).map_err(|e| e.to_string())?;
    assert_rejected(
        fixture,
        &changed,
        &fixture.source_bytes,
        context,
        "reference closure differs",
        "reference closure differs",
    )
}

fn reject_foreign(
    fixture: &OpenFixture,
    context: &ValidationContext,
    original: &Value,
    (row, index): EdgePath,
) -> Result<(), String> {
    let mut changed = original.clone();
    let symbol =
        &mut changed["reference_closure"]["captured"]["records"][row]["edges"][index]["symbol"];
    assert_ne!(*symbol, Value::String("foreign-contract-edge".into()));
    *symbol = Value::String("foreign-contract-edge".into());
    assert_eq!(edge_paths(&changed)?.len(), edge_paths(original)?.len());
    reject_changed(fixture, context, changed)
}

fn reject_duplicate(
    fixture: &OpenFixture,
    context: &ValidationContext,
    original: &Value,
    paths: &[EdgePath],
) -> Result<(), String> {
    let mut changed = original.clone();
    let (row, index) = paths[1];
    let duplicate = edge(original, paths[0]).clone();
    assert_ne!(edge(original, paths[1]), &duplicate);
    changed["reference_closure"]["captured"]["records"][row]["edges"][index] = duplicate;
    assert_eq!(edge_paths(&changed)?.len(), paths.len());
    reject_changed(fixture, context, changed)
}
