use syn::{Item, spanned::Spanned as _};

use super::{
    ast::{Ast, only},
    model::{FixedAstSite, OrderedRegistration},
    pins,
    source::VerifiedSourceBytes,
};
use crate::source_closure::{
    ast_visit::app_action_pattern_variants,
    requirement_diagnostic::file_command_route::command_dispatch::match_action,
    source_action_binding::SourceActionRouteCandidate,
};

pub(super) struct ActionSites {
    pub(super) definition: FixedAstSite,
    pub(super) construction: FixedAstSite,
    pub(super) dispatch: FixedAstSite,
    pub(super) pattern: FixedAstSite,
}

impl ActionSites {
    pub(super) fn derive(
        bytes: &VerifiedSourceBytes,
        command: &OrderedRegistration,
        variant: &str,
        primary: bool,
    ) -> Result<Self, String> {
        let (path, method) = if primary {
            (pins::DISPATCH, "dispatch_action")
        } else {
            (pins::SECONDARY, "dispatch_secondary")
        };
        let (dispatch, pattern) = dispatch_sites(&bytes.ast(path)?, variant, method)?;
        let construction = command
            .fields
            .get("action")
            .ok_or("missing action field")?
            .clone();
        Ok(Self {
            definition: definition(&bytes.ast(pins::ACTION_TYPES)?, variant)?,
            construction,
            dispatch,
            pattern,
        })
    }

    pub(super) fn matches(&self, route: &SourceActionRouteCandidate) -> bool {
        self.definition.matches_fact(&route.definition)
            && self.construction.matches_fact(&route.construction)
            && self.dispatch.matches_fact(&route.dispatch)
            && self.pattern.matches_fact(&route.dispatch_variant_pattern)
    }
}

fn definition(ast: &Ast<'_>, variant: &str) -> Result<FixedAstSite, String> {
    let enums = ast
        .file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Enum(item) if item.ident == "AppAction" => Some(item),
            _ => None,
        })
        .collect();
    let owner = only(enums, "AppAction enum")?;
    let item = only(
        owner
            .variants
            .iter()
            .filter(|item| item.ident == variant)
            .collect(),
        variant,
    )?;
    if !matches!(item.fields, syn::Fields::Unit) || !item.attrs.is_empty() {
        return Err(format!(
            "expected an unconditional unit AppAction::{variant}"
        ));
    }
    ast.site(
        item.span(),
        "crate::app_action::app_action_types::AppAction",
        "enum_variant",
    )
}

fn dispatch_sites(
    ast: &Ast<'_>,
    variant: &str,
    method: &'static str,
) -> Result<(FixedAstSite, FixedAstSite), String> {
    let matches = match_action(&ast.file, method)?
        .arms
        .iter()
        .map(|arm| matching_arm_sites(ast, arm, variant, method))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .collect();
    only(matches, variant)
}

fn matching_arm_sites(
    ast: &Ast<'_>,
    arm: &syn::Arm,
    variant: &str,
    method: &'static str,
) -> Result<Vec<(FixedAstSite, FixedAstSite)>, String> {
    app_action_pattern_variants(&arm.pat)
        .into_iter()
        .filter(|(name, _)| name == variant)
        .map(|(_, span)| {
            if matches!(&arm.pat, syn::Pat::Guard(_)) || !arm.attrs.is_empty() {
                return Err(format!("conditional target arm for {variant}"));
            }
            Ok((
                ast.site(arm.span(), method, "match_arm")?,
                ast.site(span, method, "variant_identifier_pattern")?,
            ))
        })
        .collect()
}
