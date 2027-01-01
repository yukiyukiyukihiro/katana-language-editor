"""Structural contract for the release workflow's native IME publication gate."""

import re
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
WORKFLOW = ROOT / ".github/workflows/release.yml"
NAME = "Verify three-OS native IME publication proof"
EXPECTED = '''      - name: Verify three-OS native IME publication proof
        env:
          GH_TOKEN: ${{ github.token }}
          KLE_IME_TRIGGER_SHA: ${{ github.event.pull_request.head.sha || github.sha }}
        run: |
          set -euo pipefail
          python3 -B scripts/testing/native_ime_intake.py "$GITHUB_SHA" "$KLE_IME_TRIGGER_SHA" "$GITHUB_RUN_ID" "$GITHUB_RUN_ATTEMPT"'''


def job(source, name):
    blocks = re.split(r"(?=^  [a-z][a-z0-9-]+:\s*$)", source, flags=re.MULTILINE)
    matches = [block for block in blocks if block.startswith(f"  {name}:\n")]
    if len(matches) != 1:
        raise AssertionError(f"expected one job: {name}")
    return matches[0]


def step(source, name):
    blocks = re.findall(r"^      - name: .*?(?=^      - name:|\Z)", source,
                        flags=re.MULTILINE | re.DOTALL)
    matches = [block.rstrip() for block in blocks if block.startswith(f"      - name: {name}\n")]
    if len(matches) != 1:
        raise AssertionError(f"expected one step: {name}")
    return matches[0]


def verify(source):
    release = job(source, "release")
    target = step(release, NAME)
    if target != EXPECTED:
        raise AssertionError("native IME publication step changed")
    labels = (
        "Verify D2 native publication proof",
        NAME,
        "Release check",
        "Create release tag",
        "Create GitHub Release",
        "Publish crates.io",
    )
    positions = [release.index(f"- name: {label}") for label in labels]
    if positions != sorted(positions):
        raise AssertionError("native IME publication must precede release mutation")


class NativeImePublicationGateTests(unittest.TestCase):
    def test_release_has_exact_gate_before_all_publication_mutations(self):
        verify(WORKFLOW.read_text(encoding="utf-8"))

    def test_mutations_cannot_delete_move_or_bypass_gate(self):
        source = WORKFLOW.read_text(encoding="utf-8")
        release = job(source, "release")
        target = step(release, NAME)
        release_check = step(release, "Release check")
        cases = {
            "deleted": source.replace(target + "\n", "", 1),
            "moved": source.replace(target + "\n\n" + release_check,
                                    release_check + "\n\n" + target, 1),
            "if": source.replace(target, target.replace("        env:",
                                                          "        if: always()\n        env:"), 1),
            "continue-on-error": source.replace(target, target.replace(
                "        env:", "        continue-on-error: true\n        env:"), 1),
            "wrong-sha": source.replace(target, target.replace(
                '"$GITHUB_SHA"', '"$KLE_IME_TRIGGER_SHA"'), 1),
        }
        for mutation, mutated in cases.items():
            with self.subTest(mutation=mutation):
                with self.assertRaises(AssertionError):
                    verify(mutated)


if __name__ == "__main__":
    unittest.main()
