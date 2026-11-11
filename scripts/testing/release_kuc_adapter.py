"""Shared release CLI I/O candidate; no subprocess or approval-value overrides."""
from __future__ import annotations

import argparse
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import re
import sys

from git_object_sdk import msrv_files as F
from git_object_sdk import msrv_capture_io as IO
from release_kuc_contract import _context, parse_contract, validate_release_contract
from release_kuc_contract import PolicyError

CONTRACT = 'scripts/release/kuc-release-contract.json'
PLAN = 'scripts/release/kuc-metadata-collection.json'
HELPERS = ('scripts/testing/release_kuc_contract.py',
           'scripts/testing/validate-kuc-contract.py',
           'scripts/testing/release_kuc_adapter.py',
           'scripts/testing/release_kuc_producer.py',
           'scripts/testing/git_object_sdk/msrv_files.py',
           'scripts/testing/git_object_sdk/msrv_capture_io.py')
SCHEMA = 'kle-release-kuc-owned-v1'
PROCESS_FIELDS = {'argv', 'env', 'cwd', 'pid', 'pgid', 'exit_code', 'completed',
                  'started_ns', 'finished_ns', 'stdout', 'stderr'}
ROLES = {'cargo-version', 'rustc-version', 'metadata', 'compiler'}


def require(condition, message):
    if not condition:
        raise ValueError('KUC adapter: ' + message)


def fields(value, keys, label):
    require(type(value) is dict and set(value) == set(keys), label + ' schema')
    return value


def text(value, label):
    require(type(value) is str and bool(value) and '\x00' not in value, label + ' string')
    return value


def digest(value):
    require(type(value) is str and re.fullmatch('[0-9a-f]{64}', value) is not None, 'SHA256')
    return value


def descriptor(value):
    value = fields(value, {'path', 'sha256'}, 'descriptor')
    text(value['path'], 'descriptor path')
    digest(value['sha256'])
    return value


class AuthenticatedReads:
    """認証後の同一bytesだけを解析し、同じpathの再openを避ける。"""
    def __init__(self):
        self.cache = {}

    def raw(self, value):
        value = descriptor(value)
        path, expected = value['path'], value['sha256']
        if path in self.cache:
            prior, raw = self.cache[path]
            require(prior == expected, 'conflicting descriptor')
            return raw
        raw = F.receipt(value)
        self.cache[path] = (expected, raw)
        return raw

    def document(self, value):
        return IO.loads(self.raw(value))


@dataclass(frozen=True)
class OwnedBinding:
    repo: Path
    frame: Path
    run_id: str
    owned_pgid: int
    release: str
    sources: dict
    receipt: dict


def binding(value):
    value = fields(value, {'schema', 'repo', 'frame', 'run_id', 'owned_pgid',
                           'release', 'sources', 'receipt'}, 'owned binding')
    require(value['schema'] == SCHEMA, 'owned schema version')
    repo = F.safe(text(value['repo'], 'repo'), directory=True)
    frame = F.safe(text(value['frame'], 'frame'), directory=True)
    require(type(value['owned_pgid']) is int and value['owned_pgid'] > 0, 'owned pgid')
    require(type(value['sources']) is dict and bool(value['sources']), 'source freeze map')
    sources = {}
    for path, expected in value['sources'].items():
        F.safe(text(path, 'source path'))
        sources[path] = digest(expected)
    return OwnedBinding(repo, frame, text(value['run_id'], 'run id'), value['owned_pgid'],
                        text(value['release'], 'release'), sources, descriptor(value['receipt']))


def source(reads, owned, relative):
    path = str(owned.repo / relative)
    require(path in owned.sources, 'source missing from trusted freeze: ' + relative)
    return reads.raw({'path': path, 'sha256': owned.sources[path]})


