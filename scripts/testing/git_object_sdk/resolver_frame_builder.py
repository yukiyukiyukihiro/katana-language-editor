#!/usr/bin/env python3
"""Candidate HOST preparation only. Parent-only prepare never launches Cargo."""

import argparse
import ast
import datetime
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys

from .prefixedsupport.normal_entry_fixtures import authenticated_guard
from runner_platform.sources import source_files
from .prefixedsupport.controller_images import image
from .resolver_frame_builder_parent import (
    ADMISSION, BASE, CONTROLLER, CORRECTION, CURRENT_SOURCE, EDITS, GUARD, HISTORY, OFFICIAL, ROOT,
)
from .resolver_frame_builder_candidate import (
    old_inventory, parent_observation, probe, remaining, review_value, schema_keys, utc,
)
from .resolver_frame_builder_runtime import Store, bounded_command, capacity, no_attempt, tools
from .resolver_frame_builder_sealing import controller_inventory, fail_walk, sealed_paths
from . import resolver_frame_builder_sealing as sealing
from . import resolver_frame_builder_runtime as runtime


def guard():
    module = authenticated_guard(GUARD, 'b454ecce6642a4508a9aa57dd457c17ee999e749f73fc6d95ac636b44688beb9')
    module.require(module.ROOT == ROOT and module.SOURCE_BEFORE == HISTORY, 'fixed repository/history')
    return module


def current_source(g):
    return sealing.current_source(g, source_files)


def verify_pins(g):
    return sealing.verify_pins(g, source_files)


def seal_candidate(g):
    return sealing.seal_candidate(g, source_files)


def capture_candidate(g):
    no_attempt(g)
    # source配置と出力先を分離し、過去artifactの上書きも拒否する。
    BASE.mkdir(mode=0o700)
    store = Store(g, BASE, retained_equal=True)
    history = g.load(HISTORY)
    manifests = {n: digest for n, digest in history['files'].items() if n.endswith('Cargo.toml')}
    g.require(len(manifests) == 17, 'historical source17')
    receipts = {}
    for name, expected in {'Cargo.lock': g.OLD_LOCK, **manifests}.items():
        raw = g.read(ROOT / name)
        g.require(g.sha(raw) == expected, 'historical bytes no longer available: ' + name)
        receipts[name] = store.put('retained/old/' + name, raw)
    controllers = {}
    for name in g.CONTROLLERS:
        controllers[name] = store.put('retained/controller15/' + name, image(CONTROLLER / name, read=g.read))
    official = {name: store.put('retained/official/' + name + '.jsonl', g.read(path))
                for name, path in OFFICIAL.items()}
    candidate = {}
    for name, (before, after) in EDITS.items():
        raw = g.receipt(receipts[name])
        g.require(raw.count(before) == 1, 'manifest edit not unique')
        proposed = raw.replace(before, after)
        g.require(g.sha(proposed) == g.MANIFESTS[name], 'candidate differs from reviewed manifest')
        candidate[name] = store.put('retained/manifest-candidates/' + name, proposed)
    binary, runtime = tools(g)
    git = probe(lambda: g.git_inventory(g.receipt(receipts['Cargo.lock'])))
    cached_git = probe(lambda: g.require_cached_git(g.receipt(receipts['Cargo.lock'])))
    registry = probe(g.registry_base)
    inventory = old_inventory(g, g.receipt(receipts['Cargo.lock']), manifests)
    store.dump('candidate-input-observation.json', dict(schema='kle-resolver-builder-candidate-observation-v1',
        observed_at=utc(), candidate_only=True, whole_source_frozen=False, actual_attempt_created=False,
        head=g.git_raw('rev-parse', 'HEAD').decode().strip(),
        branch=g.git_raw('symbolic-ref', '--short', 'HEAD').decode().strip(),
        tool_binaries=binary, runtime_tools=runtime, config_absence=g.absent_configs(),
        git_cache_inventory=git, cached_git_preauthentication=cached_git,
        registry_endpoint=registry, old_inventory=inventory,
        retained_old=receipts, controllers=controllers, official_records=official,
        manifest_candidate_data=candidate,
        correction=g.descriptor(CORRECTION), fixed_attempt_absent=True,
        remaining_live_inputs=remaining()))
    no_attempt(g)


def foreign_gate(g):
    return runtime.foreign_gate(g, bounded_command)


