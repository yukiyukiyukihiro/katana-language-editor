"""Git hook のみの検証。CI は基準コミットの docs_gate.py 単体で判定する。"""
import subprocess
import sys

from docs_gate import ZERO, branch_is_release, check_markdown, git, history_docs, inspect


def hook_full(command):
    return subprocess.call(command)


def full_push(updates):
    # The existing full hook tests the checkout, so do not let it authorize a
    # different incoming tip or dirty checkout. Deletions are not buildable.
    try:
        head = git("rev-parse", "HEAD").decode().strip()
        if git("status", "--porcelain"):
            raise ValueError("Full validation requires a clean checkout")
        for update in updates:
            fields = update.split()
            if len(fields) != 4 or ZERO.fullmatch(fields[1]):
                raise ValueError("Full validation requires a buildable incoming tip")
            tip = git("rev-parse", "--verify", f"{fields[1]}^{{commit}}").decode().strip()
            if tip != head:
                raise ValueError("Full validation requires pushing only the checked-out HEAD")
    except (ValueError, subprocess.CalledProcessError) as error:
        print(error, file=sys.stderr)
        return 1
    result = hook_full(["just", "JOBS=2", "check"])
    if result:
        return result
    if git("rev-parse", "HEAD").decode().strip() != head or git("status", "--porcelain"):
        print("Full validation changed the checkout", file=sys.stderr)
        return 1
    return 0


def run_commit():
    try:
        ref = git("symbolic-ref", "HEAD").decode().strip()
        tip = git("write-tree").decode().strip()
        base = git("rev-parse", "HEAD").decode().strip()
        paths = None if branch_is_release(ref) else inspect(base, tip)
    except (ValueError, subprocess.CalledProcessError):
        paths = None
    if paths is None:
        return hook_full(["just", "fmt"])
    for path in paths:
        check_markdown(path, tip)
    print("Documentation staged content validated.")
    return 0


def push_docs(remote, updates):
    if not updates:
        return None
    validated = []
    for update in updates:
        fields = update.split()
        if len(fields) != 4:
            return None
        local, tip, target, base = fields
        if branch_is_release(local) or branch_is_release(target) or ZERO.fullmatch(tip):
            return None
        if ZERO.fullmatch(base):
            # A newly-created branch has no previous tip. Verify the current
            # remote default branch and require its exact SHA to be an ancestor.
            try:
                default = git("ls-remote", "--symref", remote, "HEAD").decode().splitlines()
                if len(default) != 2 or not default[0].startswith("ref: refs/heads/"):
                    return None
                base = default[1].split()[0]
                git("merge-base", "--is-ancestor", base, tip)
            except (IndexError, ValueError, subprocess.CalledProcessError):
                return None
        try:
            git("merge-base", "--is-ancestor", base, tip)
        except subprocess.CalledProcessError:
            return None
        paths = history_docs(base, tip)
        if paths is None:
            return None
        validated.extend((path, tip) for path in paths)
    return validated


def run_hook(mode):
    if mode == "commit":
        return run_commit()
    if mode == "push":
        updates = sys.stdin.read().splitlines()
        validated = push_docs(sys.argv[2], updates)
        if validated is None:
            return full_push(updates)
        for path, tip in validated:
            check_markdown(path, tip)
        print("Documentation pushed refs validated.")
        return 0
    raise ValueError(f"unknown hook mode: {mode}")
