use super::super::{
    model::{FileIdentity, Occurrence, ReferenceKind, RequirementRow},
    selection,
    sources::SourceIndex,
};
use crate::source_closure::fingerprint::sha256_hex;

const REQUIREMENT: &str = "document.multi-tab-state";
const SOURCE_ANCHOR_ORDINAL: usize = 10;
const COMPANION_ORDINAL: usize = 12;
const ROW_SHA256: &str = "sha256:d0fbaa4c8690d4008ae6a1d42e11a3c321e57418d0e7ab500985be614530174c";
const SOURCE_PATH: &str = "crates/katana-ui/src/app/image_document.rs";
const SOURCE_SHA256: &str =
    "sha256:627b80a54c1747cb3fc0f5ecb522b6918811b266ebdb5aa2f3f235bc6c2c5e99";

pub(super) fn select(row: &mut RequirementRow, sources: &SourceIndex) -> Result<(), String> {
    if row.requirement_id != REQUIREMENT {
        return Ok(());
    }
    if sha256_hex(row.raw_row.as_bytes()) != ROW_SHA256 {
        return Err("reviewed document image requirement row differs".into());
    }
    let (file, symbol) = reviewed_occurrences(&mut row.occurrences)?;
    let Some(file) = file else {
        return Ok(());
    };
    let source = sources
        .get(&file.path)
        .ok_or("reviewed image document source is missing")?;
    if file.path != SOURCE_PATH || file.sha256 != SOURCE_SHA256 || source.sha256 != SOURCE_SHA256 {
        return Err("reviewed image document source identity differs".into());
    }
    selection::select_row_symbol(symbol, file, &source.declarations);
    Ok(())
}

fn reviewed_occurrences(
    items: &mut [Occurrence],
) -> Result<(Option<&FileIdentity>, &mut Occurrence), String> {
    let (before, tail) = items
        .split_at_mut_checked(COMPANION_ORDINAL)
        .ok_or("document image reference is missing")?;
    let anchor = before
        .get(SOURCE_ANCHOR_ORDINAL)
        .ok_or("document image reference anchor is missing")?;
    let symbol = tail
        .first_mut()
        .ok_or("document image companion symbol is missing")?;
    if anchor.kind != ReferenceKind::FileAndSymbol
        || anchor.content
            != "crates/katana-ui/src/app/image_document.rs:ImageDocumentOps::load_or_create"
        || symbol.kind != ReferenceKind::Symbol
        || symbol.content != "ImageDocumentOps::replacement_for_unloaded"
    {
        return Err("reviewed document image references differ".into());
    }
    Ok((anchor.file.as_ref(), symbol))
}
