"""Finite units only: never invoke Rust, Cargo, rustup, metadata or network."""

import signal
import sys
from pathlib import Path
import unittest

from . import msrv_capture as P
from . import msrv_capture_context as C
from . import msrv_capture_io as IO
from .prefixedsupport.capture_sample_checks import inventory_mutation, paths_and_hashes, process_boundary, real_capture
from .prefixedsupport.capture_sample_context import (
    NamesOnly, consumer_cases, incomplete_guard, topology_case, version_cases,
)
from .prefixedsupport.capture_sample_files import (
    artifact_case, capped_path, malformed_stdout, outside_artifact_case,
    extra_source, relocated_context, symlink_alias,
    temporary_root,
)


class ContextTests(unittest.TestCase):

    def test_mandatory_consumer_inputs_are_separate_from_registry_sources(self):
        root = C.REPO
        consumer, binding, manifest, invalid = consumer_cases(root)
        self.assertEqual(C.consumer_paths(consumer, binding),
                         (root / "Cargo.toml", manifest, manifest.parent / "src/main.rs"))
        for bad in invalid:
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                C.consumer_paths(bad, binding)

    def test_module_placement_and_default_home_are_not_user_pinned(self):
        self.assertEqual(C.REPO, Path(C.__file__).resolve().parents[3])
        self.assertEqual(C.HOME, Path.home().resolve())
        self.assertEqual(C.OWNED_ROOT.relative_to(C.REPO).as_posix(),
                         "tmp/acceptance/kle-owned-runtime-build-20261022")

    def test_process_topology_accepts_outer_watcher_in_different_group(self):
        text, claim, producer, mutations = topology_case()
        rows = C.parse_processes(text)
        result = C.bind_topology(rows, claim, producer)
        self.assertEqual(set(result), {100, 200, 300, 400})
        self.assertNotEqual(result[100]["pgid"], result[200]["pgid"])
        for field, value in (("watcher_pid", 400), ("timeout_pid", 300), ("owned_pgid", 10)):
            with self.subTest(field=field), self.assertRaises((ValueError, KeyError)):
                C.bind_topology(rows, {**claim, field: value}, producer)
        for pid, field, value in mutations:
            changed = {key: dict(row) for key, row in rows.items()}
            changed[pid][field] = value
            with self.subTest(pid=pid, field=field), self.assertRaises((ValueError, KeyError)):
                C.bind_topology(changed, claim, producer)
        with self.assertRaises(ValueError):
            C.parse_processes(text + text.splitlines()[0] + "\n")

    def test_no_cli_and_single_internal_process_boundary(self):
        process_boundary(self, __file__)

    def test_outer_guard_fails_closed_before_process_launch(self):
        session = incomplete_guard(P._GuardSession, Path("/unused"))
        with self.assertRaises(ValueError):
            session.checkpoint("entry")

    def test_env_reads_no_inherited_values(self):
        env, markers = C.child_environment(NamesOnly(["HOME", "PATH", "API_TOKEN", "AWS_SECRET_ACCESS_KEY"]), "/target")
        self.assertEqual(env["RUSTUP_TOOLCHAIN"], "1.95.0")
        self.assertEqual(env["CARGO_TARGET_DIR"], "/target")
        self.assertNotIn("API_TOKEN", env)
        self.assertEqual(set(markers), {"API_TOKEN", "AWS_SECRET_ACCESS_KEY"})
        self.assertEqual(env["RUSTC"], str(C.TOOL_BIN / "rustc"))

    def test_unknown_compiler_environment_is_rejected_without_value_read(self):
        for key in ("RUSTFLAGS", "RUSTC_WRAPPER", "CARGO_HOME", "CARGO_REGISTRIES_X_TOKEN", "KLE_SKIP"):
            with self.subTest(key=key), self.assertRaises(ValueError):
                C.child_environment(NamesOnly([key]), "/target")

    def test_exact_versions(self):
        for program in ("cargo", "rustc"):
            text, bad_cases = version_cases(program)
            self.assertEqual(C.parse_version(text, program)["release"], "1.95.0")
            for bad in bad_cases:
                with self.subTest(bad=bad), self.assertRaises(ValueError):
                    C.parse_version(bad, program)

    def test_fixed_check_argv(self):
        argv = C.check_argv(C.TOOL_BIN / "cargo")
        self.assertEqual(argv[1:], ["check", "--workspace", "--all-targets", "--target", C.HOST,
                                   "--locked", "--offline", "-j1", "--message-format=json", "-vv"])
        with self.assertRaises(ValueError):
            C.check_argv("/arbitrary/cargo")

    def test_binding(self):
        binding = {key: "a" * 64 if key.endswith("sha256") else "id" for key in C.BINDING_KEYS}
        C.require_binding(binding)
        for bad in ({}, {**binding, "lock_sha256": "A" * 64}, {**binding, "frame_id": ""}):
            with self.assertRaises(ValueError):
                C.require_binding(bad)

    def test_bad_nonce_rejected_before_any_directory_access(self):
        for nonce in ("../bad", "x" * 32, "a" * 31, None):
            with self.assertRaises(ValueError):
                C.create_child(nonce)

    def test_locator_rejects_alternate_without_execution(self):
        for value in ("/tmp/rustc\n", str(C.TOOL_BIN / "rustc"), str(C.TOOL_BIN / "rustc") + "\n\n"):
            with self.assertRaises(ValueError):
                C.located_binary(value, "rustc")


