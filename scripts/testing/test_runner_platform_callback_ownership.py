import ast
from dataclasses import replace
import sys
from types import ModuleType
import unittest
from runner_platform.common import InventoryError
from runner_platform import native_callback_unit as callback_unit
from runner_platform import native_callback_fixture_catalog as catalog
from runner_platform import native_callback_closure_contract as contract
from runner_platform import native_callback_test_support as support
from runner_platform.native_callback_test_support import plain
from callback_assertions import CallbackFixture


class CallbackTests(CallbackFixture, unittest.TestCase):
    def test_31_delegate_and_code_swap_at_bridge_refused_before_inner_body(self):
        for change in ("delegate", "code"):
            with self.subTest(change=change):
                inner = self.fixture("plain", sources={"test_inner": catalog.sample()})
                bundle = inner.kwargs()
                bundle.pop("closure_review")
                helper_marker = inner.root / "foreign-helper-marker"
                body_marker = inner.root / "inner-body-marker"
                original = unittest.addModuleCleanup
                code = original.__code__
                def delegate(*args, **kwargs):
                    helper_marker.write_text("ran")
                    return original(*args, **kwargs)
                def probe(approved, observed):
                    if change == "delegate":
                        support.replace_add_module_cleanup(delegate)
                    else:
                        original.__code__ = code.replace()
                try:
                    outer = self.owned_probe(inner, bundle, probe, event="call", body_marker=body_marker)
                    self.refused(outer)
                    self.assertFalse(helper_marker.exists())
                    self.assertFalse(body_marker.exists())
                    self.assertEqual(bundle["suite"]._tests, inner.cases)
                    self.assertEqual(bundle["suite"]._removed_tests, 0)
                finally:
                    original.__code__ = code
                    support.replace_add_module_cleanup(original)

    def test_32_owner_current_nonce_and_expiry_are_required(self):
        saved = []
        inner = self.fixture("plain", sources={"test_inner": catalog.sample()})
        bundle = inner.kwargs()
        bundle.pop("closure_review")
        def probe(approved, observed):
            saved.append(approved)
            owner = callback_unit._OWNER
            self.assertIs(approved.owner, owner)
            self.assertTrue(owner.active)
            self.assertIs(approved.nonce, owner.nonce)
            try:
                callback_unit._OWNER = object()
                with self.assertRaisesRegex(InventoryError, "owner"):
                    catalog.inner_bridge(bundle)
            finally:
                callback_unit._OWNER = owner
            nonce = owner.nonce
            try:
                owner.nonce = object()
                with self.assertRaisesRegex(InventoryError, "nonce"):
                    catalog.inner_bridge(bundle)
            finally:
                owner.nonce = nonce
            self.assertEqual(bundle["suite"]._tests, inner.cases)
        outer = self.owned_probe(inner, bundle, probe, event="call")
        self.complete(outer)
        self.assertIsNone(callback_unit._OWNER)
        self.assertFalse(saved[0].owner.active)
        self.assertIsNone(saved[0].owner.frame)
        with self.assertRaisesRegex(InventoryError, "owner"):
            contract.verify_seal(saved[0], initial=False)
        with self.assertRaisesRegex(InventoryError, "owner"):
            contract.enter(saved)
        with self.assertRaisesRegex(InventoryError, "owner"):
            contract._begin_outer(saved[0].owner)
        with self.assertRaises(InventoryError):
            catalog.inner_bridge(bundle)
        self.assertEqual(contract._INNER_LEASES, [])

    def test_33_regular_outer_inner_after_rejections_and_lifecycle_teardown(self):
        for review in ("plain", "inner_remove_profile"):
            with self.subTest(review=review):
                inner = self.fixture(review, sources={"test_inner": catalog.CATALOG[review]["test_tiny"]})
                bundle = inner.kwargs()
                bundle.pop("closure_review")
                captured = []
                def probe(approved, observed):
                    captured.append(approved)
                outer = self.owned_probe(inner, bundle, probe, event="call")
                self.complete(outer)
                self.assertIsNone(callback_unit._OWNER)
                self.assertFalse(captured[0].owner.active)
                self.assertEqual(contract._INNER_LEASES, [])
        inner = self.fixture("plain", sources={"test_inner": catalog.sample()})
        bundle = inner.kwargs()
        bundle.pop("closure_review")
        def invalid(approved, observed):
            bundle["policy"]["sources"].clear()
        self.refused(self.owned_probe(inner, bundle, invalid, event="call"))
        self.assertIsNone(callback_unit._OWNER)
        self.assertEqual(contract._INNER_LEASES, [])

    def test_34_finite_module_callable_literal_inventory(self):
        roots = dict(unittest=unittest, sys=sys, threading=contract.threading)
        referenced = set()
        covered = {(module.__name__, name) for module, name, value, code in contract.MODULE_CALLABLES}
        for sources in catalog.CATALOG.values():
            for raw in sources.values():
                for node in ast.walk(ast.parse(raw)):
                    if type(node) is not ast.Attribute:
                        continue
                    chain, cursor = [], node
                    while type(cursor) is ast.Attribute:
                        chain.append(cursor.attr)
                        cursor = cursor.value
                    if type(cursor) is not ast.Name or cursor.id not in roots:
                        continue
                    value = roots[cursor.id]
                    for name in reversed(chain):
                        if type(value) is not ModuleType or name not in vars(value):
                            break
                        module, value = value, vars(value)[name]
                        if callable(value):
                            referenced.add((module.__name__, name))
        self.assertTrue(referenced)
        self.assertLessEqual(referenced, covered)
        for module, name, value, code in contract.MODULE_CALLABLES:
            self.assertIs(vars(module)[name], value)
            if code is not None:
                self.assertIs(value.__code__, code)

    def test_35_spoofed_current_without_real_outer_invocation_refused(self):
        inner = self.fixture("plain", sources={"test_inner": catalog.sample()})
        bundle = inner.kwargs()
        bundle.pop("closure_review")
        owner = contract._OuterOwner(sys._getframe(), object(), contract.threading.get_ident(), active=True)
        self.assertIsNone(callback_unit._OWNER)
        try:
            callback_unit._OWNER = owner
            with self.assertRaisesRegex(InventoryError, "invocation"):
                contract.seal(bundle)
            with self.assertRaisesRegex(InventoryError, "invocation"):
                contract.enter([])
            with self.assertRaisesRegex(InventoryError, "issue"):
                contract._begin_outer(owner)
        finally:
            callback_unit._OWNER = None
        self.assertEqual(bundle["suite"]._tests, inner.cases)
        self.assertEqual(bundle["suite"]._removed_tests, 0)
        self.assertEqual(contract._INNER_LEASES, [])
