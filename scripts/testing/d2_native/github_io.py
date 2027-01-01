"""Fixed-host read-only transport, actual exit preserved."""

import subprocess

from .contract import REPO, require, strict_json
from .job_logs import log_command

REPO_API = f"repos/{REPO}"
API = REPO_API + "/actions"


def _close_pipes(process):
    for stream in (process.stdin, process.stdout, process.stderr):
        if stream is not None:
            stream.close()


def _reap(process, *, stop):
    try:
        if stop and process.poll() is None:
            try:
                process.terminate()
            except ProcessLookupError:
                pass
            if process.poll() is None:
                try:
                    process.kill()
                except ProcessLookupError:
                    pass
        process.wait()
    finally:
        _close_pipes(process)


def _bounded_read(args, max_bytes, *, popen_factory=subprocess.Popen):
    process = popen_factory(args, stdout=subprocess.PIPE)
    try:
        raw = process.stdout.read(max_bytes + 1)
        require(len(raw) <= max_bytes, "bounded API response too large")
        return_code = process.wait()
        require(return_code == 0, "bounded API request failed")
        return raw
    finally:
        if process.poll() is None:
            _reap(process, stop=True)
        else:
            process.wait()
            _close_pipes(process)


def api(endpoint, *, pages=False, binary=False, max_bytes=None):
    require(endpoint.startswith(REPO_API + "/"), "noncanonical API endpoint")
    args = ["gh", "api", "--hostname", "github.com", "--method", "GET", endpoint]
    if pages:
        args += ["--paginate", "--slurp"]
    if max_bytes is None:
        raw = subprocess.run(args, check=True, stdout=subprocess.PIPE).stdout
    else:
        require(type(max_bytes) is int and max_bytes > 0, "invalid bounded API read limit")
        raw = _bounded_read(args, max_bytes)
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
