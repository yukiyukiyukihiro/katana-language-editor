"""Authenticated installed sources and module-owned tiny Git fixtures."""

import json
from pathlib import Path
import tempfile

from . import normal_entry_fixtures as normal
from .msrv_fixtures import runtime_directory
from .relevant_git_history import resource
from .resolver_sources import load_guard, scope_sources


PIN_SHA256 = '6270f8ee91a2dc8c085b7d4648757496fbe71a772f052e64f367664bfa4b7eb3'


def inputs(module_file):
    sdk = Path(module_file).resolve(strict=True).parent
    if sdk != Path(__file__).resolve().parents[1]:
        raise ValueError('relevant Git fixture must use installed SDK root')
    data = sdk / 'prefixedsupport/resources/relevant-git-v1'
    pins = json.loads(normal.authenticated_bytes(data / 'pins.json', PIN_SHA256))
    for name, expected in pins['resources'].items():
        resource(data / name, expected)
    for name, expected in pins['existing_resources'].items():
        normal.authenticated_bytes(data.parent / name, expected)
    return sdk, data, pins


def historical_source(data, name):
    pins = json.loads(normal.authenticated_bytes(data / 'pins.json', PIN_SHA256))
    return resource(data / name, pins['resources'][name])


def modules(module_file):
    sdk, data, pins = inputs(module_file)
    guard = load_guard(sdk / 'controller/resolver_guard.py', pins['installed']['controller/resolver_guard.py'])
    # 通常テストはSDK位置からロードし、実HOME/cacheをfixture探索に使わない。
    guard.ENGINE = sdk
    scope_sources(sdk / '_resolver_git_scope.py', pins['installed']['_resolver_git_scope.py'])
    helper = guard._git_scope_helper()
    return guard, helper


def open_modules(module_file):
    sdk = Path(module_file).resolve(strict=True).parent
    root = sdk.parents[2]
    own = tempfile.TemporaryDirectory(prefix='relevant-git-', dir=runtime_directory(root))
    try:
        guard, helper = modules(module_file)
    except BaseException:
        own.cleanup()
        raise
    return own, guard, helper
