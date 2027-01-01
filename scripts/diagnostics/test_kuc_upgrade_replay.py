"""Focused verification for the local Storybook KUC replay runner."""

from hashlib import sha256
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import kuc_upgrade_replay as replay
from parity_test_log import parse_listing


SUMMARY = b"test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s"
SAMPLE = b"DiagnosticSample { record: diagnostic, disposition: Appended }"


def success(name=b"tests::first", *, row=None, captured=None):
    prefix = b"test " + name + b" ... "
    body = [b"successes:"]
    if captured is not None:
        body.extend([b"---- " + name + b" stdout ----", captured])
    body.extend([b"successes:", b"    " + name])
    return b"\n".join([b"", b"running 1 test", prefix + (row or b"ok"), *body, SUMMARY, b"", b""])


def artifact(root, binary, scope):
    package, _, kind, name = replay.SCOPES[scope]
    return dict(reason="compiler-artifact", manifest_path=str(root / "tools" / package / "Cargo.toml"),
                target=dict(kind=[kind], name=name), profile=dict(test=True), executable=str(binary))


class ManifestTest(unittest.TestCase):
    def test_retained_manifest_scope_counts(self):
        selected = replay.parse_manifest((replay.ROOT / replay.MANIFEST).read_bytes())
        self.assertEqual({scope: len(ids) for scope, ids in selected.items()}, {"host": 10, "app": 14, "editor": 2})
        self.assertEqual(selected["editor"], [
            "functional_editor::keyboard::shift_enter_is_also_a_document_newline",
            "functional_editor::keyboard::standard_keyboard_edits_preserve_renderer_semantics",
        ])

    def test_rejects_duplicate_missing_unsorted_and_invalid_ids(self):
        for ids in ([], ["a", "a"], ["b", "a"], [""], ["a*"], ["a\n"], [None], "a"):
            with self.subTest(ids=ids), self.assertRaises(ValueError):
                replay.parse_manifest(json.dumps(dict(schema_version=2, host=ids, app=["b"], editor=["c"])).encode())
        for raw in (b'{"schema_version":1,"host":["a"],"app":["b"]}',
                    b'{"schema_version":2,"host":["a"],"app":["b"]}',
                    b'{"schema_version":true,"host":["a"],"app":["b"],"editor":["c"]}',
                    b'{"schema_version":2,"host":["a"],"host":["b"],"app":["c"],"editor":["d"]}'):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                replay.parse_manifest(raw)


class ExactResultTest(unittest.TestCase):
    def test_accepts_empty_success_capture_and_storybook_diagnostics(self):
        for raw in (
            success(),
            success(row=SAMPLE + b"\nok"),
            success(row=b"\n" + SAMPLE + b"\n" + SAMPLE + b"\nok"),
            success(captured=b"\xff\nrunning 0 tests\ntest tests::other ... FAILED\n" + SUMMARY),
        ):
            with self.subTest(raw=raw):
                self.assertTrue(replay.passed_exact(raw, "tests::first", 2, 0))

    def test_rejects_zero_ignored_failure_wrong_id_and_inconsistent_totals(self):
        valid = success()
        for raw, status in (
            (valid, -9),
            (valid, None),
            (valid.replace(b"running 1 test", b"running 0 tests"), 0),
            (valid.replace(b" ... ok", b" ... ignored"), 0),
            (valid.replace(b" ... ok", b" ... FAILED"), 101),
            (success(b"tests::other"), 0),
            (valid.replace(b"1 filtered out", b"2 filtered out"), 0),
            (valid.replace(b"successes:\nsuccesses:\n    tests::first\n", b""), 0),
            (valid.replace(b"    tests::first", b"    tests::other"), 0),
            (valid.replace(b"successes:", b"test tests::first ... ok\nsuccesses:", 1), 0),
            (success(row=SAMPLE + b"\nFAILED"), 0),
            (success(row=SAMPLE + b"\ntest tests::other ... ok"), 0),
            (valid[:-2], 0),
        ):
            with self.subTest(raw=raw, status=status):
                self.assertFalse(replay.passed_exact(raw, "tests::first", 2, status))

    def test_rejects_duplicate_listing_ids(self):
        with self.assertRaisesRegex(ValueError, "duplicate listing ID"):
            parse_listing(b"tests::first: test\ntests::first: test\n\n2 tests, 0 benchmarks\n")


class RunnerTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        base = Path(directory.name).resolve()
        self.root = base / "checkout"
        self.output = self.root / "tmp/acceptance/run"
        self.output.mkdir(parents=True)
        self.target = base / "target"
        self.target.mkdir()
        self.binaries = {}
        for scope in replay.SCOPES:
            binary = self.target / scope
            binary.write_bytes(scope.encode())
            binary.chmod(0o700)
            self.binaries[scope] = binary
        manifest = self.root / replay.MANIFEST
        manifest.parent.mkdir()
        raw = json.dumps(dict(schema_version=2, host=["first", "missing", "second"], app=["third"],
                              editor=["fourth"])).encode()
        manifest.write_bytes(raw)
        self.source = {"head": "head", "files": {"Cargo.lock": "lock", replay.MANIFEST: sha256(raw).hexdigest()}}

    def test_artifact_must_be_unique_and_inside_the_target(self):
        host = artifact(self.root, self.binaries["host"], "host")
        wrong_package = dict(host, manifest_path="/elsewhere/Cargo.toml")
        raw = lambda *items: b"\n".join(json.dumps(item).encode() for item in items)
        select = lambda *items: replay.select_executable(raw(*items), self.root, self.target, "host")
        self.assertEqual(select(wrong_package, host), self.binaries["host"])
        for items in ((wrong_package,), (host, host), (dict(host, executable=str(self.root)),)):
            with self.subTest(items=items), self.assertRaises((ValueError, OSError)):
                select(*items)

    def test_replays_all_listed_ids_once_and_preserves_status_bytes_and_cwd(self):
        commands = []

        def capture(cwd, output, lease, stem, command):
            self.assertEqual(lease, 12)
            commands.append((cwd, command))
            if stem.startswith("build-"):
                scope = stem.removeprefix("build-")
                package, flags, _, _ = replay.SCOPES[scope]
                self.assertEqual(cwd, self.root)
                self.assertEqual(command[command.index("-p") + 1:], [package, *flags])
                data, stderr, status = json.dumps(artifact(self.root, self.binaries[scope], scope)).encode(), b"", 0
            elif stem == "list-host":
                data, stderr, status = b"first: test\nsecond: test\n\n2 tests, 0 benchmarks\n", b"", 0
            elif stem == "list-app":
                data, stderr, status = b"other: test\nthird: test\n\n2 tests, 0 benchmarks\n", b"", 0
            elif stem == "list-editor":
                data, stderr, status = b"fourth: test\nother: test\n\n2 tests, 0 benchmarks\n", b"", 0
            else:
                name = command[2].encode()
                data, stderr, status = success(name), b"note\xff\n", -9 if name == b"first" else 0
                if name == b"third":
                    self.binaries["app"].write_bytes(b"changed")
            stdout_name, stderr_name = f"{stem}.stdout", f"{stem}.stderr"
            (output / stdout_name).write_bytes(data)
            (output / stderr_name).write_bytes(stderr)
            return dict(command=command, stdout=stdout_name, stderr=stderr_name, exit_code=status)

        with (patch.object(replay.subprocess, "run") as git,
              patch.object(replay, "source_identity", return_value=self.source),
              patch.object(replay, "capture", side_effect=capture)):
            git.return_value.returncode = 0
            self.assertFalse(replay.run(self.root, self.output, self.target, ["rtk", "proxy", "cargo"], 12))

        result = json.loads((self.output / "result.json").read_bytes())
        self.assertEqual([(r["id"], r["status"], r["exit_code"]) for r in result["tests"]], [
            ("first", "failed", -9), ("missing", "missing", None),
            ("second", "passed", 0), ("third", "passed", 0), ("fourth", "passed", 0),
        ])
        self.assertEqual([cmd[2] for _, cmd in commands if "--exact" in cmd], ["first", "second", "third", "fourth"])
        for cwd, command in commands[len(replay.SCOPES):]:
            scope = Path(command[0]).name
            self.assertEqual(cwd, self.root / "tools" / replay.SCOPES[scope][0])
        self.assertEqual((self.output / result["tests"][0]["stderr"]).read_bytes(), b"note\xff\n")
        self.assertEqual((self.output / result["tests"][0]["stdout"]).read_bytes(), success(b"first"))
        self.assertEqual(result["source_sha256_before"], result["source_sha256_after"])
        self.assertEqual(result["lock_sha256_before"], result["lock_sha256_after"])
        self.assertNotEqual(result["binaries"]["app"]["sha256_before"], result["binaries"]["app"]["sha256_after"])
        self.assertIn("test executable drift after replay: app", result["errors"])


if __name__ == "__main__":
    unittest.main()
