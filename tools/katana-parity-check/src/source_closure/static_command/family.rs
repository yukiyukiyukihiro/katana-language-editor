use super::source::VerifiedSourceBytes;
use crate::source_closure::fixed_reference::SdkSourceRoot;

mod cd;
mod eligibility;
mod identity;
mod inputs;
mod model;
mod ownership;
mod parents;
mod pins;
mod registration;
mod selection;
mod specs;

pub(in crate::source_closure) use cd::{
    ValidatedFamilyCd, derive_embedded as derive_family_embedded, derive_sdk as derive_family_sdk,
};
pub(in crate::source_closure) use inputs::FamilySourceBundle;
pub(super) use model::FamilyAbSource;
pub(in crate::source_closure) use parents::FamilyContext;

pub(super) struct ValidatedFamilyAb {
    evidence: FamilyAbSource,
}

impl ValidatedFamilyAb {
    pub(super) fn evidence(&self) -> &FamilyAbSource {
        &self.evidence
    }
}

pub(super) fn derive_sdk(
    sdk: &SdkSourceRoot,
    context: &FamilyContext<'_>,
) -> Result<ValidatedFamilyAb, String> {
    let bundle = FamilySourceBundle::capture(sdk)?;
    let validated = derive_embedded(bundle, context)?;
    validated.evidence.bundle.require_sdk(sdk)?;
    Ok(validated)
}

pub(super) fn derive_embedded(
    bundle: FamilySourceBundle,
    context: &FamilyContext<'_>,
) -> Result<ValidatedFamilyAb, String> {
    let bytes = bundle.verify(context.sources)?;
    let parents = parents::derive(context, &bytes, &bundle)?;
    let mut evidence = collect(bundle, &bytes, parents)?;
    evidence.identity = identity::family(&evidence)?;
    Ok(ValidatedFamilyAb { evidence })
}

fn collect(
    bundle: FamilySourceBundle,
    bytes: &VerifiedSourceBytes,
    parents: model::FamilyParents,
) -> Result<FamilyAbSource, String> {
    let inventory = super::registration::derive(bytes)?;
    let commands = registration::collect(
        bytes.text(super::pins::FILE_COMMANDS)?,
        super::registration::file_commands(&inventory)?,
    )?;
    let selection = selection::derive(bytes, inventory)?;
    Ok(FamilyAbSource {
        schema: "kle.file-command-family-ab-source.v1",
        stage: model::AbStage::InputsAndRegistrationsOnly,
        execution_performed: false,
        profile_authenticated: false,
        terminal_proof_complete: false,
        parents,
        bundle,
        commands,
        selection,
        legacy_owner_links: super::owners::derive(bytes)?,
        identity: String::new(),
    })
}

#[cfg(test)]
mod tests;
