"""Finite tempFS callback-only candidate. Not a public API or native receipt."""

import ast
from pathlib import Path
import sys
import threading

from runner_platform import native_reporter as legacy
from runner_platform.common import InventoryError, digest
from runner_platform.event_records import freeze
from runner_platform.native_reporter_binding import input_digests, verify_suite
from runner_platform.native_reporter_retention import CHANNELS
from runner_platform.native_reporter_values import closed_limits
from runner_platform.sources import source_files
from . import native_callback_callers as callers
from . import native_callback_closure_contract as contract
from .native_callback_binding import prepare, verify_binding
from .native_callback_preflight import _CallbackRecorder, _CallbackResult, closure_gate


_LEASES = []
_OWNER = None


def observe_callback_unit(inventory, policy, plan, suite, bindings, *, root, unit, limits, closure_review):
    global _OWNER
    owner = None
    limits = closed_limits(limits)
    root = Path(root).resolve(strict=True)
    recorder = _CallbackRecorder(inventory, policy, plan, bindings, root, unit, limits)
    result = _CallbackResult(recorder)
    recorder.driver_code = observe_callback_unit.__code__
    recorder.driver_sites = callers.call_table(observe_callback_unit)
    before_profile = legacy._GETPROFILE()
    before = input_digests(inventory, policy, plan)
    unit_before = freeze(unit)
    native = {source for source, _ in plan["required_pairs"]}
    source_before, source_after = {}, {}
    methods_before, methods_after = [], []
    run_error = None
    prepared = entered = ran = False
    postflight = counts_complete = False
    baseline = callers.identity()
    closure_hashes, globals_before = {}, []
    inner_seals = []
    recorder.check_none("before")
    try:
        if _LEASES or _OWNER is not None:
            raise InventoryError("callback_observer_reentry_including_distinct_result")
        if before_profile is not None or not baseline:
            raise InventoryError("profile_or_stdlib_preflight")
        root, native, recorder.suites, callsites, _ = prepare(
            inventory, policy, plan, suite, bindings, root, unit)
        rows = {row["source_id"]: row for row in inventory["rows"]}
        for binding in bindings:
            node = verify_binding(binding, root)
            if (callsites[id(binding.case)] or rows[binding.source_id]["subtest_obligations"]
                    or policy["sources"][binding.source_id]["subtest_obligations"]
                    or any(isinstance(item, ast.Call) and isinstance(item.func, ast.Attribute)
                           and item.func.attr == "subTest" for item in ast.walk(node))):
                raise InventoryError("subtest_obligations_not_zero")
        closure_hashes, globals_before = closure_gate(root, inventory, bindings, closure_review, policy)
        contract.initial_state(bindings, closure_review)
        owner = contract._OuterOwner(sys._getframe(), object(), threading.get_ident())
        _OWNER = owner
        contract._begin_outer(owner)
        if closure_review == "outer_inner":
            inner_seals = [contract.seal(bindings[0].module.__dict__["INNER_BUNDLE"])]
        source_before = {row["path"]: row["sha256"] for row in inventory["source_manifest"]}
        methods_before = [True for binding in bindings if verify_binding(binding, root) is not None]
        prepared = True
        contract.enter(inner_seals)
        _LEASES.append((suite, result, tuple(bindings), tuple(recorder.suites)))
        entered = True
        suite.run(result)
        ran = True
        recorder.entry("suite_exit")
        counts_complete = True
    except BaseException as error:
        message = error.args[0] if type(error) is InventoryError and error.args and type(error.args[0]) is str else "unavailable"
        run_error = dict(type=type(error).__name__, message=message[:limits["text_bytes"]])
        recorder.error("run_or_preflight_exception")
    finally:
        # profileと旧_activeは読取り以外の操作をしない。
        recorder.check_none("exit")
        postflight = prepared
        if prepared:
            for retained in recorder.suites:
                try:
                    verify_suite(retained)
                except BaseException:
                    postflight = False
                    recorder.error("suite_dispatch_after")
            for binding in bindings:
                try:
                    verify_binding(binding, root)
                    methods_after.append(True)
                except BaseException:
                    methods_after.append(False)
                    postflight = False
                    recorder.error("binding_after")
            try:
                source_after = {path.relative_to(root).as_posix(): digest(path.read_bytes()) for path in source_files(root)}
                if source_after != source_before:
                    raise InventoryError("source_changed")
                closure_gate(root, inventory, bindings, closure_review, policy)
                for binding in bindings:
                    contract.helpers(binding, closure_review, initial=False)
                for approved in inner_seals:
                    contract.verify_seal(approved, initial=False)
                if any(module.__dict__.get(name) is not value for module, name, value in globals_before):
                    raise InventoryError("closure_global_identity_changed")
            except BaseException:
                postflight = False
                recorder.error("source_or_closure_after")
        stdlib_after = callers.identity()
        if not stdlib_after:
            postflight = False
            recorder.error("stdlib_identity_after")
        try:
            after = input_digests(inventory, policy, plan)
            if before != after or freeze(unit) != unit_before:
                raise InventoryError("input_or_unit_changed")
        except BaseException:
            after = None
            postflight = False
            recorder.error("input_or_unit_after")
        if entered:
            contract.leave()
            lease = _LEASES.pop()
            if lease[0] is not suite or lease[1] is not result:
                recorder.error("callback_lease_identity")
        if owner is not None:
            contract._end_outer(owner)
            _OWNER = None
    intact = all(getattr(result, name) is result.buffers[name] for name in CHANNELS)
    counts = {"testsRun": result.testsRun if type(result.testsRun) is int and result.testsRun >= 0 else None}
    counts.update({name: result.buffers[name].total if getattr(result, name) is result.buffers[name] else None
                   for name in CHANNELS if name != "collectedDurations"})
    counts_complete = counts_complete and intact and all(value is not None for value in counts.values())
    if not intact:
        recorder.error("result_buffer_identity")
    retention_complete = result.retention.complete and intact
    selected = set(unit["source_ids"])
    starts = {item["source_id"] for item in recorder.events if item["kind"] == "start"}
    stops = {item["source_id"] for item in recorder.events if item["kind"] == "stop"}
    outcomes = {item["source_id"] for item in recorder.events if item["kind"] == "outcome"}
    obligations_complete = selected <= starts & stops & outcomes
    if ran and not obligations_complete:
        recorder.error("selected_notifications_incomplete")
    finished = (ran and recorder.complete and postflight and counts_complete and retention_complete
                and recorder.durations_complete and obligations_complete
                and all(row["is_none"] for row in recorder.none_checks)
                and recorder.callback_counts == {**recorder.super_callback_counts, "suite_exit": 1}
                and recorder.super_callback_counts == recorder.super_completed_counts)
    if finished:
        recorder.append("end", reason="finished")
        finished = recorder.complete
    unobserved = native - recorder.observed
    return freeze(dict(
        kind="callback_unit_observation", candidate_only=True, profile_mode="not_acquired",
        input_digests=before, input_digests_after=after, unit=unit_before,
        closure_review=closure_review, closure_source_hashes=closure_hashes,
        inner_closure_seals=[dict(review=approved.review, **approved.evidence) for approved in inner_seals],
        zero_obligations_recomputed=prepared, runtime=dict(python=sys.version, platform=sys.platform,
            implementation=sys.implementation.name, executable=sys.executable),
        events=recorder.events, events_complete=recorder.complete, finished=finished,
        producer_errors=recorder.errors, diagnostic_overflow=recorder.overflow, run_error=run_error,
        counts=counts, counts_complete=counts_complete, postflight_complete=postflight,
        profile_before="none" if before_profile is None else "existing",
        profile_none_checks=recorder.none_checks, restore_attempted=False,
        owned_before_restore=None, restore_error=None, restore_fields_applicability="not_applicable",
        restored_identity=legacy._GETPROFILE() is before_profile,
        source_before=source_before, source_after=source_after,
        stdlib_identity_before=baseline, stdlib_identity_after=stdlib_after,
        method_identity_before=methods_before, method_identity_after=methods_after,
        limits=limits, usage=dict(events=len(recorder.events), bytes=recorder.used_bytes,
            nodes=recorder.used_nodes, diagnostics=len(recorder.errors),
            owner_frames_peak=recorder.owner_frames_peak),
        contexts=[], durations=recorder.durations, durations_complete=recorder.durations_complete,
        duration_usage=dict(nodes=recorder.duration_nodes, bytes=recorder.duration_bytes),
        callback_counts=recorder.callback_counts, super_callback_counts=recorder.super_callback_counts,
        super_completed_counts=recorder.super_completed_counts,
        caller_evidence=recorder.guard.rows, caller_usage=dict(nodes=recorder.guard.nodes, bytes=recorder.guard.bytes),
        result_retention_complete=retention_complete, result_retained_prefix=result.retention.records,
        result_retention_usage=dict(records=len(result.retention.records), nodes=result.retention.nodes,
                                    bytes=result.retention.bytes),
        result_counts={name: dict(attempted=result.buffers[name].total,
            retained=len(result.buffers[name]), intact=getattr(result, name) is result.buffers[name]) for name in CHANNELS},
        selected_notifications_complete=obligations_complete,
        observed_native_source_ids=sorted(recorder.observed), unobserved_native_source_ids=sorted(unobserved),
        plan_complete=not unobserved and obligations_complete,
        execution_success=finished and not unobserved and result.wasSuccessful()
            and not any(event["kind"] == "harness" or event.get("outcome", "pass") != "pass" for event in recorder.events),
        export_status="non_exportable_candidate", native_receipt_eligible=False,
    ))
