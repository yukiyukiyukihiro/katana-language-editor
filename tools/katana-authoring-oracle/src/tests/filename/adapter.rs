use std::borrow::Cow;
use std::path::{Path, PathBuf};

use katana_core::workspace::TreeEntry;
use katana_language_editor::search::filename::{FilenameOptions, FilenameQuery};
use katana_ui::shell_logic::ShellLogicOps;
use regex::Regex;

pub(super) struct Case<'a> {
    query: &'a str,
    include_raw: String,
    exclude_raw: String,
    include: Vec<Regex>,
    exclude: Vec<Regex>,
}

impl<'a> Case<'a> {
    pub(super) fn new(
        query: &'a str,
        include: &[&str],
        exclude: &[&str],
    ) -> Result<Self, regex::Error> {
        /* WHY: raw文字列を再parseせず、独立した明示valid segmentから参照引数を作る。 */
        Ok(Self {
            query,
            include_raw: include.join(","),
            exclude_raw: exclude.join(","),
            include: compile_segments(include)?,
            exclude: compile_segments(exclude)?,
        })
    }

    pub(super) fn compare(&self, tree: &[TreeEntry], root: &Path, bits: u8) -> Vec<PathBuf> {
        let plan = FilenameQuery::compile(
            self.query,
            &self.include_raw,
            &self.exclude_raw,
            options(bits),
        );
        let mut actual = Vec::new();
        self.visit(tree, root, bits, &plan, &mut actual);
        let expected = self.reference(tree, root, bits);
        assert_eq!(
            raw_paths(&actual),
            raw_paths(&expected),
            "query={:?}, include={:?}, exclude={:?}, bits={bits}",
            self.query,
            self.include_raw,
            self.exclude_raw,
        );
        actual
    }

    fn reference(&self, tree: &[TreeEntry], root: &Path, bits: u8) -> Vec<PathBuf> {
        let mut results = Vec::new();
        ShellLogicOps::collect_matches(
            tree,
            self.query,
            &self.include,
            &self.exclude,
            root,
            bits & 1 != 0,
            bits & 2 != 0,
            bits & 4 != 0,
            &mut results,
        );
        results
    }

    fn visit(
        &self,
        tree: &[TreeEntry],
        root: &Path,
        bits: u8,
        plan: &FilenameQuery,
        results: &mut Vec<PathBuf>,
    ) {
        for entry in tree {
            self.visit_entry(entry, root, bits, plan, results);
        }
    }

    fn visit_entry(
        &self,
        entry: &TreeEntry,
        root: &Path,
        bits: u8,
        plan: &FilenameQuery,
        results: &mut Vec<PathBuf>,
    ) {
        match entry {
            TreeEntry::File { path } => {
                self.candidate(entry, path, root, bits, plan, results);
            }
            TreeEntry::Directory { children, .. } => {
                self.visit(children, root, bits, plan, results);
            }
        }
    }

    fn candidate(
        &self,
        entry: &TreeEntry,
        path: &Path,
        root: &Path,
        bits: u8,
        plan: &FilenameQuery,
        results: &mut Vec<PathBuf>,
    ) {
        let (name, relative) = host_strings(path, root);
        let matched = plan.is_match(&name, &relative);
        let singleton = self.reference(std::slice::from_ref(entry), root, bits);
        assert_eq!(
            matched,
            !singleton.is_empty(),
            "candidate={path:?}, query={:?}, bits={bits}",
            self.query,
        );
        if matched {
            results.push(path.to_path_buf());
        }
    }
}

fn compile_segments(segments: &[&str]) -> Result<Vec<Regex>, regex::Error> {
    segments.iter().map(|segment| Regex::new(segment)).collect()
}

fn options(bits: u8) -> FilenameOptions {
    FilenameOptions::new()
        .with_case_sensitive(bits & 1 != 0)
        .with_whole_word(bits & 2 != 0)
        .with_regex(bits & 4 != 0)
}

/* WHY: 固定hostのnative抽出だけを行い、FS参照・正規化・coreへのpath方針導入を避ける。 */
fn host_strings<'a>(path: &'a Path, root: &Path) -> (Cow<'a, str>, Cow<'a, str>) {
    let relative = path.strip_prefix(root).unwrap_or(path);
    let name = path
        .file_name()
        .map_or(Cow::Borrowed(""), |name| name.to_string_lossy());
    (name, relative.to_string_lossy())
}

pub(super) fn raw_paths(paths: &[PathBuf]) -> Vec<&std::ffi::OsStr> {
    paths.iter().map(|path| path.as_os_str()).collect()
}
