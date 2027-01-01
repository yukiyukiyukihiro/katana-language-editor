use super::{TestDriverVisitor, lifecycle};
use crate::span::SpanOps;

#[path = "storybook_host_guard_test_sealed/finish.rs"]
mod finish;
#[path = "storybook_host_guard_test_sealed/render.rs"]
mod render;
#[path = "storybook_host_guard_test_sealed/stage.rs"]
mod stage;
#[path = "storybook_host_guard_test_sealed/syntax.rs"]
mod syntax;
#[path = "storybook_host_guard_test_sealed/types.rs"]
mod types;

pub(super) fn run_location(
    visitor: &TestDriverVisitor,
    block: &syn::Block,
) -> Option<(usize, usize)> {
    /* WHY: 描画だけを許可せず、同じstageの配送・完了まで一体で照合する。 */
    let (opening, rest) = block
        .stmts
        .split_first_chunk::<{ stage::STAGE_STATEMENTS }>()?;
    let (drawing, rest) = rest.split_first_chunk::<{ render::RENDER_STATEMENTS }>()?;
    let closing = rest.try_into().ok()?;
    let stage = stage::validate(visitor, opening)?;
    let rendered = render::validate(visitor, &stage, drawing)?;
    finish::validate(visitor, &stage, &rendered, closing)?;
    let location = SpanOps::start(rendered.run.method.span());
    Some((location.line, location.column))
}
