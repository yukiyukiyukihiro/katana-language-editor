"""Admitted child orchestration, independent of the parent's expected IDs."""

import sys
from pathlib import Path
import types
import unittest

from . import reporter
from .collection_admission import admission, require_hook
from .collection_contract import SENTINEL, exclusive_json, host_os, load_context
from .common import InventoryError, digest, packed
from .schema import validate_schema


def collect(context_path, initial, origins):
    context = load_context(context_path)
    if context != initial:
        raise InventoryError("context changed during bootstrap")
    root = Path(context["root"])
    before = admission(root)
    if digest(packed(before)) != context["source_digest"]:
        raise InventoryError("context source mismatch before collection")
    state = {"context": context, "seen": False, "candidates": []}
    reporter._active = state
    if context["mode"] == "discover":
        loader = unittest.TestLoader()
        suite = loader.discover(str(root / "scripts/testing"), pattern="test_*.py")
        if loader.errors:
            raise InventoryError("native discovery import errors: " + repr(loader.errors))
        state["candidates"] = reporter.candidates(suite, root)
        state["seen"] = True
    else:
        require_hook(root, context["script"])
        script = root / context["script"]
        module = types.ModuleType("__main__")
        module.__file__, module.__package__ = str(script), None
        sys.modules["__main__"] = module
        sys.argv = [str(script), SENTINEL + str(context_path)]
        exec(compile(script.read_bytes(), str(script), "exec"), module.__dict__)
    if not state["seen"]:
        raise InventoryError("mandatory collection runner was not reached")
    origins.check_modules()
    if load_context(context_path) != context:
        raise InventoryError("context changed during collection")
    if admission(root) != before:
        raise InventoryError("source changed during collection")
    document = {key: context[key] for key in (
        "schema_version", "nonce", "root", "mode", "script", "source_digest")}
    document.update(kind="collection_observation", host_os=host_os(), python=sys.version,
                    candidates=state["candidates"])
    validate_schema(document, "collection_observation")
    exclusive_json(context["output"], document)
