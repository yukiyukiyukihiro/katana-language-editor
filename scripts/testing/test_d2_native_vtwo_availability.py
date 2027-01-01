"""Synthetic full/empty regressions; no native/API/publication claim."""

from pathlib import Path
import unittest

from d2_native.contract import REPO
from d2_native.job_logs import extract
from d2_native.provenance import reconstruct, validate
from d2_native.receipt import native_policy
from d2_native.source import digest, packed
from d2_native.vtwo_test_support import CHECKOUT, SOURCES, TRIGGER, log_fixture, public_event


def record(event=None, **changes):
    env, _ = public_event()
    env.update(changes)
    return reconstruct(env, CHECKOUT, SOURCES, packed({} if event is None else event))


def release_guard(name, predicate):
    guard = ("github.event_name == 'workflow_dispatch' && "
             "github.ref == 'refs/heads/master' && github.ref_protected")
    if name == "native-ime":
        guard += " && inputs.publish_crates == true"
    expected = f"({guard}) || (\n        {predicate}\n      )"
    if name == "release":
        nested = expected.replace("\n", "\n  ")
        expected = f"always() && (\n        {nested}\n      )"
        return ("    needs: [source-closure, d2-native, native-ime]\n"
                f"    if: >\n      {expected}\n")
    return f"    if: >\n      {expected}\n"


