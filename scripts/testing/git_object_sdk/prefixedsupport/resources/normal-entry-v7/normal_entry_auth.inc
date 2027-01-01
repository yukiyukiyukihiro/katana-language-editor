"""Module-owned real filesystem fixtures for ordinary unittest discovery."""

import hashlib
import json
from pathlib import Path
import shutil
import tempfile
import types
import unittest

from .msrv_fixtures import RESOURCES, runtime_directory
from .. import contract as C

PIN_SHA256 = 'a23789130c230be447b0f8eb902de8e2c8185dde56a7430738fb9881978cc52d'
DATA = RESOURCES / 'normal-entry-v4'
PINS = RESOURCES / 'normal-entry-v6' / 'pins.json'
SDK = Path('scripts/testing/git_object_sdk')


def checksum(path):
    if path.is_symlink() or not path.is_file():
        raise ValueError('fixture requires an immutable regular input: ' + str(path))
    return hashlib.sha256(path.read_bytes()).hexdigest()


def authenticated_bytes(path, expected):
    if path.is_symlink() or not path.is_file():
        raise ValueError('fixture requires an immutable regular input: ' + str(path))
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != expected:
        raise ValueError('fixture controller changed: ' + path.name)
    return raw


def authenticated_manifest17():
    contract = C.load_contract()
    retained = RESOURCES / 'relevant-git-v1/builder-inputs/retained/old'
    # 現checkoutを混ぜず、固定契約の全原本を認証してから呼出側へ渡す。
    return {relative: authenticated_bytes(retained / relative, expected)
            for relative, expected in contract['manifest17_after'].items()}


def authenticated_guard(path, expected, *, name='normal_entry_frame_guard', package='', module=None):
    raw = authenticated_bytes(path, expected)
    guard = types.ModuleType(name) if module is None else module
    guard.__file__ = str(path)
    guard.__package__ = package
    # 認証した同一bufferだけを実行し、path再読込みとpyc選択を避ける。
    exec(compile(raw, str(path), 'exec', dont_inherit=True), guard.__dict__)
    return guard


def require_controller_inventory(controller, pins):
    sdk = pins['controllers']
    resolver = pins['resolver_controllers']
    required_sdk = {'anchor.sh', 'frame_guard.py', 'launch.sh', 'measure.py', 'owned_control.py',
                    'phase.sh', 'prepare.sh', 'run.sh', 'source_freeze.py', 'stages.sh'}
    required_resolver = {'resolver_prepare.sh', 'resolver_launch.sh', 'resolver_run.sh',
                         'resolver_stages.sh', 'resolver_guard.py'}
    if set(sdk) != required_sdk or set(resolver) != required_resolver:
        raise ValueError('SDK exact10 and resolver exact5 must remain distinct')
    if {p.name for p in controller.iterdir()} != required_sdk | required_resolver:
        raise ValueError('controller source inventory must be exact SDK10 plus resolver5')
    for name, expected in resolver.items():
        authenticated_bytes(controller / name, expected)
