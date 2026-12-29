"""Exercise real Cargo, libtest, Git, and persistent admission across processes."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from parity_run_runner import Run
from parity_run_state import digest, exclusive, write_json


def run_driver(root: Path, state: Path, target: Path) -> int:
    with exclusive(state) as lease:
        run = Run(root, state, lease)
        try:
            return 0 if run.execute(target) else 1
        except ValueError as error:
            run.report('blocked', reason=str(error))
            return 1


@unittest.skipUnless(os.name == "posix", "local rust-verify uses POSIX file leases")
class CargoAdmissionTests(unittest.TestCase):
    def test_failed_exact_replay_blocks_full_until_source_bound_repair(self):
        with tempfile.TemporaryDirectory(prefix="kle-parity-admission-test-") as directory:
            root = Path(directory).resolve()
            checkout, target, state = (root / name for name in ("source", "target", "state"))
            self.create_fixture(checkout)

            initial, initial_run = self.invoke(checkout, target, state)
            self.assertEqual(initial["phase"], "failed", initial)
            self.assertEqual(initial["known_failures"], {"unittests src/main.rs": ["regression"]})
            self.assertTrue((initial_run / "full.log").is_file())

            state = root / "migrated-state"
            self.register_legacy(state, initial_run)
            blocked, blocked_run = self.invoke(checkout, target, state)
            self.assertEqual(blocked["phase"], "blocked", blocked)
            self.assertIn("exact replay failed", blocked["reason"])
            self.assertFalse((blocked_run / "full.log").exists())

            body = checkout / "src/main.rs"
            body.write_text("fn main() {}\n#[test]\nfn replacement() {}\n", encoding="utf-8")
            removed, removed_run = self.invoke(checkout, target, state)
            self.assertEqual(removed["phase"], "blocked", removed)
            self.assertIn("known failed test disappeared", removed["reason"])
            self.assertFalse((removed_run / "full.log").exists())

            body.write_text("fn main() {}\n#[test]\nfn regression() {}\n", encoding="utf-8")
            passed, passed_run = self.invoke(checkout, target, state)
            self.assertEqual(passed["phase"], "passed", passed)
            self.assertEqual(passed["test_count"], 2)
            self.assertEqual(passed["known_failures"], {})
            replay = json.loads((passed_run / "replays.json").read_text(encoding="utf-8"))["tests"]
            self.assertEqual([item["id"] for item in replay], ["regression"])
            self.assertTrue(replay[0]["passed"])
            inputs = json.loads((passed_run / "inputs.json").read_text(encoding="utf-8"))
            self.assertEqual(replay[0]["binary_sha256"], inputs["binaries"]["unittests src/main.rs"])
            timings = (passed_run / "timings.jsonl").read_text(encoding="utf-8").splitlines()
            self.assertEqual({json.loads(line)["test_id"] for line in timings}, {"regression", "independent"})

    def register_legacy(self, directory: Path, initial: Path) -> None:
        output = directory / "legacy"
        output.mkdir(parents=True)
        (output / "full_pc.log").write_bytes((initial / "full.log").read_bytes())
        for moment in ("before", "after"):
            (output / f"source-{moment}.json").write_bytes((initial / "source.json").read_bytes())
        (output / "exits.tsv").write_text("full_pc\t101\nsource_unchanged\t0\nbatch_exit\t1\n", encoding="utf-8")
        listing = output / "list.log"
        listing.write_bytes(b"     Running unittests src/main.rs (test)\nregression: test\n\n1 test, 0 benchmarks\n"
                            b"     Running tests/egui_reference_delete.rs (test)\nindependent: test\n\n1 test, 0 benchmarks\n")
        write_json(directory / "legacy.json", dict(output=str(output), listing=str(listing), listing_sha256=digest(listing)))

    def create_fixture(self, checkout: Path) -> None:
        (checkout / "src").mkdir(parents=True)
        (checkout / "tests").mkdir()
        (checkout / "Cargo.toml").write_text(
            '[package]\nname = "katana-parity-check"\nversion = "0.1.0"\nedition = "2021"\n',
            encoding="utf-8",
        )
        (checkout / "src/main.rs").write_text(
            'fn main() {}\n#[test]\nfn regression() { assert_eq!(1, 2); }\n', encoding="utf-8",
        )
        (checkout / "tests/egui_reference_delete.rs").write_text(
            "#[test]\nfn independent() {}\n", encoding="utf-8",
        )
        self.command(checkout, "cargo", "generate-lockfile", "--offline")
        self.command(checkout, "git", "init", "--quiet")
        self.command(checkout, "git", "add", ".")
        self.command(checkout, "git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
                     "-c", "commit.gpgSign=false", "commit", "-qm", "fixture")

    def invoke(self, checkout: Path, target: Path, state: Path) -> tuple[dict, Path]:
        env = os.environ | {"CARGO_TARGET_DIR": str(target), "CARGO_BUILD_TARGET_DIR": str(target),
                            "CARGO_BUILD_BUILD_DIR": str(target), "CARGO_BUILD_JOBS": "1", "CARGO_NET_OFFLINE": "true"}
        process = subprocess.run([sys.executable, "-B", str(Path(__file__).resolve()), "--driver",
                                  str(checkout), str(state), str(target)],
                                 cwd=checkout, env=env, capture_output=True, text=True, check=False)
        latest = state / "latest.json"
        self.assertTrue(latest.is_file(), process.stderr)
        result = json.loads(latest.read_text(encoding="utf-8"))
        self.assertEqual(process.returncode, 0 if result["phase"] == "passed" else 1, process.stderr)
        return result, state / result["run"]

    def command(self, root: Path, *command: str) -> None:
        result = subprocess.run(command, cwd=root, capture_output=True, text=True, check=False)
        self.assertEqual(result.returncode, 0, result.stderr)


if __name__ == "__main__":
    if sys.argv[1:2] == ["--driver"]:
        raise SystemExit(run_driver(*map(Path, sys.argv[2:])))
    unittest.main()
