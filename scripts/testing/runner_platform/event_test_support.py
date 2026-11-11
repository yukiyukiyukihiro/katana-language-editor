"""Real tiny collection inputs; manual events are structural fixtures only."""

import copy

from .collection_admission import manifest
from .collection_contract import ADMISSION, POLICY, host_os
from .collection_test_support import CollectionFixture
from .common import digest, packed, read_json
from .event_audit import inspect_events, validate_events
from .event_test_observation import CollectionCapture
from .inventory import build_inventory, plan_native

FAILURE_DETAIL = dict(exception_type="builtins.AssertionError", message="failure", traceback="trace")


def event(kind, **values):
    return dict(kind=kind, **values)


def fixture_policy(inventory):
    sources = {}
    for row in inventory["rows"]:
        systems = ["macos"] if row["collection_mode"] == "main_only" else ["linux", "macos", "windows"]
        obligations = copy.deepcopy(row["subtest_obligations"])
        for obligation in obligations:
            if obligation["resolution"] == "unresolved":
                obligation.update(resolution="explicit", cases=["reviewed fixture runtime branch"])
        sources[row["source_id"]] = dict(classification="M" if len(systems) == 1 else "P",
            required_os=systems, positive_os=systems, negative_os=[], subtest_obligations=obligations)
    return dict(schema_version=1, sources=sources)


class EventFixture(CollectionFixture):
    def prepare(self, main=False, foreign_source=None):
        if main:
            self.reviewed(main=True)
        self.inventory = build_inventory(self.root)
        self.policy = fixture_policy(self.inventory)
        if foreign_source is not None:
            system = "windows" if host_os() != "windows" else "linux"
            self.policy["sources"][foreign_source].update(required_os=[system], positive_os=[system])
        (self.root / POLICY).write_bytes(packed(self.policy))
        document = dict(schema_version=1, kind="collection_admission",
                        review="reviewed tiny passive event fixture; bodies never executed",
                        files=[item for item in manifest(self.root) if item["path"] != ADMISSION])
        (self.root / ADMISSION).write_bytes(packed(document))
        self.inventory = build_inventory(self.root)
        self.plan = plan_native(self.inventory, self.policy, host_os())
        self.collection = CollectionCapture(self).run(lambda: self.collect(self.plan))
        self.source = self.plan["required_pairs"][0][0]
        self.assertFalse((self.root / "body-marker").exists())

    def envelope(self, events):
        return dict(schema_version=1, kind="native_test_events", host_os=self.plan["host_os"],
                    python=self.collection["python"], source_digest=self.inventory["source_digest"],
                    inventory_digest=digest(packed(self.inventory)), policy_digest=digest(packed(self.policy)),
                    plan_digest=digest(packed(self.plan)), collection_digest=digest(packed(self.collection)),
                    events=[dict(item, seq=index) for index, item in enumerate(events)])

    def passing(self, source=None):
        source = self.source if source is None else source
        return [event("start", source_id=source),
                event("outcome", source_id=source, outcome="pass", detail={}),
                event("stop", source_id=source)]

    def inspect(self, events):
        return inspect_events(self.inventory, self.policy, self.plan, self.collection,
                              packed(self.envelope(events)))

    def validate(self, events):
        return validate_events(self.inventory, self.policy, self.plan, self.collection,
                               packed(self.envelope(events)))

    def codes(self, events):
        return {item.code for item in self.inspect(events).violations}

    def terminal(self):
        return event("end", reason="finished")

    def subtest(self, params, index=0, outcome="pass"):
        obligation = self.policy["sources"][self.source]["subtest_obligations"][index]
        detail = {} if outcome == "pass" else copy.deepcopy(FAILURE_DETAIL)
        if outcome == "skip":
            detail = dict(reason="subtest skip")
        return event("subtest", source_id=self.source, callsite=obligation["callsite"],
                     context_hash=obligation["context_hash"], params=params, outcome=outcome, detail=detail)

    def fixture_source(self, body):
        self.write("test_sample.py", "import unittest\nclass Sample(unittest.TestCase):\n"
                   " def test_one(self):\n" + body)

    def reread_policy(self):
        return read_json(self.root / POLICY)
