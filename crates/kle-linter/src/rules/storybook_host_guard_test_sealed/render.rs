use super::super::super::{render_shape, scope::expression_name, ui};
use super::{TestDriverVisitor, lifecycle, stage::Stage, syntax as ast, types};

pub(super) const RENDER_STATEMENTS: usize = 4;

pub(super) struct Render<'a> {
    pub(super) frame: String,
    pub(super) output: String,
    pub(super) run: &'a syn::ExprMethodCall,
}

pub(super) fn validate<'a>(
    visitor: &TestDriverVisitor,
    stage: &Stage,
    statements: &'a [syn::Stmt; RENDER_STATEMENTS],
) -> Option<Render<'a>> {
    let [sink, output, clear, frame] = statements;
    let sink_name = ast::binding(sink, true)?;
    let output_name = ast::binding(output, true)?;
    let frame_name = ast::binding(frame, false)?;
    if !lifecycle::pass_constructor(ast::local(sink)?, &visitor.scope, &visitor.origins)
        || !render_shape::is_clear(ast::expression(clear, true)?, &output_name)
        || !lifecycle::finish(ast::local(frame)?, &sink_name, &output_name)
        || !ast::unique(visitor, &[&sink_name, &output_name, &frame_name])
    {
        return None;
    }
    let run = ast::method(ast::value(output)?, "run_ui", 2)?;
    validate_run(visitor, stage, run, &sink_name)?;
    Some(Render {
        frame: frame_name,
        output: output_name,
        run,
    })
}

fn validate_run(
    visitor: &TestDriverVisitor,
    stage: &Stage,
    run: &syn::ExprMethodCall,
    sink: &str,
) -> Option<()> {
    if !types::context(visitor, &run.receiver) || !types::input(visitor, run.args.first()?) {
        return None;
    }
    let context = expression_name(&run.receiver)?;
    let input = expression_name(run.args.first()?)?;
    let syn::Expr::Closure(closure) = run.args.last()? else {
        return None;
    };
    let outer = ui::closure_parameter(closure)?;
    let panel = ast::method(ui::single_expression(&closure.body)?, "show", 2)?;
    if !ast::unique(visitor, &[&context, &input]) {
        return None;
    }
    validate_panel(visitor, stage, panel, sink, &outer)
}

fn validate_panel(
    visitor: &TestDriverVisitor,
    stage: &Stage,
    panel: &syn::ExprMethodCall,
    sink: &str,
    outer: &str,
) -> Option<()> {
    if !visitor.is_panel_default(&panel.receiver) || !ast::named(panel.args.first()?, outer) {
        return None;
    }
    let syn::Expr::Closure(closure) = panel.args.last()? else {
        return None;
    };
    let inner = ui::closure_parameter(closure)?;
    let record = ast::method(ui::single_expression(&closure.body)?, "record", 1)?;
    let show = ast::method(record.args.first()?, "show_current_unforwarded", 1)?;
    (ast::named(&record.receiver, sink)
        && ast::named(&show.receiver, &stage.session)
        && ast::named(show.args.first()?, &inner)
        && ast::unique(visitor, &[outer, &inner, sink, &stage.session]))
    .then_some(())
}
