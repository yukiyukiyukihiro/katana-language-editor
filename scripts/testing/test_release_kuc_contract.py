"""Finite parser/policy units. All versions, hashes and graph data are synthetic."""
import copy
import unittest

from release_kuc_contract import PACKAGE, PolicyError, parse_contract
from release_kuc_policy_fixture import fixture, raw, sha
from release_kuc_policy_checks import PolicyChecks


class ContractTests(PolicyChecks, unittest.TestCase):
    def test_fixture_only_positive_all_consumers_rename_build_target(self):
        self.assertEqual(self.invoke().exact_registry_version, '9.8.7')

    def test_contract_duplicate_keys_nested_and_nonfinite(self):
        values = self.invalid_json()
        for case in ('duplicate-schema', 'duplicate-nested', 'nonfinite',
                     'invalid-utf8', 'array-root', 'incomplete-object'):
            value = values[case]
            with self.subTest(case=case), self.assertRaises(PolicyError):
                parse_contract(value)

    def test_contract_strict_types_unknown_missing_fields(self):
        self.invoke()
        values = self.invalid_contract_fields()
        for case in ('schema-bool', 'schema-v1', 'release-latest', 'version-equals',
                     'features-string', 'features-bool', 'union-duplicate',
                     'checksum-uppercase', 'package-other', 'source-git', 'extra-field'):
            field, value = values[case]
            c = copy.deepcopy(self.c)
            c[field] = value
            with self.subTest(case=case), self.assertRaises(PolicyError):
                parse_contract(raw(c))
        c = copy.deepcopy(self.c)
        del c['checksum']
        with self.assertRaises(PolicyError):
            parse_contract(raw(c))

    def test_context_strict_locked_full_types_and_unknown(self):
        for field, value in [('locked', False), ('no_deps', True), ('all_features', 1),
                             ('format_version', True), ('features', ['x', 'x']),
                             ('host', None), ('extra', 'x')]:
            with self.subTest(field=field):
                self.setUp()
                self.c['metadata_context'][field] = value
                self.reject('context|metadata|must|duplicates')

    def test_context_actual_mismatch(self):
        self.context['platform'] = 'other-platform'
        self.reject('context mismatch')

    def test_release_mismatch(self):
        self.c['release'] = '1.2.4'
        self.reject('release mismatch')

    def test_all_raw_sha_boundaries_and_inventory(self):
        self.invoke()
        for boundary in ('manifest', 'lock', 'inventory'):
            with self.subTest(boundary=boundary):
                self.setUp()
                self.invoke()
                self.break_binding(boundary)
                with self.assertRaisesRegex(PolicyError, 'SHA mismatch|inventory mismatch'):
                    self.invoke(repin=False)

    def test_contract_relative_manifest_path(self):
        for path in ('/Cargo.toml', '../Cargo.toml', 'a/../Cargo.toml', './Cargo.toml', 'x.txt'):
            self.setUp()
            self.invoke()
            self.c['manifests'][path] = 'a' * 64
            with self.subTest(path=path), self.assertRaisesRegex(PolicyError, 'manifest path'):
                parse_contract(raw(self.c))

    def test_root_pin_and_all_consumer_pin_versions(self):
        for path in ('Cargo.toml', 'b/Cargo.toml'):
            self.setUp()
            self.manifests[path] = self.manifests[path].replace(b'=9.8.7', b'=9.8.6')
            self.reject('exact contract version')

    def test_root_and_member_path_git_registry_unknown(self):
        additions = self.source_additions()
        for path in ('Cargo.toml', 'b/Cargo.toml'):
            for case in ('path', 'git', 'registry', 'branch'):
                addition = additions[case]
                with self.subTest(path=path, case=case):
                    self.setUp()
                    self.manifests[path] = self.manifests[path].replace(
                        b'version = "=9.8.7",', b'version = "=9.8.7", ' + addition + b',')
                    self.reject('forbidden|registry')

    def test_inherited_source_and_package_override(self):
        for addition in (b'path = "/unit"', b'package = "katana-ui-core"', b'workspace = false'):
            self.setUp()
            self.manifests['a/Cargo.toml'] = self.manifests['a/Cargo.toml'].replace(
                b'workspace = true', b'workspace = true, ' + addition)
            self.reject('override|malformed TOML')

    def test_patch_and_replace_all_manifests_renamed_package(self):
        overrides = self.package_overrides()
        for path in ('Cargo.toml', 'a/Cargo.toml', 'b/Cargo.toml'):
            for case in ('patch-path', 'patch-git-alias', 'replace-package', 'replace-alias'):
                override = overrides[case]
                with self.subTest(path=path, case=case):
                    self.setUp()
                    self.manifests[path] += override
                    self.reject('override forbidden')

    def test_duplicate_toml_and_non_utf8(self):
        for addition in (b'\n[workspace]\n', b'\xff'):
            self.setUp()
            self.manifests['Cargo.toml'] += addition
            self.reject('malformed TOML')

    def test_lock_exact_one_source_checksum_version(self):
        self.check_lock_identities()

    def test_metadata_package_identity_and_duplicates(self):
        self.check_package_identities()

    def test_package_existence_alone_is_insufficient_for_every_consumer(self):
        for index in (1, 2):
            self.setUp()
            self.metadata['resolve']['nodes'][index]['deps'] = []
            self.reject('coverage mismatch')

    def test_edge_wrong_id_name_target_kind_and_empty_kinds(self):
        for change in ('id', 'name', 'target', 'kind', 'empty'):
            with self.subTest(change=change):
                self.break_resolved_edge(change)
                self.reject('different package ID|coverage mismatch|empty')

    def test_edge_duplicate_and_unexpected_extra(self):
        self.metadata['resolve']['nodes'][1]['deps'] *= 2
        self.reject('duplicate KUC edge')
        self.setUp()
        self.metadata['resolve']['nodes'][1]['deps'][0]['dep_kinds'].append(dict(kind='dev', target=None))
        self.reject('coverage mismatch')

    def test_metadata_direct_features_and_declarations_all_consumers(self):
        for index in (1, 2):
            for field, value in [('features', []), ('source', None), ('req', '^9.8.7'),
                                 ('path', '/unit'), ('rename', 'wrong'), ('target', 'cfg(windows)')]:
                with self.subTest(index=index, field=field):
                    self.setUp()
                    self.metadata['packages'][index]['dependencies'][0][field] = value
                    self.reject('dependency|declaration|features')
        self.setUp()
        self.metadata['packages'][2]['dependencies'] = []
        self.reject('declarations missing')

    def test_features_missing_extra_and_duplicates(self):
        self.check_invalid_feature_unions()

    def test_manifest_direct_features_missing_extra_and_boolean(self):
        self.check_invalid_manifest_features()

    def test_workspace_inventory_resolve_and_node_duplicates(self):
        self.check_workspace_boundaries()

    def test_no_direct_consumer_rejected(self):
        self.remove_kuc_edges()
        self.reject('no workspace direct')

    def test_dev_and_multiple_kind_target_edges_positive(self):
        self.add_dev_edge()
        self.assertEqual(self.invoke().package, PACKAGE)

    def test_underscore_alias_positive(self):
        self.manifests['b/Cargo.toml'] = self.manifests['b/Cargo.toml'].replace(b'renamed-kuc', b'renamed_kuc')
        self.metadata['packages'][2]['dependencies'][0]['rename'] = 'renamed_kuc'
        self.assertEqual(self.invoke().package, PACKAGE)

    def test_metadata_boolean_flags_and_invalid_kinds_targets(self):
        values = self.invalid_declarations()
        for case in ('optional-true', 'optional-int', 'default-false', 'default-int',
                     'kind-list', 'kind-normal', 'target-dict', 'target-int'):
            field, value = values[case]
            with self.subTest(case=case):
                self.setUp()
                self.metadata['packages'][1]['dependencies'][0][field] = value
                self.reject('dependency|target')
        self.check_dependency_kinds()

    def test_metadata_duplicate_json_key_and_raw_boundary_type(self):
        self.check_raw_boundary()

    def test_explicit_default_features_and_optional_positive(self):
        self.make_dependency_optional()
        self.assertEqual(self.invoke().package, PACKAGE)

    def test_replace_source_qualified_and_unrelated_fail_closed(self):
        for name in ('https://unit.invalid#katana-ui-core:9.8.7', 'unrelated:1.0.0'):
            self.setUp()
            self.manifests['b/Cargo.toml'] += (
                '\n[replace]\n"' + name + '" = { path = "/unit" }\n').encode()
            self.reject('replace override forbidden')


if __name__ == '__main__':
    unittest.main()
