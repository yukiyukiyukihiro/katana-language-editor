import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path


RUNNER = Path(__file__).with_name("run-isolated-linux.sh").resolve()
RUNNER_SUPPORT = Path(__file__).parent / "isolated-linux/runner-support.sh"
RUNNER_SUPPORT = RUNNER_SUPPORT.resolve()
ENTRYPOINT = RUNNER_SUPPORT.with_name("entrypoint.sh")
BASH = shutil.which("bash")


def run_runner(arguments, temporary):
    temp_path = Path(temporary)
    home = temp_path / "home"
    home.mkdir()
    cwd = temp_path / "cwd"
    cwd.mkdir()
    empty_path = temp_path / "empty-path"
    empty_path.mkdir()
    runner = temp_path / "scripts/testing/run-isolated-linux.sh"
    runner.parent.mkdir(parents=True)
    shutil.copy2(RUNNER, runner)
    before = sorted(path.relative_to(temp_path) for path in temp_path.rglob("*"))
    environment = {"PATH": str(empty_path), "HOME": str(home), "LC_ALL": "C"}
    system_root = os.environ.get("SYSTEMROOT") or os.environ.get("SystemRoot")
    if os.name == "nt" and system_root:
        environment["SYSTEMROOT"] = system_root

    result = subprocess.run(
        [BASH, str(runner), *arguments],
        cwd=cwd,
        env=environment,
        capture_output=True,
        text=True,
        check=False,
    )
    after = sorted(path.relative_to(temp_path) for path in temp_path.rglob("*"))
    return result, cwd, before, after


