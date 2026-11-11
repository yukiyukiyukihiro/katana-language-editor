use serde::{Deserialize, Serialize};

use super::super::generation::canonical;
use crate::source_closure::{
    fingerprint::sha256_hex,
    operational_input::FIXED_KATANA_REVISION,
    source_requirement_alias_ledger::{ALIAS_LEDGER, REQUIREMENTS},
};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Ledger {
    schema: String,
    rule_revision: String,
    fixed_revision: String,
    requirements_sha256: String,
    alias_ledger_sha256: String,
    entries: Vec<DisabledEntry>,
}

/* WHY: 完全な役割別 identity 契約が揃うまでは、非空 ledger 自体を型で拒否する。 */
#[derive(Debug, Deserialize, Serialize)]
enum DisabledEntry {}

pub(super) fn checker_owned() -> Ledger {
    Ledger {
        schema: "kle.semantic-selection-ledger.stage-a.v1".into(),
        rule_revision: super::model::RULE.into(),
        fixed_revision: FIXED_KATANA_REVISION.into(),
        requirements_sha256: sha256_hex(REQUIREMENTS.as_bytes()),
        alias_ledger_sha256: sha256_hex(ALIAS_LEDGER.as_bytes()),
        entries: Vec::new(),
    }
}

pub(super) fn verify(ledger: &Ledger) -> Result<(), String> {
    if canonical(ledger)? != canonical(&checker_owned())? {
        return Err("selection ledger differs from checker-owned closed empty ledger".into());
    }
    Ok(())
}
