"""Pure saved-data regressions for the two P1s and file-entity P2."""

import copy
import json
import unittest
from . import audit as A, evidence as E, generation as G, graph, test_dual_graph as dual
from .prefixedsupport import audit_cases_saved as saved, audit_cases_v2_repairs as cases
from .prefixedsupport.audit_cases_v2_repairs import BASE, MAC, WINDOWS, MAC_TEXT


class CfgTests(unittest.TestCase):

    def setUp(self):
        self.facts = G.cfg_facts(MAC_TEXT)

    def test_v2_cfg_nested_and_trailing_comma(self):
        self.assertTrue(G.active_target('cfg(all(unix, any(target_os = "macos", windows,), not(windows),))', MAC, self.facts))

    def test_v2_cfg_exact_triple_not_substring(self):
        self.assertTrue(G.active_target(MAC, MAC, self.facts))
        self.assertFalse(G.active_target(WINDOWS, MAC, self.facts))
        self.assertFalse(G.active_target(MAC + "-suffix", MAC, self.facts))

    def test_v2_cfg_known_false_and_empty_operators(self):
        self.assertFalse(G.active_target('cfg(any(windows, target_os="linux"))', MAC, self.facts))
        self.assertTrue(G.active_target("cfg(all())", MAC, self.facts))
        self.assertFalse(G.active_target("cfg(any())", MAC, self.facts))

    def test_v2_cfg_facts_not_inferred_from_triple(self):
        self.assertTrue(G.active_target("cfg(unix)", WINDOWS, self.facts))

    def test_v2_cfg_unknown_does_not_short_circuit_to_success(self):
        # 一次設計によりcustom atom拒否だけを設定/未設定の完全一致へ移行する。
        for configured in (False, True):
            facts = cases.unknown_facts(configured)
            expected = cases.unknown_expected(configured)
            for expression, value in expected.items():
                with self.subTest(configured=configured, expression=expression):
                    self.assertEqual(G.active_target(expression, MAC, facts), value)
            for expression in ('cfg(any(unix, mystery()))', 'cfg(all(windows, mystery()))'):
                with self.assertRaisesRegex(ValueError, "unknown cfg operator"):
                    G.active_target(expression, MAC, facts)

    def test_v2_cfg_malformed_and_code_not_evaluated(self):
        for expression in ('cfg(unix)junk', 'cfg(not())', 'cfg(not(unix, windows))', 'cfg(unix windows)',
                           "cfg(target_os='macos')", 'cfg(__import__("os"))', 'cfg(unix or windows)',
                           'cfg(all(unix,,windows))', 'unix', 'cfg(cfg(unix))', 'cfg(unix # hi\n)'):
            with self.subTest(expression=expression), self.assertRaises(ValueError):
                G.active_target(expression, MAC, self.facts)

    def test_v2_cfg_missing_or_duplicate_facts_rejected(self):
        for text in ("unix\n", MAC_TEXT + "unix\n", MAC_TEXT + "all(unix)\n"):
            with self.subTest(text=text), self.assertRaises(ValueError):
                G.cfg_facts(text)


