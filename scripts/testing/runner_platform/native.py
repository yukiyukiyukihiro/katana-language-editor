"""Bounded, admitted native collection; never an execution receipt."""

from pathlib import Path
import secrets
import sys
import time

from workspace_content_oracle_process import run_leaf

from .collection_admission import admission, manifest, require_hook
from .collection_prepared import _prepare, _revalidate
from .collection_contract import (
    CHILD_SECONDS, GLOBAL_SECONDS, POLICY,
    cache_prefix, canonical_root, exclusive_json, host_os, output_path,
)
from .collection_record import CollectionRecord
from .collection_join import join_candidates
from .common import InventoryError, digest, packed, read_json
from .inventory import build_inventory, plan_native
from .schema import validate_schema


def launch_child(context_path: Path, deadline: float):
    """Reuse run_leaf's callable-signal contract and deadline-external cleanup grace."""
    return _launch_prepared(_prepare(context_path), deadline)


def _launch_prepared(prepared, deadline):
    context, before = _revalidate(prepared)
    context_path = prepared.path
    root = Path(context["root"])
    command = list(prepared.command)
    directory = context_path.parent
    exclusive_json(directory / "invocation.json", dict(argv=command, deadline=deadline))
    exclusive_json(directory / "source-before.json", before)
    try:
        _revalidate(prepared)
        result = run_leaf(command, b"", min(deadline, time.monotonic() + CHILD_SECONDS))
    except BaseException as error:
        # 証跡失敗で所有権回収に関する元の例外型・属性を失わない。
        try:
            exclusive_json(directory / "transport-error.json", dict(error=repr(error)))
        except BaseException as evidence_error:
            error.add_note(f"transport-error evidence failed: {evidence_error!r}")
        try:
            exclusive_json(directory / "source-after.json", manifest(root))
        except BaseException as evidence_error:
            error.add_note(f"source-after evidence failed: {evidence_error!r}")
        raise
    else:
        exclusive_json(directory / "source-after.json", manifest(root))
    (directory / "stdout.log").write_bytes(result.stdout)
    (directory / "stderr.log").write_bytes(result.stderr)
    exclusive_json(directory / "exit.json", dict(exit=result.returncode))
    cache_prefix(context_path)
    if admission(root) != before:
        raise InventoryError("source drift after child")
    if result.returncode != 0 or result.stdout or result.stderr:
        raise InventoryError(f"collection child failed: exit={result.returncode}, stderr={result.stderr[-2048:]!r}")
    observation = read_json(Path(context["output"]))
    validate_schema(observation, "collection_observation")
    for key in ("nonce", "root", "mode", "script", "source_digest", "host_os", "python"):
        if observation[key] != context[key]:
            raise InventoryError(f"child observation/context mismatch: {key}")
    return observation, dict(mode=context["mode"], script=context["script"], nonce=context["nonce"],
                             exit=result.returncode, stdout_sha256=digest(result.stdout),
                             stderr_sha256=digest(result.stderr))


def collect_native(root: Path, plan: dict[str, object], output: Path) -> CollectionRecord:
    deadline = time.monotonic() + GLOBAL_SECONDS
    root = canonical_root(root)
    output = output_path(root, output)
    before = admission(root)
    inventory = build_inventory(root)
    policy = read_json(root / POLICY)
    expected_plan = plan_native(inventory, policy, host_os())
    if packed(plan) != packed(expected_plan):
        raise InventoryError("supplied plan differs from actual native inventory/policy/OS")
    if inventory["source_manifest"] != before:
        raise InventoryError("source changed while planning collection")
    native = {source for source, _ in plan["required_pairs"]}
    scripts = sorted({row["source_id"].split("::")[0] for row in inventory["rows"]
                      if row["collection_mode"] == "main_only" and row["source_id"] in native})
    for script in scripts:
        require_hook(root, script)
    output.mkdir(parents=True, exist_ok=False)
    observations, children, candidates = [], [], []
    for index, (mode, script) in enumerate([("discover", "")] + [("main_only", s) for s in scripts]):
        if time.monotonic() >= deadline:
            raise TimeoutError("global collection deadline exceeded")
        directory = output / f"child-{index}"
        directory.mkdir(mode=0o700)
        context = dict(schema_version=1, kind="collection_context", nonce=secrets.token_hex(32),
                       root=str(root), mode=mode, script=script, output=str(directory / "observation.json"),
                       source_digest=digest(packed(before)), host_os=host_os(), python=sys.version)
        validate_schema(context, "collection_context")
        path = directory / "context.json"
        exclusive_json(path, context)
        observation, child = launch_child(path, deadline)
        children.append(child)
        observations.append((child, observation["candidates"]))
        candidates.extend(observation["candidates"])
    selected = join_candidates(inventory, plan, observations)
    after = admission(root)
    if after != before or time.monotonic() >= deadline:
        raise InventoryError("global source/deadline changed during collection")
    record: CollectionRecord = dict(
        schema_version=1, kind="collection", collection_only=True, cross_os_complete=False,
        host_os=host_os(), python=sys.version, inventory_digest=plan["inventory_digest"],
        policy_digest=plan["policy_digest"], plan_digest=digest(packed(plan)),
        source_before=digest(packed(before)), source_after=digest(packed(after)),
        candidates=candidates, collected_source_ids=selected,
        foreign_assignments=plan["foreign_pairs"], children=children)
    validate_schema(record, "collection")
    exclusive_json(output / "collection.json", record)
    return record
