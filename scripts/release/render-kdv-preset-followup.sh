render_kdv_followup() {
  local output_path="$1" version="$2" version_bare="$3" kdv_repo="$4"
  local status="$5" has_reference="$6" locations="$7"
  shift 7
  local -a missing_markers=("$@")
  local -a required_markers=("strings::en()" "locale::en_ltr()" "settings::default_editor()")
  mkdir -p "$(dirname "${output_path}")"
  if [[ "${status}" == "follow-up not required" ]]; then
    cat > "${output_path}" <<EOF
# KDV preset follow-up for ${version}

All required KDV preset public declarations are present in this KDV version.

- version: ${version}
- version_bare: ${version_bare}
- KDV repository: ${kdv_repo}
- status: follow-up not required
- required public APIs: ${required_markers[*]}
- KDV reference markers found: ${has_reference}
- KDV reference locations: ${locations}

## completion audit
EOF
    for marker in "${required_markers[@]}"; do
      printf -- '- `%s`: public declaration found\n' "${marker}" >> "${output_path}"
    done
    printf '%s\n' '必要な follow-up が見つからなかった場合、このファイルは新規実装要件の起点メモとして残します。' >> "${output_path}"
    return
  fi
  local title="KDV preset follow-up for katana-language-editor ${version}"
  cat > "${output_path}" <<EOF
# Issue draft

title: ${title}

## 背景
Katana Language Editor のリリース ${version}（${version_bare}）で KDV 側の preset 連携で不足 API を確認したため、必要な follow-up の起点として出力します。
KDV 参照有無: ${has_reference}
KDV 参照箇所: ${locations}
status: follow-up required

## 必要 API
- \`strings::en()\`
- \`locale::en_ltr()\`
- \`settings::default_editor()\`

## missing required markers
EOF
  if [[ "${#missing_markers[@]}" -eq 0 ]]; then
    echo '- none' >> "${output_path}"
  else
    for marker in "${required_markers[@]}"; do
      [[ " ${missing_markers[*]} " == *" ${marker} "* ]] && printf -- '- `%s`\n' "${marker}" >> "${output_path}"
    done
  fi
  cat >> "${output_path}" <<'EOF'

## completion audit
EOF
  for marker in "${required_markers[@]}"; do
    if [[ " ${missing_markers[*]} " == *" ${marker} "* ]]; then
      printf -- '- `%s`: missing\n' "${marker}" >> "${output_path}"
    else
      printf -- '- `%s`: found\n' "${marker}" >> "${output_path}"
    fi
  done
  cat >> "${output_path}" <<EOF

## Optional adapter helpers（必要に応じて）
- KDV theme / typography / spacing を 'katana_language_editor::EditorConfig' に渡すための adapter helper
- KDV settings state を \`settings::default_editor()\` の戻り値 \`ViewerSettingsState\` として公開する helper
- KDV Storybook から KLE preset を使った live harness / contract test を起動する helper

## 検証コマンド候補
\`\`\`bash
cd "${kdv_repo}"
cargo check --workspace --locked
rg -n "katana-language-editor|katana_language_editor" Cargo.toml crates tools
rg -n "strings::en\\(\\)|locale::en_ltr\\(\\)|settings::default_editor\\(\\)" src crates tools
cargo test --workspace --locked
\`\`\`

## Issue作成コマンド例
\`\`\`bash
gh issue create --repo HiroyukiFuruno/katana-document-viewer --title "${title}" --body-file "${output_path}"
\`\`\`
EOF
}
