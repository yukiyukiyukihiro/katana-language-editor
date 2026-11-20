use super::{TypedAnchor, ValidationContext};
use std::{collections::BTreeMap, sync::Arc};

pub(super) type SourceIndex<'a> = BTreeMap<&'a str, (&'a str, Arc<[TypedAnchor]>)>;

pub(super) fn build_source_index<'a>(
    sources: &[(&'a str, &'a str, &'a str)],
    context: &ValidationContext,
) -> Result<SourceIndex<'a>, String> {
    let mut index = BTreeMap::new();
    for &(path, hash, text) in sources {
        index.insert(path, (hash, context.typed_anchors(text)?));
    }
    Ok(index)
}
