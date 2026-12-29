use std::path::{Path, PathBuf};

use syn::{ImplItem, Item, Type, Visibility};

use super::fixed_ui_source::{fixed_source, is_ui_source};

const WIDGETS_SHA: &str = "sha256:aa1a356372bd39ebc258b331fd3a315e0c70d71c4db4df401d63bac0afa7cd11";

struct WidgetConstructor {
    name: &'static str,
    exported_as: &'static str,
    declaration: &'static str,
    module: (&'static str, &'static str),
    implementation: (&'static str, &'static str),
}

const CONSTRUCTORS: &[WidgetConstructor] = &[
    WidgetConstructor {
        name: "Accordion",
        exported_as: "pub use accordion::Accordion;",
        declaration: "pub mod ops;",
        module: (
            "widgets/accordion/mod.rs",
            "sha256:20ccf06fb49ff0b15d445cc08ab24f36f2ad06fff02b168f15ef851126323012",
        ),
        implementation: (
            "widgets/accordion/ops.rs",
            "sha256:f913c385ccb311e868c0025b321641732d87f3b165702111ae7abfaf01bd7d3a",
        ),
    },
    WidgetConstructor {
        name: "Modal",
        exported_as: "pub use modal::{Modal, ModalWindowButton, ModalWindowControls};",
        declaration: "mod ui;",
        module: (
            "widgets/modal/mod.rs",
            "sha256:8f43a2087b97aa03aafd47fb6774009ee2da063400d5d3259c14fabe190b1b61",
        ),
        implementation: (
            "widgets/modal/ui.rs",
            "sha256:0d0a0c64a8ea260b6fb2317cb88de688ef52c591a09f162264c1642bbbeedf18",
        ),
    },
];

pub(super) fn resolve(
    root: &Path,
    crate_src: &Path,
    segments: &[String],
) -> Result<Option<PathBuf>, String> {
    let [module, name, member] = segments else {
        return Ok(None);
    };
    if module != "widgets" || member != "new" || !is_ui_source(root, crate_src) {
        return Ok(None);
    }

    let Some(spec) = CONSTRUCTORS.iter().find(|spec| spec.name == name) else {
        return Ok(None);
    };
    let (_, widgets) = fixed_source(root, crate_src, "widgets/mod.rs", WIDGETS_SHA)?;
    let (_, module) = fixed_source(root, crate_src, spec.module.0, spec.module.1)?;
    let (path, source) = fixed_source(
        root,
        crate_src,
        spec.implementation.0,
        spec.implementation.1,
    )?;
    if !widgets.contains(spec.exported_as)
        || !module.contains(spec.declaration)
        || !module.contains("pub use types::*;")
        || !source.contains("use super::types::*;")
    {
        return Ok(None);
    }
    let syntax =
        syn::parse_file(&source).map_err(|error| format!("parse {}: {error}", path.display()))?;
    Ok(has_constructor(&syntax, spec.name).then_some(path))
}

pub(super) fn previous_module(
    target: &str,
    symbol: &str,
    verify: &impl Fn(&str, &str) -> bool,
) -> Option<&'static str> {
    let spec = CONSTRUCTORS.iter().find(|spec| {
        spec.implementation.0 == target && symbol == format!("crate::widgets::{}::new", spec.name)
    })?;
    (verify("widgets/mod.rs", WIDGETS_SHA)
        && verify(spec.module.0, spec.module.1)
        && verify(target, spec.implementation.1))
    .then_some(spec.module.0)
}

fn has_constructor(syntax: &syn::File, name: &str) -> bool {
    syntax
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Impl(item) if item.trait_.is_none() && impl_type_matches(item, name) => {
                Some(&item.items)
            }
            _ => None,
        })
        .flatten()
        .filter(|item| {
            matches!(item, ImplItem::Fn(method)
                if method.sig.ident == "new"
                    && matches!(method.vis, Visibility::Public(_))
                    && method.attrs.is_empty()
            )
        })
        .count()
        == 1
}

fn impl_type_matches(item: &syn::ItemImpl, name: &str) -> bool {
    matches!(item.self_ty.as_ref(), Type::Path(ty)
        if ty.qself.is_none() && ty.path.segments.len() == 1
            && ty.path.segments[0].ident == name
    )
}

#[cfg(test)]
mod tests {
    use super::super::fixed_ui_source::UI_SOURCE;
    use super::*;

    #[test]
    fn exported_widget_new_resolves_only_to_the_actual_inherent_constructor() -> Result<(), String>
    {
        let root = super::super::super::fixed_reference::fixed_reference_root()?;
        let source = root.join(UI_SOURCE);
        for (name, expected) in [
            ("Accordion", "widgets/accordion/ops.rs"),
            ("Modal", "widgets/modal/ui.rs"),
        ] {
            let query = |method: &str| ["widgets".into(), name.into(), method.into()];
            assert_eq!(
                resolve(root, &source, &query("new"))?,
                Some(source.join(expected))
            );
            assert_eq!(resolve(root, &source, &query("no_such_method"))?, None);
        }
        Ok(())
    }
    #[test]
    fn historical_constructor_module_requires_all_three_exact_file_digests() {
        let spec = &CONSTRUCTORS[0];
        let target = spec.implementation.0;
        let symbol = "crate::widgets::Accordion::new";
        let pinned = |path: &str, sha: &str| {
            [
                ("widgets/mod.rs", WIDGETS_SHA),
                spec.module,
                spec.implementation,
            ]
            .contains(&(path, sha))
        };
        assert_eq!(
            previous_module(target, symbol, &pinned),
            Some(spec.module.0)
        );
        assert_eq!(
            previous_module(target, symbol, &|path, sha| {
                path != "widgets/mod.rs" && pinned(path, sha)
            }),
            None
        );
        assert_eq!(
            previous_module(target, "crate::widgets::Modal::new", &pinned),
            None
        );
    }
}
