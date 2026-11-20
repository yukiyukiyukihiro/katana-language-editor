use syn::spanned::Spanned as _;

use super::{
    model::SourceProgram,
    source::{self, Sources},
    specs::ProgramSpec,
};
use crate::source_closure::{fingerprint::sha256_raw_hex, source_anchor::typed_context};

mod declaration;
mod tree;

pub(super) fn collect(sources: &impl Sources, spec: &ProgramSpec) -> Result<SourceProgram, String> {
    let text = sources.text(spec.path)?;
    let ast = source::ast(sources, spec.path)?;
    let declaration = declaration::find(&ast, spec)?;
    declaration::verify(&ast, &declaration, spec)?;
    let owner = spec.resolved_owner()?;
    let method = ast.site(declaration.span, owner, "source_method")?;
    let body = ast.site(declaration.body.span(), owner, "source_method_body")?;
    let raw = text
        .get(body.bytes.start..body.bytes.end)
        .ok_or("invalid body span")?;
    if sha256_raw_hex(raw.trim().as_bytes()) != spec.body_sha256 {
        return Err(format!("reviewed complete body differs: {}", spec.id));
    }
    let typed_owner = declaration::typed_owner(typed_context::collect(text)?, &method, spec)?;
    Ok(SourceProgram {
        id: spec.id,
        method,
        signature: ast.site(declaration.signature.span(), owner, "source_signature")?,
        typed_owner,
        nodes: tree::collect(&ast, text, owner, declaration.body)?,
    })
}
