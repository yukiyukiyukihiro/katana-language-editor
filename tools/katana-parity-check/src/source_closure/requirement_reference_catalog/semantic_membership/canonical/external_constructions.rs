use super::{ExternalSourceWitness, TypedIdentity, external_ui_dependency, identity};
use crate::source_closure::{
    operational_input::FIXED_KATANA_REVISION,
    requirement_reference_catalog::model::{Catalog, ReferenceForm},
};

const REQUIREMENTS: [&str; 2] = [
    "text.tab-not-editor-indent",
    "text.shift-tab-not-editor-unindent",
];
const EXPRESSION: &str = "EventFilter { tab: false }";

pub(in crate::source_closure::requirement_reference_catalog::semantic_membership::canonical) fn tab_filter_constructions(
    refs: &Catalog,
    external: Option<&ExternalSourceWitness>,
) -> Result<Vec<TypedIdentity>, String> {
    let Some(external) = external else {
        return Ok(Vec::new());
    };
    let Some(source) = external_ui_dependency::captured_tab_filter_construction(
        &external.lock,
        &external.archive,
    )?
    else {
        return Ok(Vec::new());
    };
    let mut facts = Vec::new();
    for row in &refs.rows {
        if REQUIREMENTS.contains(&row.requirement_id.as_str()) {
            let mut matching = row.occurrences.iter().filter(|occurrence| {
                occurrence.content == EXPRESSION && occurrence.form == ReferenceForm::CodeSpan
            });
            let occurrence = matching
                .next()
                .ok_or("reviewed Tab requirement lacks its constructor")?;
            if matching.next().is_some() {
                return Err("reviewed Tab requirement constructor is duplicated".into());
            }
            facts.push(typed_construction(row, occurrence, &source)?);
        }
    }
    Ok(facts)
}

fn typed_construction(
    row: &crate::source_closure::requirement_reference_catalog::model::RequirementRow,
    occurrence: &crate::source_closure::requirement_reference_catalog::model::Occurrence,
    source: &external_ui_dependency::RegistrySyntaxFact,
) -> Result<TypedIdentity, String> {
    Ok(TypedIdentity {
        origin: "fixed_katana_registry_dependency".into(),
        fixed_revision: FIXED_KATANA_REVISION.into(),
        path: source.path.clone(),
        file_sha256: source.file_sha256.clone(),
        row_identity: identity::digest("kle.stage-b.row-full-identity.v1", row)?,
        occurrence_identity: identity::digest(
            "kle.stage-b.occurrence-full-identity.v1",
            occurrence,
        )?,
        occurrence_ordinal: occurrence.ordinal,
        anchor: source.anchor.clone(),
    })
}