def plan_document(raw):
    plan = fields(IO.loads(raw), {'schema', 'cargo', 'rustc', 'env', 'platform', 'profile',
                                 'features', 'all_features', 'no_default_features'}, 'collection plan')
    require(plan['schema'] == 'kle-release-kuc-plan-v1', 'plan version')
    for name in ('cargo', 'rustc'):
        descriptor(plan[name])
        F.safe(plan[name]['path'])
    env = plan['env']
    require(type(env) is dict and all(type(k) is str and k and '=' not in k and '\x00' not in k
            and type(v) is str and '\x00' not in v for k, v in env.items()), 'environment map')
    require(env.get('RUSTC') == plan['rustc']['path'], 'pinned RUSTC required')
    require(not {'RUSTC_WRAPPER', 'RUSTC_WORKSPACE_WRAPPER', 'CARGO_BUILD_RUSTC'} & set(env),
            'unsupported compiler redirection')
    require(type(plan['profile']) is str and plan['profile'] in ('dev', 'release'), 'finite compiler profile')
    text(plan['platform'], 'platform')
    require(type(plan['features']) is list and all(type(v) is str and
            re.fullmatch(r'[A-Za-z0-9_./-]+', v) for v in plan['features']) and
            len(set(plan['features'])) == len(plan['features']), 'feature list')
    for flag in ('all_features', 'no_default_features'):
        require(type(plan[flag]) is bool, flag + ' boolean')
    return plan


def commands(owned, plan):
    flags = ['--manifest-path', str(owned.repo / 'Cargo.toml')]
    if plan['features']:
        flags += ['--features', ','.join(plan['features'])]
    if plan['all_features']:
        flags.append('--all-features')
    if plan['no_default_features']:
        flags.append('--no-default-features')
    cargo, rustc = plan['cargo']['path'], plan['rustc']['path']
    metadata = [cargo, 'metadata', '--format-version', '1', '--locked', *flags]
    compiler = [cargo, 'check', '--workspace', '--all-targets', '--locked',
                '--profile', plan['profile'], *flags]
    if plan['platform'] != 'all-targets':
        metadata += ['--filter-platform', plan['platform']]
        compiler += ['--target', plan['platform']]
    return {'cargo-version': [cargo, '-vV'], 'rustc-version': [rustc, '-vV'],
            'metadata': metadata, 'compiler': compiler}


def framed(owned, value):
    value = descriptor(value)
    require(F.safe(value['path']).is_relative_to(owned.frame), 'receipt outside owned frame')
    return value


def process(reads, owned, value, argv, env):
    record = fields(reads.document(framed(owned, value)), PROCESS_FIELDS, 'process')
    require(type(record['argv']) is list and record['argv'] == argv, 'actual command differs')
    require(record['env'] == env and type(record['env']) is dict, 'actual environment differs')
    require(record['cwd'] == str(owned.repo), 'actual cwd differs')
    require(type(record['exit_code']) is int and record['exit_code'] == 0
            and record['completed'] is True, 'process incomplete/failed')
    for key in ('pid', 'pgid', 'started_ns', 'finished_ns'):
        require(type(record[key]) is int and record[key] > 0, 'process integer: ' + key)
    require(record['pgid'] == owned.owned_pgid, 'process escaped owned group')
    require(record['started_ns'] <= record['finished_ns'], 'process time reversed')
    stdout = reads.raw(framed(owned, record['stdout']))
    reads.raw(framed(owned, record['stderr']))
    return record, stdout


def context_from(plan, observations):
    cargo = observations['cargo-version'].decode('utf-8', errors='strict').splitlines()
    rustc = observations['rustc-version'].decode('utf-8', errors='strict').splitlines()
    require(bool(cargo) and re.fullmatch(r'cargo \d+\.\d+\.\d+[^\r\n]*', cargo[0]) is not None,
            'cargo verbose output')
    require(bool(rustc) and rustc[0].startswith('rustc '), 'rustc verbose output')
    hosts = [line[len('host: '):] for line in rustc if line.startswith('host: ')]
    require(len(hosts) == 1 and bool(hosts[0]), 'rustc host observation')
    cargo_hosts = [line[len('host: '):] for line in cargo if line.startswith('host: ')]
    require(cargo_hosts == hosts, 'cargo/rustc host mismatch')
    return dict(cargo_version=cargo[0], host=hosts[0], platform=plan['platform'],
                profile=plan['profile'], features=plan['features'],
                all_features=plan['all_features'], no_default_features=plan['no_default_features'],
                locked=True, no_deps=False, format_version=1)


