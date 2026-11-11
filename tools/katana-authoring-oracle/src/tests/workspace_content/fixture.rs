use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use katana_core::Workspace;
use katana_core::workspace::TreeEntry;

use super::TestResult;

const UPPER: &str = concat!(
    "needle Needle NEEDLE\n",
    "bobcat catfish cat dog hotdog\n",
    "literal a.b [x] (cat|dog) .* +? ^$ \\\n",
    "#[allow(dead_code)] needle\n",
    "#[allow(unused_variables)] ALLOW allow\n",
    "  \n",
);
const RAW: &str = concat!(
    "https://example.test/needle?q=a.b\n",
    "<div data-needle=\"x\">needle</div>\n",
    "```rust\n",
    "let needle = \"日本語⭐️ needle\";\n",
    "```\n",
);
const CRLF: &str = "日本語⭐️ needle\r\n\r\nneedle\r\n";

type FileSnapshot = Vec<(PathBuf, Vec<u8>)>;

pub(super) struct Fixture {
    pub workspace: Workspace,
    bytes: FileSnapshot,
    deleted: PathBuf,
}

impl Fixture {
    fn new(root: &Path) -> io::Result<Self> {
        fs::create_dir(root.join("nested"))?;
        fs::create_dir(root.join("shapes"))?;
        let mut fixture = Self {
            workspace: Workspace::new(root, Vec::new()),
            bytes: Vec::new(),
            deleted: root.join("00-deleted.md"),
        };
        fixture.write("a.MD", UPPER.as_bytes())?;
        fixture.write("nested/b.markdown", RAW.as_bytes())?;
        fixture.write("shapes/crlf.md", CRLF.as_bytes())?;
        fixture.write("shapes/empty.md", b"")?;
        fixture.write("shapes/newlines.md", b"\n\nneedle\n\n")?;
        fixture.write("shapes/space.md", b" \n  \n\t\n")?;
        fixture.write("z.md", "needle\n".repeat(64).as_bytes())?;
        fixture.write("01-invalid.md", b"needle\xff\xfe\n")?;
        fixture.write("02-ignored.txt", b"nonmarkdown-only needle\n")?;
        fixture.write("outside.md", b"outside-only needle\n")?;
        fs::write(&fixture.deleted, b"deleted-only needle\n")?;
        fs::remove_file(&fixture.deleted)?;
        fixture.workspace = Workspace::new(root, reverse_tree(root));
        Ok(fixture)
    }

    fn write(&mut self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let path = self.workspace.root.join(name);
        fs::write(&path, bytes)?;
        self.bytes.push((path, bytes.to_vec()));
        Ok(())
    }

    fn read_bytes(&self) -> io::Result<FileSnapshot> {
        self.bytes
            .iter()
            .map(|(path, _bytes)| Ok((path.clone(), fs::read(path)?)))
            .collect()
    }
}

fn file(root: &Path, name: &str) -> TreeEntry {
    TreeEntry::File {
        path: root.join(name),
    }
}

fn reverse_tree(root: &Path) -> Vec<TreeEntry> {
    vec![
        file(root, "z.md"),
        TreeEntry::Directory {
            path: root.join("shapes"),
            children: vec![
                file(root, "shapes/space.md"),
                file(root, "shapes/newlines.md"),
                file(root, "shapes/empty.md"),
                file(root, "shapes/crlf.md"),
            ],
        },
        TreeEntry::Directory {
            path: root.join("nested"),
            children: vec![file(root, "nested/b.markdown")],
        },
        file(root, "a.MD"),
        file(root, "02-ignored.txt"),
        file(root, "01-invalid.md"),
        file(root, "00-deleted.md"),
    ]
}

pub(super) fn with_fixture<T>(inspect: impl FnOnce(&Fixture) -> TestResult<T>) -> TestResult<T> {
    let directory = tempfile::tempdir()?;
    let inspected = inspect_owned(directory.path(), inspect);
    /* WHY: 比較の成否にかかわらず実削除の失敗を回収し、Drop任せにしない。 */
    let closed = directory.close();
    match (inspected, closed) {
        (Ok((value, original, after)), Ok(())) => {
            assert_eq!(after, original, "tempFS本文bytesが検索で変更された");
            Ok(value)
        }
        (Err(error), Ok(())) => Err(error),
        (Ok(_value), Err(error)) => Err(error.into()),
        (Err(inspect_error), Err(close_error)) => Err(io::Error::other(format!(
            "inspection: {inspect_error}; tempfile.close: {close_error}"
        ))
        .into()),
    }
}

type Inspection<T> = (T, FileSnapshot, FileSnapshot);

fn inspect_owned<T>(
    root: &Path,
    inspect: impl FnOnce(&Fixture) -> TestResult<T>,
) -> TestResult<Inspection<T>> {
    let fixture = Fixture::new(root)?;
    let value = inspect(&fixture)?;
    let after = fixture.read_bytes()?;
    if fixture.deleted.try_exists()? {
        return Err(io::Error::other("削除済み候補が再作成された").into());
    }
    Ok((value, fixture.bytes, after))
}
