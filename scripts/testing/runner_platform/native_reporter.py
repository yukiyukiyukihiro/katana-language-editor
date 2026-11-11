"""Actual callback observer for reviewed single-process fixture suites only."""

import contextlib
import inspect
import math
from pathlib import Path
import sys
import threading
from types import FunctionType, GeneratorType
import unittest

from .common import InventoryError, digest
from .event_records import freeze
from .event_shapes import _event
from .native_reporter_binding import input_digests, prepare, verify_binding, verify_suite
from .native_reporter_retention import CHANNELS, ResultBudget, ResultBuffer
from .native_reporter_values import DEFAULT_LIMITS, Snapshot, closed_limits, exception_detail, json_cost, text
from .sources import source_files


_CASE = unittest.TestCase
_SUITE = unittest.TestSuite
_RESULT = unittest.TestResult
_SUB = unittest.case._SubTest
_CHAIN = unittest.case._OrderedChainMap
_HOLDER = unittest.suite._ErrorHolder
_WRAPPER = _CASE.subTest
_GENERATOR = _WRAPPER.__wrapped__
_CONSTRUCTOR = _SUB.__init__
_GETPROFILE = sys.getprofile
_SETPROFILE = sys.setprofile
_BASELINES = tuple((owner, name, inspect.getattr_static(owner, name)) for owner, names in (
    (_CASE, ("run", "__call__", "subTest", "_callTestMethod", "_callSetUp", "_callTearDown", "doCleanups")),
    (_SUITE, ("run", "__call__", "_addClassOrModuleLevelException", "_createClassOrModuleLevelException",
              "_handleClassSetUp", "_tearDownPreviousClass", "_handleModuleFixture", "_handleModuleTearDown")),
    (_SUB, ("__init__",)),
    (_RESULT, ("startTest", "stopTest", "addSuccess", "addFailure", "addError", "addSkip",
               "addExpectedFailure", "addUnexpectedSuccess", "addSubTest", "addDuration")),
    (contextlib._GeneratorContextManager, ("__enter__", "__exit__"))) for name in names)
_CODES = tuple((function, function.__code__) for _, _, function in _BASELINES if type(function) is FunctionType) + ((_GENERATOR, _GENERATOR.__code__),)
_HANDLERS = tuple((getattr(_SUITE, name).__code__, scope, local) for name, scope, local in (
    ("_handleClassSetUp", "class", "currentClass"), ("_tearDownPreviousClass", "class", "previousClass"),
    ("_handleModuleFixture", "module", "currentModule"), ("_handleModuleTearDown", "module", "previousModule")))
_ADD_HOLDER_CODE = _SUITE._addClassOrModuleLevelException.__code__
_WRAPPER_CODE, _GENERATOR_CODE, _CONSTRUCTOR_CODE = _WRAPPER.__code__, _GENERATOR.__code__, _CONSTRUCTOR.__code__
_active = False


def stdlib_identity():
    return (all(inspect.getattr_static(owner, name) is function for owner, name, function in _BASELINES)
            and all(function.__code__ is code for function, code in _CODES)
            and _WRAPPER.__wrapped__ is _GENERATOR and unittest.case._SubTest is _SUB
            and unittest.case._OrderedChainMap is _CHAIN and unittest.suite._ErrorHolder is _HOLDER
            and sys.getprofile is _GETPROFILE and sys.setprofile is _SETPROFILE)


