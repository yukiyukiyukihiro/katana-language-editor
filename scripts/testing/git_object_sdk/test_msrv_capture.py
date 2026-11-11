"""Finite units only: never invoke Rust, Cargo, rustup, metadata or network."""

import ast
import hashlib
import json
import importlib.util
import os
from pathlib import Path
import sys
import signal
import shutil
import tempfile
import unittest

from . import msrv_capture as P
from . import msrv_capture_context as C
from . import msrv_capture_io as IO


class _NamesOnly:
    def __init__(self, names):
        self.names = names

    def __iter__(self):
        return iter(self.names)

    def __len__(self):
        return len(self.names)

    def __getitem__(self, key):
        raise AssertionError("environment value read: " + key)


class ContextTests(unittest.TestCase):
    def test_mandatory_consumer_inputs_are_separate_from_registry_sources(self):
        root, package = C.REPO, "local-consumer-exact-id"
        manifest = root / "tools/katana-parity-check/Cargo.toml"
        binding = {"source_seal_sha256": "a" * 64}
        consumer = {"package_id": package, "name": "katana-parity-check", "version": "0.1.0",
                    "source": None, "metadata_rust_version": "1.95", "manifest_path": str(manifest),
                    "target": {"name": "katana-parity-check", "kind": ["bin"], "crate_types": ["bin"],
                               "src_path": str(manifest.parent / "src/main.rs")},
                    "features": ["default"], "context": "target", "workspace_root": str(root),
                    "workspace_members": [package], "root_manifest_path": str(root / "Cargo.toml"),
                    "source_seal_sha256": "a" * 64}
        self.assertEqual(C.consumer_paths(consumer, binding),
                         (root / "Cargo.toml", manifest, manifest.parent / "src/main.rs"))
        invalid = [{}, {**consumer, "archive": {}}, {**consumer, "workspace_root": "/elsewhere"},
                   {**consumer, "source_seal_sha256": "b" * 64}, {**consumer, "workspace_members": []},
                   {**consumer, "features": ["split", "split"]},
                   {**consumer, "target": {**consumer["target"], "kind": ["test"]}}]
        for bad in invalid:
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                C.consumer_paths(bad, binding)

    def test_module_placement_and_default_home_are_not_user_pinned(self):
        self.assertEqual(C.REPO, Path(C.__file__).resolve().parents[3])
        self.assertEqual(C.HOME, Path.home().resolve())
        self.assertEqual(C.OWNED_ROOT.relative_to(C.REPO).as_posix(),
                         "tmp/acceptance/kle-owned-runtime-build-20261022")

    def test_process_topology_accepts_outer_watcher_in_different_group(self):
        text = ("100 9 10 501 S Fri Oct 23 12:00:00 2026 bash\n"
                "200 100 200 501 S Fri Oct 23 12:00:01 2026 gtimeout\n"
                "300 200 200 501 S Fri Oct 23 12:00:02 2026 bash\n"
                "400 300 200 501 R Fri Oct 23 12:00:03 2026 python3\n")
        rows = C.parse_processes(text)
        claim = {"watcher_pid": 100, "timeout_pid": 200, "owned_pgid": 200}
        producer = {"pid": 400, "ppid": 300, "pgid": 200, "uid": 501}
        result = C.bind_topology(rows, claim, producer)
        self.assertEqual(set(result), {100, 200, 300, 400})
        self.assertNotEqual(result[100]["pgid"], result[200]["pgid"])
        for field, value in (("watcher_pid", 400), ("timeout_pid", 300), ("owned_pgid", 10)):
            with self.subTest(field=field), self.assertRaises((ValueError, KeyError)):
                C.bind_topology(rows, {**claim, field: value}, producer)
        for pid, field, value in ((300, "ppid", 100), (300, "ppid", 400), (300, "pgid", 10),
                                  (200, "uid", 502), (100, "pgid", 200), (200, "state", "Z"),
                                  (200, "name", "unowned")):
            changed = {key: dict(row) for key, row in rows.items()}
            changed[pid][field] = value
            with self.subTest(pid=pid, field=field), self.assertRaises((ValueError, KeyError)):
                C.bind_topology(changed, claim, producer)
        with self.assertRaises(ValueError):
            C.parse_processes(text + text.splitlines()[0] + "\n")

    def test_no_cli_and_single_internal_process_boundary(self):
        root = Path(__file__).parent
        for name in ("msrv_capture.py", "msrv_capture_context.py", "msrv_capture_io.py"):
            tree = ast.parse((root / name).read_text())
            calls = [node for node in ast.walk(tree) if isinstance(node, ast.Call)]
            self.assertFalse(any(isinstance(node.func, ast.Name) and node.func.id in ("eval", "exec") for node in calls))
            for node in calls:
                if isinstance(node.func, ast.Attribute) and node.func.attr == "Popen":
                    self.assertEqual(name, "msrv_capture_io.py")
                    keys = {item.arg: item.value for item in node.keywords}
                    self.assertFalse(ast.literal_eval(keys["start_new_session"]))
                    self.assertFalse({"shell", "preexec_fn", "process_group"} & keys.keys())
            self.assertNotIn("argparse", (root / name).read_text())

    def test_outer_guard_fails_closed_before_process_launch(self):
        class IncompleteAdapter:
            def checkpoint(self, phase, frame, binding):
                return {}
        session = P._GuardSession(IncompleteAdapter(), Path("/unused"), {})
        with self.assertRaises(ValueError):
            session.checkpoint("entry")

    def test_env_reads_no_inherited_values(self):
        env, markers = C.child_environment(_NamesOnly(["HOME", "PATH", "API_TOKEN", "AWS_SECRET_ACCESS_KEY"]), "/target")
        self.assertEqual(env["RUSTUP_TOOLCHAIN"], "1.95.0")
        self.assertEqual(env["CARGO_TARGET_DIR"], "/target")
        self.assertNotIn("API_TOKEN", env)
        self.assertEqual(set(markers), {"API_TOKEN", "AWS_SECRET_ACCESS_KEY"})
        self.assertEqual(env["RUSTC"], str(C.TOOL_BIN / "rustc"))

    def test_unknown_compiler_environment_is_rejected_without_value_read(self):
        for key in ("RUSTFLAGS", "RUSTC_WRAPPER", "CARGO_HOME", "CARGO_REGISTRIES_X_TOKEN", "KLE_SKIP"):
            with self.subTest(key=key), self.assertRaises(ValueError):
                C.child_environment(_NamesOnly([key]), "/target")

    def test_exact_versions(self):
        for program in ("cargo", "rustc"):
            text = f"{program} 1.95.0 (abcdef012 2026-01-01)\nrelease: 1.95.0\nhost: aarch64-apple-darwin\n"
            self.assertEqual(C.parse_version(text, program)["release"], "1.95.0")
            for bad in (text.replace("1.95.0", "1.99.1"), text.replace("1.95.0", "1.95.0-nightly"),
                        text.replace("aarch64-apple-darwin", "x86_64-unknown-linux-gnu"),
                        text + "release: 1.95.0\n", text.replace("release: 1.95.0\n", "")):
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
        scratch = Path(__file__).resolve().parents[3] / "tmp/acceptance/sdk-msrv-producer-normal-unit-port-20261023/scratch"
        scratch.mkdir(parents=True, exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(dir=scratch)
        self.root = Path(self.temp.name).resolve()

    def tearDown(self):
        self.temp.cleanup()

    def test_relocated_actual_like_module_uses_replica_root(self):
        replica = self.root / "replica"
        module_file = replica / "scripts/testing/git_object_sdk/msrv_capture_context.py"
        module_file.parent.mkdir(parents=True)
        shutil.copyfile(C.__file__, module_file)
        name = C.__package__ + ".relocated_context"
        spec = importlib.util.spec_from_file_location(name, module_file)
        relocated = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(relocated)
        self.assertEqual(relocated.REPO, replica)
        self.assertEqual(relocated.HOME, Path.home().resolve())
        self.assertEqual(relocated.OWNED_ROOT, replica / "tmp/acceptance/kle-owned-runtime-build-20261022")

    def test_path_and_hash(self):
        path = self.root / "input"
        path.write_bytes(b"raw\x00bytes\xff")
        self.assertEqual(IO.sha(path), hashlib.sha256(path.read_bytes()).hexdigest())
        for invalid in ("relative", str(self.root) + "/../" + self.root.name + "/input"):
            with self.assertRaises(ValueError):
                IO.safe_path(invalid)
        alias = self.root / "alias"
        alias.symlink_to(path)
        with self.assertRaises(ValueError):
            IO.safe_path(alias)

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
        path = self.root / "bytes"
        path.write_bytes(b"123")
        with self.assertRaises(ValueError):
            IO.descriptor(path, cap=2)

    def test_tree_rejects_symlink(self):
        (self.root / "link").symlink_to(self.root, target_is_directory=True)
        with self.assertRaises(ValueError):
            IO.tree_files(self.root)

    def test_source_inventory_observes_full_source_and_mutation(self):
        (self.root / "Cargo.toml").write_bytes(b"manifest")
        source = self.root / "lib.rs"
        source.write_bytes(b"source")
        with self.assertRaises(ValueError):
            C._source_inventory(self.root)
        checksum = self.root / ".cargo-checksum.json"
        (self.root / ".cargo-ok").write_bytes(b"ok")
        nested = self.root / "nested"
        nested.mkdir()
        (nested / ".cargo-ok").write_bytes(b"real archive member")
        expected = {"Cargo.toml": IO.sha(self.root / "Cargo.toml"), "lib.rs": IO.sha(source),
                    "nested/.cargo-ok": IO.sha(nested / ".cargo-ok")}
        checksum.write_text(json.dumps({"files": expected, "package": None}))
        inventory, observed = C._source_inventory(self.root)
        self.assertEqual(set(inventory), {"Cargo.toml", "lib.rs", "nested/.cargo-ok"})
        self.assertIn(str(checksum), observed)
        source.write_bytes(b"mutated")
        with self.assertRaises(ValueError):
            C._source_inventory(self.root)
        self.assertEqual(source.read_bytes(), b"mutated")

    def test_unknown_extra_source_remains_untouched_and_pending(self):
        (self.root / ".cargo-checksum.json").write_text('{"files":{},"package":null}')
        extra = self.root / "unknown-extra"
        extra.write_bytes(b"do not repair")
        with self.assertRaises(ValueError):
            C._source_inventory(self.root)
        self.assertEqual(extra.read_bytes(), b"do not repair")

    def test_entry_symlink_is_pending_without_repair_or_process(self):
        alias = self.root / "frame-alias"
        alias.symlink_to(self.root, target_is_directory=True)
        with self.assertRaises(P.CapturePending):
            P.capture(alias, None)
        self.assertTrue(alias.is_symlink())

    def test_artifact_outside_child_rejected(self):
        source, output = self.root / "lib.rs", self.root / "outside.rmeta"
        source.write_bytes(b"source")
        output.write_bytes(b"artifact")
        child = self.root / "child"
        child.mkdir()
        stdout = self.root / "stdout"
        stdout.write_text(json.dumps({"reason": "compiler-artifact", "target": {"src_path": str(source)},
                                      "filenames": [str(output)], "executable": None}) + "\n")
        with self.assertRaises(ValueError):
            P._artifact_observations(stdout, child)

    def test_artifact_source_output_observation(self):
        source, output = self.root / "lib.rs", self.root / "lib.rmeta"
        source.write_bytes(b"source")
        output.write_bytes(b"artifact")
        stdout = self.root / "stdout"
        stdout.write_text(json.dumps({"reason": "compiler-artifact", "target": {"src_path": str(source)},
                                      "filenames": [str(output)], "executable": None}) + "\n")
        files, sources = P._artifact_observations(stdout, self.root)
        self.assertEqual(files, {str(output): IO.sha(output)})
        self.assertEqual(sources, {str(source)})

    def test_artifact_malformed_json_is_rejected(self):
        stdout = self.root / "stdout"
        stdout.write_bytes(b'{"reason":"compiler-artifact","reason":"other"}\n')
        with self.assertRaises(ValueError):
            P._artifact_observations(stdout, self.root)

    def test_tiny_real_python_child_capture_not_compile_evidence(self):
        phases = []
        code = ("import os,sys;assert sys.stdin.buffer.read()==b'';assert 'API_TOKEN' not in os.environ;"
                "sys.stdout.buffer.write(b'x'*65536);sys.stderr.buffer.write(b'raw\\x00stderr');sys.exit(7)")
        argv = [sys.executable, "-I", "-S", "-B", "-c", code]
        receipt = IO._capture_process(argv, {"PATH": "/usr/bin:/bin"}, self.root, self.root, phases.append)
        self.assertEqual(receipt["exit_code"], 7)
        self.assertTrue(receipt["completed"])
        self.assertEqual(receipt["pgid"], os.getpgrp())
        self.assertEqual(Path(receipt["stdout"]["path"]).read_bytes(), b"x" * 65536)
        self.assertEqual(Path(receipt["stderr"]["path"]).read_bytes(), b"raw\x00stderr")
        self.assertEqual(phases, ["before-spawn", "spawned", "after-reap"])
        self.assertEqual(IO.loads((self.root / "process.json").read_bytes())["pid"], receipt["pid"])
        with self.assertRaises(FileExistsError):
            IO._capture_process(argv, {}, self.root, self.root, phases.append)

    def test_tiny_real_python_signal_exit_not_compile_evidence(self):
        argv = [sys.executable, "-I", "-S", "-B", "-c", "import os,signal;os.kill(os.getpid(),signal.SIGTERM)"]
        receipt = IO._capture_process(argv, {"PATH": "/usr/bin:/bin"}, self.root, self.root, lambda phase: None)
        self.assertEqual(receipt["exit_code"], -signal.SIGTERM)
        self.assertTrue(receipt["completed"])


if __name__ == "__main__":
    unittest.main()
