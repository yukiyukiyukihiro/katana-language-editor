"""In-job local verification never requests completed job logs or starts Cargo."""

from .contract import qualify_verification, require, strict_json
from .github import verify
from .receipt import validate
from .runtime import current_run, provenance, unchanged, validation_args
from .source import packed


def verify_mode(context):
    args, checkout, env = context["args"], context["checkout"], context["env"]
    require(args.expected_sha == checkout == env.get("GITHUB_SHA"), "expected/HEAD/GITHUB_SHA mismatch")
    current_run(env, args.run_id, args.run_attempt)
    path = args.receipt.absolute()
    require(not path.is_symlink() and path.parent.resolve(strict=True) == path.parent, "unsafe receipt path")
    raw, record = path.read_bytes(), provenance(context)
    value = validate(strict_json(raw), path.parent, checkout, context["sources"], context["base"], context["extra"],
                     **validation_args(context, record))
    require(value["mode"] == "native" and value["run_id"] == args.run_id and
            value["run_attempt"] == args.run_attempt, "wrong native receipt run")
    if args.in_job:
        qualify_verification(env, context["compile_context"]["host_os"], checkout, args.run_id, args.run_attempt)
        print("D2 local in-job evidence validated; NOT completed-log/remote/release proof")
    else:
        proof = verify(path.parent, raw, value, args.run_id, args.run_attempt, checkout)
        print(packed(dict(status="verified-github-native", **proof)).decode("ascii"))
    unchanged(context)
