mod capture;

use super::operational_cli::CliOptions;

pub(super) fn capture_profile(options: &CliOptions) -> Result<(), String> {
    capture::capture_profile(options)
}
