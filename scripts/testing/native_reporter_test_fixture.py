import copy
import json
from pathlib import Path
import sys
import tempfile
from types import MappingProxyType, ModuleType
import unittest
from runner_platform.inventory import build_inventory, plan_native
from runner_platform.native_reporter import observe_suite
from runner_platform.native_reporter_binding import LoadedModule, bind_case
from runner_platform.native_reporter_values import DEFAULT_LIMITS
from runner_platform.collection_contract import host_os
from runner_platform.native_reporter_test_support import main_alias


ARTIFACT = (
    Path(__file__).resolve().parents[2]
    / "tmp" / "acceptance" / "native-reporter-unit-20261023"
)


def plain(value):
    if type(value) in (dict, MappingProxyType):
        return {key: plain(item) for key, item in value.items()}
    if type(value) in (tuple, list):
        return [plain(item) for item in value]
    return value


class Fixture:
    def __init__(self, sources):
        parent = ARTIFACT / "fixtures"
        parent.mkdir(parents=True, exist_ok=True)
        self.root = Path(tempfile.mkdtemp(prefix="reviewed-", dir=parent)).resolve()
        testing = self.root / "scripts/testing"
        testing.mkdir(parents=True)
        for name, source in sources.items():
            (testing / (name + ".py")).write_text(source, encoding="utf-8")
        self.inventory = build_inventory(self.root)
        self.policy = dict(schema_version=1, sources={})
        for row in self.inventory["rows"]:
            obligations = copy.deepcopy(row["subtest_obligations"])
            for item in obligations:
                if item["resolution"] == "unresolved":
                    item.update(resolution="explicit", cases=["reviewed finite fixture branch; not a success claim"])
            self.policy["sources"][row["source_id"]] = dict(classification="P", required_os=["linux", "macos", "windows"],
                positive_os=["linux", "macos", "windows"], negative_os=[], subtest_obligations=obligations)
        self.plan = plan_native(self.inventory, self.policy, host_os())
        self.loaded = []
        self.bindings = []
        self.cases = []
        self.modules = []
        for name in sources:
            filename = str(testing / (name + ".py"))
            raw = Path(filename).read_bytes()
            compiled = compile(raw, filename, "exec")
            module = ModuleType(name)
            module.__file__ = filename
            self.modules.append((name, sys.modules.get(name)))
            sys.modules[name] = module
            exec(compiled, module.__dict__)
            main_rows = [row for row in self.inventory["rows"] if row["source_id"].split("::")[0] == "scripts/testing/" + name + ".py"
                         and row["collection_mode"] == "main_only"]
            alias_cls = None
            if main_rows:
                mixin = main_rows[0]["source_id"].split("::")[1].split(".")[0]
                wrapper = main_rows[0]["runtime_aliases"][0].split(".")[1]
                self.modules.append(("__main__", sys.modules.get("__main__")))
                alias_cls = main_alias(module, compiled, mixin, wrapper)
                sys.modules["__main__"] = module
            loaded = LoadedModule(module, filename, raw, compiled, "main_only" if main_rows else "discover")
            self.loaded.append(loaded)
            for row in self.inventory["rows"]:
                if row["source_id"].split("::")[0] != "scripts/testing/" + name + ".py":
                    continue
                cls, method = row["source_id"].split("::")[1].split(".")
                case = (alias_cls or module.__dict__[cls])(method)
                self.cases.append(case)
                self.bindings.append(bind_case(case, loaded, self.root))
        mode = self.loaded[0].mode
        self.unit = dict(mode=mode, script=self.bindings[0].definition_file if mode == "main_only" else "",
                         source_ids=[binding.source_id for binding in self.bindings])

    def close(self):
        for name, previous in self.modules:
            if previous is None:
                sys.modules.pop(name, None)
            else:
                sys.modules[name] = previous

    def observe(self, **changes):
        kwargs = dict(inventory=self.inventory, policy=self.policy, plan=self.plan,
                      suite=unittest.TestSuite(self.cases), bindings=self.bindings,
                      root=self.root, unit=self.unit, limits=dict(DEFAULT_LIMITS))
        kwargs.update(changes)
        observed = observe_suite(**kwargs)
        target = self.root / ("observation-" + str(len(list(self.root.glob("observation-*.json")))) + ".json")
        target.write_text(json.dumps(plain(observed), ensure_ascii=True, indent=2) + "\n")
        return observed


def sample(body="  pass\n", before="", after="", decorators=""):
    return "import unittest\n" + before + "class Sample(unittest.TestCase):\n" + decorators + " def test_one(self):\n" + body + after
