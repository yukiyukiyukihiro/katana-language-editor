use std::path::{Path, PathBuf};

use katana_core::workspace::TreeEntry;

const PATHS: &[&str] = &[
    "zeta.txt",
    "notes/Needle.MD",
    "src/needle.rs",
    "docs/plain.md",
    "cat.txt",
    "dog.txt",
    "scat.md",
    "dogma.md",
    "cat-tail",
    "head-dog",
    "a.b",
    "axb",
    "[x].md",
    "日本語/猫.md",
    "stars/\u{2b50}\u{fe0f}.md",
    "stars/\u{2b50}.md",
    "café.txt",
    "CAFE.txt",
    "UPPER/keep.md",
    "upper/KEEP.MD",
    "no-extension",
    "white space.md",
    "raw/../needle.md",
    "raw//./needle.md",
];

pub(super) fn root() -> PathBuf {
    PathBuf::from("/kle-filename-oracle-no-fs")
}

pub(super) fn file(path: PathBuf) -> TreeEntry {
    TreeEntry::File { path }
}

pub(super) fn directory(path: PathBuf, children: Vec<TreeEntry>) -> TreeEntry {
    TreeEntry::Directory { path, children }
}

pub(super) fn tree(root: &Path) -> Vec<TreeEntry> {
    let mut tree: Vec<TreeEntry> = PATHS.iter().map(|path| file(root.join(path))).collect();
    tree.push(directory(
        root.join("directory-hit"),
        vec![
            file(root.join("deep/visited.bin")),
            directory(
                root.join("directory-hit/nested"),
                vec![file(root.join("plain/deeper.log"))],
            ),
        ],
    ));
    tree.extend([
        file(root.join("src/needle.rs")),
        file(PathBuf::from("/kle-filename-oracle-outside/needle.md")),
        file(PathBuf::from("relative/needle.md")),
        file(PathBuf::from("/")),
    ]);
    tree
}
