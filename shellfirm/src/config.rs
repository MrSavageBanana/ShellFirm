//! Manage the app configuration by creating, deleting and modify the
//! configuration

use std::fmt;

use anyhow::{bail, Result as AnyResult};
use serde_derive::{Deserialize, Serialize};
use strum::EnumIter;

use crate::checks;

pub const DEFAULT_CHALLENGE: Challenge = Challenge::Math;

/// The user challenge when user need to confirm the command.
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, EnumIter)]
pub enum Challenge {
    /// Math challenge.
    Math,
    /// Only enter will approve the command.
    Enter,
    /// only yes typing will approve the command.
    Yes,
}

#[derive(Debug)]
/// describe configuration folder
pub struct Config {
    /// Configuration folder path.
    pub root_folder: String,
    /// config file.
    pub setting_file_path: String,
}

/// Describe the configuration yaml
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Settings {
    /// Type of the challenge.
    pub challenge: Challenge,
    /// List of all include files
    pub includes: Vec<String>,
    /// List of all ignore checks
    pub ignores_patterns_ids: Vec<String>,
    /// List of pattens id to prevent
    pub deny_patterns_ids: Vec<String>,
}

impl fmt::Display for Challenge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Math => write!(f, "Math"),
            Self::Enter => write!(f, "Enter"),
            Self::Yes => write!(f, "Yes"),
        }
    }
}

impl Default for Challenge {
    fn default() -> Self {
        DEFAULT_CHALLENGE
    }
}

impl Challenge {
    /// Convert challenge string to enum
    ///
    /// # Errors
    /// when the given challenge string is not supported
    pub fn from_string(str: &str) -> AnyResult<Self> {
        match str.to_lowercase().as_str() {
            "math" => Ok(Self::Math),
            "enter" => Ok(Self::Enter),
            "yes" => Ok(Self::Yes),
            _ => bail!("given challenge name not found"),
        }
    }
}

impl Config {
    /// Get application setting config.
    ///
    /// # Errors
    ///
    /// Will return `Err` error return on load/save config
    pub fn new(_path: Option<&str>) -> AnyResult<Self> {
        // No file operations - settings are hardcoded
        Ok(Self {
            root_folder: String::new(),
            setting_file_path: String::new(),
        })
    }

    /// Convert user settings yaml to struct.
    ///
    /// # Errors
    ///
    /// Will return `Err` has an error when loading the config file
    pub fn get_settings_from_file(&self) -> AnyResult<Settings> {
        // Hardcoded settings - all checks enabled, all denied
        Ok(Settings {
            challenge: Challenge::Math, // Doesn't matter, we always deny
            includes: vec!["my-blocks".to_string()],
            ignores_patterns_ids: vec![],
            deny_patterns_ids: vec![], // Empty because we auto-deny everything
        })
    }
}

impl Settings {
    /// Return list of active patterns by user groups
    ///
    /// # Errors
    ///
    /// Will return `Err` when could not load config file
    pub fn get_active_checks(&self) -> AnyResult<Vec<checks::Check>> {
        Ok(checks::get_all()?
            .iter()
            .filter(|&c| self.includes.contains(&c.from))
            .filter(|&c| !self.ignores_patterns_ids.contains(&c.id))
            .cloned()
            .collect::<Vec<_>>())
    }

    #[must_use]
    pub const fn get_active_groups(&self) -> &Vec<String> {
        &self.includes
    }
}

#[cfg(test)]
mod test_settings {
    use insta::assert_debug_snapshot;
    use tempdir::TempDir;

    use super::*;

    fn initialize_config_folder(temp_dir: &TempDir) -> Config {
        let temp_dir = temp_dir.path().join("app");
        Config::new(Some(&temp_dir.display().to_string())).unwrap()
    }

    #[test]
    fn can_get_active_checks() {
        let temp_dir = TempDir::new("config-app").unwrap();
        let config = initialize_config_folder(&temp_dir);
        assert_debug_snapshot!(config
            .get_settings_from_file()
            .unwrap()
            .get_active_checks()
            .is_ok());
        temp_dir.close().unwrap();
    }

    #[test]
    fn can_get_settings_from_file() {
        let temp_dir = TempDir::new("config-app").unwrap();
        let config = initialize_config_folder(&temp_dir);
        assert_debug_snapshot!(config.get_settings_from_file().unwrap().get_active_groups());
        temp_dir.close().unwrap();
    }
}
