"""Authenticate local Rust registry targets against a fixed Cargo.lock."""
import hashlib
import io
from pathlib import Path
import re
import tarfile
import tomllib
from urllib.parse import unquote, urlparse

from egui_definition_probe import _path_from_uri

CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"
MAX_ARCHIVE_BYTES = 64 * 1024 * 1024
MAX_SOURCE_BYTES = 2 * 1024 * 1024


class LockedRegistrySources:
    def __init__(self, cargo_lock, cargo_home=None):
        self.home = Path(cargo_home) if cargo_home is not None else Path.home() / ".cargo"
        self.source_root = (self.home / "registry" / "src").resolve()
        self.packages = {}
        self.archives = {}
        self.members = {}
        for package in tomllib.loads(cargo_lock.decode("utf-8")).get("package", ()):
            if package.get("source") != CRATES_IO:
                continue
            name, version, checksum = (package.get(key) for key in ("name", "version", "checksum"))
            if not all(isinstance(value, str) for value in (name, version, checksum)):
                raise ValueError("incomplete registry package in the fixed lock")
            if (not re.fullmatch(r"[A-Za-z0-9_-]+", name)
                    or not re.fullmatch(r"[A-Za-z0-9.+-]+", version)
                    or not re.fullmatch(r"[a-f0-9]{64}", checksum)):
                raise ValueError("invalid registry package in the fixed lock")
            key = f"{name}-{version}"
            if key in self.packages:
                raise ValueError(f"duplicate registry package in the fixed lock: {key}")
            self.packages[key] = (name, version, checksum)

    def read(self, uri):
        parsed = urlparse(uri)
        if parsed.scheme != "file" or parsed.netloc not in ("", "localhost"):
            return None
        if parsed.query or parsed.fragment or any(part in (".", "..") for part in unquote(parsed.path).split("/")):
            raise ValueError("malformed registry target URI")
        path = _path_from_uri(uri)
        try:
            relative = path.relative_to(self.source_root)
        except ValueError:
            return None
        if len(relative.parts) < 3 or path.suffix != ".rs":
            return None
        registry, package, *_ = relative.parts
        locked = self.packages.get(package)
        if locked is None:
            return None
        name, version, checksum = locked
        member = "/".join(relative.parts[1:])
        data = self._member(registry, package, checksum, member)
        with path.open("rb") as reader:
            if data != reader.read(len(data) + 1):
                raise ValueError(f"local registry target differs from the locked archive: {member}")
        source = dict(package=name, version=version, package_sha256=checksum,
                      member=member, source_sha256=hashlib.sha256(data).hexdigest())
        return source, data.decode("utf-8")

    def _member(self, registry, package, checksum, member):
        key = (registry, package)
        member_key = (*key, member)
        if member_key in self.members:
            return self.members[member_key]
        if key not in self.archives:
            archive = self.home / "registry" / "cache" / registry / f"{package}.crate"
            with archive.open("rb") as reader:
                compressed = reader.read(MAX_ARCHIVE_BYTES + 1)
            if len(compressed) > MAX_ARCHIVE_BYTES:
                raise ValueError(f"registry archive is too large: {package}")
            if hashlib.sha256(compressed).hexdigest() != checksum:
                raise ValueError(f"registry archive SHA-256 differs from Cargo.lock: {package}")
            self.archives[key] = compressed
        with tarfile.open(fileobj=io.BytesIO(self.archives[key]), mode="r:gz") as source:
            matches = [entry for entry in source.getmembers() if entry.name == member]
            if len(matches) != 1 or not matches[0].isreg() or matches[0].size > MAX_SOURCE_BYTES:
                raise ValueError(f"registry target is not one bounded regular member: {member}")
            reader = source.extractfile(matches[0])
            if reader is None:
                raise ValueError(f"registry target member is unreadable: {member}")
            with reader:
                self.members[member_key] = reader.read(MAX_SOURCE_BYTES + 1)
                return self.members[member_key]
