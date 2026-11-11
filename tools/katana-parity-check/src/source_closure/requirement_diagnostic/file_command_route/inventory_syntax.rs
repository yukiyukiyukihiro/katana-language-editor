use syn::{Expr, File, ImplItem, Item, Stmt, Type, spanned::Spanned};

pub(in crate::source_closure::requirement_diagnostic::file_command_route) fn unique_method<'a>(
    file: &'a File,
    owner: &str,
    method: &str,
) -> Result<&'a syn::ImplItemFn, String> {
    unique_impl_method(file, owner, None, method)
}

pub(in crate::source_closure::requirement_diagnostic::file_command_route) fn unique_impl_method<
    'a,
>(
    file: &'a File,
    owner: &str,
    trait_name: Option<&str>,
    method: &str,
) -> Result<&'a syn::ImplItemFn, String> {
    let methods = file
        .items
        .iter()
        .filter_map(|item| implementation_items(item, owner, trait_name))
        .flatten()
        .filter_map(|member| match member {
            ImplItem::Fn(function) if function.sig.ident == method => Some(function),
            _ => None,
        })
        .collect::<Vec<_>>();
    match methods.as_slice() {
        [only] => Ok(only),
        _ => Err(format!(
            "expected a single {owner}::{method} source declaration"
        )),
    }
}

fn implementation_items<'a>(
    item: &'a Item,
    owner: &str,
    trait_name: Option<&str>,
) -> Option<&'a [ImplItem]> {
    let Item::Impl(implementation) = item else {
        return None;
    };
    let Type::Path(path) = implementation.self_ty.as_ref() else {
        return None;
    };
    let matches_trait = match (&implementation.trait_, trait_name) {
        (None, None) => true,
        (Some((path, _)), Some(name)) => path.is_ident(name),
        _ => false,
    };
    let matches_owner = path.qself.is_none()
        && path.path.leading_colon.is_none()
        && path.path.segments.len() == 1
        && path
            .path
            .segments
            .first()
            .is_some_and(|name| name.ident == owner);
    (matches_trait && matches_owner).then_some(implementation.items.as_slice())
}

pub(super) fn extension_statements(statements: &[Stmt]) -> Result<&[Stmt], String> {
    let [
        Stmt::Local(initial),
        extensions @ ..,
        Stmt::Expr(Expr::Call(validation), Some(_)),
        Stmt::Expr(Expr::Path(tail), None),
    ] = statements
    else {
        return Err("fixed command inventory builder shape differs".into());
    };
    let syn::Pat::Ident(binding) = &initial.pat else {
        return Err("command inventory binding is not a local name".into());
    };
    let Expr::Path(validator) = validation.func.as_ref() else {
        return Err("command inventory validator is not a source path".into());
    };
    if binding.ident != "commands"
        || !tail.path.is_ident("commands")
        || !validator
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "validate_shortcuts")
    {
        return Err("fixed command inventory assembly differs".into());
    }
    Ok(extensions)
}

pub(super) fn extension(statement: &Stmt) -> Result<(String, String, proc_macro2::Span), String> {
    let Stmt::Expr(Expr::MethodCall(call), Some(_)) = statement else {
        return Err("command inventory mutation is not a registered extension".into());
    };
    if call.method != "extend"
        || call.args.len() != 1
        || !matches!(
            call.receiver.as_ref(), Expr::Path(receiver) if receiver.path.is_ident("commands")
        )
    {
        return Err("fixed command inventory registration differs".into());
    }
    let Some(Expr::Call(producer)) = call.args.first() else {
        return Err("command inventory mutation has no source registration".into());
    };
    let Expr::Path(path) = producer.func.as_ref() else {
        return Err("command inventory producer is not a qualified source path".into());
    };
    let (module, owner) = registration_path(path, producer.args.is_empty())?;
    Ok((module, owner, call.span()))
}

fn registration_path(path: &syn::ExprPath, no_arguments: bool) -> Result<(String, String), String> {
    let segments = path
        .path
        .segments
        .iter()
        .map(|item| &item.ident)
        .collect::<Vec<_>>();
    match segments.as_slice() {
        [module, owner, get] if no_arguments && *get == "get" => {
            Ok((module.to_string(), owner.to_string()))
        }
        _ => Err("fixed command inventory producer path differs".into()),
    }
}
