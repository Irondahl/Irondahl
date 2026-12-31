use std::fs;
use std::io::{self, Write};

use atomic_write_file::AtomicWriteFile;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

const SETTINGS_FILE_NAME: &str = "graphics_settings.json";

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum EnvironmentDetail {
    Low,
    #[default]
    Medium,
    High,
}

impl EnvironmentDetail {
    pub(crate) const fn detail_limit(self) -> usize {
        match self {
            Self::Low => 64,
            Self::Medium => 128,
            Self::High => 256,
        }
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
        }
    }
}

#[derive(Resource, Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub(crate) struct GraphicsSettings {
    environment_detail: EnvironmentDetail,
}

impl Default for GraphicsSettings {
    fn default() -> Self {
        Self {
            environment_detail: EnvironmentDetail::Medium,
        }
    }
}

impl GraphicsSettings {
    pub(crate) fn load() -> Self {
        match fs::read(settings_path()) {
            Ok(data) => match serde_json::from_slice::<Self>(&data) {
                Ok(settings) => settings,
                Err(error) => {
                    warn!("Could not read graphics settings; using defaults: {error}");
                    Self::default()
                }
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => Self::default(),
            Err(error) => {
                warn!("Could not load graphics settings; using defaults: {error}");
                Self::default()
            }
        }
    }

    pub(crate) fn save(&self) -> io::Result<()> {
        let data = serde_json::to_vec_pretty(self).map_err(|error| {
            io::Error::other(format!("could not serialize graphics settings: {error}"))
        })?;
        let mut file = AtomicWriteFile::open(settings_path())?;
        file.write_all(&data)?;
        file.commit()
    }

    pub(crate) fn environment_detail(self) -> EnvironmentDetail {
        self.environment_detail
    }

    pub(crate) fn environment_detail_limit(self) -> usize {
        self.environment_detail.detail_limit()
    }

    pub(crate) fn set_environment_detail(&mut self, detail: EnvironmentDetail) -> bool {
        if self.environment_detail == detail {
            return false;
        }
        self.environment_detail = detail;
        true
    }
}

fn settings_path() -> std::path::PathBuf {
    crate::game_paths::GamePaths::get()
        .config_dir
        .join(SETTINGS_FILE_NAME)
}

pub(crate) fn install(app: &mut App) {
    app.insert_resource(GraphicsSettings::load());
}
