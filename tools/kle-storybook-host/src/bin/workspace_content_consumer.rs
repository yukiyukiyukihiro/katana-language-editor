use std::{
    error::Error,
    io,
    path::{Path, PathBuf},
};

use katana_language_editor::search::{SearchError, workspace_content::WorkspaceContentOptions};
use kle_storybook_host::{
    WorkspaceContentHit, WorkspaceContentSearch, WorkspaceContentSearchReport,
    WorkspaceContentUnreadable,
};

#[path = "../../../katana-authoring-oracle/src/workspace_content_protocol.rs"]
mod workspace_content_protocol;

use workspace_content_protocol::{
    SCHEMA,
    dto::{Hit, Request, Response, Role, Status, Unreadable},
    error::ProtocolError,
    paths::ProtocolPaths,
    stdio::ProtocolStdio,
};

const ROLE: Role = Role::Consumer;

fn main() -> Result<(), Box<dyn Error>> {
    let request = ProtocolStdio::read_request(io::stdin().lock())?;
    let response = search(&request)?;
    ProtocolStdio::write_response(io::stdout().lock(), &response, ROLE)?;
    Ok(())
}

fn search(request: &Request) -> Result<Response, Box<dyn Error>> {
    let root = Path::new(&request.root);
    let candidates: Vec<PathBuf> = request
        .candidate_files
        .iter()
        .map(|candidate| root.join(candidate))
        .collect();
    let options = WorkspaceContentOptions::new()
        .with_case_sensitive(request.case_sensitive)
        .with_whole_word(request.whole_word)
        .with_regex(request.regex);
    match WorkspaceContentSearch::search(&candidates, &request.query, options, request.limit) {
        Ok(report) => Ok(response_from_report(root, report)?),
        Err(SearchError::Regex(_source)) => Ok(invalid_regex_response()),
        Err(error) => Err(error.into()),
    }
}

fn invalid_regex_response() -> Response {
    Response {
        schema: SCHEMA.to_owned(),
        role: ROLE,
        status: Status::InvalidRegex,
        hits: Vec::new(),
        unreadable: Vec::new(),
    }
}

fn response_from_report(
    root: &Path,
    report: WorkspaceContentSearchReport,
) -> Result<Response, ProtocolError> {
    let hits: Result<Vec<Hit>, ProtocolError> = report
        .hits
        .into_iter()
        .map(|hit| wire_hit(root, hit))
        .collect();
    let unreadable: Result<Vec<Unreadable>, ProtocolError> = report
        .unreadable
        .into_iter()
        .map(|diagnostic| wire_unreadable(root, diagnostic))
        .collect();
    Ok(Response {
        schema: SCHEMA.to_owned(),
        role: ROLE,
        status: Status::Ok,
        hits: hits?,
        unreadable: unreadable?,
    })
}

fn wire_hit(root: &Path, hit: WorkspaceContentHit) -> Result<Hit, ProtocolError> {
    Ok(Hit {
        relative_path: ProtocolPaths::relative_wire(root, &hit.path)?,
        line_index: hit.line_index,
        start_byte: hit.byte_range.start,
        end_byte: hit.byte_range.end,
        snippet: hit.snippet,
    })
}

fn wire_unreadable(
    root: &Path,
    diagnostic: WorkspaceContentUnreadable,
) -> Result<Unreadable, ProtocolError> {
    Ok(Unreadable {
        relative_path: ProtocolPaths::relative_wire(root, &diagnostic.path)?,
        error_kind: format!("{:?}", diagnostic.error.kind()),
    })
}
