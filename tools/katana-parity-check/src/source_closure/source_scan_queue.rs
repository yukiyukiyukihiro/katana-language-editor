use super::{ast_scan::SourceClosureVisitor, fingerprint::sha256_hex, scan_state::ScanState};
use std::collections::{BTreeSet, VecDeque};
use std::path::{Path, PathBuf};

pub(in crate::source_closure) trait QueueAuthority {
    fn source_text<'a>(&self, relative: &str, bytes: &'a [u8]) -> Result<&'a str, String> {
        std::str::from_utf8(bytes)
            .map_err(|error| format!("source is not UTF-8: {relative}: {error}"))
    }
    fn parse_error(&self, relative: &str, error: syn::Error) -> String {
        format!("failed to parse source {relative}: {error}")
    }
    fn root(&self) -> &Path;
    fn checked(&self, path: &Path) -> Result<PathBuf, String>;
    fn read(&self, relative: &str) -> Result<Vec<u8>, String>;
    fn verify(&self, relative: &str, sha: &str) -> Result<(), String>;
    fn missing_child(
        &self,
        path: &Path,
        error: String,
        state: &mut ScanState,
    ) -> Result<(), String>;
}

pub(in crate::source_closure) struct QueueCapture {
    pub(in crate::source_closure) state: ScanState,
    pub(in crate::source_closure) sources: Vec<(String, String)>,
}

pub(in crate::source_closure) fn run(
    authority: &impl QueueAuthority,
    seeds: Vec<PathBuf>,
) -> Result<QueueCapture, String> {
    let mut state = ScanState::default();
    let mut queue = VecDeque::from(seeds);
    let mut seen = BTreeSet::new();
    let mut sources = Vec::new();
    while let Some(path) = queue.pop_front() {
        if let Some(source) = scan(authority, &path, &mut state, &mut queue, &mut seen)? {
            sources.push(source);
        }
    }
    state.finalize_unscanned_targets();
    super::qualified_action_binding::resolve(&mut state, |path| authority.read(path))?;
    for (path, file) in &state.files {
        authority.verify(path, &file.sha256)?;
    }
    Ok(QueueCapture { state, sources })
}

pub(in crate::source_closure) fn scan(
    authority: &impl QueueAuthority,
    path: &Path,
    state: &mut ScanState,
    queue: &mut VecDeque<PathBuf>,
    seen: &mut BTreeSet<PathBuf>,
) -> Result<Option<(String, String)>, String> {
    let canonical = authority.checked(path)?;
    if !seen.insert(canonical.clone()) {
        return Ok(None);
    }
    let relative = super::path_resolution::relative_path(authority.root(), &canonical);
    let bytes = authority.read(&relative)?;
    let (text, syntax) = parse(authority, &relative, &bytes)?;
    let sha = sha256_hex(&bytes);
    authority.verify(&relative, &sha)?;
    state.record_file(relative.clone(), sha);
    let mut children = Vec::new();
    SourceClosureVisitor::new(
        authority.root(),
        &canonical,
        &relative,
        state,
        &mut children,
    )
    .scan_file(&syntax);
    enqueue(authority, children, queue, state)?;
    Ok(Some((relative, text.into())))
}

fn enqueue(
    authority: &impl QueueAuthority,
    children: Vec<PathBuf>,
    queue: &mut VecDeque<PathBuf>,
    state: &mut ScanState,
) -> Result<(), String> {
    for child in children {
        match authority.checked(&child) {
            Ok(path) => queue.push_back(path),
            Err(error) => authority.missing_child(&child, error, state)?,
        }
    }
    Ok(())
}

fn parse<'a>(
    authority: &impl QueueAuthority,
    relative: &str,
    bytes: &'a [u8],
) -> Result<(&'a str, syn::File), String> {
    let text = authority.source_text(relative, bytes)?;
    let syntax = syn::parse_file(text).map_err(|error| authority.parse_error(relative, error))?;

    Ok((text, syntax))
}
