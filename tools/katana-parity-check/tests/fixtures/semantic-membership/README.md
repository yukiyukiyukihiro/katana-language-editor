# Stage A semantic-membership baseline

`requirement-bindings.json.gz` is the immutable, source-derived diagnostic baseline
for the private `katana-parity-check` tool, not a user document or a published core
crate asset. Keep this file in version control together with this README and the
test helper. It is intentionally outside ignored `tmp/`.

## Identity And Provenance

| Field | Value |
| --- | --- |
| Original raw bytes | 106048047 |
| Raw SHA-256 | `e407010fb3ec0917631cf1e91342be1ec0c3d3bf3186936cc0c10878e72bc611` |
| Gzip bytes | 9946500 |
| Gzip SHA-256 | `71817f6d4505e18c405c121d8d14f635a85460e082a00972771c90fe8aa7513d` |
| Diagnostic schema | `requirement-binding-diagnostic-v1` |
| Fixed public KatanA revision | `4f6a6287c650a38633c7baeb544a92e739c68567` |
| Upstream source | `https://github.com/HiroyukiFuruno/katana` at the fixed revision |
| Original retained artifact | `tmp/acceptance/parity-import-fix-gates-20261021/requirement-bindings.json` in the producing KLE workspace |
| Gzip metadata | mtime 0, empty filename, no comment, XFL 2, OS 255; header `1f8b08000000000002ff` |
| Generator | Python 3.14.3 standard `gzip.GzipFile`, zlib 1.2.12, compression level 9 |

The artifact was authenticated before compression, not regenerated from current
source. Its top-level provenance is diagnostic-only, `execution_performed=false`,
`passing_claimed=false`; all source catalogs identify the fixed revision above.
The extension, KLE/KUC tree and release-profile fingerprints remain
`diagnostic:not-captured`. No environment, credentials, user input, network capture,
or runtime execution was added. Existing source evidence and unresolved records
remain byte-for-byte unchanged, including the 145 requirement rows, 612 files and
23 semantic-unclassified rows. Do not redact/reformat/replace the raw JSON and then
silently update its pin.

License: this KLE-generated diagnostic fixture and helper are covered by the
repository's MIT license (`../../../../../LICENSE`, Copyright (c) 2026 Hiroyuki
Furuno). Source-derived evidence retains upstream ownership and applicable source
license notices; this fixture does not relicense upstream or third-party code.
The producing source revision and attribution above must accompany redistributions.

## Deterministic Generation

Use the authenticated original raw artifact, not a fresh diagnostic. From the KLE
root, with the generator versions recorded above:

```python
import gzip
import hashlib
import shutil
from pathlib import Path

raw = Path("tmp/acceptance/parity-import-fix-gates-20261021/requirement-bindings.json")
destination = Path("tools/katana-parity-check/tests/fixtures/semantic-membership/requirement-bindings.json.gz")
assert raw.stat().st_size == 106048047
with raw.open("rb") as source:
    assert hashlib.file_digest(source, "sha256").hexdigest() == "e407010fb3ec0917631cf1e91342be1ec0c3d3bf3186936cc0c10878e72bc611"
with raw.open("rb") as source, destination.open("xb") as output:
    with gzip.GzipFile(filename="", mode="wb", compresslevel=9, mtime=0, fileobj=output) as compressed:
        shutil.copyfileobj(source, compressed, 1024 * 1024)
with destination.open("rb") as source:
    assert hashlib.file_digest(source, "sha256").hexdigest() == "71817f6d4505e18c405c121d8d14f635a85460e082a00972771c90fe8aa7513d"
```

`xb` intentionally refuses to overwrite the fixed fixture. Different zlib versions
may change compressed bytes; that is not authorization to change either pin.

## Self-Contained Test Supply

The Rust test helper embeds this versioned gzip using `include_bytes!` rooted at
`CARGO_MANIFEST_DIR/tests/fixtures/semantic-membership/`. No ignored artifact,
environment-variable override, download, external decompression command or
missing-fixture skip is used by Rust tests. Existing direct `flate2 = "1.1.10"`
provides the standard `GzDecoder`. The helper verifies compressed SHA, reads at
most the expected raw length plus one byte, requires exact length, rejects trailing
compressed bytes and checks raw SHA. The production retention pin is unchanged.

Fixture provisioning is independent of the original producer's temporary files.
SDK-dependent tests still require the existing authenticated fixed KatanA SDK
checkout; embedding this baseline does not remove that separate test prerequisite.
Host gzip roundtrip evidence is not a Rust compilation or test result.
