"""Actual callback observer for reviewed single-process fixture suites only."""

from pathlib import Path
import sys
import threading

from .common import InventoryError, digest
from .event_records import freeze
from .native_reporter_anchors import _GETPROFILE, _SETPROFILE, _HOLDER, _SUB, stdlib_identity
from .native_reporter_binding import input_digests, prepare, verify_binding, verify_suite
from .native_reporter_events import _Recorder
from .native_reporter_result import _ObservedResult
from .native_reporter_retention import CHANNELS
from .native_reporter_values import DEFAULT_LIMITS, closed_limits
from .sources import source_files

_active = False


def observe_suite(inventory, policy, plan, suite, bindings, *, root, unit, limits):
    global _active
    limits = closed_limits(limits)
    root = Path(root).resolve(strict=True)
    recorder = _Recorder(inventory, policy, plan, bindings, root, unit, limits)
    digests_before = input_digests(inventory, policy, plan)
    digests_after = None
    unit_before = freeze(unit)
    postflight_complete = True
    result = _ObservedResult(recorder)
    before_profile = _GETPROFILE()
    baseline = stdlib_identity()
    stdlib_after = False
    source_before = {}
    source_after = {}
    run_error = None
    restore_error = None
    owned_before_restore = False
    restored = _GETPROFILE() is before_profile
    counts_complete = False
    prepared = False
    entered = False
    method_before = []
    method_after = []
    native = {source for source, _ in plan["required_pairs"]}
    try:
        if _active or before_profile is not None:
            raise InventoryError("existing_profile_or_nested_observer")
        if not baseline:
            raise InventoryError("stdlib_identity_before")
        root, native, recorder.suites, recorder.callsites, recorder.positions = prepare(
            inventory, policy, plan, suite, bindings, root, unit)
        source_before = {row["path"]: row["sha256"] for row in inventory["source_manifest"]}
        method_before = [True for binding in bindings if verify_binding(binding, root) is not None]
        prepared = True
        _active = True
        entered = True
        _SETPROFILE(recorder.profile)
        if _GETPROFILE() is not recorder.profile:
            raise InventoryError("profile_install_identity")
        suite.run(result)
        recorder.entry("suite_exit")
        counts_complete = True
    except BaseException as error:
        run_error = "suite_or_preflight_exception:" + type(error).__name__
        recorder.error("run_exception")
    finally:
        if entered:
            owned_before_restore = _GETPROFILE() is recorder.profile
            if not owned_before_restore:
                recorder.error("profile_ownership_before_restore")
            try:
                _SETPROFILE(before_profile)
            except BaseException as error:
                restore_error = type(error).__name__
                recorder.error("profile_restore_error")
            restored = _GETPROFILE() is before_profile
            if not restored:
                recorder.error("profile_restore_identity")
            _active = False
        if prepared:
            for retained_suite in recorder.suites:
                try:
                    verify_suite(retained_suite)
                except BaseException:
                    postflight_complete = False
                    recorder.error("suite_dispatch_after")
            for binding in bindings:
                try:
                    verify_binding(binding, root)
                    method_after.append(True)
                except BaseException:
                    method_after.append(False)
                    postflight_complete = False
                    recorder.error("method_identity_after")
            try:
                source_after = {path.relative_to(root).as_posix(): digest(path.read_bytes())
                                for path in source_files(root)}
            except (OSError, InventoryError):
                postflight_complete = False
                recorder.error("source_read_after")
            if source_after != source_before:
                postflight_complete = False
                recorder.error("source_changed")
        try:
            stdlib_after = stdlib_identity()
        except BaseException:
            stdlib_after = False
            recorder.error("stdlib_identity_recheck_failed")
        if not stdlib_after:
            postflight_complete = False
            recorder.error("stdlib_identity_after")
        try:
            digests_after = input_digests(inventory, policy, plan)
            if digests_after != digests_before:
                recorder.error("inputs_changed")
                postflight_complete = False
        except BaseException:
            postflight_complete = False
            recorder.error("input_rehash_failed")
        try:
            if freeze(unit) != unit_before:
                postflight_complete = False
                recorder.error("unit_changed")
        except BaseException:
            postflight_complete = False
            recorder.error("unit_refreeze_failed")
    counts = {"testsRun": result.testsRun if type(result.testsRun) is int and result.testsRun >= 0 else None}
    for name in ("failures", "errors", "skipped", "expectedFailures", "unexpectedSuccesses"):
        values = getattr(result, name)
        counts[name] = values.total if values is result.buffers[name] else None
    if (any(value is None for value in counts.values())
            or not all(getattr(result, name) is result.buffers[name] for name in CHANNELS)):
        counts_complete = False
        recorder.error("result_counts_unavailable")
    if counts_complete and recorder.complete and restored and owned_before_restore:
        recorder.append("end", reason="finished")
    contexts = [dict(source_id=helper["binding"].source_id, callsite=helper["obligation"]["callsite"],
                     entered=helper["entered"], constructed=helper["constructed"], notified=helper["notified"])
                for helper in recorder.helpers]
    output = dict(kind="reporter_observation", input_digests=digests_before,
                  input_digests_after=digests_after, postflight_complete=postflight_complete,
                  export_status="requires_collection_join" if recorder.complete else "non_exportable",
                  unit=unit_before, runtime=dict(python=sys.version, executable=sys.executable,
                                         implementation=sys.implementation.name, platform=sys.platform),
                  events=recorder.events, events_complete=recorder.complete,
                  producer_errors=recorder.errors, diagnostic_overflow=recorder.overflow,
                  run_error=run_error, counts=counts, counts_complete=counts_complete,
                  profile_before="none" if before_profile is None else "existing",
                  owned_before_restore=owned_before_restore, restore_error=restore_error,
                  restored_identity=restored, source_before=source_before, source_after=source_after,
                  stdlib_identity_before=baseline, stdlib_identity_after=stdlib_after,
                  method_identity_before=method_before, method_identity_after=method_after,
                  limits=limits, usage=dict(events=len(recorder.events), bytes=recorder.used_bytes,
                      nodes=recorder.used_nodes, snapshot_nodes=recorder.snapshot.nodes,
                      snapshot_reserved_bytes=recorder.snapshot.bytes, helpers=len(recorder.helpers),
                      constructors=recorder.constructor_total, pending_peak=recorder.pending_peak,
                      owner_frames_peak=recorder.owner_frames_peak,
                      diagnostics=len(recorder.errors)), contexts=contexts,
                  callback_counts=recorder.callback_counts, durations=recorder.durations,
                  durations_complete=recorder.durations_complete,
                  duration_usage=dict(nodes=recorder.duration_nodes, bytes=recorder.duration_bytes),
                  super_callback_counts=recorder.super_callback_counts,
                  super_completed_counts=recorder.super_completed_counts,
                  result_retention_complete=result.retention.complete and all(
                      getattr(result, name) is result.buffers[name] for name in CHANNELS),
                  result_retained_prefix=result.retention.records,
                  result_retention_usage=dict(records=len(result.retention.records),
                      nodes=result.retention.nodes, bytes=result.retention.bytes),
                  result_counts={name: dict(attempted=result.buffers[name].total,
                      retained=len(result.buffers[name]), intact=getattr(result, name) is result.buffers[name])
                      for name in CHANNELS},
                  observed_native_source_ids=sorted(recorder.observed),
                  unobserved_native_source_ids=sorted(native - recorder.observed))
    recorder.helpers.clear()
    recorder.pending.clear()
    recorder.constructors.clear()
    return freeze(output)
