use crate::system::ProcessService;
use std::fmt;
#[cfg(test)]
use std::process::Command;
use std::process::ExitStatus;

use crate::physical_bootstrap_types::{
    ChildLaunchError, KatanAChild, KatanACommand, LaunchRequest,
};

impl fmt::Display for ChildLaunchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Command(error) => write!(formatter, "KatanA command is invalid: {error}"),
            Self::WorkspaceConfig(error) => {
                write!(
                    formatter,
                    "KatanA workspace config preparation failed: {error}"
                )
            }
            Self::Spawn(error) => write!(formatter, "KatanA child failed to start: {error}"),
            Self::Build(status) => write!(formatter, "KatanA build failed: {status}"),
            Self::Wait(error) => write!(formatter, "KatanA child wait failed: {error}"),
            Self::Kill(error) => write!(formatter, "KatanA child termination failed: {error}"),
        }
    }
}

impl std::error::Error for ChildLaunchError {}

impl KatanACommand {
    pub fn from_request(request: &LaunchRequest) -> Result<Self, ChildLaunchError> {
        request
            .prepare_workspace_config()
            .map_err(ChildLaunchError::WorkspaceConfig)?;
        let manifest_path = request.fixed_katana_root.join("Cargo.toml");
        let mut build_command = ProcessService::create_command("cargo");
        build_command
            .arg("build")
            .arg("--manifest-path")
            .arg(&manifest_path)
            .arg("-p")
            .arg("katana-ui")
            .arg("--bin")
            .arg("KatanA")
            .current_dir(request.fixed_katana_root())
            .env("CARGO_TARGET_DIR", &request.target_dir);
        let mut command = ProcessService::create_command(katana_binary_path(request));
        command
            .current_dir(request.fixed_katana_root())
            .env("KATANA_CONFIG_DIR", &request.config_dir);
        Ok(Self {
            build_command,
            command,
        })
    }

    pub fn spawn(mut self) -> Result<KatanAChild, ChildLaunchError> {
        let build_status = self
            .build_command
            .status()
            .map_err(ChildLaunchError::Spawn)?;
        if !build_status.success() {
            return Err(ChildLaunchError::Build(build_status));
        }
        let child = self.command.spawn().map_err(ChildLaunchError::Spawn)?;
        Ok(KatanAChild { child })
    }

    #[cfg(test)]
    fn command(&self) -> &Command {
        &self.command
    }

    #[cfg(test)]
    fn build_command(&self) -> &Command {
        &self.build_command
    }
}

fn katana_binary_path(request: &LaunchRequest) -> std::path::PathBuf {
    let binary = if cfg!(windows) {
        "KatanA.exe"
    } else {
        "KatanA"
    };
    request.target_dir.join("debug").join(binary)
}

impl KatanAChild {
    pub(crate) fn process_id(&self) -> u32 {
        self.child.id()
    }

    pub fn try_wait(&mut self) -> Result<Option<ExitStatus>, ChildLaunchError> {
        self.child.try_wait().map_err(ChildLaunchError::Wait)
    }

    pub fn wait(mut self) -> Result<ExitStatus, ChildLaunchError> {
        self.child.wait().map_err(ChildLaunchError::Wait)
    }

    pub fn terminate(&mut self) -> Result<(), ChildLaunchError> {
        self.child.kill().map_err(ChildLaunchError::Kill)
    }
}

#[cfg(test)]
#[path = "physical_bootstrap_tests.rs"]
mod tests;
