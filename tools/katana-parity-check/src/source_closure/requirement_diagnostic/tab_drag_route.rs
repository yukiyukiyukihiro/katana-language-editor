#[path = "tab_drag_route/ast.rs"]
mod ast;
use ast::{find_if, find_statement, method};

const CALLER: &str = "crates/katana-ui/src/views/top_bar/tab_bar/tab_item/mod.rs";
const WRAPPER: &str = "crates/katana-ui/src/views/top_bar/tab_bar/tab_item/drag.rs";
const ROUTE: &str = "crates/katana-ui/src/views/top_bar/tab_drag.rs";
const DRAG: &str = "crates/katana-ui/src/views/top_bar/tab_bar/drag.rs";

#[derive(serde::Serialize)]
pub(in crate::source_closure::requirement_diagnostic) struct TabDragRouteDiagnostic {
    requirement_id: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    sources: Vec<FixedSource>,
    routes: Vec<RouteSpan>,
}

#[derive(serde::Serialize)]
struct FixedSource {
    path: &'static str,
    sha256: String,
}

#[derive(serde::Serialize)]
struct RouteSpan {
    distinction: &'static str,
    path: &'static str,
    start_line: usize,
    start_column: usize,
    end_line: usize,
    end_column: usize,
}

fn span(path: &'static str, distinction: &'static str, span: proc_macro2::Span) -> RouteSpan {
    let start = span.start();
    let end = span.end();
    RouteSpan {
        distinction,
        path,
        start_line: start.line,
        start_column: start.column + 1,
        end_line: end.line,
        end_column: end.column + 1,
    }
}

fn matches_tokens(span: proc_macro2::Span, expected: &str) -> bool {
    let actual = span
        .source_text()
        .and_then(|value| value.parse::<proc_macro2::TokenStream>().ok());
    let Ok(expected) = expected.parse::<proc_macro2::TokenStream>() else {
        return false;
    };
    actual.is_some_and(|value| value.to_string() == expected.to_string())
}

fn verify(caller: &str, wrapper: &str, route: &str) -> Result<Vec<RouteSpan>, String> {
    let caller = syn::parse_file(caller).map_err(|error| error.to_string())?;
    let wrapper = syn::parse_file(wrapper).map_err(|error| error.to_string())?;
    let route = syn::parse_file(route).map_err(|error| error.to_string())?;

    let show = method(&caller, "show")?;
    let handle_drag = method(&wrapper, "handle_drag")?;
    let check_drag_stopped = method(&wrapper, "check_drag_stopped")?;
    let route_handle = method(&route, "handle_drag")?;
    let route_stopped = method(&route, "check_drag_stopped")?;

    let (ghost_call, stopped_call, wrapper_drag, wrapper_stopped) =
        verify_wrapper_calls(show, handle_drag, check_drag_stopped)?;
    let (stop_guard, ghost_store, ghost_render, stopped_guard, ghost_fetch) =
        verify_route_guards(route_handle, route_stopped)?;
    Ok(vec![
        span(CALLER, "document_tab_ghost_call", ghost_call),
        span(CALLER, "document_tab_drag_stopped_call", stopped_call),
        span(WRAPPER, "typed_handle_drag_wrapper", wrapper_drag),
        span(WRAPPER, "typed_drag_stopped_wrapper", wrapper_stopped),
        span(ROUTE, "drag_active_guard", stop_guard),
        span(ROUTE, "ghost_x_store", ghost_store),
        span(ROUTE, "ghost_render", ghost_render),
        span(ROUTE, "drag_stopped_guard", stopped_guard),
        span(ROUTE, "ghost_x_retrieval", ghost_fetch),
    ])
}

type WrapperCallSpans = (
    proc_macro2::Span,
    proc_macro2::Span,
    proc_macro2::Span,
    proc_macro2::Span,
);
type RouteGuardSpans = (
    proc_macro2::Span,
    proc_macro2::Span,
    proc_macro2::Span,
    proc_macro2::Span,
    proc_macro2::Span,
);

fn verify_wrapper_calls(
    show: &syn::ImplItemFn,
    handle_drag: &syn::ImplItemFn,
    check_drag_stopped: &syn::ImplItemFn,
) -> Result<WrapperCallSpans, String> {
    Ok((
        required_statement(
            show,
            "let ghost_info = self.handle_drag(ui, &tab_interact, tab_rect, &title, is_changelog);",
        )?,
        required_statement(
            show,
            "let dragged_source = self.check_drag_stopped(ui, &tab_interact);",
        )?,
        required_statement(
            handle_drag,
            "TabDragOps::handle_drag(ui, DOCUMENT_TAB_DRAG_ID, self.idx, tab_interact, full_rect, |ui, ghost_rect| { super::super::tab_ghost::render_drag_ghost(ui, self.idx, ghost_rect, title, is_changelog, self.is_active, self.doc.is_pinned,); },)",
        )?,
        required_statement(
            check_drag_stopped,
            "TabDragOps::check_drag_stopped(ui, DOCUMENT_TAB_DRAG_ID, self.idx, tab_interact)",
        )?,
    ))
}

fn verify_route_guards(
    route_handle: &syn::ImplItemFn,
    route_stopped: &syn::ImplItemFn,
) -> Result<RouteGuardSpans, String> {
    Ok((
        required_branch(route_handle, "!is_dragged", "return None;")?,
        required_statement(
            route_handle,
            "ui.memory_mut(|memory| { memory.data.insert_temp(Self::ghost_x_id(id_salt, index), ghost_rect.center().x); });",
        )?,
        required_statement(route_handle, "render_ghost(ui, ghost_rect);")?,
        required_branch(route_stopped, "!response.drag_stopped()", "return None;")?,
        required_statement(
            route_stopped,
            "let ghost_x = ui.memory(|memory| { memory.data.get_temp::<f32>(Self::ghost_x_id(id_salt, index)) })?;",
        )?,
    ))
}

mod reviewed_effects;
pub(in crate::source_closure) use reviewed_effects::{
    REORDER_START, SAME_SLOT_TRANSFER_START, SAME_SLOT_UNGROUP_START, drag_route_id,
    reference_tab_drag_candidates, reviewed_tab_drag_candidates,
};

#[path = "tab_drag_route/no_action.rs"]
mod no_action;

#[path = "tab_drag_route/audit.rs"]
mod audit_impl;
pub(super) use audit_impl::audit;

#[cfg(test)]
#[path = "tab_drag_route/tests.rs"]
mod tests;

fn required_statement(
    method: &syn::ImplItemFn,
    expected: &str,
) -> Result<proc_macro2::Span, String> {
    find_statement(method, expected)
}

fn required_branch(
    method: &syn::ImplItemFn,
    condition: &str,
    consequence: &str,
) -> Result<proc_macro2::Span, String> {
    find_if(method, condition, consequence)
}
