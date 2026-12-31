# Verify the public release is externally complete without mutating repositories
release-completion-audit:
    RELEASE_REPO="{{RELEASE_REPO}}" bash scripts/release/verify-release-completion.sh "{{VERSION}}"

# List all current public release blockers without mutating repositories
release-blocker-audit:
    RELEASE_REPO="{{RELEASE_REPO}}" bash scripts/release/verify-release-blockers.sh "{{VERSION}}"

# 三OSの型検査と公開前の検査で同一の依存境界を強制する。
release-compatibility-check:
    python3 -B scripts/release/release_compatibility.py

# Synchronize the clean local default and remove only verified published release branches.
release-cleanup-local:
    bash scripts/governance/release-cleanup.sh local --tag "{{VERSION}}"

# Delete only origin release branches already contained in the verified published release.
release-cleanup-remote:
    bash scripts/governance/release-cleanup.sh remote --tag "{{VERSION}}"

# Verify VERSION follows the published release line
release-target-check:
    bash scripts/release/verify-version.sh "{{VERSION}}"
    python3 scripts/release/verify-release-target.py --target-version "{{VERSION}}" --repo "{{RELEASE_REPO}}"

# Verify both publishable packages include the repository LICENSE unchanged.
release-package-license-check:
    set -o pipefail; \
    for package in katana-language-editor katana-language-editor-egui; do \
        package_dir="crates/$package"; \
        if ! cmp -s LICENSE "$package_dir/LICENSE"; then \
            printf 'package %s LICENSE is missing or differs from the repository LICENSE\n' "$package" >&2; \
            exit 1; \
        fi; \
        if ! {{CARGO_RAW}} package -p "$package" --locked --allow-dirty --list | awk '$0 == "LICENSE" { found++ } END { exit found != 1 }'; then \
            printf 'package %s does not contain exactly one LICENSE entry\n' "$package" >&2; \
            exit 1; \
        fi; \
    done

# Verify package metadata and dry-run the first publishable crate
release-verify: check coverage release-package-license-check
    bash scripts/release/verify-version.sh "{{VERSION}}"
    bash scripts/release/verify-internal-dependencies.sh "{{VERSION}}"
    {{CARGO}} package -p katana-language-editor -p katana-language-editor-egui --locked --allow-dirty
    {{CARGO}} publish -p katana-language-editor --dry-run --locked --allow-dirty

# Run every release prerequisite that does not require the separately generated
# three-OS source-closure artifact.
release-preflight-check: release-target-check pre-push-check coverage release-package-license-check
    bash scripts/release/verify-version.sh "{{VERSION}}"
    bash scripts/release/verify-internal-dependencies.sh "{{VERSION}}"
    {{CARGO}} package -p katana-language-editor -p katana-language-editor-egui --locked --allow-dirty
    {{CARGO}} publish -p katana-language-editor --dry-run --locked --allow-dirty
    bash scripts/release/assert-crates-not-published.sh "{{VERSION}}"

# release-check の coverage/package 実行後に生成物を解放する
release-check-clean-generated-artifacts:
    {{CARGO}} clean
    for target_dir in target/llvm-cov-target tools/katana-interface-check/target tools/katana-downstream-check/target tools/katana-parity-check/target tools/kle-storybook/target; do \
        if test -f "$target_dir/CACHEDIR.TAG" && test "$(sed -n '1p' "$target_dir/CACHEDIR.TAG")" = "Signature: 8a477f597d28d172789f06886806bc55"; then \
            {{CARGO}} clean --target-dir "$target_dir"; \
        else \
            printf 'skip unsafe or absent Cargo target: %s\n' "$target_dir"; \
        fi; \
    done

# Verify release branch readiness before merging
release-check: release-target-check release-check-clean-generated-artifacts
    just d2-native-receipt-check
    just release-verify
    just kle-release-parity-check
    RELEASE_REPO="{{RELEASE_REPO}}" bash scripts/release/assert-release-publication-state.sh "{{VERSION}}"

# Show recent Release workflow runs
release-status:
    gh run list --repo {{RELEASE_REPO}} --workflow Release --limit 5

# Require current-run remote proof only at the formal publication gate.
d2-native-receipt-check:
    test -n "{{D2_NATIVE_RECEIPT}}"
    python3 scripts/testing/d2_native_acceptance.py verify-receipt --receipt "{{D2_NATIVE_RECEIPT}}" --run-id "${GITHUB_RUN_ID:?current GitHub run required}" --run-attempt "${GITHUB_RUN_ATTEMPT:?current GitHub attempt required}" --expected-sha "$(git rev-parse HEAD)"
