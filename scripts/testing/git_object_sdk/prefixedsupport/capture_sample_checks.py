"""実ファイル、実プロセスと起動境界の検査。"""

import ast
import hashlib
import os
from pathlib import Path
import sys

from .. import msrv_capture_context as C, msrv_capture_io as IO
from .capture_sample_files import child_argv, input_path, source_inventory


def process_boundary(self, source):
    root = Path(source).parent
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


def paths_and_hashes(self):
    path = input_path(self.root)
    self.assertEqual(IO.sha(path), hashlib.sha256(path.read_bytes()).hexdigest())
    for invalid in ("relative", str(self.root) + "/../" + self.root.name + "/input"):
        with self.assertRaises(ValueError):
            IO.safe_path(invalid)
    alias = self.root / "alias"
    alias.symlink_to(path)
    with self.assertRaises(ValueError):
        IO.safe_path(alias)


def inventory_mutation(self):
    with self.assertRaises(ValueError):
        C._source_inventory(self.root)
    source, checksum, expected = source_inventory(self.root, IO.sha)
    inventory, observed = C._source_inventory(self.root)
    self.assertEqual(set(inventory), {"Cargo.toml", "lib.rs", "nested/.cargo-ok"})
    self.assertIn(str(checksum), observed)
    source.write_bytes(b"mutated")
    with self.assertRaises(ValueError):
        C._source_inventory(self.root)
    self.assertEqual(source.read_bytes(), b"mutated")


def real_capture(self):
    phases = []
    argv = child_argv(sys.executable)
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
