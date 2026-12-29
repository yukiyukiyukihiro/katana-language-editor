use super::super as legacy;
use super::{FamilyContext, FamilySourceBundle, ValidatedFamilyAb};
use crate::source_closure::fixed_reference::SdkSourceRoot;

mod branch_view;
mod continuations;
mod dispatch;
mod handlers;
mod links;
mod model;
mod obligations;
mod owners;
mod program;
mod source;
mod specs;
#[cfg(test)]
mod tests;

use model::FamilyCdSource;

const SAVE_COMMAND_INDEX: usize = 3;

pub(in crate::source_closure) struct ValidatedFamilyCd {
    evidence: FamilyCdSource,
    dispatch_sites: Vec<[dispatch::scope::DispatchSite; 2]>,
    workspace_sites: Vec<[dispatch::scope::DispatchSite; 2]>,
}

impl ValidatedFamilyCd {
    pub(in crate::source_closure) fn input_json(&self) -> Result<String, String> {
        serde_json::to_string(&self.evidence.ab.bundle).map_err(|error| error.to_string())
    }

    pub(in crate::source_closure) fn proof_json(&self) -> Result<String, String> {
        let value = serde_json::to_value(&self.evidence).map_err(|error| error.to_string())?;
        serde_json::to_string(&value).map_err(|error| error.to_string())
    }

    #[cfg(test)]
    pub(super) fn evidence(&self) -> &FamilyCdSource {
        &self.evidence
    }
}

pub(in crate::source_closure) fn derive_sdk(
    sdk: &SdkSourceRoot,
    context: &FamilyContext<'_>,
) -> Result<ValidatedFamilyCd, String> {
    let ab = super::derive_sdk(sdk, context)?;
    let result = finish(ab)?;
    result.evidence.ab.bundle.require_sdk(sdk)?;
    Ok(result)
}

pub(in crate::source_closure) fn derive_embedded(
    bundle: FamilySourceBundle,
    context: &FamilyContext<'_>,
) -> Result<ValidatedFamilyCd, String> {
    finish(super::derive_embedded(bundle, context)?)
}

fn finish(ab: ValidatedFamilyAb) -> Result<ValidatedFamilyCd, String> {
    let sources = source::VerifiedPrograms::new(&ab.evidence().bundle)?;
    let owner_links = owners::derive(&sources)?;
    let programs = handlers::derive(&sources)?;
    let (commands, dispatch_sites) = dispatch::derive(&sources, &programs)?;
    let links = links::derive(&programs)?;
    dispatch::routes::require(&commands, &programs, &links)?;
    let continuations = continuations::derive(&programs, &links)?;
    let save = save_route(&sources, &commands)?;
    let workspace_sites = dispatch::workspace::capture(&sources, &programs, &links)?;
    drop(sources);
    let mut evidence = FamilyCdSource {
        schema: "kle.file-command-family-cd-source.v1",
        ab: ab.evidence,
        commands,
        programs,
        owner_links,
        links,
        continuations,
        legacy_save: save,
        identity: String::new(),
    };
    evidence.identity = digest(&evidence)?;
    Ok(ValidatedFamilyCd {
        evidence,
        dispatch_sites,
        workspace_sites,
    })
}

fn save_route(
    sources: &source::VerifiedPrograms<'_>,
    commands: &[model::CommandProgram],
) -> Result<legacy::model::SaveRouteProof, String> {
    let save = commands
        .get(SAVE_COMMAND_INDEX)
        .ok_or("missing Save source program")?;
    legacy::save_route::derive(&sources.legacy, &save.registration)
}

fn digest(evidence: &FamilyCdSource) -> Result<String, String> {
    super::identity::digest(&(
        evidence.schema,
        &evidence.ab,
        &evidence.commands,
        &evidence.programs,
        &evidence.owner_links,
        &evidence.links,
        &evidence.continuations,
        &evidence.legacy_save,
    ))
}
