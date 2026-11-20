use super::{model::SourceProgram, program, source::Sources, specs};

pub(super) fn derive(sources: &impl Sources) -> Result<Vec<SourceProgram>, String> {
    specs::all()
        .iter()
        .map(|spec| program::collect(sources, spec))
        .collect()
}
