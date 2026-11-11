"""Fixed-role Cargo metadata selection and actual build evidence collection."""

import os
import re

from workspace_content_oracle_receipts import POLICIES, _policy, from_cargo_output

from .common import TOOLCHAIN, decode, write_json
from .io import capture
from .environment import BuildPolicyError, reject_config_files, require_fixed_inputs
from .platforms import require_controller_platform
from .snapshots import check_sources


def require_environment(root):
    require_controller_platform()
    require_fixed_inputs(root, os.environ)
    if os.getpriority(os.PRIO_PROCESS, 0) != 19:
        raise BuildPolicyError("producer actual nice must be 19")
    if (root / "target").is_symlink():
        raise ValueError("target must not be a symlink")
    reject_config_files(root)


def package_id(root, role, raw):
    metadata = decode(raw)
    manifest, source, target, _ = _policy(root, role)
    if type(metadata) is not dict or type(metadata.get("packages")) is not list:
        raise ValueError("invalid current Cargo metadata")
    matches = []
    for package in metadata["packages"]:
        if (type(package) is not dict or package.get("name") != POLICIES[role][1]
                or package.get("manifest_path") != str(manifest)):
            continue
        targets = [item for item in package.get("targets", []) if
                   item.get("name") == target and item.get("kind") == ["bin"]
                   and item.get("src_path") == str(source)]
        if len(targets) != 1 or type(package.get("id")) is not str or not package["id"]:
            raise ValueError("metadata fixed bin is missing or ambiguous")
        matches.append(package["id"])
    if len(matches) != 1:
        raise ValueError("metadata fixed package is missing or ambiguous")
    if metadata.get("target_directory") != str(root / "target"):
        raise ValueError("effective Cargo target directory differs")
    return matches[0]


def native_host(root, frame, lease, owner):
    output, code = capture(["rustc", "+" + TOOLCHAIN, "-vV"], root, frame,
                           "native-rustc", lease["deadline_monotonic"], owner)
    hosts = re.findall(rb"^host: ([A-Za-z0-9_-]+)$", output, re.MULTILINE)
    releases = re.findall(rb"^release: (\S+)$", output, re.MULTILINE)
    if code or len(hosts) != 1 or releases != [TOOLCHAIN.encode("ascii")]:
        raise ValueError("native host observation failed")
    return hosts[0].decode("ascii")


def build_pair(root, frame, lease, context, owner):
    ids, receipts, outputs, invocations, codes, snapshots = {}, {}, {}, {}, {}, {}
    deadline = lease["deadline_monotonic"]
    for role in POLICIES:
        require_environment(root)
        check_sources(root, frame, lease, role + "-pre-metadata", owner)
        manifest, _, _, args = _policy(root, role)
        metadata_args = ["cargo", "+" + TOOLCHAIN, "metadata", "--locked", "--offline",
                         "--format-version", "1", "--manifest-path", str(manifest)]
        raw, code = capture(metadata_args, root, frame, role + "-metadata", deadline, owner)
        if code:
            raise ValueError(f"{role} metadata exited {code}")
        ids[role] = package_id(root, role, raw)
        check_sources(root, frame, lease, role + "-pre-build", owner)
        require_environment(root)
        invocations[role] = dict(cargo_args=args, cargo_build_jobs=1,
                                 nice=os.getpriority(os.PRIO_PROCESS, 0), toolchain=TOOLCHAIN)
        outputs[role], codes[role] = capture(["cargo", "+" + TOOLCHAIN, *args], root,
                                           frame, role + "-build", deadline, owner)
        require_environment(root)
        snapshots[role] = check_sources(root, frame, lease, role + "-post-build", owner)
        receipts[role] = from_cargo_output(root, role, context, ids[role], outputs[role],
                                         codes[role], snapshots[role], invocations[role])
        write_json(frame / (role + "-receipt.provisional.json"), receipts[role])
    return receipts, ids, outputs, invocations, codes, snapshots
