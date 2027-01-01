use std::path::{Path, PathBuf};

use syn::{
    Attribute, Ident, Item, LitStr, Token,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
};

use super::fixed_ui_source::{fixed_source, is_ui_source};

#[cfg(test)]
use super::fixed_ui_source::UI_SOURCE;
const ROOT_SHA: &str = "sha256:f13117b1d8f8a092bd183fa336fa8c02252836b819c77bce1a4476f9767fd564";
const EXPORT_SHA: &str = "sha256:9ce8de1521788dac8194ff6c78c1e329e0dea487840b995041961e39b7b87deb";
const DECLARATION_SHA: &str =
    "sha256:e17587d040c8df90e2dad9876c58c801625305139a85366eaed8452c7d38130d";

pub(super) fn resolve(
    root: &Path,
    crate_src: &Path,
    segments: &[String],
) -> Result<Option<PathBuf>, String> {
    let (symbol, variant) = match segments {
        [symbol] => (symbol, None),
        [symbol, variant] => (symbol, Some(variant.as_str())),
        _ => return Ok(None),
    };
    if symbol != "Icon" || !is_ui_source(root, crate_src) {
        return Ok(None);
    }

    let (_, crate_root) = fixed_source(root, crate_src, "lib.rs", ROOT_SHA)?;
    let (_, exports) = fixed_source(root, crate_src, "icon/mod.rs", EXPORT_SHA)?;
    let (path, declarations) = fixed_source(root, crate_src, "icon/types.rs", DECLARATION_SHA)?;
    if !crate_root.contains("pub use icon::*;")
        || !exports.contains("pub use types::{ALL_ICONS, Icon, IconOps, IconRegistry, IconSize};")
        || !declarations.contains("pub enum Icon {")
    {
        return Ok(None);
    }
    let found = includes_variant(&declarations, variant)
        .map_err(|error| format!("parse {}: {error}", path.display()))?;
    Ok(found.then_some(path))
}

pub(super) fn previous_module(
    target: &str,
    symbol: &str,
    verify: &impl Fn(&str, &str) -> bool,
) -> Option<&'static str> {
    let icon = symbol.strip_prefix("crate::Icon")?;
    let is_icon = icon.is_empty()
        || icon
            .strip_prefix("::")
            .is_some_and(|member| syn::parse_str::<Ident>(member).is_ok());
    (is_icon
        && target == "icon/types.rs"
        && verify("icon/mod.rs", EXPORT_SHA)
        && verify(target, DECLARATION_SHA))
    .then_some("icon/mod.rs")
}

fn includes_variant(source: &str, requested: Option<&str>) -> syn::Result<bool> {
    let syntax = syn::parse_file(source)?;
    let mut declarations = syntax.items.into_iter().filter_map(|item| match item {
        Item::Macro(item) if item.mac.path.is_ident("define_icons") => Some(item.mac),
        _ => None,
    });
    let Some(invocation) = declarations.next() else {
        return Ok(false);
    };
    if declarations.next().is_some() {
        return Ok(false);
    }
    let variants =
        invocation.parse_body_with(Punctuated::<IconVariant, Token![,]>::parse_terminated)?;
    Ok(if let Some(name) = requested {
        let mut matches = variants.iter().filter(|variant| variant.name == name);
        matches.next().is_some_and(IconVariant::unconditional) && matches.next().is_none()
    } else {
        !variants.is_empty()
    })
}

struct IconVariant {
    attributes: Vec<Attribute>,
    name: Ident,
}

impl IconVariant {
    fn unconditional(&self) -> bool {
        self.attributes
            .iter()
            .all(|attr| attr.path().is_ident("allow"))
    }
}

impl Parse for IconVariant {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let attributes = input.call(Attribute::parse_outer)?;
        let name = input.parse()?;
        input.parse::<Token![=>]>()?;
        input.parse::<LitStr>()?;
        Ok(Self { attributes, name })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crate_qualified_reexport_resolves_before_filesystem_module_probes() -> Result<(), String> {
        let root = super::super::super::fixed_reference::fixed_reference_root()?;
        let caller = root.join(UI_SOURCE).join("views/app_frame/breadcrumbs.rs");
        let resolved = super::super::resolve_rust_name_path_candidates(
            root,
            &caller,
            &["crate".into(), "Icon".into(), "ChevronRight".into()],
        )?;
        assert_eq!(resolved, [root.join(UI_SOURCE).join("icon/types.rs")]);
        Ok(())
    }

    #[test]
    fn reexported_icon_resolves_only_when_the_fixed_variant_exists() -> Result<(), String> {
        let root = super::super::super::fixed_reference::fixed_reference_root()?;
        let crate_src = root.join(UI_SOURCE);
        let types = crate_src.join("icon/types.rs");
        assert_eq!(
            resolve(root, &crate_src, &["Icon".into()])?,
            Some(types.clone())
        );
        assert_eq!(
            resolve(root, &crate_src, &["Icon".into(), "ChevronRight".into()])?,
            Some(types)
        );
        assert_eq!(
            resolve(root, &crate_src, &["Icon".into(), "NotARealIcon".into()])?,
            None
        );
        Ok(())
    }
}
