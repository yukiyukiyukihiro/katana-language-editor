#!/usr/bin/env bash
set -euo pipefail

version="$(bash "$(dirname "$0")/verify-version.sh" "${1:-}" | awk -F= '$1 == "version_bare" { print $2 }')"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

require_token() {
  local name="$1"
  if [[ -n "${!name:-}" ]]; then
    return
  fi
  echo "${name} is required." >&2
  exit 1
}

publish_if_needed() {
  local package="$1"
  local token="$2"
  if cargo info "${package}@${version}" --registry crates-io >/dev/null 2>&1; then
    echo "${package} ${version} already published; skipping."
    return
  fi
  cargo publish -p "${package}" --locked --token "${token}"
}

require_kuc_release_set() {
  local workspace_manifest="${PWD}/Cargo.toml"
  local kuc_release_set

  kuc_release_set="$(python3 "${SCRIPT_DIR}/kuc_release_set.py" --manifest "${workspace_manifest}")"

  [[ -n "${kuc_release_set}" ]] || {
    echo "KUC release set is empty; refusing to publish KLE." >&2
    exit 1
  }

  while IFS=$'\t' read -r package registry_version; do
    [[ -n "${package}" && -n "${registry_version}" ]] || {
      echo "KUC release set contains an incomplete package/version entry." >&2
      exit 1
    }
    if ! cargo info "${package}@${registry_version}" --registry crates-io >/dev/null 2>&1; then
      echo "${package} ${registry_version} is not visible on crates.io; refusing to publish KLE." >&2
      exit 1
    fi
  done <<< "${kuc_release_set}"
}

wait_for_crate() {
  local package="$1"
  for _ in {1..30}; do
    if cargo info "${package}@${version}" --registry crates-io >/dev/null 2>&1; then
      return
    fi
    sleep 10
  done
  echo "${package} ${version} did not become visible on crates.io in time." >&2
  exit 1
}

require_token CARGO_REGISTRY_TOKEN
require_kuc_release_set
publish_if_needed katana-language-editor "${CARGO_REGISTRY_TOKEN}"
wait_for_crate katana-language-editor
publish_if_needed katana-language-editor-egui "${CARGO_REGISTRY_TOKEN}"
wait_for_crate katana-language-editor-egui
