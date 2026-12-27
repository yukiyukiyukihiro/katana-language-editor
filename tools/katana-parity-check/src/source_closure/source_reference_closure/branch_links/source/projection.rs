use super::super::{
    parsed::ParsedSource,
    test_support::{self, SupportSite},
};
use super::{
    BranchInput, InvalidEvidence, Qualification, Relation, byte_site::ByteSites, relation,
};
use crate::source_closure::static_command::ValidatedFamilyCd;

pub(in crate::source_closure::source_reference_closure::branch_links) struct PreparedProjection {
    source: Box<str>,
    support: SupportSite,
    sites: ByteSites,
}

fn qualification(
    input: &BranchInput,
    support: &SupportSite,
    site: Option<&crate::source_closure::requirement_reference_catalog::model::SyntaxEvidence>,
    execution: Option<(String, String)>,
) -> Qualification {
    if let Some((proof, outcome)) = execution {
        Qualification::ExecutionRequired { proof, outcome }
    } else if support.matches(&input.branch, &input.edge, site) {
        Qualification::TestSourceSupportOpen {
            proof: support.proof.clone(),
        }
    } else {
        Qualification::Open
    }
}

impl PreparedProjection {
    pub(in crate::source_closure::source_reference_closure::branch_links) fn new(
        checked: &ValidatedFamilyCd,
    ) -> Result<Self, InvalidEvidence> {
        let source = checked.file_current_source()?;
        let parsed = ParsedSource::parse(source)?;
        let support = test_support::from_parsed(&parsed)?;
        let sites = ByteSites::from_parsed(&parsed)?;
        Ok(Self {
            source: source.into(),
            support,
            sites,
        })
    }

    pub(in crate::source_closure::source_reference_closure::branch_links) fn project(
        &self,
        inputs: &[BranchInput],
        checked: &ValidatedFamilyCd,
        occurrence: &str,
    ) -> Result<Vec<Relation>, InvalidEvidence> {
        /* WHY: 純indexは同operationの完全一致bytesにだけ束縛し、認証/失敗をcacheしない。 */
        if checked.file_current_source()? != self.source.as_ref() {
            return Err(
                "branch projection source differs from immutable parsed input"
                    .to_owned()
                    .into(),
            );
        }
        self.project_verified(inputs, checked, occurrence)
    }

    fn project_verified(
        &self,
        inputs: &[BranchInput],
        checked: &ValidatedFamilyCd,
        occurrence: &str,
    ) -> Result<Vec<Relation>, InvalidEvidence> {
        let mut matcher = checked.file_open_view()?;
        let rows = inputs
            .iter()
            .map(|input| {
                let site = self.sites.get(&input.edge);
                let source = &self.sites.source_sha256;
                let execution = matcher.identity(&input.branch, &input.edge, site, source)?;
                let qualification = qualification(input, &self.support, site, execution);
                relation(input, occurrence, qualification)
            })
            .collect::<Result<Vec<_>, _>>()?;
        matcher.finish()?;
        Ok(rows)
    }
}
