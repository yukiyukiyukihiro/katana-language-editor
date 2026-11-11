"""Fixed offline cat-file collection; a receipt is not an authentication verdict."""

import hashlib
import os
from pathlib import Path
import re
import selectors
import subprocess
import time

from . import msrv_files as F, msrv_git as G

GIT = Path("/Library/Developer/CommandLineTools/usr/bin/git")
GIT_SHA256 = "5c5d6527325adcf024e229a9eb540cc0bdd21e1e23ce8f125cf3d8b3704e2659"
OBJECT_CAP = 4 * 1024 * 1024
STDERR_CAP = 64 * 1024
TOTAL_CAP = 64 * 1024 * 1024
OBJECT_COUNT = 4096
ENV = {"PATH": "/usr/bin:/bin", "LANG": "C", "LC_ALL": "C",
       "HOME": "/dev/null", "XDG_CONFIG_HOME": "/dev/null", "GIT_OPTIONAL_LOCKS": "0",
       "GIT_NO_LAZY_FETCH": "1", "GIT_NO_REPLACE_OBJECTS": "1", "GIT_CONFIG_NOSYSTEM": "1",
       "GIT_CONFIG_SYSTEM": "/dev/null", "GIT_CONFIG_GLOBAL": "/dev/null",
       "GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "protocol.allow", "GIT_CONFIG_VALUE_0": "never",
       "GIT_PAGER": "", "PAGER": "", "GIT_TERMINAL_PROMPT": "0"}
VIEW_CONFIG = b"[core]\nrepositoryformatversion = 0\nbare = true\n"


class Pending(ValueError):
    def __init__(self, kind, detail):
        self.kind = kind
        super().__init__(detail)


def identity(binary):
    info = F.safe(binary).stat()
    return {"device": info.st_dev, "inode": info.st_ino, "size": info.st_size,
            "mtime_ns": info.st_mtime_ns, "ctime_ns": info.st_ctime_ns, "mode": info.st_mode}


