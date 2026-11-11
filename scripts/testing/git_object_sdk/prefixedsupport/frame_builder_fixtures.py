"""Saved builder records and authenticated code; virtual prepare only."""

import json
from pathlib import Path

from . import normal_entry_fixtures as normal
from .relevant_git_scope_fixtures import inputs, modules


def initial_inputs(module_file, loaded):
    sdk, data, pins = inputs(module_file)

    def raw(path):
        if path == loaded.GUARD:
            expected = pins['installed']['controller/resolver_guard.py']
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


def builder(module_file):
    sdk, data, pins = inputs(module_file)
    loaded = normal.authenticated_guard(sdk / 'resolver_frame_builder.py',
                                       pins['installed']['resolver_frame_builder.py'],
                                       package=__package__.rpartition('.')[0])
    saved = data / 'builder-inputs'
    loaded.BASE = saved
    loaded.CURRENT_SOURCE = saved / 'CURRENT-SOURCE.json'
    loaded.HISTORY = saved / 'history.json'
    loaded.CORRECTION = saved / 'correction.data'
    loaded.OFFICIAL = {name: saved / 'retained/official' / (name + '.jsonl')
                       for name in ('katana-ui-core', 'gix-odb', 'gix-pack', 'gix-zlib')}

    def unit_guard():
        guard, _helper = modules(module_file)
        guard.ROOT = loaded.ROOT
        guard.OUT = loaded.ROOT / 'tmp/acceptance/dependency-owned-resolver-attempt-01'
        guard.FRAME = guard.OUT / 'frame'
        guard.SOURCE_BEFORE = loaded.HISTORY
        return guard

    loaded.guard = unit_guard
    return saved, loaded
