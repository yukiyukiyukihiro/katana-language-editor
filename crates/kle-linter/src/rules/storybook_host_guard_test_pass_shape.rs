use super::{TestDriverVisitor, scope::expression_name};
use crate::span::SpanOps;

#[path = "storybook_host_guard_test_pass_lifecycle.rs"]
mod lifecycle;

#[path = "storybook_host_guard_test_sealed.rs"]
mod sealed;

#[path = "storybook_host_guard_test_closed_editor.rs"]
mod closed_editor;

impl TestDriverVisitor {
    pub(super) fn canonical_run(&self, block: &syn::Block) -> Option<(usize, usize)> {
        if let Some(location) = self.adapter_run_location(block) {
            return Some(location);
        }
        let [
            syn::Stmt::Local(frame),
            syn::Stmt::Local(output),
            syn::Stmt::Expr(clear, _),
            syn::Stmt::Local(result),
            syn::Stmt::Expr(tail, None),
        ] = block.stmts.as_slice()
        else {
            return None;
        };
        let (frame_name, output_name) = self.driver_binding_names(frame, output, result)?;
        if !self.valid_sink_lifecycle(frame, result, &frame_name, &output_name)
            || !super::render_shape::is_clear(clear, &output_name)
            || !super::render_shape::is_result_tuple(tail, &frame_name, &output_name)
        {
            return None;
        }
        self.run_location(output, &frame_name)
    }

    fn adapter_run_location(&self, block: &syn::Block) -> Option<(usize, usize)> {
        closed_editor::run_location(self, block).or_else(|| sealed::run_location(self, block))
    }

    fn driver_binding_names(
        &self,
        frame: &syn::Local,
        output: &syn::Local,
        result: &syn::Local,
    ) -> Option<(String, String)> {
        let frame_name = lifecycle::binding(frame, true)?;
        let output_name = lifecycle::binding(output, true)?;
        if frame_name == output_name
            || self.scope.count(&frame_name) != 2
            || !self.scope.unique(&output_name)
            || lifecycle::binding(result, false)? != frame_name
            || self.scope.binds("Ok")
            || self.origins.reserved_macro("Ok")
        {
            return None;
        }
        Some((frame_name, output_name))
    }

    fn run_location(&self, output: &syn::Local, frame: &str) -> Option<(usize, usize)> {
        let syn::Expr::MethodCall(call) = &*output.init.as_ref()?.expr else {
            return None;
        };
        if self.scope.binds("input")
            || !self.run_ui_shape(call, Some(frame))
            || !input_call(call.args.first()?)
        {
            return None;
        }
        let location = SpanOps::start(call.method.span());
        Some((location.line, location.column))
    }

    fn valid_sink_lifecycle(
        &self,
        frame: &syn::Local,
        result: &syn::Local,
        frame_name: &str,
        output_name: &str,
    ) -> bool {
        lifecycle::pass_constructor(frame, &self.scope, &self.origins)
            && lifecycle::finish(result, frame_name, output_name)
    }
}

fn input_call(expr: &syn::Expr) -> bool {
    let syn::Expr::Call(call) = expr else {
        return false;
    };
    call.attrs.is_empty()
        && expression_name(&call.func).as_deref() == Some("input")
        && call.args.len() == 1
        && call.args.first().and_then(expression_name).as_deref() == Some("events")
}
