"""Collect every semantic failure without discarding later diagnostics."""

from .definition_paths import definition_path
from .event_records import Violation


def inventory_owners(inventory):
    sources = [row["source_id"] for row in inventory["rows"]]
    return {"module": {definition_path(source) for source in sources},
            "class": {source.rsplit(".", 1)[0] for source in sources}, "runner": {"runner"}}


class Lifecycle:
    def __init__(self, inventory, plan):
        self.known = {row["source_id"] for row in inventory["rows"]}
        self.native = {source for source, _ in plan["required_pairs"]}
        self.owners = inventory_owners(inventory)
        self.active = None
        self.ends, self.violations = [], []
        self.starts = {source: [] for source in self.native}
        self.stops = {source: [] for source in self.native}
        self.outcomes = {source: [] for source in self.native}
        self.subtests = {source: [] for source in self.native}

    def add(self, code, event=None, source=None):
        sequences = () if event is None else (event["seq"],)
        self.violations.append(Violation(code, sequences, () if source is None else (source,)))

    def consume(self, index, event):
        if event["seq"] != index:
            self.add("sequence_mismatch", event, event.get("source_id"))
        if self.ends:
            self.add("event_after_end", event, event.get("source_id"))
        kind = event["kind"]
        if kind == "end":
            self.end(event)
        elif kind == "harness":
            self.harness(event)
        else:
            self.test_event(event)

    def end(self, event):
        if self.ends:
            self.add("duplicate_end", event)
        self.ends.append(event)
        if event["reason"] != "finished":
            self.add("stream_non_success", event)

    def harness(self, event):
        self.add("harness_non_success", event)
        if event["owner"] not in self.owners[event["scope"]]:
            self.add("unknown_harness_owner", event)

    def test_event(self, event):
        source = event["source_id"]
        if source not in self.native:
            code = "foreign_source_id" if source in self.known else "unknown_source_id"
            self.add(code, event, source)
            return
        kind = event["kind"]
        if kind == "start":
            self.start(source, event)
        elif kind == "stop":
            self.stop(source, event)
        else:
            if self.active != source:
                self.add("inactive_" + kind, event, source)
            target = self.outcomes if kind == "outcome" else self.subtests
            target[source].append(event)
            if event["outcome"] != "pass":
                self.add(kind + "_non_success", event, source)

    def start(self, source, event):
        if self.starts[source]:
            self.add("duplicate_start", event, source)
        if self.active is not None:
            self.add("concurrent_start", event, source)
        elif not self.starts[source] and not self.ends:
            self.active = source
        self.starts[source].append(event)

    def stop(self, source, event):
        if self.active != source:
            self.add("inactive_stop", event, source)
        if self.stops[source]:
            self.add("duplicate_stop", event, source)
        self.stops[source].append(event)
        if self.active == source:
            self.active = None

    def finish_source(self, source):
        if not self.starts[source]:
            self.add("missing_start", source=source)
        if not self.stops[source]:
            self.add("missing_stop", source=source)
        outcomes, subtests = self.outcomes[source], self.subtests[source]
        passes = [event for event in outcomes if event["outcome"] == "pass"]
        failures = [event for event in outcomes + subtests if event["outcome"] != "pass"]
        if not outcomes and not failures:
            self.add("missing_outcome", source=source)
        if len(passes) > 1:
            self.violations.append(Violation("parent_pass_count",
                                            tuple(event["seq"] for event in passes), (source,)))
        if passes and failures:
            self.violations.append(Violation("parent_pass_conflict",
                                            tuple(event["seq"] for event in outcomes + subtests), (source,)))

    def finish(self, events):
        if not self.ends:
            self.add("incomplete_stream")
        elif events[-1]["kind"] != "end":
            self.add("end_not_last", self.ends[-1])
        for source in sorted(self.native):
            self.finish_source(source)
        return self.violations


def lifecycle_violations(inventory, plan, events):
    state = Lifecycle(inventory, plan)
    for index, event in enumerate(events):
        state.consume(index, event)
    return state.finish(events)