class _Recorder:
    def __init__(self, inventory, policy, plan, bindings, root, unit, limits):
        self.inventory, self.policy, self.plan = inventory, policy, plan
        self.bindings, self.root, self.unit, self.limits = bindings, root, unit, limits
        self.by_case = {id(binding.case): binding for binding in bindings}
        self.events, self.errors, self.helpers, self.constructors = [], [], [], {}
        self.pending = {}
        self.overflow = False
        self.complete = True
        self.used_bytes, self.used_nodes, self.pending_peak = 2, 1, 0
        self.owner_frames_peak = 0
        self.constructor_total = 0
        self.thread = threading.get_ident()
        self.snapshot = Snapshot(limits)
        self.profile = self.trace
        self.observed = set()
        self.callback_counts = {}
        self.durations = []
        self.duration_nodes, self.duration_bytes = 1, 2
        self.durations_complete = True
        self.super_callback_counts = {}
        self.super_completed_counts = {}
        self.suites = []

    def error(self, code):
        self.complete = False
        if len(self.errors) < self.limits["diagnostics"]:
            self.errors.append(code)
        else:
            self.overflow = True

    def entry(self, name):
        self.callback_counts[name] = self.callback_counts.get(name, 0) + 1
        if threading.get_ident() != self.thread:
            self.error("callback_thread")
        if _GETPROFILE() is not self.profile:
            self.error("profile_ownership")
        if not stdlib_identity():
            self.error("stdlib_identity")
        for suite in self.suites:
            try:
                verify_suite(suite)
            except InventoryError:
                self.error("suite_dispatch_changed")
        self.prune()

    def append(self, kind, **fields):
        if not self.complete:
            return
        item = dict(seq=len(self.events), kind=kind, **fields)
        try:
            _event(item)
            nodes, size = json_cost(item, self.limits)
            size += bool(self.events)
            if (len(self.events) >= self.limits["events"]
                    or self.used_nodes + nodes > self.limits["json_nodes"]
                    or self.used_bytes + size > self.limits["raw_bytes"]):
                raise ValueError("event_budget")
        except (ValueError, TypeError, UnicodeError, OverflowError):
            self.error("event_budget_or_shape")
            return
        self.used_nodes += nodes
        self.used_bytes += size
        self.events.append(item)

    def bound(self, case, check=False):
        binding = self.by_case.get(id(case))
        if binding is None or binding.case is not case:
            raise ValueError("unbound_callback")
        if check:
            verify_binding(binding, self.root)
        return binding

    def prune(self):
        pending = 0
        for frame_id, helper in list(self.pending.items()):
            generator = helper.get("generator")
            if generator is not None and generator.gi_frame is None:
                helper.pop("generator")
                helper.pop("context", None)
                helper.pop("frame", None)
                del self.pending[frame_id]
            elif generator is not None:
                pending += 1
        return pending

    def trace(self, frame, event, arg):
        if not self.complete or threading.get_ident() != self.thread:
            if threading.get_ident() != self.thread:
                self.error("profile_thread")
            return
        try:
            if event == "return" and frame.f_code is _WRAPPER_CODE and frame.f_locals.get("func") is _GENERATOR:
                self.helper(frame, arg)
            elif event == "call" and frame.f_code is _GENERATOR_CODE:
                helper = self.pending.get(id(frame))
                if helper is not None and helper.get("frame") is frame:
                    helper["entered"] = True
            elif event == "return" and frame.f_code is _CONSTRUCTOR_CODE:
                self.constructor(frame)
        except BaseException:
            # profile callbackから例外やI/Oをtestへ漏らさない。
            self.error("profile_graph_or_snapshot")

    def helper(self, frame, context):
        args = frame.f_locals.get("args")
        if (type(args) is not tuple or not args or type(context) is not contextlib._GeneratorContextManager
                or context.func is not _GENERATOR or context.args is not args
                or type(context.gen) is not GeneratorType or context.gen.gi_code is not _GENERATOR_CODE):
            raise ValueError("helper_identity")
        binding = self.bound(args[0])
        caller = frame.f_back
        if caller is None or caller.f_code is not binding.code or caller.f_code.co_filename != binding.loader.filename:
            raise ValueError("helper_caller")
        position = self.positions[id(binding.case)].get(caller.f_lasti)
        if position is None or any(part is None for part in position):
            raise ValueError("missing_exact_position")
        matches = [obligation for span, obligation in self.callsites[id(binding.case)] if span == position]
        if len(matches) != 1:
            raise ValueError("ambiguous_or_missing_callsite")
        pending = self.prune()
        if len(self.helpers) >= self.limits["helpers"] or pending >= self.limits["pending_contexts"]:
            raise ValueError("helper_budget")
        self.pending_peak = max(self.pending_peak, pending + 1)
        helper = dict(context=context, generator=context.gen, frame=context.gen.gi_frame,
                      parent=binding.case, binding=binding, obligation=matches[0],
                      entered=False, constructed=False, notified=False)
        self.pending[id(context.gen.gi_frame)] = helper
        self.helpers.append(helper)

    def constructor(self, frame):
        self.constructor_total += 1
        if self.constructor_total > self.limits["constructors"]:
            raise ValueError("constructor_budget")
        values = frame.f_locals
        subtest, parent, params = values.get("self"), values.get("test_case"), values.get("params")
        generator_frame = frame.f_back
        observed = self.pending.get(id(generator_frame))
        matches = [observed] if observed is not None and observed.get("frame") is generator_frame else []
        if (len(matches) != 1 or generator_frame.f_code is not _GENERATOR_CODE
                or generator_frame.f_locals.get("self") is not parent
                or generator_frame.f_locals.get("params_map") is not params
                or type(subtest) is not _SUB or subtest.test_case is not parent or subtest.params is not params):
            raise ValueError("constructor_identity")
        helper = matches[0]
        if helper["parent"] is not parent or not helper["entered"] or helper["constructed"]:
            raise ValueError("constructor_parent")
        snapshot = self.snapshot.params(params, _CHAIN)
        helper["constructed"] = True
        if id(subtest) in self.constructors:
            raise ValueError("constructor_duplicate")
        self.constructors[id(subtest)] = dict(object=subtest, parent=parent, params=snapshot,
                                             helper=helper, notified=False)

    def subtest(self, parent, subtest, outcome, detail):
        binding = self.bound(parent)
        record = self.constructors.get(id(subtest))
        if (record is None or record["object"] is not subtest or record["parent"] is not parent
                or subtest.test_case is not parent or record["notified"]):
            raise ValueError("subtest_callback_identity")
        current = self.snapshot.params(subtest.params, _CHAIN)
        # dictの等価性だけでなく、挿入順もconstructor snapshotと照合する。
        if list(current.items()) != list(record["params"].items()):
            raise ValueError("params_changed")
        record["notified"] = True
        helper = record["helper"]
        helper["notified"] = True
        self.append("subtest", source_id=binding.source_id,
                    callsite=helper["obligation"]["callsite"], context_hash=helper["obligation"]["context_hash"],
                    params=record["params"], outcome=outcome, detail=detail)

    def owner(self, holder, result):
        if type(holder) is not _HOLDER:
            raise ValueError("not_standard_holder")
        frame = sys._getframe(1)
        found = False
        try:
            for index in range(self.limits["owner_frames"]):
                if frame is None:
                    break
                self.owner_frames_peak = max(self.owner_frames_peak, index + 1)
                local = frame.f_locals
                if frame.f_code is _ADD_HOLDER_CODE:
                    if local.get("error") is not holder or local.get("result") is not result or not any(local.get("self") is suite for suite in self.suites):
                        raise ValueError("holder_frame_identity")
                    found = True
                elif found and any(frame.f_code is code for code, _, _ in _HANDLERS):
                    if local.get("result") is not result or not any(local.get("self") is suite for suite in self.suites):
                        raise ValueError("handler_frame_identity")
                    scope, key = next((scope, key) for code, scope, key in _HANDLERS if frame.f_code is code)
                    if scope == "class":
                        owner = local.get(key)
                        matches = {binding.source_id.rsplit(".", 1)[0] for binding in self.bindings if binding.cls is owner}
                    else:
                        owner, name = local.get("module"), local.get(key)
                        matches = {binding.definition_file for binding in self.bindings if binding.module is owner
                                   and sys.modules.get(name) is owner and binding.module.__name__ == name}
                    if len(matches) != 1:
                        raise ValueError("holder_owner_unbound")
                    return scope, next(iter(matches))
                frame = frame.f_back
        finally:
            del frame
        raise ValueError("holder_owner_frame_missing")

    def outcome(self, test, outcome, detail, result):
        if type(test) is _HOLDER:
            scope, owner = self.owner(test, result)
            self.append("harness", scope=scope, owner=owner, outcome=outcome, detail=detail)
        elif type(test) is _SUB:
            self.subtest(test.test_case, test, outcome, detail)
        else:
            self.append("outcome", source_id=self.bound(test).source_id, outcome=outcome, detail=detail)


