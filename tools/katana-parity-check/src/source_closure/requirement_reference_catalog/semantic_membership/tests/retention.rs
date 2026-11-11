use super::super::{ledger, retention};
use super::baseline;

#[test]
fn retention_authenticates_real_baseline_and_all_ordered_records() -> Result<(), String> {
    let bytes = baseline()?;
    let source = retention::authenticate(&bytes)?;
    let retained = retention::build(&bytes)?;
    assert_eq!(retained.sets[0].pointer, "");
    assert_eq!(retained.sets[0].count, 1);
    for set in &retained.sets {
        assert_eq!(set.count, set.records.len());
        for record in &set.records {
            let value = source
                .pointer(&record.pointer)
                .ok_or("retained pointer missing")?;
            assert_eq!(
                record.record_sha256,
                super::super::identity::digest("kle.stage-a.retained-record.v1", value)?
            );
        }
    }
    assert_eq!(
        retained
            .sets
            .last()
            .ok_or("semantic retention missing")?
            .count,
        23
    );
    let mut changed = bytes.clone();
    changed.push(b' ');
    assert!(retention::build(&changed).is_err());
    Ok(())
}

#[test]
fn closed_empty_ledger_rejects_nonempty_and_self_authored_authority() -> Result<(), String> {
    let ledger = ledger::checker_owned();
    ledger::verify(&ledger)?;
    let original = serde_json::to_value(&ledger).map_err(|error| error.to_string())?;
    for entry in [
        serde_json::json!({}),
        serde_json::json!({"role":"implementation_membership"}),
    ] {
        let mut changed = original.clone();
        changed["entries"] = serde_json::json!([entry]);
        assert!(serde_json::from_value::<ledger::Ledger>(changed).is_err());
    }
    let mut changed = original.clone();
    changed["fixed_revision"] = serde_json::json!("attacker");
    let parsed: ledger::Ledger =
        serde_json::from_value(changed).map_err(|error| error.to_string())?;
    assert!(ledger::verify(&parsed).is_err());
    let mut changed = original;
    changed["reviewed"] = serde_json::json!(true);
    assert!(serde_json::from_value::<ledger::Ledger>(changed).is_err());
    Ok(())
}
