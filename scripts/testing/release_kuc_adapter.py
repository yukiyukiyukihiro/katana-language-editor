"""Owned KUC receipt consumer and its stable public adapter surface."""
from __future__ import annotations

import argparse
import hashlib
import json
import sys

from git_object_sdk import msrv_capture_io as IO
from release_kuc_contract import _context, parse_contract, validate_release_contract
from release_kuc_contract import PolicyError
from release_kuc_adapter_core import AuthenticatedReads, binding, commands
from release_kuc_adapter_core import context_from, framed, plan_document, process
from release_kuc_adapter_core import require, source, fields

CONTRACT = 'scripts/release/kuc-release-contract.json'
PLAN = 'scripts/release/kuc-metadata-collection.json'
HELPERS = ('scripts/testing/release_kuc_contract.py',
           'scripts/testing/validate-kuc-contract.py',
           'scripts/testing/release_kuc_adapter.py',
           'scripts/testing/release_kuc_producer.py',
           'scripts/testing/git_object_sdk/msrv_files.py',
           'scripts/testing/git_object_sdk/msrv_capture_io.py')
SCHEMA = 'kle-release-kuc-owned-v1'
ROLES = {'cargo-version', 'rustc-version', 'metadata', 'compiler'}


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
