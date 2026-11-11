"""Cargo package-ID grammar regressions from actual locked metadata."""

from pathlib import Path
import unittest

from . import evidence


GIT = "git+https://github.com/lapce/floem?rev=1351ffb162faeb8be983f1301d718a0d5fb59c27"
COMMIT = "1351ffb162faeb8be983f1301d718a0d5fb59c27"


class MetadataPackageIdentityTests(unittest.TestCase):
    def test_actual_cargo_git_version_only_and_explicit_ids_are_valid(self):
        package = dict(name="floem", version="0.2.0", source=GIT + "#" + COMMIT,
                       id=GIT + "#0.2.0")
        evidence.package_id(package)
        evidence.package_id({**package, "id": GIT + "#floem@0.2.0"})

    def test_actual_cargo_path_version_only_and_explicit_ids_are_valid(self):
        directory = Path(__file__).resolve().parent
        base = "path+" + directory.as_uri()
        package = dict(name=directory.name, version="0.1.0", source=None,
                       manifest_path=str(directory / "Cargo.toml"), id=base + "#0.1.0")
        evidence.package_id(package)
        evidence.package_id({**package, "id": base + "#" + directory.name + "@0.1.0"})

    def test_elided_git_name_cannot_disagree_with_source_path(self):
        package = dict(name="floem-editor-core", version="0.2.0", source=GIT + "#" + COMMIT,
                       id=GIT + "#0.2.0")
        with self.assertRaisesRegex(ValueError, "ID/identity disagreement"):
            evidence.package_id(package)

    def test_git_revision_query_cannot_be_replaced_in_package_id(self):
        package = dict(name="floem", version="0.2.0", source=GIT + "#" + COMMIT,
                       id=GIT.replace(COMMIT, "other-revision") + "#0.2.0")
        with self.assertRaisesRegex(ValueError, "ID/identity disagreement"):
            evidence.package_id(package)
