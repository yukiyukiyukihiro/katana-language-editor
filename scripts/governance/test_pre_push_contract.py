"""実行手順が承認済みの操作順から外れた時点で検出する。"""

from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

from pre_push_contract import ROOT, main, verify_linux, verify_motion


class PrePushContractTests(unittest.TestCase):
    def test_current_sources_match_independently_reviewed_commands(self):
        main()

    def test_preflight_precedes_local_and_ci_compilation(self):
        just = (ROOT / "Justfile").read_text(encoding="utf-8")
        for path in (
            "pre-push-check: governance-test ",
            "governance-test: collector-contract-preflight",
            "collector-contract-preflight: check-reviewed-references",
            "check-types: check-reviewed-references ",
            "check-reviewed-references:\n    python3 -B scripts/governance/pre_push_contract.py\n",
        ):
            self.assertIn("\n" + path, just)
        ci = (ROOT / ".github/workflows/test-and-build.yml").read_text(encoding="utf-8")
        self.assertLess(ci.index("run: just check-types"), ci.index("run: just unit-test"))

    def test_real_pre_push_and_ci_recipes_stop_before_compilation(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory)
            governance = fixture / "scripts/governance"
            shutil.copytree(ROOT / "scripts/governance/contracts", governance / "contracts")
            shutil.copy(ROOT / "scripts/governance/pre_push_contract.py", governance)
            for recipe, path, old, new, error in (
                ("pre-push-check", "scripts/testing/isolated-linux/entrypoint.sh",
                 "export RUSTY_V8_ARCHIVE_SHA256", "", "isolated Linux entrypoint"),
                ("check-types", "scripts/recipes/storybook.just",
                 "mkdir -p target/acceptance", "mkdir -p target/old", "reviewed output"),
            ):
                with self.subTest(recipe=recipe):
                    actual = (ROOT / path).read_text(encoding="utf-8")
                    self.assertIn(old, actual)
                    target = fixture / path
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_text(actual.replace(old, new), encoding="utf-8")
                    result = subprocess.run(
                        ["just", "--justfile", str(ROOT / "Justfile"), "--working-directory", directory,
                         "VERSION=v0.1.0", recipe],
                        text=True, capture_output=True, timeout=30,
                    )
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn(error, result.stderr)
                    self.assertNotIn("cargo check", result.stderr)
                    self.assertFalse((fixture / "target").exists())
                    target.write_text(actual, encoding="utf-8")

    def test_missing_or_reordered_v8_and_fetch_steps_are_rejected(self):
        linux = (ROOT / "scripts/testing/isolated-linux/entrypoint.sh").read_text(encoding="utf-8")
        start = linux.index('if [[ "$task" == pre-push-check ]]; then')
        end = linux.index('if [[ "$stage" == prepare ]]; then')
        archive = linux[start:end]
        without = linux[:start] + linux[end:]
        offline = "export CARGO_NET_OFFLINE=true"
        fetch = "cargo fetch --locked --manifest-path /workspace/Cargo.toml"
        for case, source in {
            "legacy without V8": without,
            "archive after prepare exits": without.replace(offline, archive + offline),
            "test downloads": linux.replace('oracle_v8.py "$stage"', "oracle_v8.py prepare"),
            "missing checksum": linux.replace("export RUSTY_V8_ARCHIVE_SHA256", ""),
            "missing fetch": linux.replace(fetch, ""),
            "missing offline": linux.replace(offline, ""),
        }.items():
            with self.subTest(case=case), self.assertRaisesRegex(ValueError, "isolated Linux"):
                verify_linux(source)

    def test_old_motion_output_and_incomplete_gate_are_rejected(self):
        source = (ROOT / "scripts/recipes/storybook.just").read_text(encoding="utf-8")
        mkdir = "mkdir -p target/acceptance"
        invoke = "    just storybook-motion-artifact\n"
        start = source.index("    set -euo", source.index("storybook-motion-artifact:"))
        stop = source.index("    {{CARGO}} run", start)
        legacy = '    output_dir="{{STORYBOOK_MOTION_ARTIFACT_OUTPUT}}"; '
        legacy += 'if test -z "$output_dir"; then output_dir="target/acceptance/'
        legacy += 'kle-storybook-motion-artifact-$(date -u +%Y%m%dT%H%M%SZ)-$$"; fi; '
        for case, changed in {
            "legacy command": source[:start] + legacy + source[stop:].lstrip(),
            "missing parent": source.replace(mkdir, ""),
            "wrong parent": source.replace(mkdir, "mkdir -p target/other"),
            "wrong destination": source.replace('output_dir="target/', 'output_dir="other/'),
            "missing generation": source.replace(invoke, ""),
            "test before generation": source.replace(invoke, "") + invoke,
            "missing test": source.split(invoke)[0] + invoke,
        }.items():
            with self.subTest(case=case), self.assertRaises(ValueError):
                verify_motion(changed)
