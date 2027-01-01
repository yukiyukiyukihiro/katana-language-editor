"""既存の検査 ID と、責務分割後の実ファイルを一対一で照合する。"""

from .common import InventoryError


SDK = "scripts/testing/git_object_sdk/"
ACCEPTANCE = SDK + "test_acceptance_adapter.py"
VERIFIER = SDK + "test_msrv_verifier.py"
RESOLVER = SDK + "test_resolver_guard.py"
PARTITIONS = {
    SDK + "test_acceptance_clock.py": (ACCEPTANCE, ("ClockTests",)),
    SDK + "test_acceptance_files.py": (ACCEPTANCE, ("FileTests",)),
    SDK + "test_acceptance_git.py": (ACCEPTANCE, ("GitTests",)),
    SDK + "test_acceptance_raw.py": (ACCEPTANCE, ("RawTests",)),
    SDK + "test_msrv_verifier_build.py": (VERIFIER, ("BuildScriptTests", "ParserTests",)),
    SDK + "test_msrv_verifier_evidence.py": (VERIFIER, ("VerifierTests",)),
    SDK + "test_resolver_guard_closure.py": (RESOLVER, ("RawClosureTests",)),
    SDK + "test_resolver_guard_collection.py": (RESOLVER, ("CollectionUnitDataTests",)),
    SDK + "test_resolver_guard_commands.py": (RESOLVER, ("CommandsTests",)),
    SDK + "test_resolver_guard_compatibility.py": (RESOLVER, ("CompatibilityTests", "NormalFixtureCompatibilityTests",)),
    SDK + "test_resolver_guard_diff.py": (RESOLVER, ("DiffTests",)),
    SDK + "test_resolver_guard_measure.py": (RESOLVER, ("MeasureTests", "MeasurementBudgetTests",)),
    SDK + "test_resolver_guard_owned.py": (RESOLVER, ("OwnedHelperTests",)),
    SDK + "test_resolver_guard_publication.py": (RESOLVER, ("PublicationBudgetTests",)),
    SDK + "test_resolver_guard_schema.py": (RESOLVER, ("SchemaTests",)),
    SDK + "test_resolver_guard_shell.py": (RESOLVER, ("ShellTests",)),
    SDK + "test_resolver_guard_window.py": (RESOLVER, ("WindowTests",)),
}


def index(partitions):
    owners = {}
    for file, (original, classes) in partitions.items():
        if original in partitions or not classes:
            raise InventoryError("invalid definition partition")
        for cls in classes:
            if (original, cls) in owners:
                raise InventoryError("duplicate definition owner")
            owners[original, cls] = file
    return owners


OWNERS = index(PARTITIONS)


def source_id(file, qualname):
    owner = qualname.split(".", 1)[0]
    original = PARTITIONS[file][0] if file in PARTITIONS else file
    if OWNERS.get((original, owner), original) != file:
        raise InventoryError("unexpected definition owner: " + file)
    return original + "::" + qualname


def definition_path(source):
    original, qualname = source.split("::", 1)
    if original in PARTITIONS:
        raise InventoryError("physical file used as logical ID")
    return OWNERS.get((original, qualname.split(".", 1)[0]), original)
