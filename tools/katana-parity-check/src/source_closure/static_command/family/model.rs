use std::collections::BTreeMap;

use serde::Serialize;

use super::super::model::{
    BindingPolicy, FixedAstSite, InventoryProducer, OrderPolicy, RawT3RouteRef, RequirementRef,
    SourceParents,
};
use super::{eligibility::Eligibility, inputs::FamilySourceBundle, specs::FileCommandKey};

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum AbStage {
    InputsAndRegistrationsOnly,
}

#[derive(Serialize)]
pub(in super::super) struct FamilyAbSource {
    pub(super) schema: &'static str,
    pub(super) stage: AbStage,
    pub(super) execution_performed: bool,
    pub(super) profile_authenticated: bool,
    pub(super) terminal_proof_complete: bool,
    pub(super) parents: FamilyParents,
    pub(super) bundle: FamilySourceBundle,
    pub(super) commands: Vec<CommandEligibility>,
    pub(super) selection: FamilySelection,
    pub(super) legacy_owner_links: Vec<FixedAstSite>,
    pub(super) identity: String,
}

#[derive(Serialize)]
pub(super) struct FamilyParents {
    pub(super) legacy: SourceParents,
    pub(super) requirement: RequirementRef,
    pub(super) final_source_sha256: String,
    pub(super) final_branch_sha256: String,
    pub(super) manifest_sha256: String,
    pub(super) raw_t2_sha256: String,
    pub(super) raw_t3_sha256: String,
    pub(super) structured_sha256: String,
    pub(super) raw_file_routes_sha256: String,
    pub(super) legacy_raw_routes: Vec<RawT3RouteRef>,
}

#[derive(Serialize)]
pub(super) struct CommandEligibility {
    pub(super) key: FileCommandKey,
    pub(super) producer_index: usize,
    pub(super) inventory_index: usize,
    pub(super) eligibility: Eligibility,
    pub(super) predicate: FixedAstSite,
}

#[derive(Serialize)]
pub(super) struct FamilySelection {
    pub(super) binding_policy: BindingPolicy,
    pub(super) order_policy: OrderPolicy,
    pub(super) requires_command_eligibility: bool,
    pub(super) inventory: Vec<InventoryProducer>,
    pub(super) sites: BTreeMap<&'static str, Vec<FixedAstSite>>,
}