def capture(binary, gitdir, kind, oid, directory, deadline_ns, *, object_directory=None):
    if kind not in ("commit", "tree") or not re.fullmatch(r"[0-9a-f]{40}", oid):
        raise ValueError("fixed cat-file input required")
    if time.monotonic_ns() >= deadline_ns:
        raise Pending("deadline", "original collection deadline expired before spawn")
    if object_directory is None:
        raise ValueError("explicit object directory required")
    gitdir = F.safe(gitdir, directory=True)
    object_directory = F.safe(object_directory, directory=True)
    environment = {**ENV, "GIT_OBJECT_DIRECTORY": str(object_directory)}
    directory.mkdir()
    argv = [str(binary), "--git-dir=" + str(gitdir), "cat-file", kind, oid]
    started = time.monotonic_ns()
    wall_started = time.time_ns()
    process = None
    failure = None
    code = None
    descriptors = {}
    counts = {"stdout": 0, "stderr": 0}
    flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW
    with os.fdopen(os.open(directory / "stdout", flags, 0o600), "wb") as stdout, \
            os.fdopen(os.open(directory / "stderr", flags, 0o600), "wb") as stderr, \
            selectors.DefaultSelector() as selector:
        try:
            remaining = (deadline_ns - time.monotonic_ns()) / 1e9
            if remaining <= 0:
                raise Pending("deadline", "original deadline expired")
            process = subprocess.Popen(argv, cwd=gitdir, env=environment, stdin=subprocess.DEVNULL,
                                       stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                       shell=False, close_fds=True)
            for pipe, name, stream, cap in ((process.stdout, "stdout", stdout, OBJECT_CAP),
                                            (process.stderr, "stderr", stderr, STDERR_CAP)):
                os.set_blocking(pipe.fileno(), False)
                selector.register(pipe, selectors.EVENT_READ, (name, stream, cap))
            while selector.get_map():
                remaining = (deadline_ns - time.monotonic_ns()) / 1e9
                if remaining <= 0:
                    raise Pending("deadline", "original deadline expired during capture")
                for key, events in selector.select(remaining):
                    name, stream, cap = key.data
                    raw = os.read(key.fd, min(65536, cap - counts[name] + 1))
                    if not raw:
                        selector.unregister(key.fileobj)
                        key.fileobj.close()
                        continue
                    available = cap - counts[name]
                    stream.write(raw[:available])
                    counts[name] += min(len(raw), available)
                    if len(raw) > available:
                        raise Pending("byte_cap", "bounded raw capture exceeded")
            remaining = (deadline_ns - time.monotonic_ns()) / 1e9
            if remaining <= 0:
                raise Pending("deadline", "original deadline expired before reap")
            code = process.wait(timeout=remaining)
        except (OSError, subprocess.SubprocessError, Pending) as error:
            failure = {"type": type(error).__name__, "message": str(error),
                       "kind": getattr(error, "kind", "probe_failure")}
        finally:
            if process is not None:
                if process.poll() is None:
                    process.kill()
                code = process.wait()
                for pipe in (process.stdout, process.stderr):
                    if pipe is not None and not pipe.closed:
                        pipe.close()
            for stream in (stdout, stderr):
                stream.flush()
                os.fsync(stream.fileno())
    finished = time.monotonic_ns()
    for name in counts:
        descriptors[name] = F.descriptor(directory / name)
    row = {"argv": argv, "cwd": str(gitdir), "object_directory": str(object_directory),
           "input_oid": oid, "kind": kind, "deadline_ns": deadline_ns,
           "started_ns": started, "finished_ns": finished, "wall_started_ns": wall_started,
           "wall_finished_ns": time.time_ns(), "exit_code": code, "exception": failure,
           "completed": failure is None and code == 0 and finished <= deadline_ns,
           **descriptors}
    F.dump(directory / "command.json", row)
    if not row["completed"]:
        raise Pending(failure["kind"] if failure else "object_unavailable",
                      "cat-file incomplete; raw command receipt retained")
    return F.receipt(descriptors["stdout"])


