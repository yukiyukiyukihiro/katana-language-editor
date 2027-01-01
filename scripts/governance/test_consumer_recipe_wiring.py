import os
import pathlib
import subprocess
import tempfile
import unittest

from test_update_recipe import cargo_arguments


ROOT = pathlib.Path(__file__).resolve().parents[2]
RUN = "same-run-42"
SOURCE = "canonical source"
MAPPING = "reviewed 'mapping' $(not-a-command).json"
SOURCE_ARGS = [
    "--input", f"{SOURCE}/leaf-manifest.json",
    "--source-closure", f"{SOURCE}/source-closure.json",
    "--branches", f"{SOURCE}/branch-catalog.json",
    "--mapping", MAPPING,
]
PARITY = ["run", "--locked", "-p", "katana-parity-check", "--", "source-closure"]


def invoke(recipe, arguments, run_id=RUN, *, dry_run=True):
    environment = os.environ.copy()
    environment["SOURCE_CLOSURE_RUN_ID"] = run_id
    environment["NO_COLOR"] = "1"
    flags = ["--dry-run"] if dry_run else []
    return subprocess.run(
        ["just", *flags, recipe, *arguments],
        cwd=ROOT, env=environment, text=True, capture_output=True, timeout=30,
    )


class ConsumerRecipeWiringTests(unittest.TestCase):
    def test_motion_recipe_prepares_only_the_default_parent(self):
        for output in ("", "custom dir/'quoted' $(not-a-command)/new"):
            with self.subTest(output=output), tempfile.TemporaryDirectory() as directory:
                root = pathlib.Path(directory)
                result = subprocess.run(
                    ["just", "--justfile", str(ROOT / "Justfile"), "--working-directory", directory,
                     "VERSION=v0.1.0", r"CARGO=printf '%s\n'",
                     f"STORYBOOK_MOTION_ARTIFACT_OUTPUT={output}", "storybook-motion-artifact"],
                    text=True, capture_output=True, timeout=30,
                )
                self.assertEqual(result.returncode, 0, result.stderr)
                args = result.stdout.splitlines()
                self.assertEqual(args[-2], "--artifact-output")
                if output:
                    self.assertEqual(args[-1], output)
                    self.assertFalse((root / "target").exists())
                    self.assertFalse((root / output).parent.exists())
                else:
                    self.assertTrue(args[-1].startswith("target/acceptance/kle-storybook-motion-artifact-"))
                    self.assertTrue((root / args[-1]).parent.is_dir())
                    self.assertFalse((root / args[-1]).exists())

    def commands(self, recipe, arguments):
        result = invoke(recipe, arguments)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "")
        guard, *commands = result.stderr.splitlines()
        self.assertTrue(guard.startswith("test -n "), guard)
        return [cargo_arguments(line) for line in commands]

    def test_profile_uses_the_same_verified_source_before_and_after_render(self):
        profile, plan, artifact = "macos-latest", "plan dir/plan.json", "media dir"
        provenance = ["--profile-id", profile, "--run-id", RUN]
        self.assertEqual(
            self.commands("source-closure-consumer-profile", [SOURCE, MAPPING, profile, plan, artifact]),
            [
                PARITY + ["emit-consumer-plan"] + SOURCE_ARGS + provenance + ["--output", plan],
                ["run", "--locked", "-p", "kle-storybook", "--", "--consumer-artifact-plan",
                 "--consumer-plan-input", plan, "--artifact-output", artifact],
                PARITY + ["validate-consumer-artifact"] + SOURCE_ARGS + provenance
                + ["--artifact-dir", artifact],
            ],
        )

    def test_join_requires_three_distinct_profile_arguments_and_same_run_id(self):
        inputs = ["macOS media", "Windows media", "Linux media"]
        self.assertEqual(
            self.commands("source-closure-consumer-join", [SOURCE, MAPPING, *inputs, "release bundle"]),
            [
                PARITY + ["join-consumer-artifacts"] + SOURCE_ARGS + [
                    "--run-id", RUN, "--macos-artifact", inputs[0], "--windows-artifact", inputs[1],
                    "--linux-artifact", inputs[2], "--output-dir", "release bundle",
                ],
            ],
        )

    def test_missing_run_id_refuses_before_starting_cargo(self):
        for recipe, arguments in [
            ("source-closure-consumer-profile", [SOURCE, MAPPING, "macos-latest", "plan", "media"]),
            ("source-closure-consumer-join", [SOURCE, MAPPING, "mac", "win", "linux", "bundle"]),
        ]:
            with self.subTest(recipe=recipe):
                result = invoke(recipe, arguments, "", dry_run=False)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("SOURCE_CLOSURE_RUN_ID", result.stderr)
                self.assertNotIn("cargo run", result.stderr)
