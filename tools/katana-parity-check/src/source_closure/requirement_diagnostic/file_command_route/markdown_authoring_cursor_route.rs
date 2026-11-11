use std::path::Path;

use syn::{
    Expr, ExprCall, ExprIf,
    spanned::Spanned,
    visit::{self, Visit},
};

use super::super::super::shortcut_arbitration::tokens;
use super::{CURSOR, ShortcutRule, SourceText, fixed_text, rule, unique_impl_method};
use crate::source_closure::requirement_reference_catalog::model::SyntaxEvidence;

const LAYOUT_ARG: usize = 8;
const TEXT_EDIT_ARG: usize = 11;
const TAKE: &str = "app.pending_editor_cursor.take()";
const PASS: &str = "self.pending_cursor";
const APPLY: &str = "if let Some(cursor_range) = pending_cursor {
    EditorLogicOps::apply_pending_cursor(ui, response.id, cursor_range);
}";
const TEXT_EDIT: &str = "crates/katana-ui/src/views/panels/editor/text_edit.rs";

struct Delivery {
    path: &'static str,
    owner: &'static str,
    method: &'static str,
    call: &'static str,
    arg_index: usize,
    argument: &'static str,
}

const DELIVERY: &[Delivery] = &[
    Delivery {
        path: "crates/katana-ui/src/views/app_frame/central_content.rs",
        owner: "CentralContent",
        method: "render_single_mode",
        call: "crate::views::panels::editor::EditorContent::new",
        arg_index: LAYOUT_ARG,
        argument: TAKE,
    },
    Delivery {
        path: "crates/katana-ui/src/views/layout/split_horizontal.rs",
        owner: "HorizontalSplit",
        method: "show",
        call: "EditorContent::new",
        arg_index: LAYOUT_ARG,
        argument: TAKE,
    },
    Delivery {
        path: "crates/katana-ui/src/views/layout/split_vertical.rs",
        owner: "VerticalSplit",
        method: "show",
        call: "EditorContent::new",
        arg_index: LAYOUT_ARG,
        argument: TAKE,
    },
    Delivery {
        path: "crates/katana-ui/src/views/panels/editor/ui.rs",
        owner: "EditorContent",
        method: "show",
        call: "super::text_edit::TextEditRenderer::render",
        arg_index: TEXT_EDIT_ARG,
        argument: PASS,
    },
];

pub(super) fn capture(root: &Path) -> Result<Vec<ShortcutRule>, String> {
    let mut routes = DELIVERY
        .iter()
        .map(|spec| delivery(spec, &fixed_text(root, spec.path)?))
        .collect::<Result<Vec<_>, _>>()?;
    routes.push(apply(&fixed_text(root, TEXT_EDIT)?)?);
    Ok(routes)
}

#[derive(Default)]
struct Expressions<'a> {
    calls: Vec<&'a ExprCall>,
    branches: Vec<&'a ExprIf>,
}

impl<'a> Visit<'a> for Expressions<'a> {
    fn visit_expr_call(&mut self, value: &'a ExprCall) {
        self.calls.push(value);
        visit::visit_expr_call(self, value);
    }

    fn visit_expr_if(&mut self, value: &'a ExprIf) {
        self.branches.push(value);
        visit::visit_expr_if(self, value);
    }
}

fn delivery(spec: &Delivery, text: &str) -> Result<ShortcutRule, String> {
    let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
    let source = SourceText::new(text, &syntax)?;
    let method = unique_impl_method(&syntax, spec.owner, None, spec.method)?;
    let mut expressions = Expressions::default();
    expressions.visit_block(&method.block);
    let call_name = tokens(spec.call)?;
    let mut arguments = Vec::new();
    for call in expressions.calls {
        if !matches!(call.func.as_ref(), Expr::Path(_)) {
            continue;
        }
        if tokens(&source.evidence(call.func.span())?.raw)? == call_name {
            let arg = call
                .args
                .iter()
                .nth(spec.arg_index)
                .ok_or("missing cursor argument")?;
            arguments.push(source.evidence(arg.span())?);
        }
    }
    rule(
        spec.path,
        text,
        spec.method,
        arguments,
        &[spec.argument],
        CURSOR,
    )
}

fn apply(text: &str) -> Result<ShortcutRule, String> {
    let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
    let source = SourceText::new(text, &syntax)?;
    let method = unique_impl_method(&syntax, "TextEditRenderer", None, "render")?;
    let mut expressions = Expressions::default();
    expressions.visit_block(&method.block);
    let expected = tokens("let Some(cursor_range) = pending_cursor")?;
    let mut evidence: Vec<SyntaxEvidence> = Vec::new();
    for branch in expressions.branches {
        if tokens(&source.evidence(branch.cond.span())?.raw)? == expected {
            evidence.push(source.evidence(branch.span())?);
        }
    }
    rule(TEXT_EDIT, text, "render", evidence, &[APPLY], CURSOR)
}

#[cfg(test)]
#[path = "markdown_authoring_cursor_route_tests.rs"]
mod tests;
