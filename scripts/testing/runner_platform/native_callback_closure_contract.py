"""Closed finite fixture contract, not an arbitrary source approval mechanism."""

from dataclasses import dataclass
from pathlib import Path
import sys
import threading

from runner_platform import native_reporter as legacy
from runner_platform.common import digest, packed
from runner_platform.collection_contract import host_os
from runner_platform.native_reporter_binding import Binding, input_digests, prepare, verify_binding
from runner_platform.native_reporter_values import DEFAULT_LIMITS
from . import native_callback_fixture_catalog as catalog
from .native_callback_fixture_state import (
    MODULE_CALLABLES, compiled_digest, helpers, initial_state, module_callables, refuse,
)
from .native_callback_paths import is_fixture_root


INNER_SOURCES = {
    key: {"scripts/testing/test_inner.py": digest(catalog.CATALOG[key]["test_tiny"].encode())}
    for key in ("plain", "inner_remove_profile", "inner_restore_refusal")
}


BUNDLE_KEYS = {"inventory", "policy", "plan", "suite", "bindings", "root", "unit", "limits"}
_INNER_LEASES = []


@dataclass(eq=False)
class _OuterOwner:
    frame: object
    nonce: object
    thread: int
    active: bool = False


def _owner(owner=None, *, direct=False):
    from . import native_callback_unit as callback_unit
    current = callback_unit._OWNER
    if owner is None:
        owner = current
    if (type(owner) is not _OuterOwner or current is not owner or not owner.active
            or owner.thread != threading.get_ident()):
        refuse("inner_outer_owner_inactive")
    frame = sys._getframe(1)
    if direct:
        frame = frame.f_back
    else:
        while frame is not None and frame is not owner.frame:
            frame = frame.f_back
    if (frame is not owner.frame or frame is None
            or frame.f_code is not callback_unit.observe_callback_unit.__code__
            or frame.f_locals.get("owner") is not owner):
        refuse("inner_outer_owner_invocation")
    return owner


def _begin_outer(owner):
    from . import native_callback_unit as callback_unit
    frame = sys._getframe(1)
    if (type(owner) is not _OuterOwner or callback_unit._OWNER is not owner
            or owner.active or frame is not owner.frame
            or frame.f_code is not callback_unit.observe_callback_unit.__code__
            or frame.f_locals.get("owner") is not owner):
        refuse("inner_outer_owner_issue")
    owner.active = True


def _end_outer(owner):
    _owner(owner, direct=True)
    if _INNER_LEASES:
        refuse("inner_outer_owner_live_lease")
    owner.active = False
    owner.frame = None


def inner_contract(bundle, *, initial):
    if type(bundle) is not dict or set(bundle) != BUNDLE_KEYS:
        refuse("inner_bundle_shape")
    root = bundle["root"]
    if type(root) is not type(Path()) or root != root.resolve(strict=True) or not is_fixture_root(root):
        refuse("inner_root")
    inventory, policy, plan = (bundle[key] for key in ("inventory", "policy", "plan"))
    if any(type(bundle[key]) is not dict for key in ("inventory", "policy", "plan", "unit", "limits")):
        refuse("inner_input_types")
    manifest = {row["path"]: row["sha256"] for row in inventory["source_manifest"]}
    reviews = [key for key, expected in INNER_SOURCES.items() if manifest == expected]
    if len(reviews) != 1:
        refuse("inner_unreviewed_manifest")
    review = reviews[0]
    bindings = bundle["bindings"]
    if type(bindings) not in (list, tuple) or len(bindings) != 1 or type(bindings[0]) is not Binding:
        refuse("inner_binding_domain")
    expected_unit = dict(mode="discover", script="", source_ids=["scripts/testing/test_inner.py::Sample.test_one"])
    expected_policy = dict(schema_version=1, sources={row["source_id"]:
        dict(classification="P", required_os=[host_os()], positive_os=[host_os()], negative_os=[],
             subtest_obligations=[]) for row in inventory["rows"]})
    if bundle["unit"] != expected_unit or policy != expected_policy or bundle["limits"] != DEFAULT_LIMITS:
        refuse("inner_unit_policy_limits")
    if initial:
        prepare(inventory, policy, plan, bundle["suite"], bindings, root, bundle["unit"])
        initial_state(bindings, review)
    else:
        verify_binding(bindings[0], root)
        helpers(bindings[0], review, initial=False)
    return review, dict(manifest=manifest, input_digests=input_digests(inventory, policy, plan),
                        unit_digest=digest(packed(bundle["unit"])), limits_digest=digest(packed(bundle["limits"])),
                        binding=dict(source_id=bindings[0].source_id, definition_hash=bindings[0].definition_hash,
                                     loader_sha256=digest(bindings[0].loader.raw),
                                     compiled_sha256=compiled_digest(bindings[0].loader.compiled)))


def references(bundle):
    binding = bundle["bindings"][0]
    return (binding, binding.loader, binding.loader.compiled, binding.loader.raw, binding.case, binding.cls,
            binding.module, binding.method, binding.function, binding.code)


def namespaces(bundle):
    binding = bundle["bindings"][0]
    return tuple((owner, tuple(vars(owner).items())) for owner in (binding.module, binding.cls))


@dataclass(frozen=True, eq=False)
class InnerSeal:
    owner: _OuterOwner
    nonce: object
    bundle: dict
    values: tuple
    refs: tuple
    namespaces: tuple
    review: str
    evidence: dict


def seal(bundle):
    owner = _owner()
    review, evidence = inner_contract(bundle, initial=True)
    return InnerSeal(owner, owner.nonce, bundle, tuple(bundle.items()), references(bundle), namespaces(bundle), review, evidence)


def verify_seal(approved, *, initial):
    owner = _owner(approved.owner)
    if approved.nonce is not owner.nonce:
        refuse("inner_seal_owner_nonce")
    bundle = approved.bundle
    if set(bundle) != BUNDLE_KEYS or any(bundle[key] is not value for key, value in approved.values):
        refuse("inner_seal_value_identity")
    if any(value is not expected for value, expected in zip(references(bundle), approved.refs)):
        refuse("inner_seal_binding_loader_identity")
    review, evidence = inner_contract(bundle, initial=initial)
    if review != approved.review or evidence != approved.evidence:
        refuse("inner_seal_digest")
    for owner, values in approved.namespaces:
        if any(vars(owner).get(key) is not value for key, value in values):
            refuse("inner_seal_helper_identity")


def enter(seals):
    owner = _owner()
    if _INNER_LEASES:
        refuse("inner_lease_reentry")
    if any(type(approved) is not InnerSeal or approved.owner is not owner
           or approved.nonce is not owner.nonce for approved in seals):
        refuse("inner_lease_owner")
    _INNER_LEASES.append((owner, tuple(seals), set()))


def leave():
    owner = _owner(direct=True)
    if len(_INNER_LEASES) != 1 or _INNER_LEASES[0][0] is not owner:
        refuse("inner_lease_owner_end")
    _INNER_LEASES.pop()


def invoke(bundle):
    if len(_INNER_LEASES) != 1:
        refuse("inner_bridge_without_outer_lease")
    owner, seals, consumed = _INNER_LEASES[0]
    _owner(owner)
    module_callables()
    matching = [approved for approved in seals if approved.bundle is bundle]
    if len(matching) != 1 or id(matching[0]) in consumed:
        refuse("inner_bridge_unsealed_or_repeated")
    approved = matching[0]
    verify_seal(approved, initial=True)
    consumed.add(id(approved))
    return legacy.observe_suite(**bundle)
