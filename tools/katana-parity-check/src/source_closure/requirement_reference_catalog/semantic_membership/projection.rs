use super::super::model::{Catalog, Occurrence, RequirementRow, SelectionOutcome};
use super::{
    identity,
    model::{
        Basis, Membership, OccurrenceMemberships, OpenObligation, RequirementMemberships, Role,
        Target,
    },
};
use crate::source_closure::fixed_reference::SdkSourceRoot;

pub(super) fn rows(
    catalog: &Catalog,
    sdk: &SdkSourceRoot,
) -> Result<Vec<RequirementMemberships>, String> {
    catalog
        .rows
        .iter()
        .map(|row| row_memberships(row, sdk))
        .collect()
}

fn row_memberships(
    row: &RequirementRow,
    sdk: &SdkSourceRoot,
) -> Result<RequirementMemberships, String> {
    Ok(RequirementMemberships {
        requirement_id: row.requirement_id.clone(),
        row_identity_sha256: identity::digest("kle.stage-a.row.v1", row)?,
        occurrences: row
            .occurrences
            .iter()
            .map(|item| occurrence(item, sdk))
            .collect::<Result<_, _>>()?,
    })
}

fn occurrence(item: &Occurrence, sdk: &SdkSourceRoot) -> Result<OccurrenceMemberships, String> {
    let candidate_identity_sha256 = item
        .candidates
        .iter()
        .map(|candidate| identity::candidate(candidate, sdk))
        .collect::<Result<Vec<_>, _>>()?;
    let mut result = OccurrenceMemberships {
        ordinal: item.ordinal,
        occurrence_identity_sha256: identity::digest("kle.stage-a.occurrence.v1", item)?,
        ordered_candidate_set_sha256: identity::digest(
            "kle.stage-a.ordered-candidates.v1",
            &item.candidates,
        )?,
        candidate_identity_sha256,
        targets: Vec::new(),
        open_obligations: vec![OpenObligation::BehaviorAndExecutionNotProven],
    };
    let (targets, selection_obligations) =
        selection_membership(item, sdk, &result.candidate_identity_sha256)?;
    result.targets = targets;
    result.open_obligations.extend(selection_obligations);
    if !item.unresolved.is_empty() {
        result
            .open_obligations
            .push(OpenObligation::InheritedUnresolvedRetained);
    }
    Ok(result)
}

type SelectionMembership = (Vec<Membership>, Vec<OpenObligation>);

fn selection_membership(
    item: &Occurrence,
    sdk: &SdkSourceRoot,
    candidate_identities: &[String],
) -> Result<SelectionMembership, String> {
    let mut obligations = Vec::new();
    let targets = match item.selection {
        SelectionOutcome::FileOnly => vec![file_membership(
            item.file
                .as_ref()
                .ok_or("file-only occurrence lacks file identity")?,
            sdk,
        )?],
        SelectionOutcome::FileLineRange => vec![line_range_membership(item, sdk)?],
        SelectionOutcome::FileSet => item
            .authenticated_files()
            .map(|file| file_membership(file, sdk))
            .collect::<Result<Vec<_>, _>>()?,
        SelectionOutcome::UniqueSyntacticCandidate => {
            vec![unique_candidate_membership(item, candidate_identities)?]
        }
        SelectionOutcome::MultipleCandidates => {
            obligations.extend([
                OpenObligation::AmbiguousReference,
                OpenObligation::ReviewedSelectionAbsent,
            ]);
            Vec::new()
        }
        SelectionOutcome::NoCandidate | SelectionOutcome::Unsupported => {
            obligations.push(OpenObligation::UnsupportedOrMissingReference);
            Vec::new()
        }
    };
    Ok((targets, obligations))
}

fn file_membership(
    file: &super::super::model::FileIdentity,
    sdk: &SdkSourceRoot,
) -> Result<Membership, String> {
    if crate::source_closure::fingerprint::sha256_hex(&sdk.read(&file.path)?) != file.sha256 {
        return Err("membership file differs from fixed SDK".into());
    }
    Ok(Membership {
        role: Role::File,
        basis: Basis::AuthenticatedFileSourceOnly,
        target: Target::File {
            identity: file.clone(),
        },
    })
}

fn line_range_membership(item: &Occurrence, sdk: &SdkSourceRoot) -> Result<Membership, String> {
    let range = item
        .line_range
        .as_ref()
        .ok_or("line range occurrence lacks source evidence")?;
    let bytes = sdk.read(&range.file.path)?;
    let source = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    if item.file.as_ref() != Some(&range.file)
        || crate::source_closure::fingerprint::sha256_hex(&bytes) != range.file.sha256
        || super::super::line_ranges::capture(
            &range.file,
            source,
            range.first_line,
            range.last_line,
        )
        .as_ref()
            != Some(range)
    {
        return Err("line range membership differs from fixed SDK".into());
    }
    Ok(Membership {
        role: Role::SourceLineRange,
        basis: Basis::AuthenticatedLineRange,
        target: Target::LineRange {
            identity: range.clone(),
        },
    })
}

fn unique_candidate_membership(
    item: &Occurrence,
    candidate_identities: &[String],
) -> Result<Membership, String> {
    if item.candidates.len() != 1 {
        return Err("unique occurrence does not contain exactly one candidate".into());
    }
    Ok(Membership {
        role: identity::role(&item.candidates[0]),
        basis: Basis::UniqueSyntacticSourceOnly,
        target: Target::Local {
            candidate_index: 0,
            identity_sha256: candidate_identities[0].clone(),
        },
    })
}
