use super::{exact_path, expr_path, no_attributes};
use crate::workspace::WorkspaceModel;
use syn::{Expr, ImplItem, Item, Stmt, Type};

const BASE: &str = "tools/kle-storybook/src/root_dispatch_evidence";

pub(in crate::rules) fn has_bindings(workspace: &WorkspaceModel) -> bool {
    let root_path = workspace.root().join(format!("{BASE}.rs"));
    let trace_path = workspace.root().join(format!("{BASE}/callbacks.rs"));
    let dispatcher_path = workspace.root().join(format!("{BASE}/dispatcher.rs"));
    let root = workspace
        .rust_files()
        .iter()
        .find(|file| file.path() == root_path);
    let trace = workspace
        .rust_files()
        .iter()
        .find(|file| file.path() == trace_path);
    let dispatcher = workspace
        .rust_files()
        .iter()
        .find(|file| file.path() == dispatcher_path);
    root.zip(trace)
        .zip(dispatcher)
        .is_some_and(|((root, trace), dispatcher)| {
            bound_root(root.syntax())
                && bound_trace(trace.syntax())
                && bound_dispatcher(dispatcher.syntax())
        })
}

fn bound_root(file: &syn::File) -> bool {
    bound_module(file, "callbacks", "root_dispatch_evidence/callbacks.rs")
        && bound_module(file, "dispatcher", "root_dispatch_evidence/dispatcher.rs")
        && file.items.iter().filter(|item| matches!(item, Item::Struct(value)
        if value.ident == "StorybookGenericRootForwarder"
            && value.fields.iter().filter(|field| field.ident.as_ref().is_some_and(|name| name == "callbacks")
                && matches!(&field.ty, Type::Path(value) if value.qself.is_none()
                    && exact_path(&value.path, "crate::root_runtime::root_dispatch_evidence::callbacks::CallbackTrace"))).count() == 1
            && value.fields.iter().filter(|field| field.ident.as_ref().is_some_and(|name| name == "global_action_events")
                && global_action_events_type(&field.ty)).count() == 1
    )).count() == 1
}

fn global_action_events_type(ty: &Type) -> bool {
    let Type::Path(value) = ty else { return false };
    let mut path = value.path.clone();
    let Some(last) = path.segments.last_mut() else {
        return false;
    };
    let arguments = std::mem::replace(&mut last.arguments, syn::PathArguments::None);
    let syn::PathArguments::AngleBracketed(arguments) = arguments else {
        return false;
    };
    value.qself.is_none()
        && exact_path(&path, "::std::vec::Vec")
        && arguments.args.len() == 1
        && matches!(arguments.args.first(), Some(syn::GenericArgument::Type(Type::Path(event)))
            if event.qself.is_none()
                && exact_path(&event.path, "katana_ui_core::egui::text_command_surface::KucGlobalActionEvent"))
}

fn bound_module(file: &syn::File, name: &str, expected: &str) -> bool {
    file.items.iter().filter(|item| matches!(item, Item::Mod(value)
        if value.ident == name && value.content.is_none() && value.attrs.len() == 1
            && matches!(&value.attrs[0].meta, syn::Meta::NameValue(attribute)
                if attribute.path.is_ident("path")
                    && matches!(&attribute.value, Expr::Lit(value) if value.attrs.is_empty()
                        && matches!(&value.lit, syn::Lit::Str(path) if path.value() == expected)))
    )).count() == 1
}

fn bound_dispatcher(file: &syn::File) -> bool {
    file.items.len() == 2 && file.items.iter().filter(|item| matches!(item, Item::Use(value)
        if value.attrs.is_empty() && value.leading_colon.is_none()
            && matches!(&value.tree, syn::UseTree::Path(path) if path.ident == "super"
                && matches!(&*path.tree, syn::UseTree::Name(name) if name.ident == "StorybookGenericRootForwarder"))
    )).count() == 1
}

fn bound_trace(file: &syn::File) -> bool {
    let structures = file.items.iter().filter(|item| matches!(item, Item::Struct(value)
        if value.ident == "CallbackTrace" && value.fields.len() == 1
            && value.fields.iter().all(|field| field.ident.as_ref().is_some_and(|name| name == "records")
                && records_type(&field.ty))
    )).count();
    let records = file.items.iter().filter_map(|item| match item {
        Item::Impl(value) if value.trait_.is_none() && no_attributes(value)
            && matches!(&*value.self_ty, Type::Path(ty) if ty.qself.is_none() && exact_path(&ty.path, "CallbackTrace")) => Some(value),
        _ => None,
    }).flat_map(|item| &item.items).filter(|item| match item {
        ImplItem::Fn(method) if method.sig.ident == "record" => record_body(method),
        _ => false,
    }).count();
    structures == 1 && records == 1
}

fn records_type(ty: &Type) -> bool {
    let Type::Path(value) = ty else { return false };
    let mut plain = value.path.clone();
    let Some(last) = plain.segments.last_mut() else {
        return false;
    };
    let arguments = std::mem::replace(&mut last.arguments, syn::PathArguments::None);
    if value.qself.is_some() || !exact_path(&plain, "::std::vec::Vec") {
        return false;
    }
    let syn::PathArguments::AngleBracketed(arguments) = arguments else {
        return false;
    };
    let Some(syn::GenericArgument::Type(Type::Tuple(tuple))) = arguments.args.first() else {
        return false;
    };
    let elements: Vec<_> = tuple.elems.iter().collect();
    arguments.args.len() == 1
        && matches!(elements.as_slice(), [Type::Path(class), Type::Path(count)]
        if class.qself.is_none() && count.qself.is_none()
            && exact_path(&class.path, "katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventChildClass")
            && exact_path(&count.path, "usize"))
}

fn record_body(method: &syn::ImplItemFn) -> bool {
    let [Stmt::Expr(Expr::MethodCall(call), Some(_))] = method.block.stmts.as_slice() else {
        return false;
    };
    let Expr::Field(field) = &*call.receiver else {
        return false;
    };
    call.method == "push"
        && call.turbofish.is_none()
        && expr_path(&field.base, "self")
        && matches!(&field.member, syn::Member::Named(name) if name == "records")
        && call.args.len() == 1
        && matches!(call.args.first(), Some(Expr::Tuple(tuple)) if tuple.elems.len() == 2
            && expr_path(&tuple.elems[0], "class") && expr_path(&tuple.elems[1], "count"))
}

#[cfg(test)]
mod tests;
