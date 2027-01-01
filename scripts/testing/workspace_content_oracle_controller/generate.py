"""Generate new frames only; historical controller evidence remains immutable."""

import re
import shlex
import sys
from pathlib import Path

from workspace_content_oracle_producer.common import OUTPUT, ROOT, decode, file_sha, write_json
from workspace_content_oracle_producer.platforms import require_controller_platform

from .baseline import HASHES, MEASURE_HASH, patch_exact, pinned_templates, trusted_templates
from .run_extension import extend_run
from .segments import RUN_PARTS, split_run

OLD_OUT = 'out="$root/tmp/acceptance/source-auth-clippy-types-gates-20261022"'
EXTRA = '''
while IFS= read -r -d '' path; do
  printf '%s\\0' "$path" >> "$out/source-paths.nul"
done < "$out/producer-source-paths.nul"
printf '%s\\0' "$out/producer-source-paths.nul" "$out/generation.json" >> "$out/source-paths.nul"
'''


def source_paths():
    directory = ROOT / "scripts/testing"
    paths = set(directory.glob("workspace_content_oracle_*.py"))
    for name in ("workspace_content_oracle_producer", "workspace_content_oracle_controller"):
        paths.update((directory / name).rglob("*.py"))
    paths.update((directory / "workspace_content_oracle_controller/fixtures").glob("*.txt"))
    return sorted(paths)


def render(templates, frame):
    replacement = 'out=' + shlex.quote(str(frame))
    rendered = {name: patch_exact(templates[name], OLD_OUT, replacement)
                for name in ("run.sh", "prepare.sh", "launch.sh")}
    for name in ("run.sh", "prepare.sh", "launch.sh"):
        rendered[name] = patch_exact(rendered[name],
            'root=/Users/hiroyuki_furuno/works/private/katana-language-editor',
            'root=' + shlex.quote(str(ROOT)))
    rendered["launch.sh"] = patch_exact(rendered["launch.sh"],
        'probe_bin=/Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin',
        'probe_bin=' + shlex.quote(str(Path(sys.executable).parent)))
    rendered["launch.sh"] = patch_exact(rendered["launch.sh"],
        '[[ -x "$probe_bin/python3.14" && -x "$probe_bin/python3" ]] || exit 2',
        '[[ -x ' + shlex.quote(sys.executable) + ' ]] || exit 2')
    rendered["run.sh"] = extend_run(rendered["run.sh"])
    prepare = patch_exact(rendered["prepare.sh"],
        'run.sh|launch.sh|prepare.sh|stages.sh|phase.sh)',
        'run.sh|launch.sh|prepare.sh|stages.sh|phase.sh|generation.json|producer-source-paths.nul|'
        + '|'.join(RUN_PARTS) + ')')
    verify = 'python3 -B "$root/scripts/testing/workspace_content_oracle_controller.py" verify --frame "$out"\n'
    prepare = patch_exact(prepare,
        'git ls-files --cached --others --exclude-standard -z > "$out/source-paths.nul"',
        verify + 'git ls-files --cached --others --exclude-standard -z > "$out/source-paths.nul"')
    prepare = patch_exact(prepare,
        'LC_ALL=C sort -zu "$out/source-paths.nul" > "$out/source-paths-sorted.nul"',
        EXTRA + 'LC_ALL=C sort -zu "$out/source-paths.nul" > "$out/source-paths-sorted.nul"')
    rendered["prepare.sh"] = prepare
    rendered["launch.sh"] = patch_exact(rendered["launch.sh"],
        'exec bash -x "$out/run.sh" 2> "$out/controller.xtrace"',
        verify.rstrip() + '\nexec python3 -B "$root/scripts/testing/workspace_content_oracle_controller.py" supervise --frame "$out"')
    rendered["phase.sh"] = patch_exact(templates["phase.sh"],
        'exec /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3 -I -S -B',
        'exec ' + shlex.quote(sys.executable) + ' -I -S -B')
    rendered["stages.sh"] = '''#!/usr/bin/env bash
set -euo pipefail
root=''' + shlex.quote(str(ROOT)) + '''
out=${KLE_GATE_OUTPUT:?Output directory required}
export CARGO_BUILD_JOBS=1 CARGO_NET_OFFLINE=true RUST_TEST_THREADS=1 RUSTUP_AUTO_INSTALL=0
export RAYON_NUM_THREADS=1 CARGO_TARGET_DIR="$root/target" RUSTUP_TOOLCHAIN=1.99.1
exec python3 -B "$root/scripts/testing/workspace_content_oracle_producer.py" --frame "$out" --controller-fd 7
'''
    rendered.update(split_run(rendered["run.sh"], frame))
    return rendered


def generate(frame):
    require_controller_platform()
    frame = Path(frame)
    if (frame.parent != OUTPUT or not re.fullmatch(r"frame-[A-Za-z0-9_-]+", frame.name)
            or OUTPUT.resolve(strict=True) != OUTPUT):
        raise ValueError("generation requires a new canonical OUTPUT/frame-* directory")
    templates = trusted_templates()
    rendered = render(templates, frame)
    frame.mkdir(mode=0o700)
    for name, source in rendered.items():
        with (frame / name).open("x", encoding="utf-8") as stream:
            stream.write(source)
    with (frame / "producer-source-paths.nul").open("xb") as stream:
        for path in sorted(source_paths() + [frame / name for name in rendered]):
            stream.write(bytes(path) + b"\0")
    write_json(frame / "generation.json", dict(
        legacy_sha256=HASHES, measure_sha256=MEASURE_HASH,
        generated_sha256={name: file_sha(frame / name) for name in rendered},
        producer_sources_sha256={str(path): file_sha(path) for path in source_paths()},
        release_evidence=False))
    return frame


def verify_generation(frame):
    frame = Path(frame)
    manifest = decode((frame / "generation.json").read_bytes())
    if (manifest.get("legacy_sha256") != HASHES
            or manifest.get("measure_sha256") != MEASURE_HASH):
        raise ValueError("generation baseline metadata differs")
    expected_sources = {str(path): file_sha(path) for path in source_paths()}
    if manifest.get("producer_sources_sha256") != expected_sources:
        raise ValueError("generation source contents or source set changed")
    rendered = render(pinned_templates(), frame)
    expected_list = b"".join(bytes(path) + b"\0" for path in sorted(
        source_paths() + [frame / name for name in rendered]))
    if (frame / "producer-source-paths.nul").read_bytes() != expected_list:
        raise ValueError("generation source path list changed")
    actual = {name: file_sha(frame / name) for name in rendered}
    if (manifest.get("generated_sha256") != actual
            or any((frame / name).is_symlink()
                   or (frame / name).read_text("utf-8") != text
                   for name, text in rendered.items())):
        raise ValueError("generated controller differs from pinned extension")
