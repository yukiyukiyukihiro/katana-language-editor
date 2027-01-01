"""Isolated stdlib-first child entry; no checkout import precedes verification."""

import importlib.machinery
import sys


class SourceOnly(importlib.machinery.SourceFileLoader):
    def __init__(self, fullname, path, expected):
        super().__init__(fullname, path)
        self.expected = expected

    def get_code(self, fullname):
        source = self.get_data(self.path)
        if self.expected is not None and sha(source) != self.expected:
            raise ImportError(f"unreviewed import bytes: {fullname}")
        return self.source_to_code(source, self.path)


class BootstrapSources(importlib.machinery.PathFinder):
    @classmethod
    def find_spec(cls, fullname, path=None, target=None):
        spec = super().find_spec(fullname, path, target)
        if spec is not None and type(spec.loader) is importlib.machinery.SourceFileLoader:
            spec.loader = SourceOnly(fullname, spec.origin, None)
        return spec


def from_sources(load):
    # 空の専用prefixでは標準ライブラリのpyc探索を省き、checkout追加前に元へ戻す。
    isolated = __name__ == "__main__" and sys.flags.isolated and sys.flags.no_site and sys.dont_write_bytecode
    if not isolated:
        return load()
    index = sys.meta_path.index(importlib.machinery.PathFinder)
    sys.meta_path[index] = BootstrapSources
    try:
        return load()
    finally:
        sys.meta_path[index] = importlib.machinery.PathFinder


def bootstrap_imports():
    import hashlib
    import json
    import os
    from pathlib import Path
    import sysconfig
    return hashlib, json, os, Path, sysconfig


hashlib, json, os, Path, sysconfig = from_sources(bootstrap_imports)
PREFIX = "--kle-collect-only="
STDLIB = Path(sysconfig.get_path("stdlib")).resolve()
STDLIB_PATHS = tuple(sys.path)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def unique(items):
    result = {}
    for key, value in items:
        if key in result:
            raise ValueError("duplicate context/admission field")
        result[key] = value
    return result


def decode(data):
    return json.loads(data, object_pairs_hook=unique,
                      parse_constant=lambda value: (_ for _ in ()).throw(ValueError(value)))


def verified_path(root, relative):
    path = root / relative
    if not path.is_relative_to(root) or path != path.resolve(strict=True):
        raise ValueError("noncanonical admission path")
    current = root
    for part in path.relative_to(root).parts:
        current /= part
        if current.is_symlink():
            raise ValueError("symlink in admission path")
    return path


class Origins:
    def __init__(self, root, files, context_path):
        self.root, self.files = root, files
        self.context_path = context_path

    def check(self, origin, name, *, verify_bytes=True):
        if origin in {"built-in", "frozen"}:
            return
        if not origin:
            raise ImportError(f"namespace/unknown origin: {name}")
        path = Path(origin).resolve(strict=True)
        if path.is_relative_to(STDLIB) and not any(
                part in {"site-packages", "dist-packages"} for part in path.parts):
            return
        if name.split(".")[0] in sys.stdlib_module_names:
            raise ImportError(f"nonstdlib origin: {name}")
        relative = path.relative_to(self.root).as_posix()
        if not relative.startswith("scripts/testing/") or path.suffix != ".py":
            raise ImportError(f"unreviewed import origin: {name}")
        path = verified_path(self.root, relative)
        expected = self.files.get(relative)
        if expected is None or (verify_bytes and sha(path.read_bytes()) != expected):
            raise ImportError(f"unreviewed import bytes: {name}")
        return expected

    def find_spec(self, fullname, path=None, target=None):
        spec = (importlib.machinery.BuiltinImporter.find_spec(fullname)
                or importlib.machinery.FrozenImporter.find_spec(fullname))
        if spec is not None:
            return spec
        standard = fullname.split(".")[0] in sys.stdlib_module_names
        search = (STDLIB_PATHS if path is None else path) if standard else path
        spec = importlib.machinery.PathFinder.find_spec(fullname, search)
        if spec is None:
            raise ModuleNotFoundError(f"module unavailable in approved path: {fullname}", name=fullname)
        expected = self.check(spec.origin, fullname, verify_bytes=standard)
        if not standard:
            # 読んだ原本を一度だけ照合し、照合したバイト列をそのままコンパイルする。
            spec.loader = SourceOnly(fullname, spec.origin, expected)
        return spec

    def main_code(self, script):
        name = "__main__"
        origin = str(script)
        expected = self.check(origin, name, verify_bytes=False)
        if expected is None:
            raise ImportError(f"unreviewed main script: {origin}")
        return SourceOnly(name, origin, expected).get_code(name)

    def check_modules(self):
        verify_cache_prefix(self.context_path)
        for name, module in tuple(sys.modules.items()):
            if module is None:
                continue
            spec = getattr(module, "__spec__", None)
            origin = spec.origin if spec else getattr(module, "__file__", None)
            if origin is None and name in sys.builtin_module_names:
                continue
            self.check(origin, name)


def verify_cache_prefix(context_path):
    parent = context_path.parent
    expected = parent / "pycache-prefix"
    if (not context_path.is_absolute() or parent != parent.resolve(strict=True)
            or sys.pycache_prefix != str(expected)
            or sys._xoptions.get("pycache_prefix") != str(expected)
            or not sys.dont_write_bytecode or expected.exists() or expected.is_symlink()):
        raise ValueError("fresh child-specific pycache prefix and -B are mandatory")


def preload_collector_stdlib():
    # collectorが遅延利用するstdlibは、正しい起動を確認してから検索path追加前に確定する。
    import ast
    import inspect
    import textwrap
    import types
    import unittest


def main():
    if not (sys.flags.isolated and sys.flags.no_site and sys.dont_write_bytecode):
        raise ValueError("collection requires -I -S -B")
    if len(sys.argv) != 2 or not sys.argv[1].startswith(PREFIX) or not sys.argv[1][len(PREFIX):]:
        raise ValueError("exact collection sentinel required")
    context_path = Path(sys.argv[1][len(PREFIX):])
    verify_cache_prefix(context_path)
    from_sources(preload_collector_stdlib)
    context = decode(context_path.read_bytes())
    root = Path(context["root"])
    if not root.is_absolute() or root != root.resolve(strict=True):
        raise ValueError("noncanonical checkout")
    os.chdir(root)
    admission_path = verified_path(root, "scripts/testing/runner_platform/collection-admission.json")
    admission_bytes = admission_path.read_bytes()
    document = decode(admission_bytes)
    files = {}
    for item in document["files"]:
        path = verified_path(root, item["path"])
        if item["path"] in files or sha(path.read_bytes()) != item["sha256"]:
            raise ValueError("admission bytes differ before import")
        files[item["path"]] = item["sha256"]
    files[admission_path.relative_to(root).as_posix()] = sha(admission_bytes)
    origins = Origins(root, files, context_path)
    origins.check(__file__, "__main__")
    origins.check_modules()
    sys.meta_path.insert(0, origins)
    sys.path.append(str(root / "scripts/testing"))
    from runner_platform.collection_child import collect
    collect(context_path, context, origins)
    verify_cache_prefix(context_path)


if __name__ == "__main__":
    main()
