#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PUBLIC_API_CHECKER="${SCRIPT_DIR}/verify-kdv-public-api.py"
source "${SCRIPT_DIR}/render-kdv-preset-followup.sh"

version_stdout="$(bash "${SCRIPT_DIR}/verify-version.sh" "${1:-}")"
version=""
version_bare=""
while IFS= read -r line; do
  case "${line}" in
    version=*)
      version="${line#version=}"
      ;;
    version_bare=*)
      version_bare="${line#version_bare=}"
      ;;
  esac
done <<< "${version_stdout}"

if [[ -z "${version}" || -z "${version_bare}" ]]; then
  echo "Failed to normalize version from verify-version output." >&2
  exit 1
fi

kdv_repo="${2:-${KDV_REPO:-../katana-document-viewer}}"
output_path="${3:-${KDV_FOLLOWUP_OUTPUT:-target/release/kdv-preset-followup-${version}.md}}"

manifest_file="${kdv_repo}/Cargo.toml"
if [[ ! -d "${kdv_repo}" ]]; then
  echo "KDV repo does not exist: ${kdv_repo}" >&2
  exit 1
fi
if [[ ! -f "${manifest_file}" ]]; then
  echo "KDV manifest does not exist: ${manifest_file}" >&2
  exit 1
fi
if [[ ! -r "${manifest_file}" ]]; then
  echo "KDV manifest is not readable: ${manifest_file}" >&2
  exit 1
fi
if [[ ! -r "${PUBLIC_API_CHECKER}" ]]; then
  echo "KDV public API checker is not readable: ${PUBLIC_API_CHECKER}" >&2
  exit 1
fi

kdv_reference_markers=(
  "katana-language-editor"
  "katana_language_editor"
)
required_markers=(
  "strings::en()"
  "locale::en_ltr()"
  "settings::default_editor()"
)

grep_args=(
  --fixed-strings
  --binary-files=without-match
  --exclude-dir='.git'
  --exclude-dir='target'
)

has_kdv_reference=false
reference_locations=()

record_reference_location() {
  local location="$1"
  reference_locations+=("${location}")
}

has_reference_in_file() {
  local marker="$1"
  local target="$2"
  grep -n --fixed-strings -- "${marker}" "${target}" >/dev/null 2>&1
}

has_public_preset_surface() {
  python3 "${PUBLIC_API_CHECKER}" \
    --manifest "${manifest_file}" \
    --required-api strings:en \
    --required-api locale:en_ltr \
    --required-api settings:default_editor
}

missing_public_preset_apis() {
  python3 "${PUBLIC_API_CHECKER}" \
    --manifest "${manifest_file}" \
    --required-api strings:en \
    --required-api locale:en_ltr \
    --required-api settings:default_editor \
    --report-missing
}

for marker in "${kdv_reference_markers[@]}"; do
  if has_reference_in_file "${marker}" "${manifest_file}"; then
    has_kdv_reference=true
    record_reference_location "${manifest_file}"
  fi
done

for crate_path in \
  "${kdv_repo}/crates/katana-language-editor" \
  "${kdv_repo}/tools/katana-language-editor" \
  "${kdv_repo}/crates/katana_language_editor" \
  "${kdv_repo}/tools/katana_language_editor"
do
  if [[ -d "${crate_path}" ]]; then
    has_kdv_reference=true
    record_reference_location "${crate_path}"
  fi
done

for marker in "${kdv_reference_markers[@]}"; do
  if [[ -d "${kdv_repo}/crates" ]] && grep -R -n "${grep_args[@]}" -- "${marker}" "${kdv_repo}/crates" >/dev/null 2>&1; then
    has_kdv_reference=true
    record_reference_location "${kdv_repo}/crates"
  fi
  if [[ -d "${kdv_repo}/tools" ]] && grep -R -n "${grep_args[@]}" -- "${marker}" "${kdv_repo}/tools" >/dev/null 2>&1; then
    has_kdv_reference=true
    record_reference_location "${kdv_repo}/tools"
  fi
done

missing_markers=()
if ! has_public_preset_surface; then
  missing_api_output="$(missing_public_preset_apis)"
  while IFS= read -r missing_api; do
    case "${missing_api}" in
      missing_required_api=strings:en) missing_markers+=("strings::en()") ;;
      missing_required_api=locale:en_ltr) missing_markers+=("locale::en_ltr()") ;;
      missing_required_api=settings:default_editor) missing_markers+=("settings::default_editor()") ;;
      *)
        echo "Unexpected KDV API diagnostic: ${missing_api}" >&2
        exit 1
        ;;
    esac
  done <<< "${missing_api_output}"
fi

if [[ "${#missing_markers[@]}" -eq 0 ]]; then
  followup_status="follow-up not required"
else
  followup_status="follow-up required"
fi

reference_locations_text="$(printf "%s\n" "${reference_locations[@]}" | sed '/^$/d' | sort -u | tr '\n' ' ' | sed 's/[[:space:]]*$//')"
if [[ -z "${reference_locations_text}" ]]; then
  reference_locations_text="none"
fi

render_kdv_followup "${output_path}" "${version}" "${version_bare}" "${kdv_repo}" \
  "${followup_status}" "${has_kdv_reference}" "${reference_locations_text}" "${missing_markers[@]}"

echo "kdv preset follow-up artifact generated: ${output_path}"
