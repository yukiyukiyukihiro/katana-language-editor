use super::support::{Fixture, TestResult};
use crate::SaveStage;
use std::{fs, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Settings,
    Global,
    V2,
}

pub const TARGETS: [Target; 3] = [Target::Settings, Target::Global, Target::V2];

impl Target {
    pub fn path(self, f: &Fixture) -> PathBuf {
        match self {
            Self::Settings => f.path("settings/settings.json"),
            Self::Global => f.global_file.clone(),
            Self::V2 => f.session_path(),
        }
    }

    pub fn stage(self) -> SaveStage {
        match self {
            Self::Settings => SaveStage::SettingsWrite,
            Self::Global => SaveStage::GlobalWrite,
            Self::V2 => SaveStage::V2Write,
        }
    }

    pub fn collide(self, f: &mut Fixture, mkdir: bool) -> TestResult {
        if self == Self::Global && mkdir {
            return global_mkdir_collision(f);
        }
        let path = self.path(f);
        if path.is_file() {
            fs::remove_file(&path)?;
        }
        let parent = path.parent().ok_or("collision parent")?;
        if mkdir {
            if parent.is_dir() {
                fs::remove_dir(parent)?;
            }
            fs::write(parent, b"directory blocker")?;
        } else {
            fs::create_dir_all(parent)?;
            fs::create_dir(&path)?;
        }
        Ok(())
    }

    pub fn recover(self, f: &Fixture, mkdir: bool) -> TestResult {
        if self == Self::Global && mkdir {
            fs::remove_file(f.path("global/blocker"))?;
            fs::create_dir_all(f.path("global/blocker/missing"))?;
            return Ok(());
        }
        let path = self.path(f);
        if mkdir {
            let parent = path.parent().ok_or("recovery parent")?;
            fs::remove_file(parent)?;
            fs::create_dir_all(parent)?;
        } else {
            fs::remove_dir(path)?;
        }
        Ok(())
    }

    pub fn assert_blocked(self, f: &Fixture, mkdir: bool) -> TestResult {
        let path = self.path(f);
        if !mkdir {
            assert!(path.is_dir());
        } else if self == Self::Global {
            assert_eq!(fs::read(f.path("global/blocker"))?, b"ancestor blocker");
        } else {
            let parent = path.parent().ok_or("blocker parent")?;
            assert_eq!(fs::read(parent)?, b"directory blocker");
        }
        Ok(())
    }
}

fn global_mkdir_collision(f: &mut Fixture) -> TestResult {
    f.global_file = f.path("global/blocker/missing/workspace.json");
    f.store = crate::AppGroupStore::new(f.path("settings/settings.json"), f.global_file.clone());
    fs::write(f.path("global/blocker"), b"ancestor blocker")?;
    assert!(!f.path("global/blocker/missing").exists());
    Ok(())
}
