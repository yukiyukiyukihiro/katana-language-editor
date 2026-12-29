#!/usr/bin/env python3
"""Fail-closed static-frame and generated-output seal checks."""

import argparse
from contextlib import contextmanager
import hashlib
import importlib.util
import json
import math
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import time
import uuid

CONTROLLERS = (
    "prepare.sh", "launch.sh", "run.sh", "stages.sh", "phase.sh",
    "measure.py", "source_freeze.py", "owned_control.py", "anchor.sh",
)
ENGINE = Path("scripts/testing/git_object_sdk")
CONTRACT_FILE = "stack-v3.json"
MANIFEST_FILE = "manifests-v2.sha256"
FRAME_INPUTS = ("before.toml", "after.toml", "baseline.json", "parent-observation.json", "sdk-pin-selection.json")
LEGACY_REQUIRED = (
    "tmp/acceptance/locked-history-metadata-20261021/manifests-source.sha256", "Cargo.lock",
    "tools/katana-authoring-oracle/Cargo.lock", "tools/katana-authoring-oracle/history/Cargo.lock",
    "tools/katana-authoring-oracle/history-locked/Cargo.lock", "tools/katana-authoring-oracle/formatting-reference/Cargo.lock",
    "tmp/acceptance/git-object-authority-design-20261021/metadata-stage.sh",
    "tmp/acceptance/git-object-authority-design-20261021/audit-sdk-metadata.py",
    "tmp/acceptance/git-object-authority-design-20261021/audit-sdk-metadata-evidence.py",
    "tmp/acceptance/git-object-authority-design-20261021/test_sdk_metadata.py",
    "tmp/acceptance/git-object-authority-design-20261021/registry-evidence.json",
    "tmp/acceptance/git-object-authority-design-20261021/gix-hash-index.jsonl",
    "tmp/acceptance/git-object-authority-design-20261021/gix-object-index.jsonl",
    "tmp/acceptance/git-object-authority-design-20261021/gix-odb-index.jsonl",
    "tmp/acceptance/git-object-authority-design-20261021/gix-pack-index.jsonl",
    "tmp/acceptance/git-object-authority-design-20261021/gix-hash-0.28.0.crate",
    "tmp/acceptance/git-object-authority-design-20261021/gix-object-0.66.0.crate",
    "tmp/acceptance/git-object-authority-design-20261021/gix-odb-0.86.0.crate",
    "tmp/acceptance/git-object-authority-design-20261021/gix-pack-0.76.0.crate",
)


# -I -S での単独呼出しでも、署名対象と同じ入力だけを読み込む。
from pathlib import Path as _Path
from hashlib import sha256 as _sha256

_entry = _Path(__file__).absolute()
_loader = _entry.parents[1] / "prefixedsupport/controller_archive.py"
_raw = _loader.read_bytes()
if _loader.resolve(strict=True) != _loader or _sha256(_raw).hexdigest() != "fd1e051abb3af79ff8ff8356077fe49d09321f44c1a121495b0a4273038e964f":
    raise ValueError("controller loader differs from reviewed source")
_scope = {}
exec(compile(_raw, str(_loader), "exec", dont_inherit=True), _scope)
_source = _scope["assemble"](_entry)
exec(compile(_source, __file__, "exec", dont_inherit=True))
