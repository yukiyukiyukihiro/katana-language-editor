"""Synthetic 9.8.7 structure only, never a real Cargo resolution."""

from release_kuc_contract import PolicyError
from release_kuc_contract import validate_release_contract
from release_kuc_consumers_fixture import EXTRA, STORY, DOWNSTREAM, three_consumers, raw, sha


class ConsumerChecks:
    def setUp(self):
        self.c, self.manifests, self.lock, self.metadata, self.context = three_consumers()

    def invoke(self):
        return validate_release_contract(raw(self.c), self.manifests, self.lock,
            raw(self.metadata), release='1.2.3', metadata_context=self.context)

    def reject(self, pattern):
        with self.assertRaisesRegex(PolicyError, pattern):
            self.invoke()

    def extend_unpinned_features(self):
        self.c['resolved_feature_union'].append('arbitrary')
        self.manifests[STORY] = self.manifests[STORY].replace(
            b'features = ["storybook-artifacts"] }', b'features = ["storybook-artifacts", "arbitrary"] }')
        self.metadata['packages'][2]['dependencies'][0]['features'].append('arbitrary')
        self.metadata['resolve']['nodes'][0]['features'].append('arbitrary')

    def extend_story_outside_union(self):
        self.manifests[STORY] = self.manifests[STORY].replace(
            b'katana-ui-core = { workspace = true, features = ["storybook-artifacts"] }',
            b'katana-ui-core = { workspace = true, features = ["storybook-artifacts", "arbitrary"] }')
        self.c['manifests'][STORY] = sha(self.manifests[STORY])
        self.metadata['packages'][2]['dependencies'][0]['features'].append('arbitrary')

    def extend_downstream(self):
        self.manifests[DOWNSTREAM] = self.manifests[DOWNSTREAM].replace(
            b'workspace = true', b'workspace = true, features = ["unit-approved-extra"]')
        self.c['manifests'][DOWNSTREAM] = sha(self.manifests[DOWNSTREAM])
        self.c['resolved_feature_union'].append('unit-approved-extra')
        self.metadata['resolve']['nodes'][0]['features'].append('unit-approved-extra')
        self.metadata['packages'][3]['dependencies'][0]['features'].append('unit-approved-extra')

    def remove_feature(self, feature):
        self.c['direct_features'].remove(feature)
        self.c['resolved_feature_union'].remove(feature)
        self.manifests['Cargo.toml'] = self.manifests['Cargo.toml'].replace(
            ('"' + feature + '"').encode(), b'')
        self.c['manifests']['Cargo.toml'] = sha(self.manifests['Cargo.toml'])
        for package in self.metadata['packages'][1:]:
            package['dependencies'][0]['features'].remove(feature)
        self.metadata['resolve']['nodes'][0]['features'].remove(feature)

    def relocate_workspace(self):
        self.metadata['workspace_root'] = '/other-checkout'
        self.metadata['target_directory'] = '/other-checkout/target'
        for package in self.metadata['packages'][1:]:
            package['manifest_path'] = package['manifest_path'].replace('/unit-only', '/other-checkout')
            for dep in package['dependencies']:
                if 'path' in dep:
                    dep['path'] = dep['path'].replace('/unit-only', '/other-checkout')

    def relocate_member_ids(self):
        replacements = {pid: 'path+file:///relocated/' + pid
                        for pid in self.metadata['workspace_members']}
        self.metadata['workspace_members'] = [replacements[pid]
                                               for pid in self.metadata['workspace_members']]
        for package in self.metadata['packages'][1:]:
            package['id'] = replacements[package['id']]
        for node in self.metadata['resolve']['nodes']:
            node['id'] = replacements.get(node['id'], node['id'])
            for edge in node['deps']:
                edge['pkg'] = replacements.get(edge['pkg'], edge['pkg'])

    def change_identity(self, change):
        self.metadata['target_directory'] = '/other/target'
        if change == 'package':
            self.metadata['packages'][0]['version'] = '9.8.6'
        elif change == 'edge':
            self.metadata['resolve']['nodes'][3]['deps'][0]['pkg'] = 'adapter'
        else:
            self.context['host'] = 'unapproved-host'

    def context_changes(self):
        return dict(cargo_version='different', host='different', platform='different',
            profile='different', features=['storybook-artifacts'], all_features=True,
            no_default_features=True, locked=False, no_deps=True, format_version=2)

    def omit_downstream_feature(self):
        self.manifests[DOWNSTREAM] = self.manifests[DOWNSTREAM].replace(
            b'workspace = true', b'version = "=9.8.7", features = ["egui"]')
        self.c['manifests'][DOWNSTREAM] = sha(self.manifests[DOWNSTREAM])

    def extend_root_features(self):
        self.manifests['Cargo.toml'] = self.manifests['Cargo.toml'].replace(
            b'"text-raster"]', b'"text-raster", "storybook-artifacts"]')
        self.c['manifests']['Cargo.toml'] = sha(self.manifests['Cargo.toml'])

    def check_forward_maps(self):
        for mapping in ({}, {'default': [], EXTRA: []},
                        {'default': [], EXTRA: ['katana-ui-core/arbitrary']},
                        {'default': [], EXTRA: ['katana-ui-core?/storybook-artifacts']}):
            self.setUp()
            self.metadata['packages'][1]['features'] = mapping
            self.reject('feature map differs')

    def check_forwarder_identity(self):
        for field, value in (('source', 'git+fake'), ('path', '/outside'), ('req', '^1'),
                             ('optional', True), ('uses_default_features', False),
                             ('rename', 'wrong'), ('kind', 'dev'), ('target', 'cfg(unix)')):
            self.setUp()
            self.metadata['packages'][2]['dependencies'][1][field] = value
            self.reject('forwarder dependency')

    def check_forwarder_count(self):
        declarations = self.metadata['packages'][2]['dependencies']
        declarations.append(dict(declarations[1]))
        self.reject('forwarder dependency declaration missing/duplicate')
        self.setUp()
        self.metadata['packages'][2]['dependencies'].pop()
        self.reject('forwarder dependency declaration missing/duplicate')

    def check_resolved_edge(self):
        for field, value in (('pkg', 'downstream'), ('name', 'wrong'), ('dep_kinds', [])):
            self.setUp()
            self.metadata['resolve']['nodes'][2]['deps'][1][field] = value
            self.reject('forwarder resolved edge mismatch')
