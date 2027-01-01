"""Budgeted standard-result retention without skipping standard callbacks."""

import math

from .native_reporter_values import json_cost, text


CHANNELS = ("failures", "errors", "skipped", "expectedFailures", "unexpectedSuccesses", "collectedDurations")


class ResultBudget:
    def __init__(self, recorder):
        self.recorder = recorder
        self.records = []
        self.nodes, self.bytes = 1, 2
        self.complete = True

    def offer(self, channel, item):
        if not self.complete:
            return False
        limits = self.recorder.limits
        try:
            if channel == "unexpectedSuccesses":
                test, diagnostic = item, ""
            else:
                if type(item) is not tuple or len(item) != 2:
                    raise ValueError("result_record_shape")
                test, diagnostic = item
            binding = self.recorder.by_case.get(id(test))
            source = binding.source_id if binding is not None and binding.case is test else "internal fixture notification"
            if channel == "collectedDurations":
                if type(diagnostic) is not float or not math.isfinite(diagnostic) or diagnostic < 0:
                    raise ValueError("result_duration")
                diagnostic = diagnostic.hex()
            else:
                text(diagnostic, limits["text_bytes"])
            record = dict(channel=channel, source_id=source, diagnostic=diagnostic)
            nodes, size = json_cost(record, limits)
            # stdlibのtest参照とtuple/list slot分も、保持前の保守的な枠へ含める。
            nodes += 4
            size += 64 + bool(self.records)
            if (len(self.records) >= limits["events"] or self.nodes + nodes > limits["json_nodes"]
                    or self.bytes + size > limits["raw_bytes"]):
                raise ValueError("result_retention_budget")
        except (ValueError, TypeError, UnicodeError, OverflowError):
            self.complete = False
            self.recorder.error("result_retention_budget_or_shape")
            return False
        self.nodes += nodes
        self.bytes += size
        self.records.append(record)
        return True


class ResultBuffer(list):
    def __init__(self, budget, channel):
        super().__init__()
        self.budget, self.channel = budget, channel
        self.total = 0

    def append(self, item):
        # 件数は実superのappend到達時に増やす。超過後もcallback自体は省略しない。
        self.total += 1
        if self.budget.offer(self.channel, item):
            super().append(item)
