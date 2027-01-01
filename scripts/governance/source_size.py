"""Git の index と実検査ツリーに同一の物理行数規約を適用する。"""
import argparse
from pathlib import Path
import subprocess
import sys


MAX_LINES = 200
EXTENSIONS = {
    ".rs", ".inc", ".py", ".sh", ".bash", ".zsh", ".ps1", ".cmd", ".bat",
    ".swift", ".m", ".mm", ".c", ".cpp", ".h", ".hpp", ".rb", ".js",
    ".ts", ".tsx", ".jsx", ".mjs", ".cjs", ".just", ".yml", ".yaml",
}
ENTRYPOINTS = {"justfile", ".justfile", "makefile", "dockerfile", "containerfile"}


def git(*args):
    return subprocess.check_output(["git", *args])


def paths(*args):
    return (Path(name.decode("utf-8")) for name in git(*args, "-z").split(b"\0") if name)


def staged_files():
    # 作業ツリーの短いファイルによる、長いステージ済みファイルの隠蔽を防ぐ。
    for path in paths("diff", "--cached", "--name-only", "--no-renames", "--diff-filter=ACMT"):
        entry = git("--literal-pathspecs", "ls-files", "--stage", "-z", "--", str(path))
        if not entry.startswith((b"100644 ", b"100755 ")):
            raise ValueError(f"{path}: expected a regular staged file")
        yield path, git("cat-file", "blob", entry.split(b" ", 2)[1].decode("ascii"))


def workspace_files():
    for path in paths("ls-files", "--cached", "--others", "--exclude-standard"):
        if not is_source(path) and path.suffix and not path.exists():
            continue
        if path.is_symlink() or not path.is_file():
            raise ValueError(f"{path}: expected a regular source tree entry")
        if is_source(path):
            yield path, path.read_bytes()
        else:
            with path.open("rb") as stream:
                if stream.read(2) == b"#!":
                    yield path, b"#!" + stream.read()


def is_source(path):
    # 配布時に .data を付けた実装と、起動先で Python に戻す収集ドライバーも検査する。
    if path.suffix.lower() == ".data":
        if path.name.lower().endswith("-capture.data"):
            return True
        path = path.with_suffix("")
    return (
        path.suffix.lower() in EXTENSIONS
        or path.name.lower() in ENTRYPOINTS
        or path.name.lower().startswith(("dockerfile.", "containerfile."))
    )


def check(files):
    failures = []
    checked = 0
    for path, data in files:
        if not is_source(path) and not data.startswith(b"#!"):
            continue
        checked += 1
        lines = data.count(b"\n") + int(bool(data) and not data.endswith(b"\n"))
        if lines > MAX_LINES:
            failures.append(f"{path}: {lines} lines exceeds {MAX_LINES}")
    return checked, failures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--staged", action="store_true")
    args = parser.parse_args()
    try:
        checked, failures = check(staged_files() if args.staged else workspace_files())
        if not args.staged and not checked:
            raise ValueError("no implementation files found")
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(error, file=sys.stderr)
        return 1
    for message in failures:
        print(message, file=sys.stderr)
    print(f"source-size: checked={checked} violations={len(failures)} limit={MAX_LINES}")
    return int(bool(failures))


if __name__ == "__main__":
    sys.exit(main())
