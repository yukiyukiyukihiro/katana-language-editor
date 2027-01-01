use super::*;
use crate::host_projection_provider::{HostProjectionProvider, HostProjectionProviderError};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease;

struct FailingProvider;
impl HostProjectionProvider for FailingProvider {
    type Lease = EguiTextCommandSurfaceHostProjectionLease;
    type Error = &'static str;
    fn retain_lease(
        &mut self,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, HostProjectionProviderError<Self::Error>>
    {
        Err(HostProjectionProviderError::Provider("provider failed"))
    }
    fn synchronize_lease(
        &mut self,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, HostProjectionProviderError<Self::Error>>
    {
        Err(HostProjectionProviderError::Provider("provider failed"))
    }
}

fn production_source() -> String {
    let source = include_str!("root_editor.rs").replace("\r\n", "\n");
    source
        .split_once("#[cfg(test)]")
        .map_or(source.as_str(), |(production, _)| production)
        .to_owned()
}

fn boundary_body(source: &str) -> String {
    let mut body = source.to_owned();
    for declaration in [
        "#[path = \"root_editor/ui_selection.rs\"]\nmod ui_selection;",
        "#[path = \"root_editor/selection_dialog.rs\"]\nmod selection_dialog;",
    ] {
        assert_eq!(body.matches(declaration).count(), 1);
        body = body.replace(declaration, "");
    }
    body
}

fn named_struct_fields(source: &str, name: &str) -> Result<Option<syn::Fields>, &'static str> {
    let file = syn::parse_file(source).map_err(|_| "source is not valid Rust")?;
    Ok(file.items.into_iter().find_map(|item| match item {
        syn::Item::Struct(item) if item.ident == name => Some(item.fields),
        _ => None,
    }))
}

#[test]
fn boundary_body_removes_only_complete_module_declarations() {
    let source = format!("{}\nlet selection = decode(token);", production_source());
    let body = boundary_body(&source);
    assert!(body.contains("let selection = decode(token);"));
    assert!(!body.contains("mod ui_selection;"));
    assert!(!body.contains("mod selection_dialog;"));
}

#[test]
fn failed_provider_is_typed_and_fail_closed() {
    let result = EguiTextCommandSurfaceEditor::new(FailingProvider);
    assert!(matches!(
        result,
        Err(EguiTextCommandSurfaceEditorError::Binding(
            HostProjectionBindingError::Provider(HostProjectionProviderError::Provider(
                "provider failed"
            ))
        ))
    ));
}

#[test]
fn source_contract_has_only_the_binding_field() -> Result<(), &'static str> {
    let source = production_source();
    let fields = named_struct_fields(&source, "EguiTextCommandSurfaceEditor")?
        .ok_or("editor definition was not found")?;
    let syn::Fields::Named(fields) = fields else {
        return Err("editor definition does not have named fields");
    };
    assert_eq!(fields.named.len(), 1);
    let field = &fields.named[0];
    assert_eq!(
        field.ident.as_ref().map(ToString::to_string).as_deref(),
        Some("binding")
    );
    let syn::Type::Path(field_type) = &field.ty else {
        return Err("binding field type was not a path");
    };
    let Some(binding) = field_type.path.segments.last() else {
        return Err("binding field type path was empty");
    };
    assert_eq!(binding.ident, "HostProjectionBinding");
    let syn::PathArguments::AngleBracketed(arguments) = &binding.arguments else {
        return Err("binding field type had no type arguments");
    };
    assert!(
        matches!(arguments.args.first(), Some(syn::GenericArgument::Type(syn::Type::Path(provider))) if provider.path.is_ident("Provider"))
    );
    assert_eq!(arguments.args.len(), 1);
    assert!(named_struct_fields(&source, "EguiTextCommandSurfaceEditorTypo")?.is_none());
    Ok(())
}

#[test]
fn show_delegates_to_binding_once() {
    assert_eq!(
        production_source()
            .matches("self.binding\n            .show_and_forward_once(")
            .count(),
        1
    );
}

#[cfg(feature = "storybook-artifacts")]
#[test]
fn artifact_show_delegates_to_binding_once() {
    assert_eq!(
        production_source()
            .matches("self.binding\n            .show_write_artifact_and_forward_once(")
            .count(),
        1
    );
}

#[test]
fn production_source_has_no_domain_semantic_state_or_token_operations() {
    let source = boundary_body(&production_source());
    for forbidden in [
        "EguiTextCommandSurfacePresentationToken",
        "KucRootEffectRouter",
        "KucRootEventBatchContext",
        "EguiTextCommandSurfaceRootEventTransport",
        "dispatch_once",
        "TextContent",
        "query",
        "selection",
        "cursor",
        "font",
        "emoji",
        "child",
        "host state",
        "semantic",
        "decode",
        "clone",
        "serialize",
        "inspect",
    ] {
        assert!(!source.contains(forbidden), "source contains `{forbidden}`");
    }
}
