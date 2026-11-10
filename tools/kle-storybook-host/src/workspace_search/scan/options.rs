use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
const DEFAULT_SCAN_DEPTH: usize = 10;

#[derive(Clone)]
pub struct WorkspaceScanOptions {
    pub ignored_directories: Vec<String>,
    pub max_depth: usize,
    pub visible_extensions: Vec<String>,
    pub extensionless_excludes: Vec<String>,
    pub cancel_token: Arc<AtomicBool>,
    pub in_memory_dirs: HashSet<PathBuf>,
}

impl Default for WorkspaceScanOptions {
    fn default() -> Self {
        Self {
            ignored_directories: [
                ".git",
                ".terraform",
                "node_modules",
                "target",
                ".idea",
                ".vscode",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
            max_depth: DEFAULT_SCAN_DEPTH,
            visible_extensions: ["md", "markdown", "txt"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            extensionless_excludes: ["LICENSE", "Justfile"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            cancel_token: Arc::new(AtomicBool::new(false)),
            in_memory_dirs: HashSet::new(),
        }
    }
}
