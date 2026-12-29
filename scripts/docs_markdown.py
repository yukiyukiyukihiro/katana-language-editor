"""Markdown のリンク解析と CLI による検証。CI は基準コミットから読み込む。"""
import json
import os
import re
import shutil
import subprocess
import tempfile


def inline_destinations(line):
    """Extract balanced link destinations, including escaped and nested parentheses."""
    for marker in re.finditer(r"(?<!\\)\]\(", line):
        start = marker.end()
        depth = 1
        escaped = False
        angled = False
        for offset in range(start, len(line)):
            char = line[offset]
            if escaped:
                escaped = False
                continue
            if char == "\\":
                escaped = True
                continue
            if char == "<" and offset == start:
                angled = True
            if char == ">":
                angled = False
            if angled:
                continue
            if char == "(":
                depth += 1
            elif char == ")":
                depth -= 1
                if depth == 0:
                    break
        else:
            raise ValueError("incomplete Markdown link")
        value = line[start:offset].strip()
        if value.startswith("<"):
            if ">" not in value:
                raise ValueError("incomplete angle-bracket link")
            yield value[1:value.index(">")]
        elif value:
            yield re.sub(r"\\([()])", r"\1", value.split()[0])
        else:
            raise ValueError("empty Markdown link")


def markdown_lint(path, content):
    executable = shutil.which("markdownlint")
    if executable is None:
        raise ValueError("markdownlint is required (npm install -g markdownlint-cli@0.50.1)")
    # Syntax, link and reference rules only; avoid reformatting valid project prose.
    rules = {"default": False, "MD042": True, "MD047": True, "MD052": True, "MD053": True}
    with tempfile.TemporaryDirectory() as directory:
        config = os.path.join(directory, "markdownlint.json")
        with open(config, "w", encoding="utf-8") as stream:
            json.dump(rules, stream)
        result = subprocess.run([executable, "--config", config, "--stdin"], input=content.encode("utf-8"), capture_output=True)
        if result.returncode:
            raise ValueError(f"{path}: Markdown lint failed: {result.stderr.decode('utf-8', errors='replace')}")
