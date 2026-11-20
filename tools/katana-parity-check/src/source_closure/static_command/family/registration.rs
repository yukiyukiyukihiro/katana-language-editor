use super::super::{
    ast::checked_tokens,
    model::{FixedAstSite, OrderedRegistration},
    pins,
};
use super::{
    eligibility::Eligibility,
    model::CommandEligibility,
    ownership,
    specs::{self, Specification},
};
use crate::source_closure::fingerprint::sha256_hex;

pub(super) fn collect(
    text: &str,
    registrations: &[OrderedRegistration],
) -> Result<Vec<CommandEligibility>, String> {
    ownership::verify(text)?;
    if registrations.len() != specs::COMMAND_COUNT {
        return Err("family registration count differs".into());
    }
    registrations
        .iter()
        .zip(&specs::SPECIFICATIONS)
        .enumerate()
        .map(|(index, (entry, spec))| command(text, entry, spec, index))
        .collect()
}

fn command(
    text: &str,
    entry: &OrderedRegistration,
    spec: &Specification,
    index: usize,
) -> Result<CommandEligibility, String> {
    verify_entry(text, entry, spec, index)?;
    for (name, expected) in spec.fields() {
        checked_tokens(field(text, entry, name)?, &expected, name)?;
    }
    let eligibility = Eligibility::parse(field(text, entry, "is_available")?)?;
    if eligibility != spec.eligibility {
        return Err("command eligibility differs".into());
    }
    Ok(CommandEligibility {
        key: spec.key,
        producer_index: index,
        inventory_index: entry.inventory_index,
        eligibility,
        predicate: entry
            .fields
            .get("is_available")
            .ok_or("missing availability")?
            .clone(),
    })
}

fn verify_entry(
    text: &str,
    entry: &OrderedRegistration,
    spec: &Specification,
    index: usize,
) -> Result<(), String> {
    if entry.id != spec.id
        || entry.producer_index != index
        || entry.inventory_index != specs::FILE_INVENTORY_OFFSET + index
        || entry.fields.len() != specs::FIELD_COUNT
    {
        return Err("foreign or reordered family registration".into());
    }
    let construction = &entry.construction_item;
    source_slice(text, construction)?;
    if construction.node_kind != "command_inventory_item"
        || entry.fields.values().any(|field| {
            field.node_kind != "field_expression"
                || field.bytes.start < construction.bytes.start
                || field.bytes.end > construction.bytes.end
        })
    {
        return Err("foreign field kind or construction parent".into());
    }
    Ok(())
}

fn field<'a>(text: &'a str, entry: &OrderedRegistration, name: &str) -> Result<&'a str, String> {
    let site = entry
        .fields
        .get(name)
        .ok_or_else(|| format!("missing family field: {name}"))?;
    source_slice(text, site)
}

pub(super) fn source_slice<'a>(text: &'a str, site: &FixedAstSite) -> Result<&'a str, String> {
    let raw = text
        .get(site.bytes.start..site.bytes.end)
        .ok_or("invalid field source span")?;
    if site.path != pins::FILE_COMMANDS
        || site.file_sha256 != sha256_hex(text.as_bytes())
        || site.excerpt_sha256 != sha256_hex(raw.as_bytes())
        || site.resolved_owner != "FileCommands::get"
    {
        return Err("foreign field owner/hash/span".into());
    }
    Ok(raw)
}
