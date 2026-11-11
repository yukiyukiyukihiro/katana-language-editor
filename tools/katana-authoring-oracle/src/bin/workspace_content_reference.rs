use std::{error::Error, io, path::Path};

use katana_core::{Workspace, search::WorkspaceSearchOps, workspace::TreeEntry};

#[path = "../workspace_content_protocol.rs"]
mod workspace_content_protocol;

use workspace_content_protocol::{
    SCHEMA,
    dto::{Hit, Request, Response, Role, Status},
    error::ProtocolError,
    paths::ProtocolPaths,
    stdio::ProtocolStdio,
};

const ROLE: Role = Role::Reference;

fn main() -> Result<(), Box<dyn Error>> {
    let request = ProtocolStdio::read_request(io::stdin().lock())?;
    let response = Response {
        schema: SCHEMA.to_owned(),
        role: ROLE,
        status: Status::Ok,
        hits: search(&request)?,
        unreadable: Vec::new(),
    };
    ProtocolStdio::write_response(io::stdout().lock(), &response, ROLE)?;
    Ok(())
}

fn workspace_from_request(request: &Request) -> Workspace {
    let root = Path::new(&request.root);
    let tree = request
        .candidate_files
        .iter()
        .map(|candidate| TreeEntry::File {
            path: root.join(candidate),
        })
        .collect();
    Workspace::new(root, tree)
}

fn search(request: &Request) -> Result<Vec<Hit>, ProtocolError> {
    let root = Path::new(&request.root);
    let workspace = workspace_from_request(request);
    let found = WorkspaceSearchOps::search_workspace(
        &workspace,
        &request.query,
        request.case_sensitive,
        request.whole_word,
        request.regex,
        request.limit,
    );
    found
        .into_iter()
        .map(|hit| {
            Ok(Hit {
                relative_path: ProtocolPaths::relative_wire(root, &hit.file_path)?,
                line_index: hit.line_number,
                start_byte: hit.start_col,
                end_byte: hit.end_col,
                snippet: hit.snippet,
            })
        })
        .collect()
}
