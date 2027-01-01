"""承認済みの旧入力は分割後の原本から復元し、照合のみに使う。"""

import hashlib
from pathlib import Path

from .. import msrv_files as F
from .builder_sources import builder_images
from .normal_entry_fixtures import authenticated_bytes
from .relevant_git_history import resource
from .retained_controls import generation_bytes
from .reviewed_sources import verified_sources


SDK = Path("scripts/testing/git_object_sdk")
MAPS = Path("scripts/testing/runner_platform/resources/sdk-source-partitions-v1")
PINS = {
    "audit.py": "1910f6e2de6377213150b7b2144d374b86d3432014b3e84361b9ac220b072a82",
    "evidence.py": "57133540df7b217081205e8eb7c26b0dd1f9c24e66850f3b1fe7111cf505f515",
    "generation.py": "4e9f5df71796a6b5106ad8cec18909a56c3b4285c3c09c704719bf10e694e67c",
    "graph.py": "8e44b8798951d7c9ccce91ddc2fb716a05c453a109325dfd0d560ecb5931e976",
    "prefixedsupport/frame_builder_fixtures.py": "31e9de63a50b01bba8ff38a11c35c228535b4f6d43df7a085a105c7e937cd079",
    "prefixedsupport/normal_entry_fixtures.py": "f6024f2a36083cc855626bb5ee48369b499395777fba5e077cc98b57246312d5",
    "prefixedsupport/relevant_git_scope_fixtures.py": "190dfa35a4dc8885b31dff1f3cd664465a01559090247529ecb636cb59a6cf22",
    "prefixedsupport/resolver_normal_fixtures.py": "2917180957b425c362fadcd97e9b3320fdaf9fb080516f4c4db21bee2ee85479",
    "test_acceptance_adapter.py": "0aa881225ed3087c20d90e6079ce2870f713ca5d92e137006714792d7ba397a4",
    "test_audit.py": "e2d47c2f2d21a9f789a7b9093e13a874494d7cdb8a11355970b8176ddf789ae4",
    "test_collector_adapter.py": "2506cddbdebbb4bfdc4b5fc914ff3ff2b096eb168550d795e38fc205992ee0db",
    "test_collector_raw_binding.py": "4a1981271d426b82a4b1891b8f86461a285ac7a16c0d56da8ff385ef9458e75a",
    "test_dual_graph.py": "0f1977d28e9b14425cc0e27ae0f8b86aff0c7c058305b79a75a80f0fa805062e",
    "test_frame_builder.py": "27b78150a1a9a2b983eb50365cbc0db34c2b125421e87ccd2a8c07c0d482e7b6",
    "test_frame_builder_repair.py": "9da93d0b7595078d9f52b2a232a698e2648b21217b10acfbba6f0fdf7cfd5339",
    "test_git_v2.py": "3496f62ed949619c4c1e464c9d73ef4bbc6d06182eb28c1dbee81462cd90ccb8",
    "test_git_v3.py": "c71ba265b27fdf619ead6cf81109813097052dafbe2f590804632771f175dedc",
    "test_msrv_capture.py": "86f4749ba476927183bb68a0547e3eaddf096a07f927cf34bac162022ef57ed8",
    "test_msrv_capture_v2.py": "cb25d3852b27b3a1644cdcebcbb7ebb23467f5f8b9937f66511e762c071678e3",
    "test_msrv_repairs.py": "f502e4bcce6e30de0c160c70b2797801ef863fb5d3ba8b52f7e5f8979a841353",
    "test_msrv_running_records.py": "9d8962210b6c042ca43158fb5c456839fcb8ec21bb10ee54b605e2f83f5d0e98",
    "test_msrv_verifier.py": "01071322298ff47896a6efcb4a064453abf59c4ab14bcdfd404bb5f6f5a078ad",
    "test_portable_resources.py": "4da5005367cdf2a26faf3c2438fec29610975e82b91d52d1666c230744057dbc",
    "test_relevant_git_scope.py": "696afff764a27f217e01f318c5357c1d50481873b2d420b0a72b7b30ac709119",
    "test_resolver_capture_io.py": "f935ba4d942511aa076b25d48bfb70c7834a8c5438a8a0bdcb1eced4b22c1a89",
    "test_resolver_guard.py": "6231c030d2cde9c4e1b84de9458dd54b478673559fadcc3a2138a8633f93ce5b",
    "test_resolver_zexpiry.py": "0af9cd49a141c18eda7f2ae915a93087d0b57a105e2a6e27360720fb2669dcb4",
    "test_tracked_links.py": "2ad8206f2c2600df2c3d817a6362e5763554f28f12f0d963418d03356fe8b083",
    "test_v2_repairs.py": "93eb1eaefc4206ee9c97677d8d7c75a5a0177fdc8c1a3a2aaa261d97fca57755",
    "test_v3_repairs.py": "e0ba8f058db441c9d17f42a5663d45ea4f5a1e2ec0143f10471dada6779a8f3a",
}


