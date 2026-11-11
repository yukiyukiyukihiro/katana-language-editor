use syn::{Expr, ImplItem, ItemImpl, Stmt, Type};

const ROOT: &str = "katana_ui_core::egui::text_command_surface";
const STANDARD_TYPE_PATH_SEGMENTS: usize = 3;
mod bindings;
mod catalog;
pub(super) use bindings::has_bindings;
use catalog::CALLBACKS;

pub(super) fn is_observer(node: &ItemImpl) -> bool {
    no_attributes(node)
        && node.modifiers.require_empty().is_ok()
        && node.unsafety.is_none()
        && node.generics.params.is_empty()
        && node.generics.where_clause.is_none()
        && matches!(&*node.self_ty, Type::Path(value)
            if value.qself.is_none() && exact_path(&value.path, "StorybookGenericRootForwarder"))
        && node.trait_.as_ref().is_some_and(|(path, _)| {
            exact_path(path, &format!("{ROOT}::KucRootEventBatchDispatcher"))
        })
        && node.items.len() == CALLBACKS.len() + 1
        && valid_error(&node.items[0])
        && CALLBACKS.iter().all(|(name, class, event)| {
            node.items
                .iter()
                .filter(|item| valid_method(item, name, class, event))
                .count()
                == 1
        })
}

fn valid_error(item: &ImplItem) -> bool {
    matches!(item, ImplItem::Type(value)
        if value.ident == "Error" && value.attrs.is_empty()
            && value.generics.params.is_empty() && value.generics.where_clause.is_none()
            && matches!(&value.ty, Type::Path(value) if value.qself.is_none()
                && exact_path(&value.path, "std::convert::Infallible")))
}

fn valid_method(item: &ImplItem, name: &str, class: &str, event: &str) -> bool {
    let ImplItem::Fn(method) = item else {
        return false;
    };
    let signature = &method.sig;
    method.attrs.is_empty()
        && matches!(method.vis, syn::Visibility::Inherited)
        && method.modifiers.require_empty().is_ok()
        && signature.ident == name
        && signature.asyncness.is_none()
        && signature.constness.is_none()
        && matches!(signature.safety, syn::Safety::Default)
        && signature.abi.is_none()
        && signature.variadic.is_none()
        && signature.generics.params.is_empty()
        && signature.generics.where_clause.is_none()
        && valid_inputs(signature, event)
        && valid_output(&signature.output)
        && method.block.stmts.len() == 2
        && record_statement(&method.block.stmts[0], class)
        && unit_ok(&method.block.stmts[1])
}

fn valid_inputs(signature: &syn::Signature, event: &str) -> bool {
    let arguments: Vec<_> = signature.inputs.iter().collect();
    let [syn::FnArg::Receiver(receiver), syn::FnArg::Typed(argument)] = arguments.as_slice() else {
        return false;
    };
    receiver.attrs.is_empty()
        && matches!(
            receiver.kind,
            syn::ReceiverKind::Reference(_, None, Some(_))
        )
        && receiver.mutability.is_none()
        && argument.attrs.is_empty()
        && matches!(&*argument.pat, syn::Pat::Ident(value)
            if value.ident == "events" && value.attrs.is_empty() && value.by_ref.is_none()
                && value.mutability.is_none() && value.subpat.is_none())
        && vector_of(&argument.ty, event)
}

fn vector_of(ty: &Type, event: &str) -> bool {
    let Type::Path(value) = ty else { return false };
    if value.qself.is_some() || value.path.segments.len() != STANDARD_TYPE_PATH_SEGMENTS {
        return false;
    }
    let parts: Vec<_> = value.path.segments.iter().collect();
    if parts[0].ident != "std"
        || parts[1].ident != "vec"
        || parts[2].ident != "Vec"
        || !parts[0].arguments.is_empty()
        || !parts[1].arguments.is_empty()
    {
        return false;
    }
    let syn::PathArguments::AngleBracketed(args) = &parts[2].arguments else {
        return false;
    };
    args.args.len() == 1
        && matches!(args.args.first(), Some(syn::GenericArgument::Type(Type::Path(value)))
        if value.qself.is_none() && exact_path(&value.path, event))
}

fn valid_output(output: &syn::ReturnType) -> bool {
    let syn::ReturnType::Type(_, ty) = output else {
        return false;
    };
    let Type::Path(value) = &**ty else {
        return false;
    };
    let parts: Vec<_> = value.path.segments.iter().collect();
    if value.qself.is_some()
        || parts.len() != STANDARD_TYPE_PATH_SEGMENTS
        || parts[0].ident != "std"
        || parts[1].ident != "result"
        || parts[2].ident != "Result"
        || !parts[0].arguments.is_empty()
        || !parts[1].arguments.is_empty()
    {
        return false;
    }
    let syn::PathArguments::AngleBracketed(args) = &parts[2].arguments else {
        return false;
    };
    let values: Vec<_> = args.args.iter().collect();
    matches!(values.as_slice(), [syn::GenericArgument::Type(Type::Tuple(unit)), syn::GenericArgument::Type(Type::Path(error))]
        if unit.elems.is_empty() && error.qself.is_none() && exact_path(&error.path, "Self::Error"))
}

fn record_statement(statement: &Stmt, class: &str) -> bool {
    let Stmt::Expr(Expr::MethodCall(call), Some(_)) = statement else {
        return false;
    };
    if call.method != "record" || call.turbofish.is_some() || call.args.len() != 2 {
        return false;
    }
    let Expr::Field(field) = &*call.receiver else {
        return false;
    };
    let valid_sink = expr_path(&field.base, "self")
        && matches!(&field.member, syn::Member::Named(name) if name == "callbacks");
    let arguments: Vec<_> = call.args.iter().collect();
    valid_sink
        && expr_path(
            arguments[0],
            &format!("{ROOT}::EguiTextCommandSurfaceRootEventChildClass::{class}"),
        )
        && matches!(arguments[1], Expr::MethodCall(length) if length.method == "len"
            && length.turbofish.is_none() && length.args.is_empty() && expr_path(&length.receiver, "events"))
}

fn unit_ok(statement: &Stmt) -> bool {
    matches!(statement, Stmt::Expr(Expr::Call(call), None)
        if expr_path(&call.func, "::std::result::Result::Ok") && call.args.len() == 1
            && matches!(call.args.first(), Some(Expr::Tuple(unit)) if unit.elems.is_empty()))
}

fn expr_path(expression: &Expr, expected: &str) -> bool {
    matches!(expression, Expr::Path(value) if value.qself.is_none() && exact_path(&value.path, expected))
}

fn exact_path(path: &syn::Path, expected: &str) -> bool {
    path.leading_colon.is_some() == expected.starts_with("::")
        && path
            .segments
            .iter()
            .all(|segment| segment.arguments.is_empty())
        && path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .eq(expected.trim_start_matches("::").split("::"))
}

fn no_attributes(node: &ItemImpl) -> bool {
    use syn::visit::Visit;
    struct Attributes(bool);
    impl<'ast> Visit<'ast> for Attributes {
        fn visit_attribute(&mut self, _: &'ast syn::Attribute) {
            self.0 = true;
        }
    }
    let mut attributes = Attributes(false);
    attributes.visit_item_impl(node);
    !attributes.0
}

#[cfg(test)]
mod tests;
