"""Linux隔離手順と操作媒体の実行経路を、Rustと同じ独立した承認原本で先に照合する。"""

from itertools import takewhile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONTRACTS = Path(__file__).resolve().parent / "contracts"


def verify_linux(source):
    lines = source.splitlines()
    if not lines or lines[0] != "#!/usr/bin/env bash":
        raise ValueError("isolated Linux entrypoint: invalid shebang")
    expected = (CONTRACTS / "isolated-linux.txt").read_text(encoding="utf-8").splitlines()
    commands = [line.strip() for line in lines[1:] if line.strip() and not line.lstrip().startswith("#")]
    if commands != [line for line in expected if line]:
        raise ValueError("isolated Linux entrypoint: reviewed preparation, fetch or offline execution changed")


def verify_motion(source):
    lines = source.splitlines()
    expected = (CONTRACTS / "storybook-motion.txt").read_text(encoding="utf-8").splitlines()
    header = "storybook-motion-artifact:"
    gate = "storybook-motion-artifact-gate:"
    if lines.count(header) != 1 or lines.count(gate) != 1:
        raise ValueError("missing or duplicate motion recipe")
    start = lines.index(header) - 1
    end = lines.index(gate)
    body = takewhile(lambda s: not s.strip() or s[0].isspace(), lines[start + 2:])
    actual = lines[start:start + 2] + [s for s in body if s.strip()]
    if actual != expected:
        raise ValueError("storybook-motion-artifact: reviewed output or preflight changed")
    gate_body = takewhile(lambda s: not s.strip() or s[0].isspace(), lines[end + 1:])
    checked = (CONTRACTS / "storybook-motion-gate.txt").read_text(encoding="utf-8").splitlines()
    if [gate, *(s for s in gate_body if s.strip())] != checked:
        raise ValueError("motion generation must precede the exact KUC plan test")


def main():
    verify_linux((ROOT / "scripts/testing/isolated-linux/entrypoint.sh").read_text(encoding="utf-8"))
    verify_motion((ROOT / "scripts/recipes/storybook.just").read_text(encoding="utf-8"))


if __name__ == "__main__":
    main()