def _collect(frame, metadata, lock, deadline_ns, binary, expected_hash, *, _alias=False):
    from . import evidence as E
    frame = F.safe(frame, directory=True)
    try:
        binary = F.safe(binary)
        actual_hash = F.sha(binary)
        binary_identity = identity(binary)
    except (OSError, ValueError) as error:
        raise Pending("binary_unavailable", str(error)) from error
    if actual_hash != expected_hash:
        raise Pending("binary_pin", "Git executable SHA256 mismatch")
    if type(deadline_ns) is not int or deadline_ns <= time.monotonic_ns():
        raise Pending("deadline", "original collection deadline expired")
    area = frame / "git-object-proof"
    area.mkdir()
    (area / "objects").mkdir()
    (area / "commands").mkdir()
    (area / "views").mkdir()
    packages = {}
    admins = {}
    views = {}
    total = count = 0
    pending = None
    try:
        for package in metadata["packages"]:
            source = package.get("source")
            if not isinstance(source, str) or not source.startswith("git+"):
                continue
            E.package_id(package)
            if (not re.fullmatch(r"git\+[^#]+#[0-9a-f]{40}", source)
                    or E.identity(package) not in lock or package["id"] in packages):
                raise ValueError("Git metadata/lock identity mismatch")
            revision = source.rsplit("#", 1)[1]
            root = F.safe(Path(package["manifest_path"])).parent
            # Cargo checkout 構造に一意に束縛し、任意 caller root は受け取らない。
            candidates = [p for p in (root, *root.parents)
                          if p.parent.parent.name == "checkouts"
                          and p.parent.parent.parent.name == "git"
                          and re.fullmatch(r"[0-9a-f]{7,40}", p.name)
                          and revision.startswith(p.name)]
            if len(candidates) != 1:
                raise Pending("checkout_binding", "metadata checkout root binding pending")
            checkout = candidates[0]
            gitdir = F.safe(checkout / ".git", directory=True)
            objects_dir = F.safe(gitdir / "objects", directory=True)
            for forbidden in (gitdir / "commondir", objects_dir / "info/alternates",
                              objects_dir / "info/http-alternates", gitdir / "shallow"):
                if forbidden.exists() or forbidden.is_symlink():
                    raise Pending("external_object_store", "external/partial object store not admitted")
            pack = objects_dir / "pack"
            if pack.exists():
                F.safe(pack, directory=True)
                if any(p.name.endswith(".promisor") for p in pack.iterdir()):
                    raise Pending("external_object_store", "promisor object store not admitted")
            # 元config/include/refs/graftsをGitに渡さず、現frameの固定bytesだけを読む。
            view = area / "views" / str(len(views) + 1)
            view.mkdir()
            (view / "objects").mkdir()
            (view / "refs").mkdir()
            views[package["id"]] = {"path": str(view), "object_directory": str(objects_dir),
                "files": {"HEAD": F.write(view / "HEAD", revision.encode() + b"\n"),
                          "config": F.write(view / "config", VIEW_CONFIG)}}
            objects = {}
            record = {"revision": revision, "package_path": str(root.relative_to(checkout)), "objects": objects}
            G.checkout_root(record, root)

            def read(oid, kind):
                nonlocal count, total
                if oid not in objects:
                    count += 1
                    if count > OBJECT_COUNT:
                        raise Pending("object_cap", "collector object count cap")
                    if F.sha(binary) != expected_hash or identity(binary) != binary_identity:
                        raise Pending("binary_pin", "Git executable changed before command")
                    payload = capture(binary, view, kind, oid,
                                      area / "commands" / str(count), deadline_ns,
                                      object_directory=objects_dir)
                    if F.sha(binary) != expected_hash or identity(binary) != binary_identity:
                        raise Pending("binary_pin", "Git executable changed during command")
                    raw = kind.encode() + b" " + str(len(payload)).encode() + b"\0" + payload
                    total += len(raw)
                    if total > TOTAL_CAP:
                        raise Pending("total_byte_cap", "collector aggregate byte cap")
                    if hashlib.sha1(raw).hexdigest() != oid:
                        raise ValueError("cat-file canonical Git object SHA mismatch")
                    destination = area / "objects" / oid
                    descriptor = F.descriptor(destination) if destination.exists() else F.write(destination, raw)
                    if F.receipt(descriptor) != raw:
                        raise ValueError("existing object differs")
                    objects[oid] = descriptor
                return G.object_bytes(oid, objects, kind)

            if _alias:
                from . import msrv_git_alias as Alias
                read(revision, "commit")
                scope = Alias.derive_scope(record, root, read)
                G.validate_objects(frame, objects)
                observation = Alias.observe_scope(record, root, scope)
                packages[package["id"]] = record
                admins[package["id"]] = observation.to_json()
                continue
            first = read(revision, "commit").split(b"\n", 1)[0]
            if not re.fullmatch(rb"tree [0-9a-f]{40}", first):
                raise ValueError("commit root tree missing")
            tree = first[5:].decode()
            for part in G.package_parts(record["package_path"]):
                rows = G.parse_rows(read(tree, "tree"))
                mode, tree = rows[part.encode("utf-8")]
                if mode != b"40000":
                    raise ValueError("package ancestor not tree")
            work = [(tree, 0)]
            expanded = 0
            while work:
                oid, depth = work.pop()
                expanded += 1
                if depth > 128 or expanded > OBJECT_COUNT:
                    raise Pending("tree_cap", "tree depth/expansion cap")
                rows = G.parse_rows(read(oid, "tree"))
                work.extend((child, depth + 1) for mode, child in rows.values() if mode == b"40000")
            G.validate_objects(frame, objects)
            admin = G.admin_snapshot(record, root)
            files = G.package_tree(record, root, admin)
            packages[package["id"]] = record
            admins[package["id"]] = {"admin": admin, "files": G.source_details(files, admin)}
        F.dump(frame / "git-source-proof.json", {"schema": "kle-sdk-git-objects-v2" if _alias else "kle-sdk-git-objects-v1", "packages": packages})
        F.dump(frame / "git-source-admin.json", {"schema": "kle-sdk-git-admin-v2" if _alias else "kle-sdk-git-admin-v1", "packages": admins})
        # collector の完了宣言ではなく、元 verifier が live source を再認証する。
        if _alias:
            from .msrv_git_alias import source_map_v2
            authenticated = source_map_v2(frame, metadata, lock)
        else:
            authenticated = G.source_map(frame, metadata, lock)
    except (Pending, ValueError, KeyError, OSError, UnicodeError) as error:
        pending = {"kind": getattr(error, "kind", "authentication_failure"),
                   "exception": type(error).__name__, "detail": str(error)}
        authenticated = {}
    inventory = F.inventory(F.tree_files(area))
    for name in ("git-source-proof.json", "git-source-admin.json"):
        if (frame / name).exists():
            F.merge(inventory, F.inventory([frame / name]))
    receipt = {"schema": "kle-sdk-git-collector-v3", "status": "pending" if pending else "collected",
               "pending": pending, "binary": {"path": str(binary), "sha256": expected_hash,
                                                "identity": binary_identity},
               "views": views,
               "deadline_ns": deadline_ns, "objects": count, "canonical_bytes": total,
               "artifact_sha256": inventory, "artifact_seal": F.canonical(inventory)}
    descriptor = F.dump(frame / "git-collector-receipt.json", receipt)
    if pending:
        raise Pending(pending["kind"], pending["detail"])
    # 初回も同じpure入口を使い、親sealへ渡すdomainの二重定義を避ける。
    from .msrv_git_verify import _revalidate
    return _revalidate(frame, metadata, lock, binary, expected_hash, _alias=_alias)


