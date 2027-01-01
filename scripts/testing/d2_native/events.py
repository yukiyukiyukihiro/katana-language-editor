"""Normalize only public fields of the current run's event document."""

import re

from .contract import REPO, keys, positive, require
from .shapes import boolean, sha, text

PR_FIELDS = ("state", "ref", "number", "head_sha", "base_sha", "merge_sha", "head_ref", "base_ref", "merged")
PUSH_FIELDS = ("ref", "before", "after", "created", "deleted", "forced")
ACTIONS = {"opened", "reopened", "synchronize", "closed"}


def validate_snapshot(name, action, value, checkout):
    if name == "pull_request":
        validate_pr(action, value, checkout)
    elif name == "push":
        keys(value, PUSH_FIELDS)
        require(action is None, "unexpected push action")
        sha(value["before"])
        sha(value["after"])
        for field in ("created", "deleted", "forced"):
            boolean(value[field])
        require(not value["deleted"] and checkout == value["after"], "push checkout mismatch")
    else:
        require(name == "workflow_dispatch" and action is None, "unsupported event")
        keys(value, ("ref",))
    require(text(value["ref"]).startswith(("refs/heads/", "refs/tags/", "refs/pull/")), "invalid ref")
    return value


def project(event, env, checkout):
    require(type(event) is dict, "invalid event document")
    name, ref = env.get("GITHUB_EVENT_NAME"), text(env.get("GITHUB_REF"))
    action = event.get("action")
    if name == "pull_request":
        value = project_pr(event, ref)
    elif name == "push":
        repository(event)
        require(all(field in event for field in PUSH_FIELDS), "incomplete push event")
        value = {field: event[field] for field in PUSH_FIELDS}
        require(value["ref"] == ref, "push event ref mismatch")
    else:
        repository(event)
        require(name == "workflow_dispatch" and event.get("ref") == ref, "dispatch event ref mismatch")
        value = dict(ref=ref)
    return name, action, validate_snapshot(name, action, value, checkout)


def pr_ref(ref, action):
    text(ref)
    pull = re.fullmatch(r"refs/pull/[1-9][0-9]*/merge", ref) is not None
    branch = ref.startswith("refs/heads/") and len(ref) > len("refs/heads/")
    require(pull or branch, "invalid PR ref")
    if action is not None:
        require(branch if action == "closed" else pull, "PR action/ref mismatch")


def validate_pr(action, value, checkout):
    require(action is None or type(action) is str and action in ACTIONS, "unsupported PR action")
    require(type(value) is dict and value.get("state") in ("full", "empty"), "invalid PR details state")
    pr_ref(value.get("ref"), action)
    if value["state"] == "empty":
        keys(value, ("state", "ref"))
        return
    keys(value, PR_FIELDS)
    require(action in ACTIONS, "full PR action missing")
    positive(value["number"])
    for field in ("head_sha", "base_sha"):
        sha(value[field])
    if value["merge_sha"] is not None:
        sha(value["merge_sha"])
        require(checkout == value["merge_sha"], "PR merge/checkout contradiction")
    text(value["head_ref"])
    text(value["base_ref"])
    merged = boolean(value["merged"])
    require(merged == (action == "closed"), "ambiguous closed/merged event")
    expected = "refs/heads/" + value["base_ref"] if merged else f"refs/pull/{value['number']}/merge"
    require(value["ref"] == expected, "PR checkout/ref mismatch")


def repository(event, optional=False):
    if optional and "repository" not in event:
        return
    repo = event.get("repository")
    require(type(repo) is dict and repo.get("full_name") == REPO, "event repository mismatch")


def project_pr(event, ref):
    require("pull_request" in event or event == {}, "missing PR details")
    pr = event.get("pull_request", {})
    require(type(pr) is dict, "invalid PR object")
    if not pr:
        require(set(event) <= {"repository", "action", "number", "pull_request"}, "unknown empty PR envelope")
        repository(event, optional=True)
        if "number" in event:
            positive(event["number"])
            require(ref == f"refs/pull/{event['number']}/merge" or ref.startswith("refs/heads/"),
                    "empty PR number/ref contradiction")
        return dict(state="empty", ref=ref)
    repository(event)
    require(type(event.get("number")) is int and type(pr.get("number")) is int and
            event["number"] == pr["number"], "PR number mismatch")
    require(all(field in pr for field in ("head", "base", "merge_commit_sha", "merged")), "incomplete full PR")
    for field in ("head", "base"):
        require(type(pr[field]) is dict and "sha" in pr[field] and "ref" in pr[field], "incomplete PR branch")
    return dict(state="full", ref=ref, number=event["number"], head_sha=pr["head"]["sha"],
                base_sha=pr["base"]["sha"], merge_sha=pr["merge_commit_sha"],
                head_ref=pr["head"]["ref"], base_ref=pr["base"]["ref"], merged=pr["merged"])
