"""Authenticate cursor call-hierarchy boundaries against a pinned Rust source archive."""

from collections import defaultdict
import hashlib
import io
import tarfile
from urllib.parse import urlparse

from cursor_call_hierarchy_probe import _contains, _excerpt
from egui_definition_probe import _path_from_uri

VERSION = "1.97.1"
ARCHIVE_SHA256 = "e9a1e616d04c6845895c827a178b9227f7c7199f3f4a80af81ab3aff7b80156b"
ARCHIVE_PREFIX = f"rust-src-{VERSION}/rust-src/lib/rustlib/src/rust"
MAX_ARCHIVE_BYTES = 64 * 1024 * 1024
MAX_SOURCE_BYTES = 2 * 1024 * 1024


def authenticate_stdlib_boundaries(boundaries, sysroot, archive):
    source_root = (sysroot / "lib/rustlib/src/rust").resolve(strict=True)
    targets = defaultdict(list)
    for boundary in boundaries:
        if boundary["reason"] != "outside_locked_registry_sources":
            continue
        path = _library_path(boundary["item"]["uri"], source_root)
        if path is not None:
            targets[path.relative_to(source_root).as_posix()].append((path, boundary))

    with archive.open("rb") as reader:
        compressed = reader.read(MAX_ARCHIVE_BYTES + 1)
    if len(compressed) > MAX_ARCHIVE_BYTES or hashlib.sha256(compressed).hexdigest() != ARCHIVE_SHA256:
        raise ValueError(f"rust-src archive differs from pinned Rust {VERSION} SHA-256")
    verified = []
    with tarfile.open(fileobj=io.BytesIO(compressed), mode="r:xz") as source:
        members = _archive_members(source, targets)
        for member, entry in sorted(members.items(), key=lambda pair: pair[1].offset_data):
            data = _read_member(source, entry, member)
            for path, boundary in targets[member]:
                field, proof = _verify_target(path, boundary["item"], member, data)
                verified.append((boundary, field, proof))
    for boundary, field, proof in verified:
        boundary[field] = proof


def _library_path(uri, source_root):
    parsed = urlparse(uri)
    if parsed.scheme != "file" or parsed.netloc not in ("", "localhost") or parsed.query or parsed.fragment:
        return None
    path = _path_from_uri(uri)
    if not path.is_relative_to(source_root / "library") or path.suffix != ".rs":
        return None
    return path


def _archive_members(source, targets):
    wanted = {f"{ARCHIVE_PREFIX}/{member}": member for member in targets}
    found = {}
    for entry in source.getmembers():
        member = wanted.get(entry.name)
        if member is None:
            continue
        if member in found or not entry.isreg() or entry.size > MAX_SOURCE_BYTES:
            raise ValueError(f"rust-src target is not one bounded regular member: {member}")
        found[member] = entry
    if missing := sorted(targets.keys() - found.keys()):
        raise ValueError(f"rust-src targets missing from archive: {', '.join(missing)}")
    return found


def _read_member(source, entry, member):
    reader = source.extractfile(entry)
    if reader is None:
        raise ValueError(f"rust-src target member is unreadable: {member}")
    with reader:
        return reader.read(MAX_SOURCE_BYTES + 1)


def _verify_target(path, item, member, data):
    with path.open("rb") as reader:
        if data != reader.read(len(data) + 1):
            raise ValueError(f"local standard-library target differs from pinned rust-src: {member}")
    text = data.decode("utf-8")
    _contains(item["range"], item["selectionRange"], "standard-library target", nonempty=True)
    identifier = _excerpt(text, item["selectionRange"], "standard-library target identifier")
    excerpt = _excerpt(text, item["range"], "standard-library target span")
    proof = dict(toolchain_version=VERSION, archive_sha256=ARCHIVE_SHA256, member=member,
                 source_sha256=hashlib.sha256(data).hexdigest(),
                 span_sha256=hashlib.sha256(excerpt.encode()).hexdigest())
    if identifier == item["name"]:
        return "authenticated_definition", proof
    if member == "library/core/src/num/mod.rs" and identifier == excerpt == "uint_impl!":
        return "authenticated_macro_invocation", dict(proof, spelling=identifier)
    raise ValueError(f"standard-library definition identifier differs: {member}")
