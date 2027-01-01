"""Sequential native cases: successful exact raw before fresh child collection."""

from .case_lease import app_bytes, app_lease
from .case_receipts import entry
from .case_replay import exact
from .contract import qualify
from .lease import frame_bytes, native_lease
from .process import run


def execute_case(context, directory, case, command, env, inventories):
    sha = context["checkout"]
    run_id, attempt = qualify(env, context["compile_context"]["host_os"], sha)
    lease = native_lease if case["case_id"] == "L" else app_lease
    read = frame_bytes if case["case_id"] == "L" else app_bytes
    with lease(env, sha, run_id, attempt) as lease_value:
        child_env, path = lease_value[:2]
        directory_identity = lease_value[2] if len(lease_value) == 3 else None
        record, raw = run(context["root"], directory, case["label"], command, child_env)
        exact(raw, record["exit_code"], case, inventories[case["scope"]])
        original = read(path, directory_identity) if directory_identity is not None else read(path)
        result = entry(case, original, sha, run_id, attempt, child_env["KLE_D2_NATIVE_SESSION_TOKEN"])
        with (directory / case["child_path"]).open("xb") as stream:
            stream.write(original)
    return record, raw, result
