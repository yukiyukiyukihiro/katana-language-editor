"""Owned-runner integration candidate. Not called by finite helper tests.

The caller is the trusted in-process owner, not a CLI-selected runner. It must
freeze the complete source/config inventory, tool binaries and this code before
calling, keep its resource/ownership guard active, and seal the returned closure.
"""
from dataclasses import dataclass
from pathlib import Path

from git_object_sdk import msrv_files as F
from git_object_sdk import msrv_capture_io as IO
from release_kuc_contract import parse_contract
from release_kuc_adapter import (AuthenticatedReads, CONTRACT, PLAN, HELPERS, SCHEMA,
                                 ROLES, commands, context_from, plan_document,
                                 process, require, source, validate_owned)


@dataclass(frozen=True)
class CollectionScope:
    repo: Path
    frame: Path
    run_id: str
    owned_pgid: int
    release: str
    sources: dict


def collect_owned(owned: CollectionScope, checkpoint):
    """Real processes only; owned is issued by the outer guard, never user JSON.

    This candidate runs the fixed compiler gate too, so profile is an actual
    compiler invocation label, never a fabricated cargo-metadata --profile.
    No environment is inherited, no latest/contract override is available.
    """
    checkpoint('before-kuc-source')
    F.safe(owned.frame, directory=True)
    destination_receipt = owned.frame / 'receipt.json'
    require(not destination_receipt.exists(), 'output receipt already exists')
    reads = AuthenticatedReads()
    contract = parse_contract(source(reads, owned, CONTRACT))
    plan = plan_document(source(reads, owned, PLAN))
    for relative in HELPERS:
        source(reads, owned, relative)
    inputs = {}
    for relative in (*dict(contract.manifests), 'Cargo.lock'):
        source(reads, owned, relative)
        path = str(owned.repo / relative)
        inputs[relative] = {'path': path, 'sha256': owned.sources[path]}
    for name in ('cargo', 'rustc'):
        tool = plan[name]
        require(owned.sources.get(tool['path']) == tool['sha256'], 'tool outside source freeze')
        reads.raw(tool)
    # Cargoが読むconfigを含む完全freezeはouter ownerの責務。前後で一件も変化させない。
    before = F.inventory(owned.sources)
    require(before == owned.sources, 'source freeze changed before collection')
    argv_by_role = commands(owned, plan)
    records, observations = {}, {}
    for role in ('cargo-version', 'rustc-version', 'metadata', 'compiler'):
        checkpoint('before-kuc-' + role)
        destination = owned.frame / role
        destination.mkdir(mode=0o700)
        IO._capture_process(argv_by_role[role], dict(plan['env']), owned.repo,
                            destination, checkpoint)
        desc = F.descriptor(destination / 'process.json')
        _, observations[role] = process(reads, owned, desc, argv_by_role[role], plan['env'])
        records[role] = desc
        checkpoint('after-kuc-' + role)
    require(set(records) == ROLES, 'incomplete observation roles')
    require(F.inventory(owned.sources) == before, 'source freeze changed during collection')
    context = context_from(plan, observations)
    envelope = {'schema': SCHEMA, 'run_id': owned.run_id, 'inputs': inputs,
                'processes': records, 'metadata_context': context}
    actual_descriptor = F.dump(destination_receipt, envelope)
    # Expected digestは生成前に予言しない。返却descriptorをouterがsealに結合する。
    checkpoint('after-kuc-receipt')
    return actual_descriptor


def finish_owned(owned):
    """Outer must replace only receipt descriptor with the just-sealed result."""
    return validate_owned(owned)
