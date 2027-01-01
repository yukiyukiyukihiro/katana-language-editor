#!/usr/bin/env python3
"""Conservative documentation-only validation for CI and Git hooks."""
import os
import posixpath
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit

from docs_markdown import inline_destinations, markdown_lint

DOCS = frozenset({"README.md", "README.ja.md", "README.en.md"})
ZERO = re.compile(r"^0+$")
OID = re.compile(r"^[0-9a-f]{40,64}$")
FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")
HTML_LINK = re.compile(r"\b(?:href|src)\s*=\s*(['\"])(.*?)\1", re.IGNORECASE)
REFERENCE = re.compile(r"^ {0,3}\[[^\]]+\]:\s*(?:<([^>]+)>|(\S+))")


def git(*args):
    return subprocess.check_output(["git", *args], stderr=subprocess.DEVNULL)


def regular_docs(base, tip):
    """Return paths or None; malformed diff, deletion, rename or mode change is full."""
    if not base or not tip or ZERO.fullmatch(base) or ZERO.fullmatch(tip):
        return None
    if not OID.fullmatch(base) or not OID.fullmatch(tip):
        return None
    raw = git("diff", "--raw", "-z", "--no-renames", base, tip, "--")
    fields = raw.split(b"\0")
    if fields[-1] != b"" or len(fields) % 2 != 1 or not raw:
        return None
    paths = []
    for header, path in zip(fields[0:-1:2], fields[1:-1:2]):
        meta = header.decode("ascii").split()
        name = path.decode("utf-8")
        if len(meta) != 5 or name not in DOCS:
            return None
        old, new, _, _, action = meta
        if new != "100644" or (old, action) not in { (":100644", "M"), (":000000", "A") }:
            return None
        paths.append(name)
    return paths


def check_link(path, destination, tip):
    if destination.startswith("#"):
        return
    parts = urlsplit(destination)
    if parts.scheme in {"http", "https"}:
        if not parts.hostname or any(c.isspace() for c in destination):
            raise ValueError(f"{path}: invalid URL: {destination}")
        return
    if parts.scheme == "mailto" and parts.path:
        return
    if parts.scheme or parts.netloc or destination.startswith("/"):
        raise ValueError(f"{path}: unsupported link: {destination}")
    target = posixpath.normpath(posixpath.join(posixpath.dirname(path), unquote(parts.path)))
    if target == ".." or target.startswith("../"):
        raise ValueError(f"{path}: link escapes repository: {destination}")
    if target == ".":
        return
    try:
        git("cat-file", "-e", f"{tip}:{target}")
    except subprocess.CalledProcessError as error:
        raise ValueError(f"{path}: missing relative link target: {destination}") from error


def check_markdown(path, tip):
    content = git("show", f"{tip}:{path}").decode("utf-8")
    if not content.strip() or "\x00" in content or not content.endswith("\n"):
        raise ValueError(f"{path}: empty, binary or missing final newline")
    active = None
    for number, line in enumerate(content.splitlines(), 1):
        fence = FENCE.match(line)
        if fence:
            run, suffix = fence.groups()
            if active is None:
                active = run
            elif run[0] == active[0] and len(run) >= len(active) and not suffix.strip():
                active = None
            continue
        if active is not None:
            continue
        line = re.sub(r"`[^`]*`", "", line)
        try:
            for destination in inline_destinations(line):
                check_link(path, destination, tip)
        except ValueError as error:
            raise ValueError(f"{path}:{number}: {error}") from error
        for match in HTML_LINK.finditer(line):
            check_link(path, match.group(2), tip)
        match = REFERENCE.match(line)
        if match:
            check_link(path, match.group(1) or match.group(2), tip)
    if active is not None:
        raise ValueError(f"{path}: unclosed Markdown code fence")
    markdown_lint(path, content)


def inspect(base, tip):
    try:
        paths = regular_docs(base, tip)
    except (ValueError, UnicodeError, subprocess.CalledProcessError):
        return None
    return paths


def history_docs(base, tip):
    """Inspect every pushed commit, not just the endpoint; merges require full."""
    try:
        git("merge-base", "--is-ancestor", base, tip)
        rows = git("rev-list", "--parents", f"{base}..{tip}").decode().splitlines()
        if not rows:
            return None
        for row in rows:
            fields = row.split()
            if len(fields) != 2 or inspect(fields[1], fields[0]) is None:
                return None
        return inspect(base, tip)
    except (ValueError, UnicodeError, subprocess.CalledProcessError):
        return None


def branch_is_release(ref):
    return not ref.startswith("refs/heads/") or ref.startswith("refs/heads/release/")


def main():
    mode = sys.argv[1]
    if mode in {"commit", "push"}:
        from docs_hooks import run_hook
        return run_hook(mode)
    if mode == "ci":
        base, tip, ref = sys.argv[2:5]
        paths = None if branch_is_release(ref) else history_docs(base, tip)
        if paths is None:
            print("Full validation required.")
            return 0
        for path in paths:
            check_markdown(path, tip)
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
            output.write("docs_only=true\n")
        print("Documentation change scope and content verified.")
        return 0
    raise ValueError(f"unknown mode: {mode}")


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, UnicodeError, subprocess.CalledProcessError) as error:
        print(error, file=sys.stderr)
        sys.exit(1)