def collect_and_source_map(frame, metadata, lock, deadline_ns):
    result = _collect(frame, metadata, lock, deadline_ns, GIT, GIT_SHA256)
    from .msrv_git_verify import revalidate_and_source_map
    if result != revalidate_and_source_map(frame, metadata, lock):
        raise ValueError("initial/revalidation complete domain differs")
    return result


def collect_fixture(frame, metadata, lock, deadline_ns, *, fixture_scope, binary, expected_hash):
    scope = F.safe(fixture_scope, directory=True)
    if not F.safe(frame, directory=True).is_relative_to(scope):
        raise ValueError("fixture frame outside own scope")
    for package in metadata["packages"]:
        if not F.safe(Path(package["manifest_path"])).is_relative_to(scope):
            raise ValueError("fixture source outside own scope")
    return _collect(frame, metadata, lock, deadline_ns, binary, expected_hash)


def collect_alias_and_source_map(frame, metadata, lock, deadline_ns):
    result = _collect(frame, metadata, lock, deadline_ns, GIT, GIT_SHA256, _alias=True)
    from .msrv_git_verify import revalidate_alias_and_source_map
    if result != revalidate_alias_and_source_map(frame, metadata, lock):
        raise ValueError("initial/revalidation complete alias domain differs")
    return result


def collect_alias_fixture(frame, metadata, lock, deadline_ns, *, fixture_scope, binary, expected_hash):
    scope = F.safe(fixture_scope, directory=True)
    if not F.safe(frame, directory=True).is_relative_to(scope):
        raise ValueError("fixture frame outside own scope")
    for package in metadata["packages"]:
        if not F.safe(package["manifest_path"]).is_relative_to(scope):
            raise ValueError("fixture source outside own scope")
    return _collect(frame, metadata, lock, deadline_ns, binary, expected_hash, _alias=True)
