use super::fixture::{self, Case};
use crate::source_closure::fingerprint::sha256_hex;
use serde_json::Value;

#[test]
fn inspection_keeps_roles_order_and_rejects_foreign_parents() -> Result<(), String> {
    fixture::with_positive(check)
}

fn check(case: &Case<'_>) -> Result<(), String> {
    let binding = &case.fixture.binding;
    let before = binding.source_completeness_with_reference(case.reference)?;
    assert!(!before.is_empty());
    let report = case.reference.inspect_branches(binding)?;
    let json = serde_json::to_value(report).map_err(|e| e.to_string())?;
    assert_eq!(
        json["parents"]["source_sha256"],
        sha256_hex(&case.fixture.source_bytes)
    );
    assert_eq!(json["parents"]["t2_fingerprint"], binding.t2.fingerprint);
    assert_eq!(
        json["parents"]["structured_fingerprint"],
        binding.structured.fingerprint
    );
    assert_rows(case, &json)?;
    super::guards::check(case)?;
    let links = &case.reference.branch_links;
    for (name, sites) in [
        ("bound_commands", &links.command_sites),
        ("bound_handlers", &links.bound_handlers),
    ] {
        let actual = json[name].as_object().ok_or("missing bound sites")?;
        assert_eq!(actual.len(), sites.len());
        for (id, site) in sites {
            assert_eq!(actual[id]["occurrence"], site.occurrence);
            assert_eq!(actual[id]["qualification"]["status"], "execution_required");
        }
    }
    assert_eq!(
        before,
        binding.source_completeness_with_reference(case.reference)?
    );
    let mut foreign = binding.clone();
    foreign.t2.unbound_branches.swap(0, 1);
    assert!(case.reference.inspect_branches(&foreign).is_err());
    let Err(reason) = case.embedded.inspect_branches(binding) else {
        return Err("inspection admitted an embedded-only reference".into());
    };
    assert!(reason.contains("provided SDK"), "{reason}");
    Ok(())
}

fn assert_rows(case: &Case<'_>, json: &Value) -> Result<(), String> {
    let rows = json["unbound"].as_array().ok_or("missing unbound rows")?;
    let raw = &case.fixture.binding.structured.unbound_branches;
    assert_eq!(rows.len(), fixture::RAW_UNBOUND);
    let mut counts = std::collections::BTreeMap::new();
    for (ordinal, row) in rows.iter().enumerate() {
        assert_eq!(row["ordinal"], ordinal);
        assert_eq!(row["branch_id"], raw[ordinal].branch_id);
        let qualification = &row["qualification"];
        let status = qualification["status"].as_str().ok_or("missing role")?;
        *counts.entry(status).or_insert(0_usize) += 1;
        assert_eq!(
            row["occurrence_identity"].is_string(),
            status == "execution_required"
        );
        assert_eq!(
            qualification["outcome"].is_string(),
            status == "execution_required"
        );
        assert_eq!(
            qualification["proof"].is_string(),
            status != "unresolved_no_reviewed_relation"
        );
    }
    assert_eq!(counts.len(), 3);
    assert_eq!(counts["test_source_support_open"], fixture::SUPPORT_SITES);
    assert!(counts["unresolved_no_reviewed_relation"] > 0);
    assert_eq!(
        rows[fixture::execution(case)?]["qualification"]["status"],
        "execution_required"
    );
    assert_eq!(
        rows[fixture::support(case)?]["qualification"]["status"],
        "test_source_support_open"
    );
    eprintln!("source inspection (not execution): {counts:?}");
    Ok(())
}