def prepare_parent(g, writers_finished):
    g.require(writers_finished, 'parent must establish all source writers finished')
    g.require(os.getpriority(os.PRIO_PROCESS, 0) >= 19, 'nice19 required')
    no_attempt(g)
    observed = verify_pins(g)
    for name, expected in g.MANIFESTS.items():
        g.require(g.sha(g.read(ROOT / name)) == expected, 'parent manifest adoption missing: ' + name)
    old = observed['retained_old']['Cargo.lock']
    raw = g.receipt(old)
    g.require(g.read(ROOT / 'Cargo.lock') == raw and len(g.package_map(raw)) == 724, 'old724 current lock')
    history = g.load(HISTORY)['files']
    old17 = {n: observed['retained_old'][n] for n in history if n.endswith('Cargo.toml')}
    g.require(len(old17) == 17, 'old17 closure')
    for name, desc in old17.items():
        g.require(g.sha(g.receipt(desc)) == history[name], 'old17 retained history differs')
    binaries, runtime = tools(g)
    absence = g.absent_configs()
    git = g.git_inventory(raw)
    g.require_cached_git(raw)
    g.registry_base()
    for name, desc in observed['official_records'].items():
        previous, requested, checksum = g.KNOWN[name]
        packages = g.package_map(raw)
        g.official_record(g.receipt(desc), name, requested, checksum)
        g.official_record(g.receipt(desc), name, previous,
                          packages[(name, previous, g.REGISTRY_SOURCE)]['checksum'])
    source = g.source_universe()
    state = g.git_state()
    g.require(bytes.fromhex(state['branch']).decode().strip() == 'refs/heads/release/v0.1.0', 'release branch')
    g.require(bytes.fromhex(state['stashes']) == b'', 'stash must remain empty')
    foreign = foreign_gate(g)
    capacity(g)
    no_attempt(g)
    # mkdirは既存pathを上書きしない。失敗後もrootやmarkerを削除・再利用しない。
    g.OUT.mkdir(mode=0o700)
    g.FRAME.mkdir(mode=0o700)
    (g.OUT / 'controller').mkdir(mode=0o700)
    store = Store(g, g.FRAME)
    for name in g.CONTROLLERS:
        g.write(g.OUT / 'controller' / name, image(CONTROLLER / name, read=g.read))
        g.require(g.sha(g.read(g.OUT / 'controller' / name))
                  == g.sha(g.read(BASE / 'retained/controller15' / name)), 'copied controller differs from candidate')
    inventory = store.dump('inputs/old-inventory.json', old_inventory(g, raw,
        {n: history[n] for n in old17}))
    status = store.put('inputs/git-status.nul', g.git_raw('status', '--porcelain=v1', '-z'))
    head = g.git_raw('rev-parse', 'HEAD').decode().strip()
    branch = g.git_raw('symbolic-ref', '--short', 'HEAD').decode().strip()
    observation = store.dump('inputs/parent-observation.json', parent_observation(g, head, branch, inventory, status))
    git_desc = store.dump('inputs/git-cache-inventory.json', git)
    store.dump('inputs/preparation-observation.json', dict(observed_at=utc(), config_absence=absence,
        foreign=foreign, limits=g.LIMITS, parent_writers_finished_asserted=True,
        source17_current={n: g.sha(g.read(ROOT / n)) for n in old17}, candidate_only=True,
        current_source_manifest=g.descriptor(CURRENT_SOURCE), semantic_contract_satisfied=False, release_approved=False))
    implementation = {str(p): g.sha(g.read(p)) for p in g.mandatory_files(copied=False)}
    pins = g.load(BASE / 'PIN-MANIFEST.json')
    implementation.update({str(ROOT / p): digest for p, digest in pins['candidate_artifacts'].items()})
    for path in (BASE / 'PIN-MANIFEST.json', CURRENT_SOURCE, CORRECTION):
        implementation[str(path)] = g.sha(g.read(path))
    review = review_value(g, observation, old, {n: old17[n] for n in g.MANIFESTS}, implementation,
                          binaries, observed['official_records'], runtime, git_desc)
    g.validate_review(review)
    store.dump('resolver-review.json', review)
    g.require(g.source_universe() == source and g.git_state() == state, 'source/git changed during preparation')
    g.require(g.git_inventory(raw) == git and g.absent_configs() == absence, 'cache/config changed during preparation')
    foreign_gate(g)
    verify_pins(g)
    g.prepare()
    g.verify_prepared()
    verify_pins(g)
    g.require(g.source_universe() == source and g.git_state() == state, 'source/git changed during freeze')
    capacity(g)
    g.require(not os.path.lexists(g.FRAME / 'resolver-consumed.json'), 'unexpected consumed marker')
    print('Prepared unconsumed frame only; parent review required. Cargo/native not run.')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('operation', choices=('capture-candidate', 'seal-candidate', 'prepare-after-parent-adoption'))
    parser.add_argument('--all-writers-finished', action='store_true')
    args = parser.parse_args()
    g = guard()
    g.require(Path(sys.executable).resolve() == g.PYTHON, 'fixed Python required')
    def expired(_signal, _frame):
        raise TimeoutError('600-second HOST preparation budget; no retry or cleanup')
    signal.signal(signal.SIGALRM, expired)
    signal.setitimer(signal.ITIMER_REAL, 600)
    if args.operation == 'capture-candidate':
        g.require(not args.all_writers_finished, 'capture is not a full-source freeze')
        capture_candidate(g)
    elif args.operation == 'seal-candidate':
        g.require(not args.all_writers_finished, 'seal is not a full-source freeze')
        seal_candidate(g)
    else:
        prepare_parent(g, args.all_writers_finished)


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        print('HOST preparation refused: ' + str(error), file=sys.stderr)
        raise SystemExit(1)
