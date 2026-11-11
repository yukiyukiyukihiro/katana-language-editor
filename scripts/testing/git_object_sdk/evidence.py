"""Strict saved-input readers. No Cargo, network, or actual lock access."""

import hashlib
import json
from pathlib import Path
from urllib.parse import unquote, urlsplit
import re
import tarfile
import tomllib

REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
MSRV = (1, 95, 0)


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def pairs(items):
    result = {}
    for key, value in items:
        if key in result:
            raise ValueError(f"duplicate JSON key: {key}")
        result[key] = value
    return result


def loads(raw):
    def invalid(value):
        raise ValueError(f"invalid JSON constant: {value}")
    return json.loads(raw, object_pairs_hook=pairs, parse_constant=invalid)


def read_json(path):
    return loads(Path(path).read_text(encoding="utf-8"))


def version(value):
    if not isinstance(value, str) or not re.fullmatch(r"(0|[1-9]\d*)\.(0|[1-9]\d*)(?:\.(0|[1-9]\d*))?", value):
        raise ValueError(f"malformed rust-version/version: {value!r}")
    return tuple(int(part) for part in (value.split(".") + ["0"])[:3])


def msrv(value):
    if value is None:
        return "unknown"
    if version(value) > MSRV:
        raise ValueError(f"MSRV exceeds 1.95.0: {value}")
    return "known"


def satisfies(actual, requirement):
    if requirement.startswith("="):
        return version(actual) == version(requirement[1:])
    raw = requirement.removeprefix("^")
    low = version(raw)
    if low[0]:
        high = (low[0] + 1, 0, 0)
    elif low[1]:
        high = (0, low[1] + 1, 0)
    else:
        high = (0, 0, low[2] + 1)
    return low <= version(actual) < high


def identity(package):
    return package["name"], package["version"], package.get("source")


def lock_packages(path):
    result = {}
    for package in tomllib.loads(Path(path).read_text(encoding="utf-8")).get("package", []):
        key = identity(package)
        if key in result:
            raise ValueError(f"duplicate lock identity: {key}")
        result[key] = package
    return result


def dependency(text, packages):
    fields = text.split(" ", 2)
    if len(fields) > 2 and not (fields[2].startswith("(") and fields[2].endswith(")")):
        raise ValueError(f"malformed lock dependency: {text}")
    matches = [key for key in packages if key[0] == fields[0]
               and (len(fields) < 2 or key[1] == fields[1])
               and (len(fields) < 3 or lock_source_matches(key[2], fields[2][1:-1]))]
    if len(matches) != 1:
        raise ValueError(f"ambiguous/dangling lock dependency: {text}")
    return matches[0]


def lock_source_matches(resolved, reference):
    if resolved == reference:
        return True
    # Cargo.lockのGit依存辺はcommit suffixを省略するが、URL/queryは変えない。
    if not isinstance(resolved, str) or not reference.startswith("git+") or "#" in reference:
        return False
    base, separator, commit = resolved.rpartition("#")
    return separator == "#" and base == reference and re.fullmatch(r"[0-9a-f]{40}", commit) is not None


def unique(items, field):
    result = {}
    for item in items:
        key = item[field]
        if key in result:
            raise ValueError(f"duplicate metadata {field}: {key}")
        result[key] = item
    return result


def package_id(package):
    source = package.get("source")
    name, ver = package["name"], package["version"]
    if source == REGISTRY:
        base = source
    elif source and source.startswith("git+"):
        base = source.split("#")[0]
    elif source is None:
        base = f"path+{Path(package['manifest_path']).parent.as_uri()}"
    else:
        raise ValueError(f"unsupported metadata source identity: {source}")
    expected = {f"{base}#{name}@{ver}"}
    if source != REGISTRY:
        inferred = unquote(urlsplit(base).path).rstrip("/").rsplit("/", 1)[-1]
        if inferred.removesuffix(".git") == name:
            expected.add(f"{base}#{ver}")
    if package["id"] not in expected:
        raise ValueError(f"metadata ID/identity disagreement: {package['id']}")


