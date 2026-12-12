use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct Settings {
    pub close_to_tray: bool,
    pub suspend_on_hide: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            close_to_tray: true,
            suspend_on_hide: true,
        }
    }
}

pub fn load(path: &Path) -> Settings {
    let Ok(contents) = fs::read_to_string(path) else {
        return Settings::default();
    };

    serde_json::from_str(&contents).unwrap_or_default()
}

pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let contents = serde_json::to_string_pretty(settings)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let temporary_path: PathBuf = path.with_extension("json.tmp");

    fs::write(&temporary_path, format!("{contents}\n"))?;
    fs::rename(temporary_path, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_close_to_tray() {
        assert!(Settings::default().close_to_tray);
    }

    #[test]
    fn loads_partial_settings_with_defaults() {
        let settings: Settings = serde_json::from_str("{}").expect("valid settings");
        assert!(settings.close_to_tray);
    }

    #[test]
    fn saves_and_loads_settings() {
        let path = std::env::temp_dir().join(format!(
            "emus-wrapper-settings-test-{}.json",
            std::process::id()
        ));
        let settings = Settings {
            close_to_tray: false,
            suspend_on_hide: false,
        };

        save(&path, &settings).expect("save settings");
        assert!(!load(&path).close_to_tray);
        assert!(!load(&path).suspend_on_hide);
        let _ = fs::remove_file(path);
    }
}
