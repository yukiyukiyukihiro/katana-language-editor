import hashlib
import io
from pathlib import Path
import tarfile
import tempfile
import unittest

from cursor_transitive_probe import _tuple_constructor, follow_cursor_transitive_hierarchy
from locked_registry_source_probe import CRATES_IO, LockedRegistrySources

SOURCE = b"fn first() { second(); }\nfn second() { first(); }\n"
MEMBER = "probe-1.0.0/src/lib.rs"


def _fixture(root):
    local = root / "registry" / "src" / "index" / MEMBER
    local.parent.mkdir(parents=True)
    local.write_bytes(SOURCE)
    archive = root / "registry" / "cache" / "index" / "probe-1.0.0.crate"
    archive.parent.mkdir(parents=True)
    with tarfile.open(archive, "w:gz") as target:
        entry = tarfile.TarInfo(MEMBER)
        entry.size = len(SOURCE)
        target.addfile(entry, io.BytesIO(SOURCE))
    checksum = hashlib.sha256(archive.read_bytes()).hexdigest()
    lock = f'''[[package]]
name = "probe"
version = "1.0.0"
source = "{CRATES_IO}"
checksum = "{checksum}"
'''.encode()
    return local, lock


def _span(line, start, end):
    return dict(start=dict(line=line, character=start), end=dict(line=line, character=end))


def _item(local, name, line, end, kind=12):
    return dict(uri=local.as_uri(), name=name, kind=kind, range=_span(line, 0, end),
                selectionRange=_span(line, 3, 3 + len(name)))


class Client:
    def __init__(self, result):
        self.result = result
        self.calls = []

    def request(self, method, params):
        self.calls.append((method, params["item"]["name"]))
        return self.result


class CursorTransitiveTests(unittest.TestCase):
    def test_checks_package_checksum_and_local_source_bytes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path, lock = _fixture(root)
            registry = LockedRegistrySources(lock, root)
            source, text = registry.read(path.as_uri())
            self.assertEqual((source["member"], text), (MEMBER, SOURCE.decode()))
            wrong_lock = lock.replace(source["package_sha256"].encode(), b"0" * 64)
            with self.assertRaisesRegex(ValueError, "SHA-256"):
                LockedRegistrySources(wrong_lock, root).read(path.as_uri())
            path.write_bytes(b"different")
            with self.assertRaisesRegex(ValueError, "local registry target differs"):
                registry.read(path.as_uri())

    def test_recursive_cycle_retains_external_boundary_without_revisiting_root(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path, lock = _fixture(root)
            first = _item(path, "first", 0, 24)
            second = _item(path, "second", 1, 24)
            external = _item(root / "sysroot.rs", "outside", 0, 18)
            direct = dict(roots=[dict(root=first, outgoing=dict(
                outcome="calls", calls=[dict(to=second)]))])
            client = Client([dict(to=first, fromRanges=[_span(1, 14, 19)]),
                             dict(to=external, fromRanges=[_span(1, 14, 19)])])
            result = follow_cursor_transitive_hierarchy(client, direct, lock, root)
            self.assertEqual(client.calls, [("callHierarchy/outgoingCalls", "second")])
            self.assertEqual((result["visited"], len(result["nodes"]), result["call_count"]), (3, 2, 3))
            self.assertEqual([entry["reason"] for entry in result["boundaries"]],
                             ["outside_locked_registry_sources"])
            self.assertFalse(result["semantic_complete"])

    def test_conflicting_owners_remain_visible_without_losing_the_graph(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path, lock = _fixture(root)
            first = _item(path, "first", 0, 24)
            alternate = dict(first, range=_span(0, 3, 24))
            second = _item(path, "second", 1, 24)
            direct = dict(roots=[dict(root=first, outgoing=dict(
                outcome="calls", calls=[dict(to=second)]))])
            client = Client([dict(to=alternate, fromRanges=[_span(1, 14, 19)])])
            result = follow_cursor_transitive_hierarchy(client, direct, lock, root)
            self.assertEqual(result["visited"], 2)
            self.assertEqual(len(result["nodes"]), 2)
            conflict, = result["boundaries"]
            self.assertEqual(conflict["reason"], "conflicting_call_hierarchy_item")
            self.assertEqual(conflict["item"], first)
            self.assertEqual(conflict["alternatives"], [alternate])

    def test_recognizes_only_the_reviewed_tuple_struct_declaration(self):
        item = dict(name="CharIndex", kind=23)
        source = dict(member="epaint-0.36.1/src/text/index.rs")
        self.assertTrue(_tuple_constructor(item, source, "#[derive(Clone)]\npub struct CharIndex(pub usize)"))
        self.assertFalse(_tuple_constructor(item, source, "pub struct CharIndex { value: usize }"))
        self.assertFalse(_tuple_constructor(item, source, "pub struct CharIndex(pub u8)"))
        wrong_source = dict(member="epaint-0.36.1/src/lib.rs")
        self.assertFalse(_tuple_constructor(item, wrong_source, "pub struct CharIndex(pub usize)"))
        id_item = dict(name="Id", kind=23)
        id_source = dict(member="egui-0.36.1/src/id.rs")
        self.assertTrue(_tuple_constructor(id_item, id_source, "pub struct Id(NonZeroU64);"))
        self.assertFalse(_tuple_constructor(id_item, id_source, "pub struct Id(NonZero<u64>);"))

    def test_range_identifier_mismatch_does_not_admit_a_node(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path, lock = _fixture(root)
            item = _item(path, "wrong", 0, 24)
            client = Client(None)
            result = follow_cursor_transitive_hierarchy(client, dict(
                roots=[dict(root=item, outgoing=dict(outcome="empty", calls=[]))]), lock, root)
            self.assertEqual(result["nodes"], [])
            self.assertEqual(result["boundaries"][0]["reason"], "unverified_callable_name_or_kind")
            self.assertEqual(client.calls, [])