def read_map(root, name):
    path = root / MAPS / (Path(name).name + ".json")
    raw = authenticated_bytes(F.safe(path), PINS[name])
    table = F.decode(raw)
    if set(table) != {"sources", "ranges"} or table["sources"][0][0] != name:
        raise ValueError("fixture partition does not start at its entry")
    return table


def original_link_case(raw):
    # 旧テストでは Git 操作も検査も同じ TestCase のメソッドだった。
    return (raw.replace(b"repo.case.", b"self.")
            .replace(b"repo.scope.", b"S.").replace(b"repo.guard.", b"G.")
            .replace(b"repo.", b"self.").replace(b"zlib.compress", b"old.zlib.compress"))


def reconstruct(sdk, table, expected):
    members = []
    seen = set()
    for relative, digest in table["sources"]:
        path = sdk / relative
        if path in seen or path.resolve(strict=True) != path or not path.is_relative_to(sdk):
            raise ValueError("unexpected fixture partition source")
        seen.add(path)
        raw = authenticated_bytes(path, digest)
        if table["sources"][0][0] == "test_tracked_links.py" and relative.startswith("prefixedsupport/tracked_link_"):
            raw = original_link_case(raw)
        members.append(raw.splitlines(keepends=True))

    result = bytearray()
    # 文字列は移動で変わった旧配線。範囲は原本番号、1始まりの両端、復元時の字下げ。
    for part in table["ranges"]:
        if isinstance(part, str):
            result.extend(part.encode("utf-8"))
            continue
        index, first, last, spaces = part
        if (not all(type(n) is int for n in part) or not 0 <= index < len(members)
                or not 1 <= first <= last <= len(members[index]) or spaces not in range(0, 17, 4)):
            raise ValueError("invalid fixture partition range")
        for line in members[index][first - 1:last]:
            if line.strip():
                result.extend(b" " * spaces)
            result.extend(line)
    if hashlib.sha256(result).hexdigest() != expected:
        raise ValueError("fixture partition differs from original")
    return bytes(result)


def historical_source(root, relative, expected):
    sdk = root / SDK
    path = F.safe(root / relative)
    name = path.relative_to(sdk).as_posix()
    if name in PINS:
        return reconstruct(sdk, read_map(root, name), expected)
    if name == "test_resources/v2-negative-control/generation.py":
        raw = generation_bytes(path)
        if hashlib.sha256(raw).hexdigest() != expected:
            raise ValueError("generation control differs from original")
        return raw
    if name == "prefixedsupport/resources/normal-entry-v4/original-run.sh.data":
        from .controller_images import image
        return image(path, expected)
    if name == "resolver_frame_builder.py":
        return builder_images(sdk, expected)[0]
    if name.startswith("prefixedsupport/resources/relevant-git-v1/"):
        return resource(path, expected)
    if path.parent == sdk or path.parent == sdk / "controller":
        return verified_sources(path, expected)[0]
    return authenticated_bytes(path, expected)