class IsolatedLinuxArgumentTests(unittest.TestCase):
    def test_entrypoint_creates_acceptance_directory_before_running_just(self):
        lines = ENTRYPOINT.read_text(encoding="utf-8").splitlines()
        initialize = "mkdir -p /workspace/tmp/acceptance"
        self.assertIn(initialize, lines)
        prepare = lines.index('if [[ "$stage" == prepare ]]; then')
        prepare_exit = lines.index("    exit 0", prepare)
        prepare_end = lines.index("fi", prepare_exit)
        launch = next(index for index, line in enumerate(lines) if line.startswith("exec xvfb-run "))
        self.assertGreater(lines.index(initialize), prepare_end)
        self.assertLess(lines.index(initialize), launch)

    @unittest.skipUnless(os.name == "posix", "native fd-based build cleanup requires POSIX")
    def test_d2_raw_log_survives_build_output_cleanup(self):
        with tempfile.TemporaryDirectory() as temporary:
            run = Path(temporary).resolve() / "run.d2-proof"
            target = run / "build-target"
            target.mkdir(parents=True)
            (target / "object.o").write_bytes(b"build output")
            (target / "compile.log").write_bytes(b"compile evidence")
            raw = run / "d2-evidence" / "kle-d2.012345678901" / "raw" / "all.log"
            raw.parent.mkdir(parents=True)
            raw.write_bytes(b"test result: FAILED\n")

            result = subprocess.run(
                [BASH, "-c", 'set -euo pipefail; source "$1"; run_dir="$2"; '
                 'build_target_dir="$run_dir/build-target"; cleanup_build_output',
                 "d2-evidence-unit", RUNNER_SUPPORT.as_posix(), run.as_posix()],
                cwd=run, capture_output=True, text=True, check=False,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertFalse(target.exists())
            self.assertEqual(raw.read_bytes(), b"test result: FAILED\n")
            self.assertEqual((run / "build-evidence" / "compile.log").read_bytes(), b"compile evidence")

    def test_invalid_arguments_exit_before_side_effects(self):
        self.assertIsNotNone(BASH, "bash must be available to run the real script")
        marker_name = "shell-metacharacters-were-executed"
        cases = (
            (),
            ("unknown",),
            ("--help",),
            ("unit", "extra"),
            ("pre-push", "extra"),
            ("",),
            (f"unit; printf injected > {marker_name}",),
            (f"$(printf injected > {marker_name})",),
        )

        for arguments in cases:
            with self.subTest(arguments=arguments), tempfile.TemporaryDirectory() as temporary:
                result, cwd, before, after = run_runner(arguments, temporary)
                marker = cwd / marker_name

                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertIn(
                    "Usage: run-isolated-linux.sh {unit|pre-push}", result.stderr
                )
                self.assertFalse(marker.exists())
                self.assertEqual(list(cwd.iterdir()), [])
                self.assertEqual(after, before)

    def test_valid_modes_require_docker_without_side_effects(self):
        self.assertIsNotNone(BASH, "bash must be available to run the real script")
        expected = "isolated-linux: Docker is required; native fallback is disabled\n"

        for mode in ("unit", "pre-push"):
            with self.subTest(mode=mode), tempfile.TemporaryDirectory() as temporary:
                result, cwd, before, after = run_runner((mode,), temporary)

                self.assertEqual(result.returncode, 2)
                self.assertEqual(result.stderr, expected)
                self.assertEqual(result.stdout, "")
                self.assertEqual(list(cwd.iterdir()), [])
                self.assertEqual(after, before)

    def test_collect_client_reaps_exiting_child_without_finalization(self):
        self.assertIsNotNone(BASH, "bash must be available to run the real script")
        for code in ("0", "7"):
            with self.subTest(exit=code), tempfile.TemporaryDirectory() as temporary:
                script = "\n".join((
                    "set -euo pipefail",
                    'source "$1"',
                    "initialize_runner_state unit /tmp/unused-lock",
                    'current_cid_path="$2"',
                    'bash -c \'exit "$1"\' _ "$3" &',
                    "docker_pid=$!",
                    "if collect_client; then result=0; else result=$?; fi",
                    '[[ "$result" == 1 && -z "$docker_pid" ]]',
                ))
                result = subprocess.run(
                    [BASH, "-c", script, "collect-client-unit", RUNNER_SUPPORT.as_posix(),
                     (Path(temporary) / "missing.cid").as_posix(), code],
                    cwd=temporary, capture_output=True, text=True, check=False,
                )
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertIn("Docker client exited before a valid CID", result.stderr)
                self.assertIn(f"interrupted Docker client result: {code}", result.stderr)

    def test_finish_client_preserves_uncertain_child_until_cleanup(self):
        self.assertIsNotNone(BASH, "bash must be available to run the real script")
        cases = (
            (f"{kind}-{code}", kind, code)
            for kind in ("missing", "incomplete", "symlink")
            for code in ("0", "7")
        )
        for case_name, cid_kind, child_code in cases:
            with self.subTest(case=case_name), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                work = root / "work"
                work.mkdir()
                cid_path = root / "container.cid"
                if cid_kind == "incomplete":
                    cid_path.write_text("\n", encoding="ascii")
                elif cid_kind == "symlink":
                    target = root / "cid-target"
                    target.write_text("a" * 64 + "\n", encoding="ascii")
                    cid_path.symlink_to(target)

                script = "\n".join(
                    (
                        "set -euo pipefail",
                        'source "$1"',
                        "initialize_runner_state unit /tmp/unused-lock",
                        'current_cid_path="$2"',
                        'bash -c \'exit "$1"\' _ "$4" &',
                        "docker_pid=$!",
                        "if wait \"$docker_pid\"; then child_result=0; else child_result=$?; fi",
                        "if finish_client \"$child_result\"; then result=0; else result=$?; fi",
                        "[[ \"$docker_pid\" =~ ^[0-9]+$ ]]",
                        "if collect_client; then collect_result=0; else collect_result=$?; fi",
                        "printf 'case=%s result=%s collect=%s docker_pid=%s\\n' "
                        '"$3" "$result" "$collect_result" "$docker_pid"',
                        "[[ $result -ne 0 && $collect_result -ne 0 ]]",
                        "[[ -z $docker_pid ]]",
                    )
                )
                result = subprocess.run(
                    [
                        BASH, "-c", script, "collect-client-unit",
                        RUNNER_SUPPORT.as_posix(), cid_path.as_posix(), case_name, child_code,
                    ],
                    cwd=work,
                    capture_output=True,
                    text=True,
                    check=False,
                )
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                expected_result = child_code if child_code != "0" else "1"
                self.assertIn(
                    f"case={case_name} result={expected_result} collect=1 docker_pid=\n",
                    result.stdout,
                )
                self.assertIn("Docker client exited before a valid CID", result.stderr)

    def test_finish_client_clears_child_for_complete_cid(self):
        self.assertIsNotNone(BASH, "bash must be available to run the real script")
        for child_result in ("0", "7"):
            with self.subTest(result=child_result), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                work = root / "work"
                work.mkdir()
                cid_path = root / "container.cid"
                cid_path.write_text("a" * 64 + "\n", encoding="ascii")
                script = "\n".join(
                    (
                        "set -euo pipefail",
                        'source "$1"',
                        "initialize_runner_state unit /tmp/unused-lock",
                        'current_cid_path="$2"',
                        'bash -c \'exit "$1"\' _ "$3" &',
                        "docker_pid=$!",
                        "if wait \"$docker_pid\"; then child_result=0; else child_result=$?; fi",
                        "if finish_client \"$child_result\"; then result=0; else result=$?; fi",
                        "printf 'result=%s docker_pid=%s\\n' \"$result\" \"$docker_pid\"",
                        '[[ "$result" == "$3" && -z "$docker_pid" ]]',
                    )
                )
                result = subprocess.run(
                    [BASH, "-c", script, "finish-client-unit", RUNNER_SUPPORT.as_posix(),
                     cid_path.as_posix(), child_result],
                    cwd=work, capture_output=True, text=True, check=False,
                )
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertIn(f"result={child_result} docker_pid=\n", result.stdout)


if __name__ == "__main__":
    unittest.main()
