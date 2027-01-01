"""Finite forwarder counterexamples; synthetic graph only."""
from copy import deepcopy
import unittest

from release_kuc_contract import PolicyError
from release_kuc_contract import validate_release_contract
from test_release_kuc_contract_v2 import three_consumers, raw, sha, STORY


class RelevantForwarderTests(unittest.TestCase):
    def setUp(self):
        self.c, self.manifests, self.lock, self.metadata, self.context = three_consumers()

    def invoke(self):
        return validate_release_contract(raw(self.c), self.manifests, self.lock,
            raw(self.metadata), release='1.2.3', metadata_context=self.context)

    def reject(self, pattern):
        with self.assertRaisesRegex(PolicyError, pattern):
            self.invoke()

    def test_empty_extra_edge_to_forwarder_cannot_evaporate(self):
        self.metadata['resolve']['nodes'][2]['deps'].append(
            dict(name='extra', pkg='adapter', dep_kinds=[]))
        self.reject('forwarder edge kinds empty')

    def test_valid_edge_plus_known_alias_redirect_cannot_hide(self):
        edge = deepcopy(self.metadata['resolve']['nodes'][2]['deps'][1])
        edge['pkg'] = 'downstream'
        self.metadata['resolve']['nodes'][2]['deps'].append(edge)
        self.reject('forwarder resolved edge mismatch')

    def test_known_alias_redirect_with_empty_kinds_rejects(self):
        edge = deepcopy(self.metadata['resolve']['nodes'][2]['deps'][1])
        edge.update(pkg='downstream', dep_kinds=[])
        self.metadata['resolve']['nodes'][2]['deps'].append(edge)
        self.reject('forwarder edge kinds empty')

    def test_split_edges_same_alias_target_disjoint_kinds_reject(self):
        self.add_build_declaration()
        edge = self.metadata['resolve']['nodes'][2]['deps'][1]
        extra = deepcopy(edge)
        extra['dep_kinds'] = [dict(kind='build', target=None)]
        self.metadata['resolve']['nodes'][2]['deps'].append(extra)
        self.reject('duplicate forwarder edge')

    def add_build_declaration(self):
        self.manifests[STORY] += b'''\n[build-dependencies]
katana-language-editor-egui = { path = "../../crates/katana-language-editor-egui", features = ["storybook-artifacts"] }
'''
        self.c['manifests'][STORY] = sha(self.manifests[STORY])
        declaration = deepcopy(self.metadata['packages'][2]['dependencies'][1])
        declaration['kind'] = 'build'
        self.metadata['packages'][2]['dependencies'].append(declaration)

    def test_single_edge_with_distinct_approved_kinds_remains_valid(self):
        self.add_build_declaration()
        self.metadata['resolve']['nodes'][2]['deps'][1]['dep_kinds'].append(
            dict(kind='build', target=None))
        self.assertEqual(self.invoke().exact_registry_version, '9.8.7')

    def test_empty_replacement_edge_rejects(self):
        self.metadata['resolve']['nodes'][2]['deps'][1]['dep_kinds'] = []
        self.reject('forwarder edge kinds empty')

    def test_valid_declaration_plus_known_alias_redirect_rejects(self):
        dep = deepcopy(self.metadata['packages'][2]['dependencies'][1])
        dep.update(path='/unit-only/tools/katana-downstream-check',
                   name='katana-downstream-check', rename='katana-language-editor-egui')
        self.metadata['packages'][2]['dependencies'].append(dep)
        self.reject('forwarder dependency declaration set mismatch')

    def test_known_alias_redirect_to_registry_without_path_rejects(self):
        dep = deepcopy(self.metadata['packages'][2]['dependencies'][1])
        dep.pop('path')
        dep.update(source='registry+https://example.invalid/index')
        self.metadata['packages'][2]['dependencies'].append(dep)
        self.reject('forwarder dependency declaration set mismatch')

    def test_unrelated_alias_is_scoped_per_consumer(self):
        dep = deepcopy(self.metadata['packages'][2]['dependencies'][1])
        dep.update(path='/unit-only/unrelated', name='unrelated',
                   rename='katana-language-editor-egui', features=[])
        self.metadata['packages'][1]['dependencies'].append(dep)
        self.metadata['resolve']['nodes'][1]['deps'].append(dict(
            name='katana_language_editor_egui', pkg='downstream', dep_kinds=[]))
        self.assertEqual(self.invoke().exact_registry_version, '9.8.7')


if __name__ == '__main__':
    unittest.main()
