use syn::{Expr, Pat, Path};

pub(super) fn registered_variant(raw: &str) -> Result<String, String> {
    let action = syn::parse_str::<Expr>(raw).map_err(|error| error.to_string())?;
    let path = match &action {
        Expr::Path(value) => &value.path,
        Expr::Struct(value) => &value.path,
        Expr::Call(call) => match call.func.as_ref() {
            Expr::Path(value) => &value.path,
            _ => return Err("unsupported command action constructor".into()),
        },
        _ => return Err("unsupported command action expression".into()),
    };
    variant(path)
}

pub(super) fn arm_variants(pattern: &Pat) -> Result<Vec<String>, String> {
    match pattern {
        Pat::Or(value) => value.cases.iter().map(arm_variant).collect(),
        single => Ok(vec![arm_variant(single)?]),
    }
}

fn arm_variant(pattern: &Pat) -> Result<String, String> {
    let path = match pattern {
        Pat::Path(value) => &value.path,
        Pat::Struct(value) if value.fields.iter().all(|field| unconstrained(&field.pat)) => {
            &value.path
        }
        Pat::TupleStruct(value) if value.elems.iter().all(unconstrained) => &value.path,
        _ => return Err("dispatch pattern is not an unconditional action variant".into()),
    };
    variant(path)
}

fn unconstrained(pattern: &Pat) -> bool {
    match pattern {
        Pat::Ident(value) => value.subpat.is_none(),
        Pat::Wild(_) | Pat::Rest(_) => true,
        _ => false,
    }
}

fn variant(path: &Path) -> Result<String, String> {
    let mut segments = path.segments.iter();
    match (segments.next(), segments.next(), segments.next()) {
        (Some(action), Some(variant), None)
            if path.leading_colon.is_none()
                && action.ident == "AppAction"
                && action.arguments.is_empty()
                && variant.arguments.is_empty() =>
        {
            Ok(variant.ident.to_string())
        }
        _ => Err("dispatch variant is not a fixed AppAction path".into()),
    }
}
