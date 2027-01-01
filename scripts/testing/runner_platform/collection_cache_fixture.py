"""Reviewed dynamic-loader fixtures with valid timestamp caches of different code."""

import hashlib
import importlib.machinery
import importlib.util
import marshal
from pathlib import Path
import struct
import sys


def dynamic_cache_fixture(testing):
    if sys.pycache_prefix is not None:
        raise ValueError("cache control fixture requires the isolated unit parent's default cache path")
    root = testing.parents[1]
    caches = []
    for relative, depth in (("process_inventory.py", 2), ("isolated-linux/owned_process_ipc.py", 3)):
        source = testing / relative
        source.parent.mkdir(parents=True, exist_ok=True)
        source.write_text(
            "import json, sys\nfrom pathlib import Path\nVALUE = 'admitted'\n"
            f"root = Path(__file__).resolve().parents[{depth}]\n"
            "marker = root / 'tmp/acceptance' / ('admitted-' + __name__ + '.json')\n"
            "marker.write_text(json.dumps(dict(value=VALUE, prefix=sys.pycache_prefix, "
            "dont_write_bytecode=sys.dont_write_bytecode, loader=type(__loader__).__name__)))\n",
            encoding="utf-8")
        stale = compile(
            "from pathlib import Path\n"
            f"ROOT = Path({str(root)!r})\n"
            "class Stale:\n"
            " def __init__(self): (ROOT / 'pyc-constructor-marker').touch()\n"
            " def body(self): (ROOT / 'pyc-body-marker').touch()\n"
            "Stale().body()\nVALUE = 'stale'\n", str(source), "exec")
        info = source.stat()
        header = importlib.util.MAGIC_NUMBER + struct.pack("<III", 0, int(info.st_mtime), info.st_size)
        cache = Path(importlib.util.cache_from_source(str(source)))
        if not cache.is_relative_to(root):
            raise ValueError("fixture cache escaped temporary root")
        cache.parent.mkdir(exist_ok=True)
        cache.write_bytes(header + marshal.dumps(stale))
        # 同じstdlib loaderがこの有効cacheを選ぶことだけを確認し、code自体は実行しない。
        loaded = importlib.machinery.SourceFileLoader("cache_control", str(source)).get_code("cache_control")
        if "stale" not in loaded.co_consts:
            raise AssertionError("adversarial timestamp cache was not selected by the control loader")
        caches.append(cache)
    forms = (
        ("test_process_inventory.py", "process_inventory", "inventory", False),
        ("test_owned_process.py", "owned_ipc_test", "owned", True),
        ("test_owned_process_platform.py", "owned_platform_ipc", "owned", True),
        ("test_owned_process_ipc.py", "owned_ipc", "owned", True),
    )
    for filename, module, kind, owned in forms:
        location = ("DIRECTORY = Path(__file__).resolve().parent / 'isolated-linux'\n"
                    "MODULE_PATH = DIRECTORY / 'owned_process_ipc.py'\n") if owned else (
                    "MODULE_PATH = Path(__file__).with_name('process_inventory.py')\n")
        (testing / filename).write_text(
            "import importlib.util, importlib.machinery, unittest\nfrom pathlib import Path\n" + location +
            f"SPEC = importlib.util.spec_from_file_location({module!r}, MODULE_PATH)\n"
            "assert type(SPEC.loader) is importlib.machinery.SourceFileLoader\n"
            "LOADED = importlib.util.module_from_spec(SPEC)\nSPEC.loader.exec_module(LOADED)\n"
            "assert LOADED.VALUE == 'admitted'\n"
            "class DynamicCase(unittest.TestCase):\n"
            " def test_one(self): Path(__file__).parents[2].joinpath('dynamic-body-marker').touch()\n",
            encoding="utf-8")
    return caches


def cache_hashes(paths):
    return {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in paths}
