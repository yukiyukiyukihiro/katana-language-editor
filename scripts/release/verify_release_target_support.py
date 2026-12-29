from __future__ import annotations

import json
import os
import subprocess
import sys
import time
from dataclasses import dataclass
from pathlib import Path
from urllib import error, request


class NoStableReleaseError(RuntimeError):
    pass


@dataclass(frozen=True, order=True)
class StableVersion:
    major: int
    minor: int
    patch: int

    @classmethod
    def parse(cls, value: str) -> "StableVersion":
        import re
        match = re.fullmatch(r"v?(\d+)\.(\d+)\.(\d+)", value.strip())
        if match is None:
            raise ValueError(f"expected a stable version like v1.2.3, got {value!r}")
        return cls(*(int(group) for group in match.groups()))

    def tag(self) -> str:
        return f"v{self.major}.{self.minor}.{self.patch}"


def github_request_headers() -> dict[str, str]:
    headers = {"Accept": "application/vnd.github+json", "X-GitHub-Api-Version": "2022-11-28", "User-Agent": "katana-language-editor-release-target-check"}
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    if token:
        headers["Authorization"] = f"Bearer {token}"
    return headers


def github_api_request_json(url: str, args: object) -> object:
    api_request = request.Request(url, headers=github_request_headers())
    for attempt in range(3):
        try:
            with request.urlopen(api_request, timeout=20) as response:
                payload = bytearray()
                while chunk := response.read(8192):
                    payload.extend(chunk)
                return json.loads(payload.decode("utf-8"))
        except error.HTTPError as release_error:
            if release_error.code == 404:
                raise NoStableReleaseError(f"no stable GitHub Release is available for {args.repo}") from release_error
            if attempt < 2:
                time.sleep(2**attempt)
                continue
            raise RuntimeError(f"could not read latest stable GitHub Release from {args.repo}: {release_error}") from release_error
        except (error.URLError, json.JSONDecodeError, UnicodeDecodeError, OSError) as release_error:
            if attempt < 2:
                time.sleep(2**attempt)
                continue
            raise RuntimeError(f"could not read latest stable GitHub Release from {args.repo}: {release_error}") from release_error


def github_release_payload(args: object) -> list[object]:
    if args.github_releases_json:
        payload = json.loads(Path(args.github_releases_json).read_text(encoding="utf-8"))
        if isinstance(payload, dict):
            return [payload]
        if isinstance(payload, list):
            return payload
        raise ValueError("GitHub Releases JSON fixture must be an object or array")
    payload = github_api_request_json(f"https://api.github.com/repos/{args.repo}/releases/latest", args)
    if not isinstance(payload, dict):
        raise ValueError("GitHub latest release payload must be an object")
    return [payload]


def stable_version_from_tag(tag_name: object) -> StableVersion | None:
    if not isinstance(tag_name, str):
        return None
    try:
        return StableVersion.parse(tag_name)
    except ValueError:
        return None


def github_stable_version_from_payload(payload: object, target: StableVersion) -> StableVersion | None:
    releases = []
    values = [payload] if isinstance(payload, dict) else payload
    if not isinstance(values, list):
        raise ValueError("GitHub Releases payload must be an object or array")
    for release in values:
        if not isinstance(release, dict) or release.get("draft") or release.get("prerelease"):
            continue
        version = stable_version_from_tag(release.get("tag_name"))
        if version is not None and version != target:
            releases.append(version)
    return max(releases) if releases else None


def latest_stable_version_from_tags(target: StableVersion, remote: str) -> StableVersion | None:
    subprocess.run(["git", "fetch", "--quiet", "--tags", remote], check=False, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    result = subprocess.run(["git", "tag", "--list", "v[0-9]*.[0-9]*.[0-9]*"], check=True, text=True, stdout=subprocess.PIPE)
    versions = [StableVersion.parse(line) for line in result.stdout.splitlines() if line]
    previous = [version for version in versions if version < target]
    return max(previous) if previous else None


def latest_stable_version(target: StableVersion, args: object) -> StableVersion | None:
    if args.latest_version:
        return StableVersion.parse(args.latest_version)
    try:
        payload = github_release_payload(args)
    except NoStableReleaseError:
        fallback = latest_stable_version_from_tags(target, args.remote)
        if fallback is None:
            print("No previous stable release found; accepting first release.", file=sys.stderr)
            return None
        return fallback
    except RuntimeError as release_error:
        fallback = latest_stable_version_from_tags(target, args.remote)
        if fallback is None:
            raise release_error
        print(f"Fallback to local tags for release-line resolution: {fallback.tag()} (GitHub release API unavailable).", file=sys.stderr)
        return fallback
    latest = github_stable_version_from_payload(payload, target)
    if latest is not None:
        return latest
    if args.github_releases_json:
        return None
    fallback = latest_stable_version_from_tags(target, args.remote)
    if fallback is None:
        print("No previous stable release found; accepting first release.", file=sys.stderr)
        return None
    print(f"Fallback to local tags for release-line resolution: {fallback.tag()} (no stable GitHub payload).", file=sys.stderr)
    return fallback
