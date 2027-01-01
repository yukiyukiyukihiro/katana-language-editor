"""Sequential real finite tempFS regressions. No checkout tests are imported."""

import ast
import copy
from dataclasses import replace
import json
import os
from pathlib import Path
import sys
import tempfile
from types import MappingProxyType, ModuleType
import unittest


from runner_platform import native_reporter as legacy
from runner_platform.collection_contract import host_os
from runner_platform.inventory import build_inventory, plan_native
from runner_platform.native_reporter_binding import LoadedModule
from runner_platform.native_reporter_values import DEFAULT_LIMITS
from runner_platform.common import InventoryError, digest

from runner_platform import native_callback_callers as callback_callers
from runner_platform import native_callback_unit as callback_unit
from runner_platform.native_callback_binding import bind_case
from runner_platform.native_callback_unit import observe_callback_unit
from runner_platform import native_callback_fixture_catalog as catalog
from runner_platform import native_callback_closure_contract as contract

from runner_platform import native_callback_paths as paths
from runner_platform.sources import source_files

OBSERVATIONS = []


def legacy_inner_bridge(bundle):
    return legacy.observe_suite(**bundle)


def plain(value):
    if type(value) in (dict, MappingProxyType):
        return {key: plain(item) for key, item in value.items()}
    if type(value) in (tuple, list):
        return [plain(item) for item in value]
    return value


class Fixture:
    serial = 0

    def __init__(self, review="plain", sources=None):
        Fixture.serial += 1
        self.root = paths.new_fixture_root(f"{Fixture.serial:03}-{review}-")
        testing = self.root / "scripts/testing"
        testing.mkdir(parents=True)
        sources = catalog.CATALOG[review] if sources is None else sources
        for name, source in sources.items():
            (testing / (name + ".py")).write_bytes(source.encode("utf-8"))
        self.review = review
        self.inventory = build_inventory(self.root)
        self.policy = dict(schema_version=1, sources={})
        for row in self.inventory["rows"]:
            self.policy["sources"][row["source_id"]] = dict(classification="P", required_os=[host_os()],
                positive_os=[host_os()], negative_os=[], subtest_obligations=copy.deepcopy(row["subtest_obligations"]))
        self.plan = plan_native(self.inventory, self.policy, host_os())
        self.previous, self.loaded, self.bindings, self.cases = [], [], [], []
        for name in sources:
            filename = str(testing / (name + ".py"))
            raw = Path(filename).read_bytes()
            compiled = compile(raw, filename, "exec")
            module = ModuleType(name)
            module.__file__ = filename
            self.previous.append((name, sys.modules.get(name)))
            sys.modules[name] = module
            exec(compiled, module.__dict__)
            if review == "class_skip":
                # inventoryのclass decorator禁止を変えず、実標準decoratorを実classへ適用する。
                assert unittest.skip("class")(module.Sample) is module.Sample
            loaded = LoadedModule(module, filename, raw, compiled, "discover")
            self.loaded.append(loaded)
            for row in self.inventory["rows"]:
                if row["source_id"].split("::")[0] != "scripts/testing/" + name + ".py":
                    continue
                cls, method = row["source_id"].split("::")[1].split(".")
                case = module.__dict__[cls](method)
                self.cases.append(case)
                self.bindings.append(bind_case(case, loaded, self.root))
        self.unit = dict(mode="discover", script="", source_ids=[binding.source_id for binding in self.bindings])

    def close(self):
        for name, previous in reversed(self.previous):
            if previous is None:
                sys.modules.pop(name, None)
            else:
                sys.modules[name] = previous

    def inject(self, **values):
        for loaded in self.loaded:
            loaded.module.__dict__.update(values)

    def kwargs(self, **changes):
        value = dict(inventory=self.inventory, policy=self.policy, plan=self.plan,
            suite=unittest.TestSuite(self.cases), bindings=self.bindings, root=self.root,
            unit=self.unit, limits=dict(DEFAULT_LIMITS), closure_review=self.review)
        value.update(changes)
        return value

    def observe(self, **changes):
        value = observe_callback_unit(**self.kwargs(**changes))
        index = len(OBSERVATIONS)
        payload = self.root / f"observation-{index:03}.json"
        payload.write_text(json.dumps(plain(value), indent=2) + "\n")
        OBSERVATIONS.append(dict(index=index, review=self.review, path=str(payload),
            finished=value["finished"], errors=plain(value["producer_errors"])))
        return value



def replace_module_cleanups(value):
    unittest.case._module_cleanups = value


def set_sys_binding(name, value):
    setattr(sys, name, value)


def replace_add_module_cleanup(value):
    unittest.addModuleCleanup = value


def channel_types(calls):
    class Meta(type):
        def __eq__(cls, other):
            calls.append("meta_eq")
            return True
        def __hash__(cls):
            calls.append("meta_hash")
            return hash("errors")
    class Evil(metaclass=Meta):
        def __eq__(self, other):
            calls.append("eq")
            return True
        def __hash__(self):
            calls.append("hash")
            return hash("errors")
    class Substr(str):
        def __eq__(self, other):
            calls.append("str_eq")
            return True
        def __hash__(self):
            calls.append("str_hash")
            return hash("errors")
    return Meta, Evil, Substr
