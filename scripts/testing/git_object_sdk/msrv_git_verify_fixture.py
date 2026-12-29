"""Fixture-scope boundaries for the pure verifier."""

from pathlib import Path

from . import msrv_files as F


def revalidate_fixture(frame, metadata, lock, *, fixture_scope, binary, expected_hash):
    scope = F.safe(fixture_scope, directory=True)
    if not F.safe(frame, directory=True).is_relative_to(scope):
        raise ValueError("fixture frame outside own scope")
    for package in metadata["packages"]:
        if not F.safe(Path(package["manifest_path"])).is_relative_to(scope):
            raise ValueError("fixture source outside own scope")
    from . import msrv_git_verify as V
    return V._revalidate(frame, metadata, lock, binary, expected_hash)


def revalidate_alias_fixture(frame, metadata, lock, *, fixture_scope, binary, expected_hash):
    scope = F.safe(fixture_scope, directory=True)
    if not F.safe(frame, directory=True).is_relative_to(scope):
        raise ValueError("fixture frame outside own scope")
    for package in metadata["packages"]:
        if not F.safe(Path(package["manifest_path"])).is_relative_to(scope):
            raise ValueError("fixture source outside own scope")
    from . import msrv_git_verify as V
    return V._revalidate(frame, metadata, lock, binary, expected_hash, _alias=True)
