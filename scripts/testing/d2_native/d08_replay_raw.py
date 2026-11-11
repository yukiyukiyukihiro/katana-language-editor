"""Independent literal D08 expectations and synthetic raw text, never OS evidence."""

from .contract import HOST_TARGET
from .native_cases import CASES

PREFIX = "workspace_navigation_coordinator::document_selection::tests::group_dispatch::aliases::unix::"
COMMON = PREFIX + "d08_symlink_raw_identity_is_separate_even_same_canonical_file"
LINUX = (COMMON, PREFIX + "d08_non_utf8_raw_distinct_paths_not_lossy_deduplicated",
         PREFIX + "d08_lossy_group_members_all_removed_but_raw_unpin_and_open_use_distinct_paths")
DARWIN = (COMMON, PREFIX + "macos::d08_macos_eilseq_raw_registry_and_background_remain_distinct_unloaded",
          PREFIX + "macos::d08_macos_eilseq_lossy_group_removal_raw_unpin_failed_open_then_background")
EXPECTED = {"Linux": LINUX, "Darwin": DARWIN, "Windows": ()}
SYSTEMS = ("Linux", "Darwin", "Windows")


def expected(system):
    return {(HOST_TARGET, name) for name in EXPECTED[system]}


def raw(rows, *, listing=False, filtered=0):
    groups = {}
    for target, name in sorted(rows):
        groups.setdefault(target, []).append(name)
    result = []
    for target, names in groups.items():
        if target.startswith("doc:"):
            result.append("   Doc-tests " + target.removeprefix("doc:"))
        else:
            case = next((row for row in CASES if row["target"] == target), None)
            descriptor = (("unittests " if case["kind"] == "bin" else "") + case["source"]) if case else "synthetic.rs"
            result.append(f"    Running {descriptor} (target/debug/deps/{target}-0123456789abcdef)")
        if listing:
            result.extend(name + ": test" for name in names)
            result.append(f"{len(names)} tests, 0 benchmarks")
        else:
            result.extend("test " + name + " ... ok" for name in names)
            result.append(f"test result: ok. {len(names)} passed; 0 failed; 0 ignored; "
                          f"0 measured; {filtered} filtered out; finished in 0.01s")
    return ("\n".join(result) + "\n").encode()


def python_raw(ids):
    lines = [f"{name.rsplit('.', 1)[1]} ({name}) ... ok" for name in sorted(ids)]
    return ("\n".join(lines) + f"\nRan {len(ids)} tests in 0.01s\n\nOK\n").encode()


def only_target(rows, target):
    return {row for row in rows if row[0] == target}


def without_d08(rows):
    return {row for row in rows if not row[1].startswith(PREFIX)}
