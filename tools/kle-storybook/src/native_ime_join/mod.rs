mod checks;
mod glyph_pixels;
mod invocation;
mod io;
mod platform_files;
mod producer;
mod schema;
#[cfg(test)]
mod tests;
mod verifier;

pub(crate) use invocation::NativeImeJoin;

pub(super) const PLATFORMS: [&str; 3] = ["macos", "windows", "linux"];
pub(super) const WINDOW: &str = "window-observation.json";
pub(super) const TRANSCRIPT: &str = "os-transcript.json";
pub(super) const KUC_ARTIFACT: &str = "native-ime-evidence-artifact.json";
pub(super) const KUC_EXPECTATIONS: &str = "native-ime-verification-expectations.json";
pub(super) const PNG: &str = "native-frame.png";
pub(super) const MANIFEST: &str = "native-frame.manifest.json";
pub(super) const INDEX_SCHEMA: &str = "kle-native-ime-trusted-index-v1";
pub(super) const WINDOW_SCHEMA: &str = "kle-native-window-observation-v1";
pub(super) const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;
