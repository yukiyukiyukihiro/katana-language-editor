"""Fixed-host read-only transport, actual exit preserved."""

import subprocess

from .contract import REPO, require, strict_json
from .job_logs import log_command

REPO_API = f"repos/{REPO}"
API = REPO_API + "/actions"


def api(endpoint, *, pages=False, binary=False):
    require(endpoint.startswith(REPO_API + "/"), "noncanonical API endpoint")
    args = ["gh", "api", "--hostname", "github.com", "--method", "GET", endpoint]
    if pages:
        args += ["--paginate", "--slurp"]
    raw = subprocess.run(args, check=True, stdout=subprocess.PIPE).stdout
    return raw if binary else strict_json(raw)


def page_items(endpoint, key):
    pages = api(endpoint + "?per_page=100", pages=True)
    require(type(pages) is list and pages, "missing GitHub pages")
    require(all(type(page) is dict and type(page.get(key)) is list for page in pages), "invalid API pages")
    return [item for page in pages for item in page[key]]


def logs(run_id, job_id, attempt):
    result = subprocess.run(log_command(run_id, job_id, attempt), check=False,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    require(result.returncode == 0 and not result.stderr, "official job log fetch failed")
    return result.stdout, result.returncode
