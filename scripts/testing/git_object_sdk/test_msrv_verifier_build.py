"""Finite synthetic units and real temporary files; never compiler execution proof."""

from copy import deepcopy
from pathlib import Path
import tempfile
import unittest

from . import evidence as E
from . import msrv_messages as M
from .prefixedsupport.msrv_fixtures import runtime_directory
from .test_msrv_verifier import CaptureFixture, REPO


class BuildScriptTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(dir=runtime_directory(REPO))
        self.addCleanup(self.temp.cleanup)
        self.f = CaptureFixture(Path(self.temp.name), build=True, two_contexts=True)

    def rejected(self):
        self.f.save_check()
        result = self.f.verify()
        self.assertEqual(result["state"], "pending", result)
        self.assertTrue(result["errors"])

    def test_copy_name_conversion_distinct_outdir_two_contexts(self):
        result = self.f.verify()
        self.assertEqual(result["state"], "accepted", result)
        self.assertEqual({r["context"] for r in result["build_outputs"]}, {"host", "target"})
        self.assertEqual(len(result["build_outputs"]), 2)
        self.assertTrue(all("binary" not in r["message"] for r in result["build_outputs"]))
        build = next(r for r in result["units"] if r["unit"]["target"]["kind"] == ["custom-build"])
        self.assertEqual(build["invocation"]["options"]["--crate-name"], "build_script_build")
        self.assertNotEqual(build["invocation"]["options"]["--out-dir"], result["build_outputs"][0]["out_dir"])
        artifact_file = Path(build["artifact"]["executable"])
        compiled = artifact_file.parent / "build_script_build-3"
        self.assertNotEqual(artifact_file.stat().st_ino, compiled.stat().st_ino)
        self.assertEqual(E.sha(artifact_file), E.sha(compiled))

    def test_missing_running_not_cached_success(self):
        self.f.executions.pop()
        self.rejected()

    def test_wrong_buildscript_package_env(self):
        self.f.executions[0][0]["CARGO_PKG_VERSION"] = "9.0.0"
        self.rejected()

    def test_cross_target_buildscript_env_is_pending(self):
        self.f.executions[0][0]["TARGET"] = "x86_64-unknown-linux-gnu"
        self.rejected()

    def test_missing_fourth_join_message_is_pending(self):
        self.f.messages.pop()
        self.rejected()

    def test_outdir_same_basename_elsewhere_rejected(self):
        self.f.messages[0]["out_dir"] = str(self.f.root / Path(self.f.messages[0]["out_dir"]).name)
        self.rejected()

    def test_two_contexts_must_not_share_outdir(self):
        self.f.invocations[1][0]["OUT_DIR"] = self.f.invocations[0][0]["OUT_DIR"]
        self.rejected()

    def test_copy_same_name_different_content_rejected(self):
        binary = Path(self.f.executions[0][1][0])
        binary.write_bytes(b"different copy")
        self.f.capture["files_after"][str(binary)] = E.sha(binary)
        self.rejected()

    def test_build_name_not_rustc_crate_name(self):
        self.f.invocations[2][1][2] = "build-script-build"
        self.rejected()

    def test_duplicate_buildscript_message_rejected(self):
        self.f.messages.append(deepcopy(self.f.messages[0]))
        self.rejected()

    def test_duplicate_buildscript_run_rejected(self):
        self.f.executions.append(deepcopy(self.f.executions[0]))
        self.rejected()


class ParserTests(unittest.TestCase):
    def test_shlex_does_not_execute_shell(self):
        value = M.running(b" Running `A='$(not-executed)' /bin/never-run`\n")[0]
        self.assertEqual(value["env"]["A"], "$(not-executed)")

    def test_bad_quote_and_duplicate_env(self):
        for raw in (b" Running `A='broken /bin/x`\n", b" Running `A=x A=y /bin/x`\n", b" Running `/bin/x\nmore`\n"):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                M.running(raw)

    def test_feature_quote_preserved(self):
        running = M.running(b" Running `/bin/rustc --crate-name a /src/a.rs --crate-type lib --emit=metadata --out-dir /out -C extra-filename=-1 --cfg 'feature=\"a\"'`\n")[0]
        self.assertEqual(M.compiler(running)["features"], ["a"])

    def test_duplicate_identity_option_rejected(self):
        with self.assertRaises(ValueError):
            M.compiler({"args": ["--crate-name", "a", "--crate-name", "b"], "program": "/rustc", "env": {}})