def validate_owned(owned, reads=None):
    reads = reads if reads is not None else AuthenticatedReads()
    contract_raw = source(reads, owned, CONTRACT)
    contract = parse_contract(contract_raw)
    plan = plan_document(source(reads, owned, PLAN))
    for path in HELPERS:
        source(reads, owned, path)
    for name in ('cargo', 'rustc'):
        tool = plan[name]
        require(owned.sources.get(tool['path']) == tool['sha256'], 'tool outside trusted freeze')
        reads.raw(tool)
    envelope = fields(reads.document(framed(owned, owned.receipt)),
                      {'schema', 'run_id', 'inputs', 'processes', 'metadata_context'}, 'owned receipt')
    require(envelope['schema'] == SCHEMA and envelope['run_id'] == owned.run_id, 'run binding')
    processes = fields(envelope['processes'], ROLES, 'process roles')
    expected = commands(owned, plan)
    observations, records = {}, {}
    for role in sorted(ROLES):
        records[role], observations[role] = process(reads, owned, processes[role],
                                                   expected[role], plan['env'])
    require(records['cargo-version']['finished_ns'] <= records['metadata']['started_ns']
            and records['rustc-version']['finished_ns'] <= records['metadata']['started_ns']
            and records['metadata']['finished_ns'] <= records['compiler']['started_ns'],
            'observation order')
    context = context_from(plan, observations)
    # profileはmetadataの架空optionではなく、同じ入力による実compiler receiptへ束縛する。
    require(_context(context) == _context(envelope['metadata_context']), 'derived context differs')
    inputs = fields(envelope['inputs'], {*dict(contract.manifests), 'Cargo.lock'}, 'input inventory')
    manifests = {}
    for relative in inputs:
        expected_descriptor = {'path': str(owned.repo / relative),
                               'sha256': owned.sources.get(str(owned.repo / relative))}
        require(inputs[relative] == expected_descriptor, 'input outside trusted source freeze')
        manifests[relative] = reads.raw(inputs[relative])
    lock = manifests.pop('Cargo.lock')
    metadata_raw = observations['metadata']
    metadata = IO.loads(metadata_raw)
    require(type(metadata) is dict and metadata.get('workspace_root') == str(owned.repo),
            'metadata cwd/root mismatch')
    receipt = validate_release_contract(contract_raw, manifests, lock, metadata_raw,
        release=owned.release, metadata_context=context)
    return dict(schema='kle-release-kuc-validation-v1', run_id=owned.run_id,
                package=receipt.package, exact_registry_version=receipt.exact_registry_version,
                contract_sha256=hashlib.sha256(contract_raw).hexdigest(),
                metadata_sha256=receipt.metadata_sha256, metadata_context=context,
                authenticated_files={p: s for p, (s, _) in reads.cache.items()},
                contract_satisfied=True, release_approved=False)


def main(argv=None):
    parser = argparse.ArgumentParser(description='Shared owned KUC contract receipt consumer')
    parser.add_argument('binding_path')
    parser.add_argument('binding_sha256')
    parser.add_argument('--format', choices=('json', 'tsv'), default='json')
    args = parser.parse_args(argv)
    try:
        reads = AuthenticatedReads()
        owned = binding(reads.document({'path': args.binding_path, 'sha256': args.binding_sha256}))
        result = validate_owned(owned, reads)
    except (ValueError, PolicyError, OSError, UnicodeError) as error:
        print('governance: ' + str(error), file=sys.stderr)
        return 1
    if args.format == 'tsv':
        print(result['package'] + '\t' + result['exact_registry_version'])
    else:
        print(json.dumps(result, sort_keys=True, allow_nan=False))
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
