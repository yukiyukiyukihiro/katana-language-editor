use super::super::super::{
    scope::expression_name,
    ui::{closure_parameter, single_expression},
};
use super::super::TestDriverVisitor;
use super::types;

pub(super) fn validate<'a>(
    visitor: &TestDriverVisitor,
    output: &'a syn::Local,
    frame: &str,
) -> Option<&'a syn::ExprMethodCall> {
    let syn::Expr::MethodCall(run) = &*output.init.as_ref()?.expr else {
        return None;
    };
    let (panel, outer_name) = panel(visitor, run)?;
    let (record, inner_name) = record(visitor, panel, &outer_name)?;
    sink(visitor, record, frame, &inner_name).then_some(run)
}

fn panel<'a>(
    visitor: &TestDriverVisitor,
    run: &'a syn::ExprMethodCall,
) -> Option<(&'a syn::ExprMethodCall, String)> {
    if !method(run, "run_ui", 2)
        || !types::reference(visitor, &run.receiver, &["egui", "Context"], false)
        || visitor.scope.binds("input")
        || !input(run.args.first()?)
    {
        return None;
    }
    let syn::Expr::Closure(outer) = run.args.last()? else {
        return None;
    };
    let outer_name = closure_parameter(outer)?;
    let syn::Expr::MethodCall(panel) = single_expression(&outer.body)? else {
        return None;
    };
    visitor
        .scope
        .unique(&outer_name)
        .then_some((panel, outer_name))
}

fn record<'a>(
    visitor: &TestDriverVisitor,
    panel: &'a syn::ExprMethodCall,
    outer_name: &str,
) -> Option<(&'a syn::ExprMethodCall, String)> {
    if !method(panel, "show", 2)
        || !visitor.is_panel_default(&panel.receiver)
        || expression_name(panel.args.first()?).as_deref() != Some(outer_name)
    {
        return None;
    }
    let syn::Expr::Closure(inner) = panel.args.last()? else {
        return None;
    };
    let inner_name = closure_parameter(inner)?;
    let syn::Expr::MethodCall(record) = single_expression(&inner.body)? else {
        return None;
    };
    visitor
        .scope
        .unique(&inner_name)
        .then_some((record, inner_name))
}

fn sink(visitor: &TestDriverVisitor, record: &syn::ExprMethodCall, frame: &str, ui: &str) -> bool {
    if !method(record, "record", 2) || expression_name(&record.receiver).as_deref() != Some(frame) {
        return false;
    }
    let Some(syn::Expr::MethodCall(before)) = record.args.first() else {
        return false;
    };
    let Some(syn::Expr::MethodCall(show)) = record.args.last() else {
        return false;
    };
    let Some(editor) = types::editor(visitor, &show.receiver) else {
        return false;
    };
    method(before, "ui_selection_before_input", 0)
        && method(show, "show_with_closed_frame", 2)
        && types::editor(visitor, &before.receiver).as_deref() == Some(editor.as_str())
        && show.args.first().and_then(expression_name).as_deref() == Some(ui)
        && show
            .args
            .last()
            .is_some_and(|dispatch| types::dispatch(visitor, dispatch))
}

fn method(call: &syn::ExprMethodCall, name: &str, arguments: usize) -> bool {
    call.method == name
        && call.args.len() == arguments
        && call.attrs.is_empty()
        && call.turbofish.is_none()
}

fn input(expression: &syn::Expr) -> bool {
    matches!(expression, syn::Expr::Call(call) if call.attrs.is_empty()
        && expression_name(&call.func).as_deref() == Some("input") && call.args.len() == 1
        && call.args.first().and_then(expression_name).as_deref() == Some("events"))
}
