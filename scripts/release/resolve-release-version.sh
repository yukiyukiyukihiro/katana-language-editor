#!/usr/bin/env bash
set -euo pipefail

EVENT_NAME="${1:?event name is required}"
INPUT_VERSION="${2:-}"
PR_HEAD_REF="${3:-}"

if [[ "${EVENT_NAME}" == "pull_request" ]]; then
  # 旧Draft #16を保持したまま公開する初版の候補だけを正規の版名に戻す。
  if [[ "${PR_HEAD_REF}" == "release/v0.1.0-candidate" ]]; then
    PR_HEAD_REF="release/v0.1.0"
  fi
  if [[ ! "${PR_HEAD_REF}" =~ ^release/v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "Release branch must be exactly release/vX.Y.Z: ${PR_HEAD_REF}" >&2
    exit 1
  fi

  scripts/release/verify-version.sh "${PR_HEAD_REF#release/}"
elif [[ -n "${INPUT_VERSION}" ]]; then
  scripts/release/verify-version.sh "${INPUT_VERSION}"
else
  scripts/release/verify-version.sh
fi
