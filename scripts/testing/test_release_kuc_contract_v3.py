import unittest

from release_kuc_contract import PolicyError
from release_kuc_contract import _canonical_path_requirement
from test_release_kuc_contract_v2 import DOWNSTREAM, three_consumers, raw, sha
from release_kuc_contract import validate_release_contract


class PathRequirementTests(unittest.TestCase):
    def test_canonical_forms(self):
        cases = {
            '*': '*',
            '0.1.0': '^0.1.0',
            '^0.1.0': '^0.1.0',
            '=0.1.0': '=0.1.0',
            '12.3.45': '^12.3.45',
        }
        for value in ('*', '0.1.0', '^0.1.0', '=0.1.0', '12.3.45'):
            expected = cases[value]
            with self.subTest(value=value):
                self.assertEqual(_canonical_path_requirement(value), expected)

    def test_unsupported_forms_reject(self):
        for value in ('>=0.1.0', '~0.1.0', '^0.1', '0.1', '01.1.0', '1.01.0',
                      '1.0.00', '1.0.0-alpha', None):
            with self.subTest(value=value), self.assertRaisesRegex(
                    PolicyError, 'unsupported path dependency version requirement'):
                _canonical_path_requirement(value)


class HistoricalPathMetadataContractTests(unittest.TestCase):
    def setUp(self):
        self.c, self.manifests, self.lock, self.metadata, self.context = three_consumers()

    def invoke(self):
        return validate_release_contract(raw(self.c), self.manifests, self.lock,
            raw(self.metadata), release='1.2.3', metadata_context=self.context)

    def test_cargo_canonical_req_matches_bare_manifest_triple(self):
        self.metadata['packages'][3]['dependencies'][1]['req'] = '^1.0.0'
        self.assertEqual(self.invoke().exact_registry_version, '9.8.7')

    def test_different_canonical_path_requirement_rejects(self):
        self.metadata['packages'][3]['dependencies'][1]['req'] = '^2.0.0'
        with self.assertRaisesRegex(PolicyError, 'forwarder dependency identity/flags mismatch'):
            self.invoke()

    def test_unsupported_path_requirement_rejects_explicitly(self):
        self.manifests[DOWNSTREAM] = self.manifests[DOWNSTREAM].replace(
            b'version = "1.0.0"', b'version = ">=1.0.0"')
        self.c['manifests'] = {path: sha(value) for path, value in self.manifests.items()}
        with self.assertRaisesRegex(PolicyError,
                                    'unsupported path dependency version requirement'):
            self.invoke()


class ForwarderBidirectionalSetTests(unittest.TestCase):
    def setUp(self):
        self.c, self.manifests, self.lock, self.metadata, self.context = three_consumers()

    def invoke(self):
        return validate_release_contract(raw(self.c), self.manifests, self.lock,
            raw(self.metadata), release='1.2.3', metadata_context=self.context)

    def test_extra_alias_edge_is_rejected_while_valid_edge_remains(self):
        story = self.metadata['resolve']['nodes'][2]
        story['deps'].append(dict(name='undeclared_adapter', pkg='adapter',
                                  dep_kinds=[dict(kind=None, target=None)]))
        with self.assertRaisesRegex(PolicyError, 'forwarder resolved edge mismatch'):
            self.invoke()

    def test_unrelated_consumer_edge_to_forwarder_is_rejected(self):
        self.metadata['resolve']['nodes'][1]['deps'].append(
            dict(name='unlisted_adapter', pkg='adapter',
                 dep_kinds=[dict(kind=None, target=None)]))
        with self.assertRaisesRegex(PolicyError, 'forwarder resolved edge mismatch'):
            self.invoke()

    def test_inactive_extra_forwarder_declaration_is_rejected(self):
        story_package = self.metadata['packages'][2]
        story_package['dependencies'].append(dict(
            name='katana-language-editor-egui', source=None, req='*',
            rename='inactive_adapter', kind=None, target=None, features=[],
            optional=True, uses_default_features=True, registry=None,
            path='/unit-only/crates/katana-language-editor-egui'))
        with self.assertRaisesRegex(PolicyError,
                                    'forwarder dependency declaration set mismatch'):
            self.invoke()

    def test_duplicate_kind_and_unknown_kind_or_target_reject(self):
        kinds = {
            'duplicate': dict(kind=None, target=None),
            'runtime': dict(kind='runtime', target=None),
            'empty-target': dict(kind=None, target=''),
        }
        for case in ('duplicate', 'runtime', 'empty-target'):
            dep_kind = kinds[case]
            with self.subTest(case=case):
                self.setUp()
                edge = self.metadata['resolve']['nodes'][2]['deps'][1]
                edge['dep_kinds'].append(dep_kind)
                expected = ('duplicate', 'forwarder resolved edge mismatch')
                if dep_kind['kind'] == 'runtime' or dep_kind['target'] == '':
                    expected = ('invalid dependency', 'invalid dependency')
                with self.assertRaisesRegex(PolicyError, expected[1]):
                    self.invoke()

    def test_unrelated_dependency_and_registry_edge_remain_allowed(self):
        story_package = self.metadata['packages'][2]
        story_package['dependencies'].append(dict(
            name='unrelated-registry', source='registry+https://example.invalid/index',
            req='^1.0.0', rename=None, kind=None, target=None, features=[],
            optional=False, uses_default_features=True, registry=None))
        story_node = self.metadata['resolve']['nodes'][2]
        story_node['deps'].append(dict(name='unrelated_registry', pkg='unrelated-id',
                                       dep_kinds=[dict(kind=None, target=None)]))
        self.assertEqual(self.invoke().exact_registry_version, '9.8.7')
