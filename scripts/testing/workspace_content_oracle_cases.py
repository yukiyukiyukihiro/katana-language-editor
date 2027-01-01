"""Deterministic inputs and owned filesystem fixture for workspace oracle runs."""

from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from types import MappingProxyType

from workspace_content_oracle_wire import MAX_USIZE, SCHEMA

QUERIES = (
    "needle", "Needle", "a.b", "[x]", "(cat|dog)", "cat|dog", ".*", "^", "$",
    r"\b", "日本語", "⭐️", "allow", "ALLOW", "https://", "<div", "```", "",
    " ", "  ", "\t", "\n", "needle\nneedle", r"needle\nneedle",
    r"(?m)^needle$", r"\r$",
)
LIMITS = (0, 1, 3, 50, MAX_USIZE)
INVALID_QUERIES = ("[", "(", "[a-")
INVALID_LIMITS = (0, 50)
_UPPER = (
    "needle Needle NEEDLE\n"
    "bobcat catfish cat dog hotdog\n"
    "literal a.b [x] (cat|dog) .* +? ^$ \\\n"
    "#[allow(dead_code)] needle\n"
    "#[allow(unused_variables)] ALLOW allow\n"
    "  \n"
)
_RAW = (
    "https://example.test/needle?q=a.b\n"
    '<div data-needle="x">needle</div>\n'
    "```rust\n"
    'let needle = "日本語⭐️ needle";\n'
    "```\n"
)
_FILES = {
    "a.MD": _UPPER.encode(),
    "nested/b.markdown": _RAW.encode(),
    "shapes/crlf.md": "日本語⭐️ needle\r\n\r\nneedle\r\n".encode(),
    "shapes/empty.md": b"",
    "shapes/newlines.md": b"\n\nneedle\n\n",
    "shapes/space.md": b" \n  \n\t\n",
    "z.md": b"needle\n" * 64,
    "01-invalid.md": b"needle\xff\xfe\n",
    "02-ignored.txt": b"nonmarkdown-only needle\n",
    "unlisted.md": b"unlisted-only needle\n",
}
_DIRECTORIES = ("nested", "shapes", "02-directory.md")
_CANDIDATES = (
    "00-missing.md", "01-invalid.md", "02-directory.md", "02-ignored.txt",
    "z.md", "shapes/space.md", "shapes/newlines.md", "shapes/empty.md",
    "shapes/crlf.md", "nested/b.markdown", "a.MD", "z.md",
)


@dataclass(frozen=True)
class Case:
    name: str
    query: str
    bits: int
    limit: int
    invalid_regex: bool = False

    def request(self, root: Path, candidate_files: tuple[str, ...]) -> dict:
        return {
            "schema": SCHEMA,
            "root": str(root),
            "query": self.query,
            "case_sensitive": bool(self.bits & 1),
            "whole_word": bool(self.bits & 2),
            "regex": bool(self.bits & 4),
            "limit": self.limit,
            "candidate_files": list(candidate_files),
        }


@dataclass(frozen=True)
class FixtureSnapshot:
    candidate_files: tuple[str, ...]
    expected_file_bytes: Mapping[str, bytes]
    expected_directory_names: tuple[str, ...]


def cases() -> tuple[Case, ...]:
    normal = tuple(
        Case(f"normal-{qi:02d}-{bits:02d}-{li:02d}", query, bits, limit)
        for qi, query in enumerate(QUERIES)
        for bits in range(8)
        for li, limit in enumerate(LIMITS)
    )
    invalid = tuple(
        Case(f"invalid-{qi:02d}-{bits:02d}-{limit}", query, bits, limit, True)
        for qi, query in enumerate(INVALID_QUERIES)
        for bits in (4, 5, 6, 7)
        for limit in INVALID_LIMITS
    )
    return normal + invalid


def expected_fixture() -> FixtureSnapshot:
    return FixtureSnapshot(_CANDIDATES, MappingProxyType(dict(_FILES)), _DIRECTORIES)


def materialize(root: Path) -> list[str]:
    for directory in ("nested", "shapes", "02-directory.md"):
        (root / directory).mkdir(parents=True, exist_ok=True)
    for relative, content in _FILES.items():
        path = root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)
    return list(_CANDIDATES)
