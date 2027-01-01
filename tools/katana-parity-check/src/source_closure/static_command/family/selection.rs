use super::super::{
    model::{BindingPolicy, InventoryProducer, OrderPolicy},
    pins, selection,
    source::VerifiedSourceBytes,
};
use super::model::FamilySelection;

pub(super) fn derive(
    bytes: &VerifiedSourceBytes,
    inventory: Vec<InventoryProducer>,
) -> Result<FamilySelection, String> {
    let sites = selection::collect_sites_text(
        bytes.text(pins::CONTEXT)?,
        bytes.text(pins::KEYS)?,
        bytes.text(pins::SHORTCUTS)?,
        bytes.text(pins::OS_SETTINGS)?,
    )?;
    Ok(FamilySelection {
        binding_policy: BindingPolicy::CurrentOsOverrideReplacesDefaults,
        order_policy: OrderPolicy::DescendingMaxEffectivePlusSeparatedPartsThenInventoryOrder,
        requires_command_eligibility: true,
        inventory,
        sites,
    })
}
