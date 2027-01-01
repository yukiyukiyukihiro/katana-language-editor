"""Synthetic v2 data, not an actual CI/native/doctest observation."""

from pathlib import Path

from .contract import REPO, base_ids, strict_json
from .provenance import MARKER, reconstruct
from .source import packed

CHECKOUT, TRIGGER = "a" * 40, "b" * 40
SOURCES = {"source.rs": "c" * 64}


def public_event(name="pull_request", action="synchronize"):
    env = dict(GITHUB_ACTIONS="true", GITHUB_REPOSITORY=REPO, GITHUB_SHA=CHECKOUT,
               GITHUB_RUN_ID="123", GITHUB_RUN_ATTEMPT="2", GITHUB_EVENT_NAME=name,
               GITHUB_REF="refs/heads/master")
    event = dict(repository=dict(full_name=REPO))
    if name == "pull_request":
        merged = action == "closed"
        env["GITHUB_REF"] = "refs/heads/master" if merged else "refs/pull/16/merge"
        event.update(action=action, number=16, pull_request=dict(number=16, head=dict(sha=TRIGGER, ref="release/test"),
                     base=dict(sha="d" * 40, ref="master"), merge_commit_sha=CHECKOUT, merged=merged))
    elif name == "push":
        event.update(ref=env["GITHUB_REF"], before="d" * 40, after=CHECKOUT,
                     created=False, deleted=False, forced=False)
    else:
        event["ref"] = env["GITHUB_REF"]
    return env, event


def provenance_fixture(name="pull_request", action="synchronize"):
    env, event = public_event(name, action)
    return reconstruct(env, CHECKOUT, SOURCES, packed(event))


def log_fixture(value=None, job="D2 Native Copy", step="checkout-provenance"):
    value = provenance_fixture() if value is None else value
    return (job + "\t" + step + "\t2026-10-23T00:00:00.000Z " + MARKER + packed(value).decode("ascii") + "\n").encode()


def supplemental_fixture():
    return strict_json(Path(__file__).with_name("supplements.json").read_bytes())


def base_fixture():
    return base_ids(strict_json(Path(__file__).with_name("base25.json").read_bytes()))


def docs_fixture():
    manifest = strict_json(Path(__file__).with_name("docs2.json").read_bytes())
    raw = ("".join(row["source_text"] for row in manifest["fences"]) +
           "#[derive(Clone, Default)]\npub struct WorkspaceEffectLog;\n").encode()
    return manifest, raw


def workflow_fixture():
    return ("jobs:\n  native:\n    runs-on: macos-latest\n    steps:\n"
            "      - name: Checkout KLE\n        uses: actions/checkout@fixed\n"
            "        with:\n          ref: ${{ github.sha }}\n"
            "      - name: checkout-provenance\n        id: checkout-provenance\n"
            "        run: python3 scripts/testing/d2_checkout_provenance.py\n"
            "      - name: compile\n        run: cargo test --all-features\n").encode()
