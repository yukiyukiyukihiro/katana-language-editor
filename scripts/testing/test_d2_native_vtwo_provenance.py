"""Pure public event normalization and two-identity regressions."""

import unittest
import copy
import hashlib
from pathlib import Path

from d2_native import github_metadata
from d2_native.contract import REPO
from d2_native.github import validate_reusable_source
from d2_native.test_support import SHA, run_fixture
from d2_native.workflow_proof import WORKFLOW
from d2_native.contract import strict_json
from d2_native.github_metadata import validate_run
from d2_native.test_support import run_fixture
from d2_native.provenance import reconstruct, validate
from d2_native.source import packed
from d2_native.vtwo_test_support import CHECKOUT, SOURCES, TRIGGER, provenance_fixture, public_event


class ProvenanceTests(unittest.TestCase):
    def test_official_reusable_workflow_api_shape(self):
        run = run_fixture()
        run["referenced_workflows"] = [dict(path=REPO + "/" + WORKFLOW + "@main",
                                              sha="d" * 40, ref="refs/heads/main")]
        identity = github_metadata.validate_run(run, 123, 2, SHA, "pull_request")
        self.assertEqual(identity["caller_path"], ".github/workflows/test-and-build.yml")
        self.assertIsNone(identity["caller_ref"])
        self.assertEqual(identity["reusable_sha"], "d" * 40)
        self.assertNotEqual(identity["reusable_sha"], identity["checkout_sha"])
        profiles = (("test-and-build.yml", ("push", "pull_request")),
                    ("release-preflight.yml", ("pull_request", "workflow_dispatch")),
                    ("release.yml", ("pull_request", "workflow_dispatch")))
        for filename, events in profiles:
            for event in events:
                run["path"], run["event"] = f".github/workflows/{filename}@main", event
                github_metadata.validate_run(run, 123, 2, SHA, event)
        for filename, event in (("test-and-build.yml", "workflow_dispatch"),
                                ("release-preflight.yml", "push"), ("release.yml", "push")):
            run["path"], run["event"] = f".github/workflows/{filename}@main", event
            with self.assertRaises(ValueError):
                github_metadata.validate_run(run, 123, 2, SHA, event)
        pinned = copy.deepcopy(run_fixture())
        pinned["referenced_workflows"][0] = dict(path=REPO + "/" + WORKFLOW + "@" + "e" * 40,
                                                 sha="e" * 40)
        self.assertEqual(github_metadata.validate_run(pinned, 123, 2, SHA)["reusable_sha"], "e" * 40)
        pinned["referenced_workflows"][0]["path"] = REPO + "/" + WORKFLOW + "@main"
        with self.assertRaises(ValueError):
            github_metadata.validate_run(pinned, 123, 2, SHA)

    def test_release_profile_accepts_native_and_source_closure(self):
        run = run_fixture()
        run["path"], run["event"] = ".github/workflows/release.yml@main", "workflow_dispatch"
        run["referenced_workflows"].append(dict(
            path=REPO + "/.github/workflows/source-closure.yml@main",
            sha="f" * 40, ref="refs/heads/main"))
        identity = github_metadata.validate_run(run, 123, 2, SHA, "workflow_dispatch")
        self.assertEqual(identity["reusable_path"], WORKFLOW)

    def test_reusable_source_hash_binding(self):
        raw = (Path(__file__).resolve().parents[2] / WORKFLOW).read_bytes()
        identity = github_metadata.validate_run(run_fixture(), 123, 2, SHA, "pull_request")
        sources = {WORKFLOW: hashlib.sha256(raw).hexdigest()}
        validate_reusable_source(identity, sources, raw)
        with self.assertRaises(ValueError):
            validate_reusable_source(identity, sources, raw + b"different ref")

    def test_qualified_reusable_path_rejections(self):
        for path in (WORKFLOW + "@main", "other/repo/" + WORKFLOW + "@main",
                     REPO + "/.github/workflows/other.yml@main", REPO + "/" + WORKFLOW):
            run = copy.deepcopy(run_fixture())
            run["referenced_workflows"][0]["path"] = path
            with self.assertRaises(ValueError):
                github_metadata.validate_run(run, 123, 2, SHA)
        duplicate = run_fixture()
        duplicate["referenced_workflows"].append(copy.deepcopy(duplicate["referenced_workflows"][0]))
        with self.assertRaises(ValueError):
            github_metadata.validate_run(duplicate, 123, 2, SHA)
        wrong_ref = run_fixture()
        wrong_ref["referenced_workflows"][0]["ref"] = "refs/heads/incorrect"
        with self.assertRaises(ValueError):
            github_metadata.validate_run(wrong_ref, 123, 2, SHA)
        unknown_release = run_fixture()
        unknown_release["path"] = ".github/workflows/release.yml@main"
        unknown_release["referenced_workflows"].append(dict(
            path="foreign/owner/.github/workflows/source-closure.yml@main",
            sha="f" * 40, ref="refs/heads/main"))
        with self.assertRaises(ValueError):
            github_metadata.validate_run(unknown_release, 123, 2, SHA)

    def test_pr_merge_and_api_trigger_are_distinct(self):
        record = provenance_fixture()
        self.assertEqual(record["checkout_sha"], CHECKOUT)
        self.assertNotEqual(record["event_snapshot"]["head_sha"], CHECKOUT)
        run = run_fixture()
        run["head_sha"] = TRIGGER
        run["repository"]["full_name"] = record["repo"]
        identity = validate_run(run, 123, 2, CHECKOUT, "pull_request", record["event_ref"])
        self.assertEqual(identity["trigger_head_sha"], TRIGGER)
        self.assertEqual(identity["checkout_sha"], CHECKOUT)

    def test_public_event_modes(self):
        for name, action in (("pull_request", "synchronize"), ("pull_request", "closed"),
                             ("push", None), ("workflow_dispatch", None)):
            record = provenance_fixture(name, action)
            self.assertEqual(record["event_name"], name)
            self.assertEqual(record["event_action"], action)
            self.assertEqual(validate(record), record)

    def test_wrong_merge_ref_and_github_sha(self):
        for mode in ("merge", "ref", "github"):
            env, event = public_event()
            if mode == "merge":
                event["pull_request"]["merge_commit_sha"] = TRIGGER
            elif mode == "ref":
                env["GITHUB_REF"] = "refs/heads/master"
            else:
                env["GITHUB_SHA"] = TRIGGER
            with self.assertRaises(ValueError):
                reconstruct(env, CHECKOUT, SOURCES, packed(event))

    def test_unknown_event_and_unmerged_closed(self):
        env, event = public_event("pull_request", "closed")
        event["pull_request"]["merged"] = False
        with self.assertRaises(ValueError):
            reconstruct(env, CHECKOUT, SOURCES, packed(event))
        env["GITHUB_EVENT_NAME"] = "unknown"
        with self.assertRaises(ValueError):
            reconstruct(env, CHECKOUT, SOURCES, packed(event))

    def test_exact_record_fields_and_scalar_types(self):
        for field, value in (("run_id", True), ("run_attempt", 2.0), ("checkout_sha", TRIGGER),
                             ("event_raw_sha256", "bad"), ("schema", "wrong")):
            record = provenance_fixture()
            record[field] = value
            with self.assertRaises(ValueError):
                validate(record)
        record = provenance_fixture()
        record["unknown"] = 1
        with self.assertRaises(ValueError):
            validate(record)

    def test_exact_event_snapshot_fields(self):
        for mode in ("extra", "missing", "bool-int"):
            record = provenance_fixture()
            if mode == "extra":
                record["event_snapshot"]["unknown"] = "value"
            elif mode == "missing":
                del record["event_snapshot"]["merged"]
            else:
                record["event_snapshot"]["number"] = True
            with self.assertRaises(ValueError):
                validate(record)

    def test_duplicate_event_and_record_json(self):
        for raw in ('{"schema":1,"schema":2}', '{"merged":true,"merged":false}', '{"number":NaN}'):
            with self.assertRaises(ValueError):
                strict_json(raw)

    def test_dispatch_inputs_not_projected(self):
        env, event = public_event("workflow_dispatch", None)
        event["inputs"] = dict(private_input="not-emitted")
        record = reconstruct(env, CHECKOUT, SOURCES, packed(event))
        self.assertEqual(record["event_snapshot"], dict(ref=env["GITHUB_REF"]))
        self.assertNotIn("not-emitted", packed(record).decode())