class AvailabilityTests(unittest.TestCase):
    def test_c_release_predicate_source_is_not_relaxed(self):
        path = Path(__file__).parent / "d2_native/c-release-contract.txt"
        source = path.read_text()
        predicate = ("github.event.pull_request.merged == true &&\n"
                     "        github.event.pull_request.head.repo.full_name == github.repository &&\n"
                     "        startsWith(github.event.pull_request.head.ref, 'release/v')")
        live = (Path(__file__).resolve().parents[2] / ".github/workflows/release.yml").read_text()
        for name, constant in (("source-closure", "SOURCE_CLOSURE_CALL"),
                               ("d2-native", "NATIVE_CALL"), ("native-ime", "IME_CALL"),
                               ("release", "PREAMBLE")):
            end = "    runs-on:" if name == "release" else "    uses:"
            for contents in (source, live):
                with self.subTest(job=name, archived=contents is source):
                    prefix = f'const RELEASE_{constant}: &str = r#"' if contents is source else '\n'
                    start = prefix + f"  {name}:\n"
                    self.assertEqual(contents.count(start), 1)
                    condition = contents.split(start, 1)[1].split(end, 1)[0]
                    self.assertEqual(condition, release_guard(name, predicate))
        self.assertNotIn("event_snapshot", source)

    def test_documented_empty_fork_proves_checkout_not_details(self):
        value = record()
        self.assertEqual(value["event_snapshot"], dict(state="empty", ref="refs/pull/16/merge"))
        self.assertIsNone(value["event_action"])
        self.assertEqual(value["checkout_sha"], CHECKOUT)
        self.assertEqual(value["event_ref"], "refs/pull/16/merge")
        self.assertEqual(value["event_raw_sha256"], digest(b"{}"))
        self.assertEqual(extract(log_fixture(value), 0, "D2 Native Copy", value), value)

    def test_empty_merged_ref_does_not_invent_release_qualification(self):
        value = record(GITHUB_REF="refs/heads/master")
        self.assertEqual(value["event_snapshot"], dict(state="empty", ref="refs/heads/master"))
        self.assertIsNone(value["event_action"])
        for forbidden in ("merged", "head_ref", "head_sha", "merge_sha", "number"):
            self.assertNotIn(forbidden, value["event_snapshot"])

    def test_empty_pr_object_and_closed_envelope(self):
        for action, ref in (("synchronize", "refs/pull/16/merge"), ("closed", "refs/heads/master")):
            event = dict(repository=dict(full_name=REPO), number=16, action=action, pull_request={})
            value = record(event, GITHUB_REF=ref)
            self.assertEqual(value["event_action"], action)
            self.assertEqual(value["event_snapshot"], dict(state="empty", ref=ref))
        self.assertEqual(record(dict(pull_request={}))["event_snapshot"]["state"], "empty")

    def test_null_merge_is_explicit_not_head_or_checkout_fallback(self):
        for action in ("opened", "reopened", "synchronize", "closed"):
            env, event = public_event(action=action)
            event["pull_request"]["merge_commit_sha"] = None
            value = reconstruct(env, CHECKOUT, SOURCES, packed(event))
            self.assertEqual(value["event_snapshot"]["state"], "full")
            self.assertIsNone(value["event_snapshot"]["merge_sha"])
            self.assertEqual(value["event_snapshot"]["head_sha"], TRIGGER)
            self.assertEqual(value["checkout_sha"], CHECKOUT)

    def test_present_wrong_merge_never_uses_head_or_merge_or(self):
        _, event = public_event()
        event["pull_request"]["merge_commit_sha"] = TRIGGER
        event["pull_request"]["head"]["sha"] = CHECKOUT
        with self.assertRaises(ValueError):
            record(event)

    def test_empty_core_still_rejects_wrong_sha_repo_run_attempt_ref(self):
        for changes in (dict(GITHUB_SHA=TRIGGER), dict(GITHUB_REPOSITORY="other/repo"),
                        dict(GITHUB_RUN_ID="0"), dict(GITHUB_RUN_ATTEMPT="0"),
                        dict(GITHUB_REF="refs/tags/v0.1.0")):
            with self.assertRaises(ValueError):
                record(**changes)

    def test_partial_pr_is_not_downgraded_to_empty(self):
        for missing in ("head", "base", "merge_commit_sha", "merged", "number"):
            _, event = public_event()
            del event["pull_request"][missing]
            with self.assertRaises(ValueError):
                record(event)
        with self.assertRaises(ValueError):
            record(dict(repository=dict(full_name=REPO)))

    def test_present_malformed_fields_are_rejected(self):
        for field, bad in (("head", None), ("base", []), ("merged", 1), ("number", True),
                           ("merge_commit_sha", ""), ("merge_commit_sha", False)):
            _, event = public_event()
            event["pull_request"][field] = bad
            with self.assertRaises(ValueError):
                record(event)

    def test_empty_envelope_rejects_bad_or_contradictory_fields(self):
        for event in (dict(pull_request=None), dict(pull_request=[], action="opened"),
                      dict(pull_request={}, action="unknown"), dict(pull_request={}, number=True),
                      dict(pull_request={}, number=17), dict(pull_request={}, action="closed"),
                      dict(pull_request={}, repository=None), dict(pull_request={}, merged=True)):
            with self.assertRaises(ValueError):
                record(event)

    def test_snapshot_union_is_closed_and_core_ref_bound(self):
        for field, bad in (("state", "partial"), ("merged", True), ("head_sha", CHECKOUT)):
            value = record()
            value["event_snapshot"][field] = bad
            with self.assertRaises(ValueError):
                validate(value)
        value = record()
        value["event_ref"] = "refs/heads/master"
        with self.assertRaises(ValueError):
            validate(value)

    def test_other_events_cannot_use_empty_pr_schema(self):
        for name in ("push", "workflow_dispatch", "unknown"):
            with self.assertRaises(ValueError):
                record(GITHUB_EVENT_NAME=name)
        value = record()
        value["event_name"] = "push"
        with self.assertRaises(ValueError):
            validate(value)

    def test_empty_log_must_match_current_run_attempt_source_and_bytes(self):
        value = record()
        for field, changed in (("run_id", 124), ("run_attempt", 1), ("source_sha256", "f" * 64),
                               ("event_raw_sha256", "f" * 64)):
            forged = dict(value, **{field: changed})
            with self.assertRaises(ValueError):
                extract(log_fixture(forged), 0, "D2 Native Copy", value)
        for raw in (b"", log_fixture(value) * 2, log_fixture(value, step="UNKNOWN STEP")):
            with self.assertRaises(ValueError):
                extract(raw, 0, "D2 Native Copy", value)

    def test_full_and_empty_receipts_cannot_be_substituted(self):
        value = record()
        from d2_native.test_support import frame_fixture
        from d2_native.contract import JOB, STEPS
        receipt = dict(mode="native", run_id=123, run_attempt=2, jobs=1, runner_os="macOS",
                       runner_environment="github-hosted", job=JOB, steps=list(STEPS), frames=frame_fixture(),
                       checkout_provenance=value, checkout_sha=CHECKOUT, github_sha=CHECKOUT,
                       source_sha256=value["source_sha256"])
        native_policy(receipt, value)
        env, event = public_event()
        full = reconstruct(env, CHECKOUT, SOURCES, packed(event))
        with self.assertRaises(ValueError):
            native_policy(receipt, full)
        with self.assertRaises(ValueError):
            native_policy(receipt, None)

    def test_schema_version_and_raw_payload_binding(self):
        value = record()
        self.assertEqual(value["schema"], "kle.d2.checkout-provenance.v2")
        env, _ = public_event()
        spaced = reconstruct(env, CHECKOUT, SOURCES, b"{ }")
        self.assertNotEqual(value["event_raw_sha256"], spaced["event_raw_sha256"])
        with self.assertRaises(ValueError):
            extract(log_fixture(spaced), 0, "D2 Native Copy", value)
        value["schema"] = "kle.d2.checkout-provenance.v1"
        with self.assertRaises(ValueError):
            validate(value)