class RepairAuditTests(unittest.TestCase):

    def setUp(self):
        dual.DualGraphTests.setUp(self)
    graph_change = dual.DualGraphTests.graph_change
    run_audit = dual.DualGraphTests.run_audit
    reject = dual.DualGraphTests.reject
    record_change = dual.DualGraphTests.record_change

    conditional = cases.conditional
    remove_target_edge = cases.remove_target_edge

    def test_v2_target_cfgunix_missing_normal_rejected_with_full_intact(self):
        self.remove_target_edge(*self.conditional())
        self.reject("omitted mandatory target normal/build")

    def test_v2_target_cfgunix_missing_build_rejected_with_full_intact(self):
        self.remove_target_edge(*self.conditional(kind="build"))
        self.reject("omitted mandatory target normal/build")

    def test_v2_target_exact_selected_triple_missing_build_rejected(self):
        self.remove_target_edge(*self.conditional(kind="build", expression=MAC))
        self.reject("omitted mandatory target normal/build")

    def test_v2_target_missing_dep_kind_cannot_hide_conditional_requirement(self):
        cases.remove_kind(self)
        self.reject("kind disagreement")

    def test_v2_unknown_cfg_rejected_even_if_edge_present(self):
        cases.unknown_cfg_repair(self)

    def test_v2_full_conditional_kind_coverage_not_just_target_identity(self):
        cases.remove_full_conditional(self)
        self.reject("omitted mandatory")

    feature_case = cases.feature_case

    def test_v2_declaration_feature_missing_only_in_target_not_hidden_by_full(self):
        cases.remove_target_feature(self)
        self.reject("required declaration/default/forwarded feature")

    def test_v2_declaration_feature_removed_from_both_unions_still_rejected(self):
        cases.remove_saved_feature(self)
        self.reject("required declaration/default/forwarded feature")

    def test_v2_default_feature_propagation_is_required(self):
        cases.remove_saved_feature(self, "default", "default")
        self.reject("required declaration/default/forwarded feature")

    def test_v2_default_local_feature_expansion_is_required(self):
        cases.remove_saved_feature(self, "default")
        self.reject("required local feature missing")

    def test_v2_default_without_default_definition_is_noop(self):
        cases.no_default_definition(self)
        self.assertTrue(self.run_audit()["ok"])

    def test_v2_dependency_feature_forwarding_strong_required(self):
        cases.remove_saved_feature(self, "strong")
        self.reject("required declaration/default/forwarded feature")

    def test_v2_dependency_feature_forwarding_weak_required_when_active(self):
        cases.remove_saved_feature(self, "weak")
        self.reject("required declaration/default/forwarded feature")

    def test_v2_local_feature_expansion_required(self):
        cases.remove_local_feature(self)
        self.reject("required local feature missing")

    def test_v2_default_and_declaration_positive_control(self):
        self.feature_case("default")
        self.assertTrue(self.run_audit()["ok"])

    def test_v2_sdk_build_dependency_feature_propagation_required(self):
        _, parent = self.feature_case()
        cases.build_dependency_feature(self, parent)
        self.reject("required declaration/default/forwarded feature")

    def test_v2_hardlinked_full_target_rejected_even_with_valid_hashes(self):
        path = self.frame / "metadata-full.json"
        path.unlink()
        path.hardlink_to(self.frame / "metadata.json")
        self.reject("distinct file entities")

    def test_v2_equal_bytes_distinct_entities_are_valid(self):
        full, target = self.frame / "metadata-full.json", self.frame / "metadata.json"
        self.assertEqual(E.sha(full), E.sha(target))
        self.assertFalse(full.samefile(target))
        self.assertTrue(self.run_audit()["ok"])

    def test_v2_cfg_receipt_binding_matrix(self):
        original = E.read_json(self.frame / "generation.json")
        changes = cases.cfg_receipt_changes()
        for index, (key, value) in enumerate(changes.items()):
            receipt = copy.deepcopy(original)
            receipt["cfg"][key] = value
            (self.frame / "generation.json").write_text(json.dumps(receipt))
            with self.subTest(key=key):
                result = A.run(self.frame, report=f"cfg-{index}.json", root=self.fixture.root)
                self.assertFalse(result["ok"], result)
                self.assertIn("rustc cfg receipt", " ".join(result["errors"]))

    def test_v2_cfg_output_change_rejected(self):
        with (self.frame / G.CFG_OUTPUT).open("a") as stream:
            stream.write('target_feature="injected"\n')
        self.reject("bound to locked inputs")

    def test_v2_cargo_rustflags_context_refused_even_after_hash_reseal(self):
        cases.reject_resealed_flags(self)

    def test_v2_cargo_config_context_refused(self):
        with self.assertRaisesRegex(ValueError, "cfg equivalence unproven"):
            G.require_context({"environment": {}, "cargo_config_files": {"/fixture/.cargo/config.toml": "0" * 64}})


class SavedRealDeclarationTests(unittest.TestCase):

    def setUp(self):
        saved.saved_set_up(self)

    def test_v2_real_memmap2_cfgunix_libc_missing_rejected(self):
        selected = saved.real_memmap2_missing(self)
        with self.assertRaisesRegex(ValueError, "omitted mandatory target normal/build"):
            graph.target_requirements(selected, self.nodes, MAC, self.facts)

    def test_v2_real_memmap2_inactive_windows_can_omit_unix_libc(self):
        selected = saved.real_memmap2_windows(self)
        windows_facts = cases.windows_facts()
        graph.target_requirements(selected, self.nodes, WINDOWS, windows_facts)

    def test_v2_real_same_destination_keeps_unselected_dep_kinds(self):
        saved.real_same_destination(self)

    def test_v2_real_unknown_custom_cfg_is_explicitly_unproven(self):
        saved.real_unknown_cfg(self)

    def test_v2_real_gix_hash_sha1dc_std_missing_rejected(self):
        saved.reject_real_feature_missing(self)

    def test_v2_saved_unknown_msrv_eleven_remains_pending(self):
        saved.saved_unknown_msrv(self)
        self.assertFalse((BASE / "actual-frame/metadata-full.json").exists())
