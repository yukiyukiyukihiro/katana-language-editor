use super::{TestDriverVisitor, lifecycle};
use crate::span::SpanOps;

#[path = "storybook_host_guard_test_closed_editor/render.rs"]
mod render;
#[path = "storybook_host_guard_test_closed_editor/types.rs"]
mod types;

/* WHY: markerやmethod名だけで許可せず、正規owner型と全passの回収を一体で限定する。 */
pub(super) fn run_location(
    visitor: &TestDriverVisitor,
    block: &syn::Block,
) -> Option<(usize, usize)> {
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
    let (frame_name, output_name) = names(visitor, frame, output, result)?;
    if !super::super::render_shape::is_clear(clear, &output_name)
        || !super::super::render_shape::is_result_tuple(tail, &frame_name, &output_name)
    {
        return None;
    }
    let run = render::validate(visitor, output, &frame_name)?;
    let location = SpanOps::start(run.method.span());
    Some((location.line, location.column))
}

fn names(
    visitor: &TestDriverVisitor,
    frame: &syn::Local,
    output: &syn::Local,
    result: &syn::Local,
) -> Option<(String, String)> {
    let frame_name = lifecycle::binding(frame, true)?;
    let output_name = lifecycle::binding(output, true)?;
    if frame_name == output_name
        || visitor.scope.count(&frame_name) != 2
        || !visitor.scope.unique(&output_name)
        || lifecycle::binding(result, false)? != frame_name
        || !types::constructor(visitor, frame)
        || !lifecycle::finish(result, &frame_name, &output_name)
        || visitor.scope.binds("Ok")
        || visitor.origins.reserved_macro("Ok")
    {
        return None;
    }
    Some((frame_name, output_name))
}
