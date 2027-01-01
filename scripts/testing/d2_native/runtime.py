"""Current physical source, compile OS, and local/remote qualification context."""

import os
from pathlib import Path
import platform

from .compile_context import capture
from .contract import REPO, base_ids, decimal, require, strict_json
from .docs import load as docs_required
from .provenance import current
from .source import head, inputs, snapshot
from .supplement_policy import select


def prepare(root, args):
    checkout = head(root)
    base, extra, sources = inputs(root)
    env = dict(os.environ)
    compile_context = capture(root, env, platform.system())
    select(extra, base_ids(base), compile_context["host_os"])
    path = root / "scripts/testing/d2_native/docs2.json"
    return dict(root=root, args=args, checkout=checkout, base=base, extra=extra, sources=sources,
                env=env, compile_context=compile_context, docs_required=docs_required(root),
                docs_manifest=strict_json(path.read_bytes()))


def current_run(env, run_id, attempt):
    require(env.get("GITHUB_ACTIONS") == "true" and env.get("GITHUB_REPOSITORY") == REPO,
            "formal verification requires current GitHub context")
    require(decimal(env.get("GITHUB_RUN_ID")) == run_id and
            decimal(env.get("GITHUB_RUN_ATTEMPT")) == attempt, "not current workflow run/attempt")


def provenance(context):
    return current(context["root"], context["env"], context["checkout"], context["sources"])


def unchanged(context):
    root = context["root"]
    require(head(root) == context["checkout"] and snapshot(root) == context["sources"], "source drift")
    require(capture(root, context["env"], platform.system()) == context["compile_context"], "compile override drift")


def validation_args(context, record=None):
    return dict(context=context["compile_context"], docs_required=context["docs_required"],
                docs_manifest=context["docs_manifest"], provenance=record)
