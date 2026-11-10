use super::{Activation, TestResult, TextDocumentRegistry, write};
use std::{path::Path, path::PathBuf};

#[path = "close/invalid.rs"]
mod invalid;
#[path = "close/matrix.rs"]
mod matrix;
#[path = "close/reopen.rs"]
mod reopen;
#[path = "close/retained.rs"]
mod retained;

fn four_documents(
    root: &Path,
    readonly: Option<usize>,
) -> TestResult<(TextDocumentRegistry, Vec<PathBuf>)> {
    let paths = ["A", "B", "C", "D"]
        .into_iter()
        .map(|name| write(root, &format!("{name}.md"), name.as_bytes()))
        .collect::<std::io::Result<Vec<_>>>()?;
    let mut registry = TextDocumentRegistry::new();
    for (index, path) in paths.iter().enumerate() {
        let is_readonly = readonly == Some(index);
        assert_eq!(
            registry.activate_text(path, is_readonly)?,
            Activation::Opened
        );
    }
    Ok((registry, paths))
}
