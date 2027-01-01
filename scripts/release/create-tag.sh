#!/usr/bin/env bash
set -euo pipefail
: "${TAG:?release tag required}"

git check-ref-format "refs/tags/${TAG}"
remote="$(git ls-remote --refs origin "refs/tags/${TAG}")"
if [[ -n "$remote" ]]; then
  git fetch --no-tags origin "refs/tags/${TAG}:refs/tags/${TAG}"
elif git rev-parse -q --verify "refs/tags/${TAG}" >/dev/null; then
  echo "Local tag ${TAG} is not published." >&2
  exit 1
fi
if git rev-parse -q --verify "refs/tags/${TAG}" >/dev/null; then
  tag_commit="$(git rev-list -n 1 "refs/tags/${TAG}")"
  head_commit="$(git rev-parse HEAD)"
  if [[ "${tag_commit}" != "${head_commit}" ]]; then
    echo "Tag ${TAG} already exists but does not point to current HEAD." >&2
    echo "tag_commit=${tag_commit}" >&2
    echo "head_commit=${head_commit}" >&2
    exit 1
  fi
  echo "Tag ${TAG} already exists and points to current HEAD."
  exit 0
fi
git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
git tag -a "${TAG}" -m "Release ${TAG}"
git push origin "refs/tags/${TAG}"