def sparse(path, name, ver):
    seen = set()
    selected = None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        if not line:
            continue
        item = loads(line)
        key = item["name"], item["vers"]
        if key in seen:
            raise ValueError(f"duplicate sparse name/version: {key}")
        seen.add(key)
        if key == (name, ver):
            selected = item
    if selected is None:
        raise ValueError(f"missing sparse record: {name}@{ver}")
    return selected


def registry(contract, data_dir):
    unknown = []
    backend = contract["backend"]
    record = sparse(data_dir / backend["sparse"], backend["name"], backend["version"])
    if record.get("yanked") is not False or record.get("cksum") != backend["checksum"]:
        raise ValueError("unreviewed backend sparse identity/checksum")
    if msrv(record.get("rust_version")) == "unknown":
        unknown.append("zlib-rs:sparse")
    if record.get("features") != backend["published_features"]:
        raise ValueError("backend published feature contract changed")
    if sha(data_dir / backend["sparse"]) != backend["source_snapshot_sha256"]:
        raise ValueError("backend primary index snapshot SHA mismatch")
    archive = data_dir / backend["archive"]
    if sha(archive) != backend["checksum"]:
        raise ValueError("backend archive checksum mismatch")
    with tarfile.open(archive, "r:gz") as stream:
        prefix = f"{backend['name']}-{backend['version']}/"
        manifest = tomllib.loads(stream.extractfile(prefix + "Cargo.toml").read().decode())
        original = tomllib.loads(stream.extractfile(prefix + "Cargo.toml.orig").read().decode())
    package = manifest["package"]
    if (package["name"], package["version"]) != (backend["name"], backend["version"]):
        raise ValueError("backend archive manifest identity mismatch")
    if manifest["features"] != backend["published_features"] or original["features"] != backend["published_features"]:
        raise ValueError("backend archive/source published feature disagreement")
    if (record.get("rust_version") != backend["published_msrv"]
            or package.get("rust-version") != backend["published_msrv"]):
        raise ValueError("backend published MSRV disagreement")
    msrv(package["rust-version"])
    for name, item in {**contract["sdk"], **contract["runtime"]}.items():
        record = sparse(data_dir / item["sparse"], name, item["version"])
        archive = data_dir / item["archive"]
        if record.get("yanked") is not False:
            raise ValueError(f"yanked/unknown sparse status: {name}")
        if record["cksum"] != item["checksum"] or sha(archive) != item["checksum"]:
            raise ValueError(f"archive/sparse exact checksum mismatch: {name}")
        if msrv(record.get("rust_version")) == "unknown":
            unknown.append(f"{name}@{item['version']}:sparse")
        with tarfile.open(archive, "r:gz") as stream:
            member = stream.extractfile(f"{name}-{item['version']}/Cargo.toml")
            if member is None:
                raise ValueError(f"missing published manifest: {name}")
            manifest = tomllib.loads(member.read().decode())
        package = manifest["package"]
        if (package["name"], package["version"]) != (name, item["version"]):
            raise ValueError(f"archive manifest identity mismatch: {name}")
        if msrv(package.get("rust-version")) == "unknown":
            unknown.append(f"{name}@{item['version']}:manifest")
        if (package.get("rust-version") is not None and record.get("rust_version") is not None
                and version(package["rust-version"]) != version(record["rust_version"])):
            raise ValueError(f"archive/sparse rust-version disagreement: {name}")
        required = {dep: value["version"] for dep, value in manifest.get("dependencies", {}).items()
                    if not value.get("optional", False)}
        if name == "gix-hash":
            required["sha1dc"] = manifest["dependencies"]["sha1dc"]["version"]
        if required != item["normal_requirements"]:
            raise ValueError(f"published normal dependency contract mismatch: {name}")
    return unknown
