"""Saved builder records and authenticated code; virtual prepare only."""

import json
import sys
import types
from pathlib import Path

from . import normal_entry_fixtures as normal
from .builder_sources import builder_sources
from .resolver_normal_fixtures import ResolverFixture
from .resolver_sources import guard_sources
from .relevant_git_scope_fixtures import inputs, modules


def initial_inputs(module_file, loaded):
    sdk, data, pins = inputs(module_file)

    def raw(path):
        if path == loaded.GUARD:
            return guard_sources(path, pins['installed']['controller/resolver_guard.py'])[1]
        elif path == sdk / 'prefixedsupport/resources/after.toml':
            expected = pins['existing_resources']['after.toml']
        else:
            expected = pins['resources'][path.relative_to(data).as_posix()]
        return normal.authenticated_bytes(path, expected)

    return dict(guard=raw(loaded.GUARD).decode(), history=json.loads(raw(loaded.HISTORY)),
                old=raw(sdk / 'prefixedsupport/resources/after.toml'),
                official={name: raw(path) for name, path in loaded.OFFICIAL.items()},
                manifests={name: raw(loaded.BASE / 'retained/old' / name)
                           for name in loaded.EDITS})


def fixture_builder(sdk, saved, expected):
    sources = builder_sources(sdk, expected)
    package = types.ModuleType('_retained_builder_' + str(id(sources)))
    package.__path__ = []
    parent = package.__name__
    support = parent + '.prefixedsupport'
    modules = {parent: package, support: sys.modules[__package__],
               support + '.normal_entry_fixtures': normal}
    names = [parent + '.' + path.stem for path in sources]
    if any(name in sys.modules for name in [*modules, *names]):
        raise ValueError('builder namespace already in use')
    sys.modules.update(modules)
    try:
        for path, raw in sources.items():
            ResolverFixture.load_verified(parent, path, raw)
            if path.name == 'resolver_frame_builder_parent.py':
                fixture_paths(package.resolver_frame_builder_parent, saved)
        return package.resolver_frame_builder
    finally:
        for name in [*names, *modules]:
            sys.modules.pop(name, None)


def fixture_paths(loaded, saved):
    loaded.BASE = saved
    loaded.CURRENT_SOURCE = saved / 'CURRENT-SOURCE.json'
    loaded.HISTORY = saved / 'history.json'
    loaded.CORRECTION = saved / 'correction.data'
    loaded.OFFICIAL = {name: saved / 'retained/official' / (name + '.jsonl')
                       for name in ('katana-ui-core', 'gix-odb', 'gix-pack', 'gix-zlib')}


def builder(module_file):
    sdk, data, pins = inputs(module_file)
    saved = data / 'builder-inputs'
    loaded = fixture_builder(sdk, saved, pins['installed']['resolver_frame_builder.py'])

    def unit_guard():
        guard, _helper = modules(module_file)
        guard.ROOT = loaded.ROOT
        guard.OUT = loaded.ROOT / 'tmp/acceptance/dependency-owned-resolver-attempt-01'
        guard.FRAME = guard.OUT / 'frame'
        guard.SOURCE_BEFORE = loaded.HISTORY
        return guard

    loaded.guard = unit_guard
    return saved, loaded
