"""Synthetic parser UNIT values only, never mocked IT or native/clipboard proof."""

from copy import deepcopy

# 隔離UNITでも同じ入力を使えるよう、既存colors.jpgの868 bytesをxxd -pで転記する。
# 元: tools/kle-storybook-host/src/image_clipboard/fixtures/colors.jpg。native実測値ではない。
JPEG = bytes.fromhex("""
ffd8ffe000104a46494600010100000100010000ffdb0043000101010101
010101010101010101010101010101010101010101010101010101010101
0101010101010101010101010101010101010101010101010101010101ff
db0043010101010101010101010101010101010101010101010101010101
010101010101010101010101010101010101010101010101010101010101
0101010101010101ffc00011080002000203011100021101031101ffc400
1f0000010501010101010100000000000000000102030405060708090a0b
ffc400b5100002010303020403050504040000017d010203000411051221
31410613516107227114328191a1082342b1c11552d1f02433627282090a
161718191a25262728292a3435363738393a434445464748494a53545556
5758595a636465666768696a737475767778797a838485868788898a9293
9495969798999aa2a3a4a5a6a7a8a9aab2b3b4b5b6b7b8b9bac2c3c4c5c6
c7c8c9cad2d3d4d5d6d7d8d9dae1e2e3e4e5e6e7e8e9eaf1f2f3f4f5f6f7
f8f9faffc4001f0100030101010101010101010000000000000102030405
060708090a0bffc400b51100020102040403040705040400010277000102
031104052131061241510761711322328108144291a1b1c109233352f015
6272d10a162434e125f11718191a262728292a35363738393a4344454647
48494a535455565758595a636465666768696a737475767778797a828384
85868788898a92939495969798999aa2a3a4a5a6a7a8a9aab2b3b4b5b6b7
b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8d9dae2e3e4e5e6e7e8e9ea
f2f3f4f5f6f7f8f9faffda000c03010002110311003f00feb03fe09c1f02
3e07f897fe09e3fb06788bc45f06be14ebfe20d7ff00630fd9735ad775dd
6be1df84355d675ad6755f81fe06bed5356d5b54bed1e7bdd4b53d4af679
ef2fefef279aeaf2ea696e2e2592691ddbe83e943f47cf00f2afa4c7d227
2bcafc10f0832dcb72df1d3c5bc065d97603c34e0cc1e070181c1f1ff106
1f0982c16130f92d3c3e170985c3d3a7430f86a14e9d1a1469c295284611
8c57e3f8ff0005fc1de3dc76378eb8ebc27f0d38d38db8d31789e2ce31e3
1e2ce04e16e23e2ae2ce2ae23ad3ce388789b89b88738cab199be7dc419e
e6f8cc66699ce739a6331598e6998e2b138ec7626be26bd5ab2fffd9
""")


def _image_case(index, name, source):
    failure = index == 2
    before = dict(text="abc", anchor=0, focus=3, revision=8, read_only=False,
                  dirty=False, undo_len=0, redo_len=0)
    after = deepcopy(before)
    if index == 0:
        after.update(text="![](images/fixed.jpg)", anchor=21, focus=21,
                     revision=9, dirty=True, undo_len=1)
    stages = _image_stages(index)
    entries = ["a.md", "images/fixed.jpg", "input.jpg"] if failure else ["a.md", "input.jpg"]
    return dict(
        case_id=name, source_path="input.jpg", clipboard_verified=True,
        focus_frame=stages[0], preparation=stages[1], frame=stages[2],
        before=before, after=after,
        effect=dict(kind=("applied", "image-conflict", "image-permission-denied")[index],
                    disposition="observed" if index == 0 else "known-failure", frame_ticket=3,
                    outcome=dict(variant=("applied", "image-conflict", "image-io")[index],
                                 path="images/fixed.jpg" if failure else None,
                                 io_kind="permission-denied" if failure else None),
                    delivered_before=2, delivered_after=3, sink_before=10, sink_after=20),
        files=_image_files(source, index, failure, entries),
        settings=dict(ingest_before=deepcopy(_image_ingest()), ingest_after=deepcopy(_image_ingest()),
                      opaque_before=[7, "keep"], opaque_after=[7, "keep"]),
        cleanup=dict(immutable_during=2 if failure else None,
                     immutable_restored=0 if failure else None, fixture_closed=True),
        failure_condition=dict(asset_mode=0o100644, parent_mode=0o40755,
                               parent_probe_before=True, parent_probe_after=True) if failure else None)


def _image_stages(index):
    return [dict(ticket=ticket, passes=1, root_identity=f"unit-image-root-{index}",
                 presentation_revision=ticket, state_revision=ticket + 10,
                 binding_epoch=4, consumed_once=True, event_cardinality=1,
                 record_hash="unit-opaque-record", accessibility_snapshot_hash="unit-opaque-AX",
                 target_node=10, focused_node=10) for ticket in (1, 2, 3)]


def _image_files(source, index, failure, entries):
    return dict(document_path="a.md", document_before=[97, 98, 99],
                document_after=[97, 98, 99], asset_path="images/fixed.jpg",
                asset_before=[111, 108, 100] if failure else None,
                asset_after=source.copy() if index == 0 else ([111, 108, 100] if failure else None),
                entries_before=entries.copy(),
                entries_after=sorted(entries + ["images/fixed.jpg"]) if index == 0 else entries.copy(),
                asset_directory_before=failure, asset_directory_after=index != 1,
                identity_before=[1, 2] if failure else None,
                identity_after=[1, 2] if index != 1 else None, temporary_count=0)


def _image_ingest():
    return dict(image_save_directory="images", image_name_format="fixed",
                create_directory_if_not_exists=True, opaque=[1],
                show_confirmation_dialog=dict(opaque=True))


def images():
    source = list(JPEG)
    cases = []
    for index, name in enumerate(("insert", "undo-conflict", "publish-failure")):
        cases.append(_image_case(index, name, source))
    return dict(schema="kle.d3.app-native-image.frames.v1", source_bytes=source, cases=cases)
