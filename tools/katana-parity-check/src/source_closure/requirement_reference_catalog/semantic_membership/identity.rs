use serde::Serialize;

use super::super::{
    generation::canonical,
    model::{Candidate, DeclarationKind, ImplContext, SyntaxEvidence},
};
use super::model::Role;
use crate::source_closure::{fingerprint::sha256_hex, fixed_reference::SdkSourceRoot};

pub(super) fn digest<T: Serialize>(domain: &str, value: &T) -> Result<String, String> {
    let mut bytes = domain.as_bytes().to_vec();
    bytes.push(0);
    bytes.extend(canonical(value)?);
    Ok(sha256_hex(&bytes))
}

pub(super) fn role(candidate: &Candidate) -> Role {
    match candidate.kind {
        DeclarationKind::TraitMethod => Role::Signature,
        DeclarationKind::ImplMethod => Role::Implementation,
        DeclarationKind::FreeFunction => Role::FreeFunction,
        DeclarationKind::TestDeclaration => Role::TestDeclaration,
        DeclarationKind::EnumVariant => Role::EnumVariant,
        DeclarationKind::StructDeclaration => Role::StructDeclaration,
    }
}

pub(super) fn candidate(candidate: &Candidate, sdk: &SdkSourceRoot) -> Result<String, String> {
    let bytes = sdk.read(&candidate.path)?;
    if sha256_hex(&bytes) != candidate.file_sha256 {
        return Err("membership candidate file differs from fixed SDK".into());
    }
    evidence(
        &bytes,
        &SyntaxEvidence {
            raw: candidate.raw.clone(),
            span: candidate.span.clone(),
            sha256: candidate.node_sha256.clone(),
        },
    )?;
    for ancestor in &candidate.ancestors {
        evidence(&bytes, &ancestor.evidence)?;
        if let Some(context) = &ancestor.impl_context {
            implementation(&bytes, context)?;
        }
    }
    if let Some(context) = &candidate.impl_context {
        implementation(&bytes, context)?;
    }
    digest("kle.stage-a.local-full-identity.v1", candidate)
}

fn evidence(bytes: &[u8], value: &SyntaxEvidence) -> Result<(), String> {
    if bytes.get(value.span.start..value.span.end) != Some(value.raw.as_bytes())
        || sha256_hex(value.raw.as_bytes()) != value.sha256
    {
        return Err("membership syntax evidence differs from fixed SDK bytes".into());
    }
    Ok(())
}

fn implementation(bytes: &[u8], context: &ImplContext) -> Result<(), String> {
    evidence(bytes, &context.evidence)?;
    evidence(bytes, &context.self_type)?;
    for value in [
        &context.trait_path,
        &context.generics,
        &context.where_clause,
    ]
    .into_iter()
    .flatten()
    {
        evidence(bytes, value)?;
    }
    Ok(())
}
