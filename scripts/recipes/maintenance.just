# Run the local parity suite only after source-bound replays of prior failures.
parity-verify-local: check-reviewed-references
    env CARGO_BUILD_JOBS=1 JOBS=1 RUSTFLAGS=-Dwarnings nice -n 19 just --justfile ../Justfile --working-directory .. rust-verify "{{justfile_directory()}}" rtk proxy python3 -B scripts/diagnostics/parity_run.py run

# Show the last local parity phase and pending exact replays without building.
# 読み取り専用のため、Cargo検証のプロセス監視や出力回収は不要。
parity-status:
    python3 -B scripts/diagnostics/parity_run.py status

# Replay the retained Storybook failures on the current source and lockfile.
kuc-upgrade-replay OUTPUT:
    env CARGO_BUILD_JOBS=1 RUSTFLAGS=-Dwarnings nice -n 19 just --justfile ../Justfile --working-directory .. rust-verify "{{justfile_directory()}}" rtk proxy python3 -B scripts/diagnostics/kuc_upgrade_replay.py "{{OUTPUT}}"

# Inspect KLE-only runner availability without registering or scheduling anything.
native-ime-runner-admission:
    python3 -B scripts/testing/native_ime_runner_admission.py

# Install the configured hooks without bypassing existing strict checks.
hooks-install:
    lefthook install

# Run the unchanged full unit-test gate inside an isolated Linux container.
unit-test-isolated:
    bash scripts/testing/run-isolated-linux.sh unit

# Run the unchanged full pre-push gate inside an isolated Linux container.
pre-push-check-isolated:
    bash scripts/testing/run-isolated-linux.sh pre-push

# Sweep old build artifacts locally (older than 7 days)
sweep:
    @bash scripts/testing/isolated-linux/target-maintenance.sh sweep {{CARGO}}

# Remove build artifacts
clean:
    bash scripts/testing/isolated-linux/target-maintenance.sh clean {{CARGO}}

# Update dependency crates to latest compatible versions
update-safe:
    {{RTK_CMD}}cargo update

# Upgrade all compatible dependency requirements, then update Cargo.lock
update:
    {{RTK_CMD}}cargo upgrade --compatible allow --incompatible ignore
    {{RTK_CMD}}cargo update
