"""Input mutations and audit assertions shared by saved graph tests."""

import copy
import json

from .. import audit as A, evidence as E, generation as G, test_audit as old


def set_up(test):
    test.fixture = old.FixedSdkAuditTests(
        methodName="test_fixed_saved_input_control_passes_without_running_sdk")
    test.fixture.setUp()
    test.addCleanup(test.fixture.doCleanups)
    test.frame = test.fixture.frame


def graph_change(test, role, update):
    path = test.frame / G.OUTPUTS[role]
    value = E.read_json(path)
    update(value)
    path.write_text(json.dumps(value))
    receipt = E.read_json(test.frame / "generation.json")
    receipt["graphs"][role]["metadata_sha256"] = E.sha(path)
    if role == "target":
        receipt["metadata_sha256"] = E.sha(path)
    (test.frame / "generation.json").write_text(json.dumps(receipt))


def run_audit(test):
    return A.run(test.frame, root=test.fixture.root)


def reject(test, text):
    result = test.run_audit()
    test.assertFalse(result["ok"], result)
    test.assertTrue(any(text in error for error in result["errors"]), result)


def record_change(test, update):
    test.fixture.change_json("generation.json", update)


def omit_unused(value):
    package = next(item for item in value["packages"] if item["name"].startswith("unit-only"))
    value["packages"].remove(package)
    value["resolve"]["nodes"] = [item for item in value["resolve"]["nodes"] if item["id"] != package["id"]]


def remove_package(value):
    value["packages"] = [item for item in value["packages"] if item["name"] != "gix-hash"]
    value["resolve"]["nodes"] = [item for item in value["resolve"]["nodes"] if "#gix-hash@" not in item["id"]]


def add_rogue(value):
    package = copy.deepcopy(value["packages"][0])
    package.update(name="rogue", version="1.0.0", id=E.REGISTRY + "#rogue@1.0.0")
    value["packages"].append(package)


def pop_node(value):
    value["resolve"]["nodes"].pop()


def omit_features(value, package_id):
    next(n for n in value["resolve"]["nodes"] if n["id"] == package_id).pop("features")


def append_sha256(value, package_id):
    next(n for n in value["resolve"]["nodes"] if n["id"] == package_id)["features"].append("sha256")


def append_default(value, package_id):
    next(n for n in value["resolve"]["nodes"] if n["id"] == package_id)["features"].append("default")


def pop_edge(value, package_id):
    next(n for n in value["resolve"]["nodes"] if n["id"] == package_id)["deps"].pop()


def remove_full_edge(value, package_id):
    next(n for n in value["resolve"]["nodes"] if n["id"] == package_id)["deps"].pop()


def assert_schema(test):
    schema = E.read_json(A.ROOT / "scripts/testing/git_object_sdk/contracts/generation-v2.schema.json")
    test.assertEqual(schema["properties"]["graphs"]["required"], ["full", "target"])
    test.assertEqual(schema["properties"]["graphs"]["properties"]["full"]["properties"]["command"]["const"],
                     G.commands(test.fixture.data["targets"][0])["full"])
    receipt = E.read_json(test.frame / "generation.json")
    expected = set(schema["$defs"]["binding"]["required"]) | set(schema["required"])
    test.assertEqual(set(receipt), expected)
    for role in ("full", "target"):
        expected_record = set(schema["$defs"]["binding"]["required"]) | set(schema["$defs"]["record"]["required"])
        test.assertEqual(set(receipt["graphs"][role]), expected_record)


def prepare_target(test, target):
    test.fixture.seal()
    receipt = E.read_json(test.frame / "generation.json")
    selection = E.read_json(test.frame / "sdk-pin-selection.json")
    selection["target"] = target
    (test.frame / "sdk-pin-selection.json").write_text(json.dumps(selection))
    receipt.update(target=target, command=G.commands(target)["target"],
                   selection_sha256=E.sha(test.frame / "sdk-pin-selection.json"))
    for role in G.OUTPUTS:
        receipt["graphs"][role].update(target=target, command=G.commands(target)[role],
                                       selection_sha256=receipt["selection_sha256"])
    test.fixture.reseal_cfg_target(receipt)
    (test.frame / "generation.json").write_text(json.dumps(receipt))
