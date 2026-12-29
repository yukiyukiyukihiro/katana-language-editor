"""Fixed SDK acceptance source admission and deadline revalidation."""

from . import audit as A
from . import evidence as E
from . import msrv_files as F
from .acceptance_entry import bootstrap_deadline
from .acceptance_context import ROOT


def _complete_git_sources(frame, deadline=None, *, _alias=False):
    from . import msrv_git_verify as Verify
    verifier = Verify.revalidate_alias_and_source_map if _alias else Verify.revalidate_and_source_map
    result = verifier(frame, F.load(frame / "metadata.json"), E.lock_packages(frame / "after.toml"))
    original = bootstrap_deadline(frame, require_seal=deadline is None)
    path = str(frame / "git-collector-receipt.json")
    receipt = F.receipt_json({"path": path, "sha256": result[path]})
    if (receipt["deadline_ns"] != original
            or (deadline is not None and deadline != original)):
        raise ValueError("collector deadline differs from authenticated watcher deadline")
    return result


def complete_git_sources(frame, deadline=None):
    return _complete_git_sources(frame, deadline)


def complete_alias_git_sources(frame, deadline=None):
    return _complete_git_sources(frame, deadline, _alias=True)


def input_map(frame, data):
    sources = A.required_sources(ROOT, data)
    paths = [frame / name for name in A.INPUTS]
    paths.extend(ROOT / name for name in sources)
    paths.extend(frame / "controller" / name for name in A.CONTROLLERS)
    return F.inventory(paths)
