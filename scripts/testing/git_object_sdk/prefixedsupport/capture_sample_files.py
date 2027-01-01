import importlib.util
import json
from pathlib import Path
import shutil
import tempfile


def relocated_context(root, source_file, package):
    replica = root / "replica"
    module_file = replica / "scripts/testing/git_object_sdk/msrv_capture_context.py"
    module_file.parent.mkdir(parents=True)
    shutil.copyfile(source_file, module_file)
    spec = importlib.util.spec_from_file_location(package + ".relocated_context", module_file)
    relocated = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(relocated)
    return replica, relocated


def source_inventory(root, sha):
    (root / "Cargo.toml").write_bytes(b"manifest")
    source = root / "lib.rs"
    source.write_bytes(b"source")
    checksum = root / ".cargo-checksum.json"
    (root / ".cargo-ok").write_bytes(b"ok")
    nested = root / "nested"
    nested.mkdir()
    (nested / ".cargo-ok").write_bytes(b"real archive member")
    expected = {"Cargo.toml": sha(root / "Cargo.toml"), "lib.rs": sha(source),
                "nested/.cargo-ok": sha(nested / ".cargo-ok")}
    checksum.write_text(json.dumps({"files": expected, "package": None}))
    return source, checksum, expected


def artifact_case(root, output_name):
    source, output = root / "lib.rs", root / output_name
    source.write_bytes(b"source")
    output.write_bytes(b"artifact")
    stdout = root / "stdout"
    stdout.write_text(json.dumps({"reason": "compiler-artifact", "target": {"src_path": str(source)},
                                  "filenames": [str(output)], "executable": None}) + "\n")
    return source, output, stdout


def outside_artifact_case(root):
    child = root / "child"
    child.mkdir()
    return child, artifact_case(root, "outside.rmeta")


def malformed_stdout(root):
    stdout = root / "stdout"
    stdout.write_bytes(b'{"reason":"compiler-artifact","reason":"other"}\n')
    return stdout


def symlink_alias(root, name):
    alias = root / name
    alias.symlink_to(root, target_is_directory=True)
    return alias


def capped_path(root):
    path = root / "bytes"
    path.write_bytes(b"123")
    return path


def temporary_root(repo):
    scratch = repo / "tmp/acceptance/sdk-msrv-producer-normal-unit-port-20261023/scratch"
    scratch.mkdir(parents=True, exist_ok=True)
    temp = tempfile.TemporaryDirectory(dir=scratch)
    return temp, Path(temp.name).resolve()


def input_path(root):
    path = root / "input"
    path.write_bytes(b"raw\x00bytes\xff")
    return path


def extra_source(root):
    (root / ".cargo-checksum.json").write_text('{"files":{},"package":null}')
    extra = root / "unknown-extra"
    extra.write_bytes(b"do not repair")
    return extra


def child_argv(python):
    code = ("import os,sys;assert sys.stdin.buffer.read()==b'';assert 'API_TOKEN' not in os.environ;"
            "sys.stdout.buffer.write(b'x'*65536);sys.stderr.buffer.write(b'raw\\x00stderr');sys.exit(7)")
    return [python, "-I", "-S", "-B", "-c", code]