class FileTests(unittest.TestCase):

    def setUp(self):
        self.temp, self.root = temporary_root(Path(__file__).resolve().parents[3])

    def tearDown(self):
        self.temp.cleanup()

    def test_relocated_actual_like_module_uses_replica_root(self):
        replica, relocated = relocated_context(self.root, C.__file__, C.__package__)
        self.assertEqual(relocated.REPO, replica)
        self.assertEqual(relocated.HOME, Path.home().resolve())
        self.assertEqual(relocated.OWNED_ROOT, replica / "tmp/acceptance/kle-owned-runtime-build-20261022")

    def test_path_and_hash(self):
        paths_and_hashes(self)

    def test_exclusive_json(self):
        path = self.root / "result.json"
        IO.exclusive_json(path, {"ok": True})
        self.assertEqual(IO.loads(path.read_bytes()), {"ok": True})
        with self.assertRaises(FileExistsError):
            IO.exclusive_json(path, {"ok": False})
        self.assertTrue(IO.loads(path.read_bytes())["ok"])

    def test_json_strict(self):
        for value in (b'{"x":1,"x":2}', b'{"x":NaN}', b'{"x":Infinity}', b'{"x":1e999}',
                      b'{} trailing', b'\xff', b'\xef\xbb\xbf{}', '{}'.encode('utf-16')):
            with self.subTest(value=value), self.assertRaises((ValueError, UnicodeError)):
                IO.loads(value)

    def test_caps(self):
        path = capped_path(self.root)
        with self.assertRaises(ValueError):
            IO.descriptor(path, cap=2)

    def test_tree_rejects_symlink(self):
        symlink_alias(self.root, "link")
        with self.assertRaises(ValueError):
            IO.tree_files(self.root)

    def test_source_inventory_observes_full_source_and_mutation(self):
        inventory_mutation(self)

    def test_unknown_extra_source_remains_untouched_and_pending(self):
        extra = extra_source(self.root)
        with self.assertRaises(ValueError):
            C._source_inventory(self.root)
        self.assertEqual(extra.read_bytes(), b"do not repair")

    def test_entry_symlink_is_pending_without_repair_or_process(self):
        alias = symlink_alias(self.root, "frame-alias")
        with self.assertRaises(P.CapturePending):
            P.capture(alias, None)
        self.assertTrue(alias.is_symlink())

    def test_artifact_outside_child_rejected(self):
        child, (source, output, stdout) = outside_artifact_case(self.root)
        with self.assertRaises(ValueError):
            P._artifact_observations(stdout, child)

    def test_artifact_source_output_observation(self):
        source, output, stdout = artifact_case(self.root, "lib.rmeta")
        files, sources = P._artifact_observations(stdout, self.root)
        self.assertEqual(files, {str(output): IO.sha(output)})
        self.assertEqual(sources, {str(source)})

    def test_artifact_malformed_json_is_rejected(self):
        stdout = malformed_stdout(self.root)
        with self.assertRaises(ValueError):
            P._artifact_observations(stdout, self.root)

    def test_tiny_real_python_child_capture_not_compile_evidence(self):
        real_capture(self)

    def test_tiny_real_python_signal_exit_not_compile_evidence(self):
        argv = [sys.executable, "-I", "-S", "-B", "-c", "import os,signal;os.kill(os.getpid(),signal.SIGTERM)"]
        receipt = IO._capture_process(argv, {"PATH": "/usr/bin:/bin"}, self.root, self.root, lambda phase: None)
        self.assertEqual(receipt["exit_code"], -signal.SIGTERM)
        self.assertTrue(receipt["completed"])


if __name__ == "__main__":
    unittest.main()
