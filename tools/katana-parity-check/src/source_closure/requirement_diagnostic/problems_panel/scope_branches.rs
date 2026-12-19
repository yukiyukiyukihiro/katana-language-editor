use super::pins::SCOPE;
use crate::source_closure::{fingerprint::sha256_hex, model::BranchRecord};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct ScopeBranches {
    changed_guard: BranchEvidence,
    scope_write: BranchEvidence,
    active_tab: BranchEvidence,
    open_tabs: BranchEvidence,
}

#[derive(Serialize)]
struct BranchEvidence {
    branch_id: String,
    source_excerpt_sha256: String,
}

struct Pin {
    id: &'static str,
    symbol: &'static str,
    kind: &'static str,
    start: usize,
    end: usize,
    excerpt: &'static str,
}

const GUARD: Pin = Pin {
    id: "branch:sha256:26e1cff22e196d1b7603f767d973e944361fcdce46c94af5b7a9d6d878b3ee38",
    symbol: "impl::render_toggle",
    kind: "if",
    start: 29,
    end: 29,
    excerpt: "sha256:561b4fdbbf487d9f6e4cdc85e59424d12a1d9c9aed4d489187ed05de2ef50179",
};
const WRITE: Pin = Pin {
    id: "branch:sha256:4f9393651f9264d963f78755e50dc1a096d5388111c2603b073de8ea4880136d",
    symbol: "impl::render_toggle",
    kind: "if_then",
    start: 29,
    end: 31,
    excerpt: "sha256:9c21ae3e81d8d111b928d19f74f40a5362520c3057b16f5c075f8130a537163e",
};
const ACTIVE: Pin = Pin {
    id: "branch:sha256:a99d5cf408aab5cbe8af71fcbb9a0fa2fb406258581b84f8172aa77af0f7de9d",
    symbol: "impl::scope_from_label",
    kind: "if_then",
    start: 50,
    end: 52,
    excerpt: "sha256:c36c253fbceae1700a96b1f3f323f142508997d37c860511fd2ad269c6112906",
};
const OPEN: Pin = Pin {
    id: "branch:sha256:1858dd3a256f09d2f436609a8f49af6b0c3c5b4e71aef5dd6737d9920e2bf1c8",
    symbol: "impl::scope_from_label",
    kind: "if_else",
    start: 52,
    end: 54,
    excerpt: "sha256:eb70e10f3542f978cb2bc02e8e3d0fcb9e2176a0d60b276fba989d7c61f43106",
};

pub(super) fn capture(branches: &[BranchRecord]) -> Result<ScopeBranches, String> {
    Ok(ScopeBranches {
        changed_guard: select(branches, &GUARD)?,
        scope_write: select(branches, &WRITE)?,
        active_tab: select(branches, &ACTIVE)?,
        open_tabs: select(branches, &OPEN)?,
    })
}

fn select(branches: &[BranchRecord], pin: &Pin) -> Result<BranchEvidence, String> {
    let mut matches = branches.iter().filter(|row| {
        row.file == SCOPE
            && row.symbol == pin.symbol
            && row.kind == pin.kind
            && row.span.start_line == pin.start
            && row.span.end_line == pin.end
    });
    let row = matches
        .next()
        .ok_or_else(|| format!("diagnostics scope branch is missing: {}", pin.id))?;
    if matches.next().is_some()
        || row.branch_id != pin.id
        || row.source_excerpt_sha256 != pin.excerpt
        || sha256_hex(row.condition.as_bytes()) != pin.excerpt
    {
        return Err(format!(
            "diagnostics scope branch is ambiguous or changed: {}",
            pin.id
        ));
    }
    Ok(BranchEvidence {
        branch_id: row.branch_id.clone(),
        source_excerpt_sha256: row.source_excerpt_sha256.clone(),
    })
}

#[cfg(test)]
mod tests;
