use super::*;

pub(super) fn assert_output(
    output: &Value,
    report: &StructuredLeafCandidatesReport,
    sources: &[(&str, &str, &str)],
) -> Result<(), String> {
    let matched = ids(output, "matched_by_tab_selector")?;
    let not_evaluated = ids(output, "not_evaluated")?;
    let all: BTreeSet<_> = report
        .candidates
        .iter()
        .map(|candidate| candidate.identity_fingerprint.as_str())
        .collect();
    assert_eq!(report.candidates.len(), 182);
    assert_eq!(all.len(), 182);
    assert_eq!(matched.len(), 22);
    assert_eq!(matched, selected_ids(report, sources)?);
    assert!(matched.is_disjoint(&not_evaluated));
    assert_eq!(
        matched
            .union(&not_evaluated)
            .copied()
            .collect::<BTreeSet<_>>(),
        all
    );
    assert_diagnostic_shape(output, &report.fingerprint)
}

pub(super) fn selected_ids<'a>(
    report: &'a StructuredLeafCandidatesReport,
    sources: &[(&str, &str, &str)],
) -> Result<BTreeSet<&'a str>, String> {
    Ok(reviewed_popup_candidates(report, sources)?
        .into_iter()
        .chain(reviewed_tab_menu_candidates(report, sources)?)
        .chain(reviewed_tab_activation_candidates(report, sources)?)
        .chain(reviewed_tab_drag_candidates(report, sources)?)
        .map(|candidate| candidate.identity_fingerprint.as_str())
        .collect())
}

pub(super) fn assert_diagnostic_shape(output: &Value, fingerprint: &str) -> Result<(), String> {
    let fields = output
        .as_object()
        .ok_or("source selection must be an object")?;
    assert_eq!(fields.len(), 7);
    assert_eq!(
        output["schema"],
        "kle.reviewed-source-selection-diagnostic.v1"
    );
    assert_eq!(output["source_candidates_fingerprint"], fingerprint);
    assert_eq!(output["diagnostic_only"], true);
    assert_eq!(output["execution_performed"], false);
    assert_eq!(output["passing_claimed"], false);
    assert!(serde_json::from_value::<GenericInteractionMapping>(output.clone()).is_err());
    Ok(())
}

pub(super) fn ids<'a>(output: &'a Value, field: &str) -> Result<BTreeSet<&'a str>, String> {
    let list = output[field]
        .as_array()
        .ok_or("missing source candidate ID list")?;
    let ids = list
        .iter()
        .map(|id| id.as_str().ok_or("non-string ID"))
        .collect::<Result<BTreeSet<_>, _>>()?;
    assert_eq!(ids.len(), list.len());
    Ok(ids)
}
