use std::collections::BTreeMap;

use syn::spanned::Spanned as _;

use super::{
    action_sites::ActionSites,
    ast::rule_sites,
    model::{OrderedRegistration, SaveRouteProof},
    owners, pins,
    source::VerifiedSourceBytes,
};
use crate::source_closure::requirement_diagnostic::file_command_route::{
    inventory::syntax::unique_impl_method,
    save_dispatch::{self, SaveDispatch},
};

pub(super) fn derive(
    bytes: &VerifiedSourceBytes,
    command: &OrderedRegistration,
) -> Result<SaveRouteProof, String> {
    let update = bytes.text(pins::UPDATE)?;
    let action = bytes.text(pins::ACTION)?;
    let dispatch = bytes.text(pins::DISPATCH)?;
    let document = bytes.text(pins::DOCUMENT)?;
    let proof = save_dispatch::capture_text(update, action, dispatch, document)?;
    let sites = ActionSites::derive(bytes, command, "SaveDocument", true)?;
    verify_dispatch_arm(dispatch, &proof, &sites)?;
    Ok(SaveRouteProof {
        definition: sites.definition,
        construction: sites.construction,
        dispatch: sites.dispatch,
        dispatch_pattern: sites.pattern,
        handler: handler_site(bytes)?,
        ordered_statements: statements(update, action, document, &proof)?,
        owner_resolution: owners::derive(bytes)?,
    })
}

fn verify_dispatch_arm(
    dispatch: &str,
    proof: &SaveDispatch,
    sites: &ActionSites,
) -> Result<(), String> {
    let arm = rule_sites(
        dispatch,
        "KatanaApp::dispatch_action",
        "match_arm",
        &proof.save_arm,
    )?;
    let [arm] = arm.as_slice() else {
        return Err("missing unique save dispatch arm".into());
    };
    if arm.bytes != sites.dispatch.bytes || arm.excerpt_sha256 != sites.dispatch.excerpt_sha256 {
        return Err("save handler arm and raw dispatch AST disagree".into());
    }
    Ok(())
}

fn statements(
    update: &str,
    action: &str,
    document: &str,
    proof: &SaveDispatch,
) -> Result<BTreeMap<&'static str, Vec<super::model::FixedAstSite>>, String> {
    [
        (update, "KatanaApp::poll_and_prepare", &proof.frame),
        (action, "ActionOps::take_action", &proof.take_action),
        (action, "ActionOps::process_action", &proof.process_action),
        (
            document,
            "DocumentOps::handle_save_document",
            &proof.save_handler,
        ),
    ]
    .into_iter()
    .map(|(text, owner, rule)| Ok((owner, rule_sites(text, owner, "statement", rule)?)))
    .collect()
}

fn handler_site(bytes: &VerifiedSourceBytes) -> Result<super::model::FixedAstSite, String> {
    let ast = bytes.ast(pins::DOCUMENT)?;
    let handler = unique_impl_method(
        &ast.file,
        "KatanaApp",
        Some("DocumentOps"),
        "handle_save_document",
    )?;
    ast.site(
        handler.block.span(),
        "DocumentOps for KatanaApp::handle_save_document",
        "impl_method_body",
    )
}
