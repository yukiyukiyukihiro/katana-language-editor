"""Reject stale reviewed reference bytes before the expensive parity suite."""

from hashlib import sha256
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CANONICAL = (ROOT / "tools/katana-parity-check/src/source_closure/requirement_reference_catalog"
             / "semantic_membership/canonical")


def digest(raw: bytes) -> str:
    return "sha256:" + sha256(raw).hexdigest()


def verify(ledger: bytes, pin: bytes, requirements: bytes) -> None:
    # Rust と同じ固定値を読む。検査中に承認値を書き換えない。
    if pin != (digest(ledger) + "\n").encode("ascii"):
        raise ValueError("reviewed file reference ledger differs from its approved SHA-256")
    # 改行を含む原文を照合し、参照の解決・所属・実行判定は Rust に委ねる。
    section = requirements.partition(b"## Editor Parity Requirements")[2]
    section = section.partition(b"### Non-Aggregate Authoring Leaf Catalog")[0]
    rows = {}
    for row in section.splitlines(keepends=True):
        if row.startswith(b"| `"):
            key = row.split(b"|", 2)[1].strip().strip(b"`")
            rows[key] = row if key not in rows else None
    for item in json.loads(ledger):
        name = item["requirement"]
        row = rows.get(name.encode())
        if row is None or digest(row) != item["row_sha256"]:
            raise ValueError(f"reviewed source row changed or missing: {name}")


def main() -> None:
    verify(
        (CANONICAL / "reviewed_file_references.json").read_bytes(),
        (CANONICAL / "role_contract/reviewed_file_references.sha256").read_bytes(),
        (ROOT / "docs/v0-1-0-editor-requirements.md").read_bytes(),
    )


if __name__ == "__main__":
    main()
