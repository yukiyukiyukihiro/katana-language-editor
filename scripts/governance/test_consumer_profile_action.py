import os
import pathlib
import shutil
import subprocess
import tempfile
import unittest


ROOT = pathlib.Path(__file__).resolve().parents[2]
SCRIPT = ROOT / ".github/actions/source-closure-consumer-profile/run.sh"


class ConsumerProfileActionTests(unittest.TestCase):
    def test_rejects_unsafe_inputs_before_cargo(self):
        bash = shutil.which("bash")
        self.assertIsNotNone(bash, "Git Bash is required to verify the CI action")
        with tempfile.TemporaryDirectory() as temp:
            root = pathlib.Path(temp)
            source = root / "canonical sources"
            source.mkdir()
            for name in ["leaf-manifest", "source-closure", "branch-catalog"]:
                (source / f"{name}.json").write_text("{}", encoding="utf-8")
            mapping = root / "reviewed mapping.json"
            mapping.write_text("{}", encoding="utf-8")
            existing = root / "existing output"
            existing.mkdir()
            self.check_rejections(bash, source, mapping, existing)

    def test_rejects_overlapping_paths_before_cargo(self):
        bash = shutil.which("bash")
        self.assertIsNotNone(bash, "Git Bash is required to verify the CI action")
        with tempfile.TemporaryDirectory() as temp:
            root = pathlib.Path(temp)
            cases = [
                (root / "plan.json", root / "plan.json", "equal or nested"),
                (root / "nested" / ".." / "plan.json",
                 root / "plan.json" / "artifact", "equal or nested"),
                (root / "PLAN.JSON", root / "plan.json" / "artifact",
                 "equal or nested"),
                (pathlib.Path(f"{root}/plan.json\nother"), root / "artifact",
                 "must not contain line breaks"),
                (pathlib.Path(f"{root}/plan.json\rother"), root / "artifact",
                 "must not contain line breaks"),
            ]
            for plan, output, expected in cases:
                with self.subTest(plan=plan, output=output):
                    result = subprocess.run(
                        [bash, str(SCRIPT), str(root), str(root / "mapping"),
                         "ubuntu-latest", "same-run", str(plan), str(output)],
                        env={**os.environ, "RUNNER_OS": "Linux", "PATH": ""},
                        text=True, capture_output=True, timeout=15,
                    )
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertIn(expected, result.stderr)
                    self.assertFalse(plan.exists())
                    self.assertFalse(output.exists())

    def test_rejects_symlink_parent_alias_before_cargo(self):
        bash = shutil.which("bash")
        self.assertIsNotNone(bash, "Git Bash is required to verify the CI action")
        with tempfile.TemporaryDirectory() as temp:
            root = pathlib.Path(temp)
            alias = root / "parent-alias"
            try:
                alias.symlink_to(root, target_is_directory=True)
            except (NotImplementedError, OSError) as error:
                self.skipTest(f"Directory symlinks are unavailable: {error}")

            plan, output = root / "plan.json", alias / "plan.json" / "artifact"
            result = subprocess.run(
                [bash, str(SCRIPT), str(root), str(root / "mapping"),
                 "ubuntu-latest", "same-run", str(plan), str(output)],
                env={**os.environ, "RUNNER_OS": "Linux", "PATH": ""},
                text=True, capture_output=True, timeout=15,
            )
            self.assertEqual(result.returncode, 2, result.stderr)
            self.assertIn("equal or nested", result.stderr)
            self.assertFalse(plan.exists())
            self.assertFalse(output.exists())

    def test_rejects_non_posix_windows_output_paths(self):
        bash = shutil.which("bash")
        self.assertIsNotNone(bash, "Git Bash is required to verify the CI action")
        for plan, output in [(r"C:\temp\plan.json", "output"),
                             ("plan.json", r"folder\artifact")]:
            with self.subTest(plan=plan, output=output):
                result = subprocess.run(
                    [bash, str(SCRIPT), "source", "mapping", "windows-latest",
                     "same-run", plan, output],
                    env={**os.environ, "RUNNER_OS": "Windows", "PATH": ""},
                    text=True, capture_output=True, timeout=15,
                )
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertIn("relative POSIX spelling", result.stderr)

    def test_safe_sibling_paths_reach_cargo_boundary(self):
        bash = shutil.which("bash")
        self.assertIsNotNone(bash, "Git Bash is required to verify the CI action")
        with tempfile.TemporaryDirectory() as temp:
            root = pathlib.Path(temp)
            source = root / "source"
            source.mkdir()
            for name in ["leaf-manifest", "source-closure", "branch-catalog"]:
                (source / f"{name}.json").write_text("{}", encoding="utf-8")
            mapping = root / "mapping.json"
            mapping.write_text("{}", encoding="utf-8")
            consumer = root / "consumer"
            consumer.mkdir()
            plan, output = consumer / "plan.json", consumer / "artifact"
            fake_bin = root / "bin"
            fake_bin.mkdir()
            fake_cargo = fake_bin / "cargo"
            fake_cargo.write_text(
                "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$CARGO_CALLS\"\nexit 73\n",
                encoding="utf-8",
            )
            fake_cargo.chmod(0o755)
            calls = root / "cargo-calls.txt"

            result = subprocess.run(
                [bash, str(SCRIPT), str(source), str(mapping), "ubuntu-latest",
                 "same-run", str(plan), str(output)],
                env={**os.environ, "RUNNER_OS": "Linux", "PATH": str(fake_bin),
                     "CARGO_CALLS": str(calls)},
                text=True, capture_output=True, timeout=15,
            )

            self.assertEqual(result.returncode, 73, result.stderr)
            self.assertIn("source-closure emit-consumer-plan", calls.read_text())
            self.assertFalse(plan.exists())
            self.assertFalse(output.exists())

    def check_rejections(self, bash, source, mapping, existing):
        plan, output = source.parent / "plan.json", source.parent / "output"
        cases = [
            ("Windows", "same-run", mapping, output, "does not match the runner OS"),
            ("Linux", "", mapping, output, "run ID is required"),
            ("Linux", "same-run", mapping, existing, "must not already exist"),
            ("Linux", "same-run", mapping.with_suffix(".missing"), output, "invalid consumer input"),
        ]
        for runner, run_id, input_mapping, target, expected in cases:
            with self.subTest(expected=expected):
                result = subprocess.run(
                    [bash, str(SCRIPT), str(source), str(input_mapping),
                     "ubuntu-latest", run_id, str(plan), str(target)],
                    env={**os.environ, "RUNNER_OS": runner, "PATH": ""},
                    text=True, capture_output=True, timeout=15,
                )
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertIn(expected, result.stderr)
                self.assertFalse(plan.exists())
                self.assertFalse(output.exists())
