use super::super::super::model::ExpressionKind;
use syn::Expr;

pub(super) fn classify(value: &Expr) -> Result<ExpressionKind, String> {
    match value {
        Expr::Call(_) => Ok(ExpressionKind::Call),
        Expr::MethodCall(_) => Ok(ExpressionKind::MethodCall),
        Expr::Assign(_) => Ok(ExpressionKind::Assignment),
        Expr::Return(_) => Ok(ExpressionKind::Return),
        Expr::If(_) => Ok(ExpressionKind::If),
        Expr::Match(_) => Ok(ExpressionKind::Match),
        Expr::Closure(_) => Ok(ExpressionKind::Closure),
        Expr::ForLoop(_) => Ok(ExpressionKind::For),
        Expr::While(_) => Ok(ExpressionKind::While),
        Expr::Loop(_) => Ok(ExpressionKind::Loop),
        Expr::Macro(_) => Ok(ExpressionKind::MacroSourceOnly),
        other => primitive(other),
    }
}

fn primitive(value: &Expr) -> Result<ExpressionKind, String> {
    match value {
        Expr::Array(_)
        | Expr::Binary(_)
        | Expr::Block(_)
        | Expr::Break(_)
        | Expr::Cast(_)
        | Expr::Continue(_)
        | Expr::Field(_)
        | Expr::Group(_)
        | Expr::Index(_)
        | Expr::Let(_)
        | Expr::Lit(_)
        | Expr::Paren(_)
        | Expr::Path(_)
        | Expr::Range(_)
        | Expr::Reference(_)
        | Expr::Repeat(_)
        | Expr::Struct(_)
        | Expr::Try(_)
        | Expr::Tuple(_)
        | Expr::Unary(_) => Ok(ExpressionKind::Value),
        _ => Err("unreviewed or opaque expression kind in source program".into()),
    }
}
