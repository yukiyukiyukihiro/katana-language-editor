# Stable Git Object SDK Audit

Only CLI: `python3 -B -m scripts.testing.git_object_sdk.audit --frame ABS_FRAME --report audit.json`.

This candidate selects only `stack-v3` with the literal checksum in `contract.py`. The historical `stack-v2` remains byte-identical, not a fallback. Source17 remains unchanged and reuses `manifests-v2.sha256`. The private parity consumer keeps exact hash0.28.1/object0.66.1 pins; ODB0.86/pack0.76/zlib0.3 are unchanged. No arbitrary contract/evidence/root/skip selector or historical-engine fallback exists.

The engine joins two distinct public Cargo metadata outputs to the saved locks.
`metadata-full.json` uses exactly `cargo metadata --locked --format-version 1 --all-features`,
without a platform filter: it must contain every after-lock identity and every
lock dependency edge. Cargo metadata has no `--all-targets` switch. Full scope
here means all platforms without filtering, not a claim that Cargo has built
every target. An output that does not meet complete lock/edge coverage fails;
the engine does not invent the missing records or fall back to subset checks.

`metadata.json` uses exactly `cargo metadata --locked --format-version 1 --filter-platform TARGET`.
It is not required to contain unrelated, unselected lock identities, but every
package must match full metadata exactly, every node must have a package and
vice versa, and every selected edge/kind/target and feature must exist in full
metadata. Mandatory normal/build edges, SDK root identities/normal closure and
the reviewed resolved feature/backend union remain strict target-side gates.
SDK policy never uses the broad all-features union as the selected OS union.

`generation.json` now requires `kle-sdk-generation-v2`, both `graphs.full` and
`graphs.target`, both exact commands, integer zero exits, byte hashes, and common
run ID/frame/cwd/toolchain/parent-selected target/lock/contract/source17/freeze/
selection hashes. The legacy top-level target summary must equal the target
record, not substitute for it. `generation.py` is the shared runtime validator
used by the audit and frame guard; `contracts/generation-v2.schema.json` describes
the successful receipt shape, with file/equality joins enforced at runtime.
Controller freeze includes frame_guard.py as well as the original seven files.

A receipt alone is not proof that its producer really ran: fresh-controller
generation/authentication and start/pre-audit/end freeze checks remain mandatory.
Both generation calls run sequentially inside the same existing monitored stage,
with unchanged nice/deadline/disk/owned-target gates and a source/lock snapshot
comparison before and after each. Seal verification binds both metadata files.
The controller refuses an existing full output as well as the old outputs.

Public Cargo.lock Git dependency references may omit the resolved commit suffix.
Such references match only a unique name/version and exact Git URL/revision query;
ambiguous commits, a changed query or a wrong explicit commit remain errors.
Cargo package-ID parsing retains both actual version-only and explicit forms.

Resolved SDK/backend feature unions are checked separately from manifest declarations. The reviewed zlib-rs0.6.8 default/std/rust-allocator/c-allocator union is exact. Primary index snapshot, archive checksum, normalized/original source features and published MSRV are joined. Newly published `lsx` is NOT enabled by this contract. Backend must already be identical in before/after locks: only gix-hash/gix-object migration remains allowed. Unreviewed backends, checksum disabling and extra features fail closed. KUC/egui/KML and other unrelated records are compared to the post23 baseline, not an older baseline.

JSON duplicate keys, duplicate package/node IDs and duplicate sparse name/version records fail closed. MSRV syntax is strict and compares all three components against 1.95.0; absent MSRV remains pending. New reports use exclusive creation; source/input collisions, existing outputs and symlinks are rejected.

Unit entry after adoption: `python3 -B -m unittest scripts.testing.git_object_sdk.test_audit scripts.testing.git_object_sdk.test_package_identity scripts.testing.git_object_sdk.test_dual_graph scripts.testing.git_object_sdk.test_lock_sources -v`.
For this unadopted candidate, use only its scoped saved_fixture.py runner at nice
19: it reads source17 bytes after checking their fixed hashes, snapshots them in
the candidate's disposable unit root, and keeps all fixture writes out of actual
source and inputs/. Existing 52 test bodies/assertions and 4 package-ID regressions
are unchanged; only fixture sealing/setup support the new dual contract.
These are pure saved-input Python units, not Mock IT/E2E or SDK execution.
CI collection, real controller launch and cross-platform runs are not certified.

This backend candidate adds one checksum-pinned official archive and a full primary sparse snapshot. Existing seven SDK archives, selected sparse files and historical backend evidence remain immutable. The binary patch includes the added evidence, with no ignored acceptance-directory runtime dependency or separate payload-copy step. Source17 manifests are read from the actual checkout root after adoption, not from an acceptance candidate path.

ODB0.87/pack0.77/zlib0.4 is a separate, unverified later delta. Its trailer/stream-finality regressions and all Rust type/runtime/MSRV validation remain unexecuted; no completion or public-release acceptance is claimed here.
# SDK Git Alias Proof v2

The fixed additive acceptance entry requires `kle-sdk-git-objects-v2` and
`kle-sdk-git-admin-v2`. Historical v1 entry points remain strict and unchanged.
`run` fixes the alias bootstrap branch; `check_frame` defaults to the fixed v2
verifier. The historical `complete_git_sources` and default `bootstrap_collect`
remain v1 for their original direct units. Explicit `_legacy` frame checking is
not used by production. No schema-based automatic fallback is performed.
The existing collector-v3 captures only commit/tree objects with its original
deadline, count and byte limits. No alias or target blob is fetched by Git.

Authentication covers each complete metadata-selected package tree and only
authenticated alias-reachable target files/subtrees and required ancestor trees
at the same locked commit. Raw readlink bytes must hash to the authenticated
120000 tree entry. Targets must be real tracked regular files or directories;
chains, escapes, cycles, untracked entries and partial target trees fail closed.
Ancestor siblings and unrelated checkout trees are not collected or walked.

The `kle-sdk-msrv-git-source-v2` ancillary descriptor uses twelve exact fields.
Its package files remain regular package-relative paths; external target files
are regular absolute keys in the existing freeze maps. Alias records never enter
generic file readers or generic receipt recursion. Proof/admin hashes refer only
to the existing fixed frame filenames. Production projection rechecks the frame,
metadata, lock, collector receipt and live sources independently. Resolver success
is not an authority or a waiver. Registry and local source behavior, Windows
paths, plan/capture versions and original fixtures remain unchanged.

