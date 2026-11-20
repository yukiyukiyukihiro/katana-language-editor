mod command;
mod continuation;
mod owners;

#[derive(Clone, Copy)]
pub(super) struct ProgramSpec {
    pub(super) id: &'static str,
    pub(super) path: &'static str,
    pub(super) owner: &'static str,
    pub(super) implementation: Option<&'static str>,
    pub(super) method: &'static str,
    pub(super) signature: &'static str,
    pub(super) visibility: &'static str,
    pub(super) body_sha256: &'static str,
}

pub(super) fn all() -> Vec<ProgramSpec> {
    command::SPECS
        .iter()
        .chain(continuation::SPECS)
        .copied()
        .collect()
}

impl ProgramSpec {
    pub(super) fn resolved_owner(&self) -> Result<&'static str, String> {
        owners::OWNERS
            .iter()
            .find(|(id, _)| *id == self.id)
            .map(|(_, owner)| *owner)
            .ok_or_else(|| format!("unknown resolved source owner: {}", self.id))
    }
}

#[cfg(test)]
pub(super) fn find(id: &str) -> Result<ProgramSpec, String> {
    all()
        .into_iter()
        .find(|spec| spec.id == id)
        .ok_or_else(|| format!("unreviewed program: {id}"))
}