class _ObservedResult(_RESULT):
    def __init__(self, recorder):
        super().__init__()
        self.recorder = recorder
        self.detail_text = "reporter bounded diagnostic unavailable"
        self.retention = ResultBudget(recorder)
        self.buffers = {name: ResultBuffer(self.retention, name) for name in CHANNELS}
        for name, buffer in self.buffers.items():
            setattr(self, name, buffer)

    def _super(self, name, method, *args):
        counts = self.recorder.super_callback_counts
        counts[name] = counts.get(name, 0) + 1
        returned = method(*args)
        counts = self.recorder.super_completed_counts
        counts[name] = counts.get(name, 0) + 1
        return returned

    def _exc_info_to_string(self, err, test):
        return self.detail_text

    def wasSuccessful(self):
        # 保持を打ち切ったlistの空判定を、実行成功へ読み替えない。
        return self.recorder.complete and self.retention.complete and super().wasSuccessful()

    def _capture(self, name, action):
        self.recorder.entry(name)
        try:
            action()
        except (ValueError, TypeError, AttributeError, KeyError, OSError, UnicodeError):
            self.recorder.error("callback_binding_or_detail")
            return False
        return True

    def _detail(self, err):
        self.detail_text = "reporter bounded diagnostic unavailable"
        result = exception_detail(err, self.recorder.limits)
        self.detail_text = result["message"]
        return result

    def startTest(self, test):
        def capture():
            binding = self.recorder.bound(test, check=True)
            self.recorder.observed.add(binding.source_id)
            self.recorder.append("start", source_id=binding.source_id)
        joined = self._capture("startTest", capture)
        self._super("startTest", super().startTest, test)
        if not joined:
            raise InventoryError("start binding refused before body")

    def stopTest(self, test):
        self._capture("stopTest", lambda: self.recorder.append("stop", source_id=self.recorder.bound(test).source_id))
        self._super("stopTest", super().stopTest, test)

    def addSuccess(self, test):
        self._capture("addSuccess", lambda: self.recorder.outcome(test, "pass", {}, self))
        self._super("addSuccess", super().addSuccess, test)

    def addFailure(self, test, err):
        self._capture("addFailure", lambda: self.recorder.outcome(test, "failure", self._detail(err), self))
        self._super("addFailure", super().addFailure, test, err)

    def addError(self, test, err):
        self._capture("addError", lambda: self.recorder.outcome(test, "error", self._detail(err), self))
        self._super("addError", super().addError, test, err)

    def addSkip(self, test, reason):
        self._capture("addSkip", lambda: self.recorder.outcome(test, "skip", {"reason": text(reason, self.recorder.limits["text_bytes"])}, self))
        self._super("addSkip", super().addSkip, test, reason)

    def addExpectedFailure(self, test, err):
        self._capture("addExpectedFailure", lambda: self.recorder.outcome(test, "expected_failure", self._detail(err), self))
        self._super("addExpectedFailure", super().addExpectedFailure, test, err)

    def addUnexpectedSuccess(self, test):
        self._capture("addUnexpectedSuccess", lambda: self.recorder.outcome(test, "unexpected_success", {}, self))
        self._super("addUnexpectedSuccess", super().addUnexpectedSuccess, test)

    def addSubTest(self, test, subtest, err):
        def capture():
            detail = {} if err is None else self._detail(err)
            outcome = "pass" if err is None else "failure" if issubclass(err[0], test.failureException) else "error"
            self.recorder.subtest(test, subtest, outcome, detail)
        self._capture("addSubTest", capture)
        self._super("addSubTest", super().addSubTest, test, subtest, err)

    def addDuration(self, test, elapsed):
        def capture():
            binding = self.recorder.bound(test)
            if type(elapsed) is not float or not math.isfinite(elapsed) or elapsed < 0:
                raise ValueError("duration_type")
            item = dict(source_id=binding.source_id, elapsed_hex=elapsed.hex())
            nodes, size = json_cost(item, self.recorder.limits)
            size += bool(self.recorder.durations)
            if (len(self.recorder.durations) >= self.recorder.limits["events"]
                    or self.recorder.duration_nodes + nodes > self.recorder.limits["json_nodes"]
                    or self.recorder.duration_bytes + size > self.recorder.limits["raw_bytes"]):
                raise ValueError("duration_budget")
            self.recorder.duration_nodes += nodes
            self.recorder.duration_bytes += size
            self.recorder.durations.append(item)
        if not self._capture("addDuration", capture):
            self.recorder.durations_complete = False
        # 標準superのstr(test)へユーザーobjectを渡さず、有界な内部表示だけを渡す。
        self._super("addDuration", super().addDuration, "reporter fixture", elapsed)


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
