use super::{TestDriverVisitor, syntax as ast, types};

pub(super) const STAGE_STATEMENTS: usize = 4;

pub(super) struct Stage {
    pub(super) session: String,
    pub(super) scope: String,
}

struct Source {
    session: String,
    key: String,
    host: String,
}

pub(super) fn validate(
    visitor: &TestDriverVisitor,
    statements: &[syn::Stmt; STAGE_STATEMENTS],
) -> Option<Stage> {
    let [key_stmt, host_stmt, grant, sync] = statements;
    let Source { session, key, host } = source(visitor, key_stmt, host_stmt)?;
    let grant_names = ast::tuple(grant)?;
    let [scope, projection] = grant_names.as_slice() else {
        return None;
    };
    let open = grant_call(grant)?;
    let sync = ast::method(
        ast::fallible(ast::expression(sync, true)?)?,
        "synchronize_stage",
        1,
    )?;
    if !ast::named(&open.receiver, &host)
        || !ast::named(open.args.first()?, &key)
        || !ast::named(&sync.receiver, &session)
        || !ast::named(sync.args.first()?, projection)
        || !ast::unique(visitor, &[&key, &host, scope, projection, &session])
    {
        return None;
    }
    Some(Stage {
        session,
        scope: scope.clone(),
    })
}

fn grant_call(grant: &syn::Stmt) -> Option<&syn::ExprMethodCall> {
    ast::method(
        ast::fallible(ast::value(grant)?)?,
        "begin_standalone_input",
        1,
    )
}

fn source(
    visitor: &TestDriverVisitor,
    key_stmt: &syn::Stmt,
    host_stmt: &syn::Stmt,
) -> Option<Source> {
    let key = ast::binding(key_stmt, false)?;
    let begin = ast::method(ast::fallible(ast::value(key_stmt)?)?, "begin_session", 0)?;
    let session = types::session(visitor, &begin.receiver)?;
    let host = ast::binding(host_stmt, false)?;
    if ast::receiver(ast::value(host_stmt)?, &["provider", "host", "clone"])? != key {
        return None;
    }
    Some(Source { session, key, host })
}
