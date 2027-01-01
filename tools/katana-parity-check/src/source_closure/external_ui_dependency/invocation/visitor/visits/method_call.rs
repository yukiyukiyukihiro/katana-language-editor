use super::EdgeVisitor;
use crate::source_closure::ast_resolution::span_to_text;
use syn::spanned::Spanned;
use syn::{Expr, ExprMethodCall};

#[path = "reviewed_input_mut.rs"]
mod reviewed_input_mut;

pub(super) fn visit(visitor: &mut EdgeVisitor, node: &ExprMethodCall) {
    if node.method == "input_mut"
        && !reviewed_input_mut::is_non_shortcut_callback(visitor, node.span())
        && visit_input_mut(visitor, node)
    {
        return;
    }
    if node.method == "consume_shortcut" && visitor.shortcut_closure_depth == 0 {
        visitor.invocation_ambiguities.push(format!(
            "consume_shortcut must be called on the immediate input_mut closure binding: {}",
            span_to_text(&visitor.file, &node.span())
        ));
    } else if is_text_edit_show(visitor, node) {
        visitor.add("method", "TextEdit::show", node.span());
        visitor.record_qualified_call("TextEdit::show", node.span());
    }
    syn::visit::visit_expr_method_call(visitor, node);
}

fn visit_input_mut(visitor: &mut EdgeVisitor, node: &ExprMethodCall) -> bool {
    match visitor.receiver_context(node.receiver.as_ref()) {
        Some(true) => visit_context_input_mut(visitor, node),
        receiver => reject_ambiguous_input_mut(visitor, node, receiver),
    }
}

fn visit_context_input_mut(visitor: &mut EdgeVisitor, node: &ExprMethodCall) -> bool {
    match super::super::shortcut::input_mut_shortcut_span(node) {
        Ok(span) => {
            visitor.add("method", "InputState::consume_shortcut", span);
            visitor.shortcut_closure_depth += 1;
            syn::visit::visit_expr_method_call(visitor, node);
            visitor.shortcut_closure_depth -= 1;
            true
        }
        Err(reason) => {
            visitor.invocation_ambiguities.push(format!(
                "egui::Context::input_mut shortcut provenance rejected: {reason}: {}",
                span_to_text(&visitor.file, &node.span())
            ));
            false
        }
    }
}

fn reject_ambiguous_input_mut(
    visitor: &mut EdgeVisitor,
    node: &ExprMethodCall,
    receiver: Option<bool>,
) -> bool {
    let reason = match receiver {
        Some(false) => "input_mut receiver is not egui::Context",
        None => "input_mut receiver provenance is ambiguous",
        Some(true) => unreachable!(),
    };
    visitor.invocation_ambiguities.push(format!(
        "{reason}: {}",
        span_to_text(&visitor.file, &node.span())
    ));
    false
}

fn is_text_edit_show(visitor: &EdgeVisitor, node: &ExprMethodCall) -> bool {
    node.method == "show"
        && matches!(node.receiver.as_ref(), Expr::Path(path)
            if path.path.segments.len() == 1
                && visitor.text_edit_bindings.get(&EdgeVisitor::path_symbol(&path.path))
                    == Some(&visitor.closure_depth))
}
