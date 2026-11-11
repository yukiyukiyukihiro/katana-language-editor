#[path = "workspace_projection_candidate/dispatch.rs"]
mod dispatch;
#[path = "workspace_projection_candidate/fixture.rs"]
mod fixture;
#[path = "workspace_projection_candidate/io.rs"]
mod io;
#[path = "workspace_projection_candidate/lifecycle.rs"]
mod lifecycle;
#[path = "workspace_projection_candidate/positive.rs"]
mod positive;
#[path = "workspace_projection_candidate/root.rs"]
mod root;
#[path = "workspace_projection_candidate/root_actions.rs"]
mod root_actions;
#[path = "workspace_projection_candidate/stale.rs"]
mod stale;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
#[cfg(all(target_os = "macos", feature = "native-acceptance"))]
#[path = "workspace_projection_candidate/native_clipboard.rs"]
mod native_clipboard;
#[cfg(all(target_os = "macos", feature = "native-acceptance"))]
#[path = "workspace_projection_candidate/native_copy.rs"]
mod native_copy;
#[path = "workspace_projection_candidate/native_frames.rs"]
mod native_frames;
#[path = "workspace_projection_candidate/native_lock.rs"]
mod native_lock;
#[cfg(all(target_os = "macos", feature = "native-acceptance"))]
#[path = "workspace_projection_candidate/native_paths.rs"]
mod native_paths;
#[path = "workspace_projection_candidate/native_policy.rs"]
mod native_policy;
#[cfg(all(target_os = "macos", feature = "native-acceptance"))]
#[path = "workspace_projection_candidate/native_runtime.rs"]
mod native_runtime;

#[path = "workspace_projection_candidate/public_status_root.rs"]
mod public_status_root;
#[path = "workspace_projection_candidate/public_tab_root.rs"]
mod public_tab_root;
