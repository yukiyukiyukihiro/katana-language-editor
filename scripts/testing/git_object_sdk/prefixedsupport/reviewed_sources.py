"""現行モジュールの同一性と分割前の入力を、それぞれ独立して照合する。"""
from dataclasses import dataclass
import hashlib


@dataclass(frozen=True)
class Partition:
    primitives: str
    primitives_hash: str
    module_hash: str
    first_definition: bytes


PARTITIONS = {
    "normal_entry_fixtures.py.data": Partition(
        "normal_entry_auth.inc",
        "2c142b8e906c552873d8106ee06de781d399b7d20f82158ad954a19860e396e9",
        "a7fa8957342d0c88e557b1184be4531832f87b848b1399a17c69154e1e5d7d23",
        b"class ModuleFixture:",
    ),
    "msrv_messages.py": Partition(
        "msrv_cargo_json.py",
        "1e35fe30f0949bb7ea6cd683b9246560f1c7997c58461f5f0aa6f6a5e9481d9c",
        "a7074517aaba33da635e9e289ad1270006ac6e5e56fa6096c2f02e4e1aea90c1",
        b"def running(",
    ),
    "msrv_plan.py": Partition(
        "msrv_catalog.py",
        "bbdaf47a1c71837bb7465e235b1790cc8d0a1f78da147f8c9ce63af97394858a",
        "97abd0cec2fffe0229d86d5b717eb8546146ac1a20796dfd29d84cf5f0e9995d",
        b"def consumer_record(",
    ),
    "msrv_capture_io.py": Partition(
        "msrv_observation_files.py",
        "42188e66a1e3130cbe0e94f28f67e5d095cb42768876ab3aa3559fa3f2df6af0",
        "fabececb8df30aed424325e4edd4f07d09dbb6c34bfffa7389ce9c0a74429d84",
        b"def _capture_process(",
    ),
    "msrv_files.py": Partition(
        "msrv_capture_receipts.py",
        "bc3c450451f0ca37d9cd235aa7aa4704eb417db86c030631bb6ef69048cff32c",
        "ec0bd6b9112d100f519505602cfaef6fa6399a7cfc79a308b5354958b97cf158",
        b"def load(path):",
    ),
    "msrv_git.py": Partition(
        "msrv_git_source.py",
        "2754ade35f27c768307949aa2e47e642008425e0325c27e5588979e900b638e6",
        "0de2ac9f4fe4d42ad9d1afb25bbacec5898751ff2cccb175d36dd2bfaa1607d5",
        b"def validate_objects(",
    ),
}


# 読込順（依存順）と旧原本上の出現順は異なる。
ADAPTER = {
    "msrv_process_snapshot.py": "4b160d062468bb7343d68c51139e9acb016d3d7c1d032aeda62ba8256931ce97",
    "msrv_resource_samples.py": "5a058f12645c761a0a69106fad88ec2ccac5b388a47f625f38fa662dd806c53b",
    "msrv_resource_publication.py": "5d7c50ca870e3a766268094f007ae7d6012060116207bd4ca827a3b28392bce5",
    "msrv_adapter.py": "4993ad367a066e6052fbbe81dcf6745b3e34e880a4599550c2b14019943e07e0",
}


def adapter_sources(path, original_hash):
    from .normal_entry_fixtures import authenticated_bytes
    sources = {path.with_name(name): authenticated_bytes(path.with_name(name), expected)
               for name, expected in ADAPTER.items()}
    process, samples, publication, adapter = sources.values()
    fixed = adapter.index(b"class FixedAdapter:")
    resolver = adapter.index(b"def resolver_publish_resource(")
    original = b"\n\n".join((
        process, publication[publication.index(b"def sample_bundle("):],
        adapter[fixed:resolver - 2], samples[samples.index(b"def resolver_sample_values("):],
        adapter[resolver:],
    ))
    if hashlib.sha256(original).hexdigest() != original_hash:
        raise ValueError("adapter differs from original: " + path.name)
    return original, sources


def verified_sources(path, original_hash):
    from .normal_entry_fixtures import authenticated_bytes
    if path.parent.name == "controller" and path.name != "resolver_guard.py":
        from .controller_images import image
        raw = image(path, original_hash)
        return raw, {path: raw}
    if path.name == "audit.py":
        # 分割した負例の必須入力だけを追加した現行版と、追加前の全バイトを別々に照合する。
        raw = authenticated_bytes(path, "91d241ee0d8db72c01ad15859fe8d54e424bd141a3c72350af45683a1b341a24")
        companion = b'"v2-negative-control/generation-receipts.inc",\n                  '
        original = raw.replace(companion, b"", 1)
        if raw.count(companion) != 1 or hashlib.sha256(original).hexdigest() != original_hash:
            raise ValueError("audit inputs differ from original")
        return original, {path: raw}
    if path.name == "resolver_guard.py":
        from .resolver_sources import guard_sources
        original, _, sources = guard_sources(path, original_hash)
        return original, sources
    if path.name == "_resolver_git_scope.py":
        from .resolver_sources import scope_sources
        return scope_sources(path, original_hash)
    if path.name == "msrv_adapter.py":
        return adapter_sources(path, original_hash)
    partition = PARTITIONS.get(path.name)
    if partition is None:
        raw = authenticated_bytes(path, original_hash)
        return raw, {path: raw}
    dependency = path.with_name(partition.primitives)
    primitives = authenticated_bytes(dependency, partition.primitives_hash)
    module = authenticated_bytes(path, partition.module_hash)
    _, declaration, body = module.partition(partition.first_definition)
    if not declaration:
        raise ValueError("missing reviewed boundary: " + path.name)
    # 厳密な旧版照合は実行用の2モジュールの照合に追加して行う。旧版は実行しない。
    original = primitives + b"\n\n" + declaration + body
    if hashlib.sha256(original).hexdigest() != original_hash:
        raise ValueError("source partition differs from original: " + path.name)
    return original, {dependency: primitives, path: module}
