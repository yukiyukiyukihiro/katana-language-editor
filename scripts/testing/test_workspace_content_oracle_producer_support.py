"""Owned on-disk unit fixtures; never stand in for Rust execution evidence."""

import os
import time
import uuid
from pathlib import Path

from workspace_content_oracle_controller.baseline import HASHES, MEASURE_HASH, pinned_templates
from workspace_content_oracle_controller.generate import render, source_paths
from workspace_content_oracle_producer.common import OUTPUT, ROOT, TOOLCHAIN, file_sha, write_json
from test_workspace_content_oracle_producer_lifecycle import close_fixture, reserve_fixture


def frame_fixture(case, *, deadline_seconds=10):
    if (type(deadline_seconds) not in (int, float)
            or deadline_seconds != 10 and not 20 <= deadline_seconds <= 30):
        raise ValueError("unit original deadline must be default 10 or bounded LOCAL 20-30 seconds")
    deadline = time.monotonic() + deadline_seconds
    OUTPUT.mkdir(parents=True, exist_ok=True)
    reserve_fixture()
    frame = OUTPUT / ("frame-unit-" + uuid.uuid4().hex)
    frame.mkdir()
    case.addCleanup(close_fixture, case, frame)
    (frame / "deadline.stdout").write_text(str(deadline) + "\n", encoding="ascii")
    rendered = render(pinned_templates(), frame)
    for name, source in rendered.items():
        (frame / name).write_text(source, encoding="utf-8", newline="\n")
    (frame / "producer-source-paths.nul").write_bytes(b"".join(
        bytes(path) + b"\0" for path in sorted(source_paths() + [frame / name for name in rendered])))
    write_json(frame / "generation.json", dict(legacy_sha256=HASHES, measure_sha256=MEASURE_HASH,
        generated_sha256={name: file_sha(frame / name) for name in rendered},
        producer_sources_sha256={str(path): file_sha(path) for path in source_paths()},
        release_evidence=False, unit_fixture_only=True))
    (frame / "prepare.complete").write_text("unit fixture only\n", encoding="ascii")
    (frame / "started-at.txt").write_text("unit fixture only\n", encoding="ascii")
    (frame / "git-state-before.nul").write_bytes(b"unit-source-snapshot-not-Git-evidence\0")
    (frame / "Cargo.lock.before").write_bytes((ROOT / "Cargo.lock").read_bytes())
    sources = [Path(os.fsdecode(path)) for path in (
        frame / "producer-source-paths.nul").read_bytes().split(b"\0") if path]
    sources += [ROOT / "Cargo.lock", ROOT / "tools/katana-authoring-oracle/Cargo.lock"]
    (frame / "source.sha256").write_text("".join(
        file_sha(path) + "  " + str(path) + "\n" for path in sources), encoding="utf-8")
    (frame / "freeze-list-before.sha256").write_text(
        file_sha(frame / "source.sha256") + "  " + str(frame / "source.sha256") + "\n")
    context = dict(root=str(ROOT), frame=str(frame), controller_pid=os.getpid(),
                   stage_pgid=os.getpid(), run_nonce=uuid.uuid4().hex * 2,
                   deadline_monotonic=deadline, toolchain=TOOLCHAIN,
                   source_snapshot_sha256=file_sha(frame / "git-state-before.nul"),
                   source_freeze_sha256=file_sha(frame / "source.sha256"),
                   root_lock_sha256=file_sha(ROOT / "Cargo.lock"),
                   oracle_lock_sha256=file_sha(ROOT / "tools/katana-authoring-oracle/Cargo.lock"))
    return frame, context
