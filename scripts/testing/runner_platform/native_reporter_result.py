"""unittest の通知を取得し、標準結果への伝達を照合する。"""
import math

from .common import InventoryError
from .native_reporter_anchors import _RESULT
from .native_reporter_retention import CHANNELS, ResultBudget, ResultBuffer
from .native_reporter_values import exception_detail, json_cost, text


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
