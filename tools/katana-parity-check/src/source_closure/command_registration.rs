use syn::{Expr, ExprStruct, Lit, Member, Pat};

const COMMAND_FIELDS: usize = 7;

pub(super) fn supports_requirement(excerpt: &str, requirement: &str) -> syn::Result<bool> {
    let registration = syn::parse_str::<ExprStruct>(excerpt)?;
    Ok(match layout_command(&registration) {
        Some("view.toggle_split_mode") => matches!(
            requirement,
            "shortcut.command-inventory-family" | "view.command-toggle-split"
        ),
        Some("view.toggle_code_preview") => matches!(
            requirement,
            "shortcut.command-inventory-family"
                | "view.command-toggle-code-preview.from-split"
                | "view.command-toggle-code-preview.from-preview"
                | "view.command-toggle-code-preview.from-code"
        ),
        _ => false,
    })
}

pub(super) fn layout_command(node: &ExprStruct) -> Option<&'static str> {
    if !node.path.is_ident("CommandInventoryItem")
        || node.fields.len() != COMMAND_FIELDS
        || node.rest.is_some()
        || !node.attrs.is_empty()
    {
        return None;
    }
    let (id, action, shortcut) = match literal(field(node, "id")?)?.as_str() {
        "view.toggle_split_mode" => (
            "view.toggle_split_mode",
            "ToggleSplitMode",
            r"primary+Shift+\",
        ),
        "view.toggle_code_preview" => (
            "view.toggle_code_preview",
            "ToggleCodePreview",
            r"primary+\",
        ),
        _ => return None,
    };
    valid_registration(node, action, shortcut).then_some(id)
}

fn valid_registration(node: &ExprStruct, action: &str, shortcut: &str) -> bool {
    matches_path(field(node, "action"), "AppAction", action)
        && matches_path(field(node, "context"), "ShortcutContext", "Global")
        && matches_path(field(node, "group"), "CommandGroup", "Behavior")
        && matches!(field(node, "label"), Some(Expr::Closure(_)))
        && always_available(field(node, "is_available"))
        && exact_default_shortcut(field(node, "default_shortcuts"), shortcut)
}

fn field<'a>(node: &'a ExprStruct, name: &str) -> Option<&'a Expr> {
    let mut matching = node
        .fields
        .iter()
        .filter(|field| matches!(&field.member, Member::Named(member) if member == name));
    let first = matching.next()?;
    matching.next().is_none().then_some(&first.expr)
}

fn literal(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(value) => match &value.lit {
            Lit::Str(text) => Some(text.value()),
            _ => None,
        },
        _ => None,
    }
}

fn matches_path(expr: Option<&Expr>, parent: &str, child: &str) -> bool {
    let Some(Expr::Path(path)) = expr else {
        return false;
    };
    path.qself.is_none()
        && path.path.leading_colon.is_none()
        && path
            .path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .eq([parent, child].map(str::to_owned))
        && path
            .path
            .segments
            .iter()
            .all(|segment| segment.arguments.is_empty())
}

fn always_available(expr: Option<&Expr>) -> bool {
    let Some(Expr::Closure(closure)) = expr else {
        return false;
    };
    closure.inputs.len() == 1
        && matches!(closure.inputs.first(), Some(Pat::Wild(_)))
        && matches!(closure.body.as_ref(), Expr::Lit(value) if matches!(&value.lit, Lit::Bool(result) if result.value))
}

fn exact_default_shortcut(expr: Option<&Expr>, expected: &str) -> bool {
    let Some(Expr::Reference(reference)) = expr else {
        return false;
    };
    let Expr::Array(values) = reference.expr.as_ref() else {
        return false;
    };
    values.elems.len() == 1 && values.elems.first().and_then(literal).as_deref() == Some(expected)
}

#[cfg(test)]
mod tests {
    use super::{layout_command, supports_requirement};

    #[test]
    fn the_same_file_cannot_authorize_a_different_command_requirement() -> syn::Result<()> {
        let preview = r#"
            CommandInventoryItem {
                id: "view.toggle_code_preview", action: AppAction::ToggleCodePreview,
                group: CommandGroup::Behavior, context: ShortcutContext::Global,
                label: || "View", is_available: |_| true, default_shortcuts: &[r"primary+\"],
            }
        "#;
        let split = preview
            .replace("view.toggle_code_preview", "view.toggle_split_mode")
            .replace("ToggleCodePreview", "ToggleSplitMode")
            .replace("primary+", "primary+Shift+");
        assert_split_requirement(&split, preview)?;
        assert_command_family_requirements([split.as_str(), preview])?;
        assert_preview_requirements(preview, &split)?;
        assert!(
            supports_requirement("CommandInventoryItem {", "view.command-toggle-split").is_err()
        );
        Ok(())
    }

    fn assert_split_requirement(split: &str, preview: &str) -> syn::Result<()> {
        assert!(supports_requirement(split, "view.command-toggle-split")?);
        assert!(!supports_requirement(preview, "view.command-toggle-split")?);
        Ok(())
    }

    fn assert_command_family_requirements(commands: [&str; 2]) -> syn::Result<()> {
        for command in commands {
            assert!(supports_requirement(
                command,
                "shortcut.command-inventory-family"
            )?);
            assert!(!supports_requirement(
                command,
                "preview.slideshow.open.windowed"
            )?);
        }
        Ok(())
    }

    fn assert_preview_requirements(preview: &str, split: &str) -> syn::Result<()> {
        for mode in ["split", "preview", "code"] {
            let requirement = format!("view.command-toggle-code-preview.from-{mode}");
            assert!(supports_requirement(preview, &requirement)?);
            assert!(!supports_requirement(split, &requirement)?);
        }
        Ok(())
    }

    #[test]
    fn only_the_typed_global_layout_registration_is_recognized() {
        let valid: syn::ExprStruct = syn::parse_quote! {
            CommandInventoryItem {
                id: "view.toggle_code_preview", action: AppAction::ToggleCodePreview,
                group: CommandGroup::Behavior, context: ShortcutContext::Global,
                label: || "View", is_available: |_| true, default_shortcuts: &[r"primary+\"],
            }
        };
        assert_eq!(layout_command(&valid), Some("view.toggle_code_preview"));
        let invalid_contexts: [syn::Expr; 2] = [
            syn::parse_quote!(ShortcutContext::Editor),
            syn::parse_quote!(|| true),
        ];
        for replacement in invalid_contexts {
            let mut invalid = valid.clone();
            for field in &mut invalid.fields {
                if matches!(&field.member, syn::Member::Named(name) if name == "context") {
                    field.expr = replacement.clone();
                }
            }
            assert!(layout_command(&invalid).is_none());
        }
    }
}
