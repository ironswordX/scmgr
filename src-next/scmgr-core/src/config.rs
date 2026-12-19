use crate::schema::config as config_schema;

use dirs;

use std::fs;
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock, RwLockReadGuard, RwLockWriteGuard};

static CONFIG: OnceLock<RwLock<config_schema::Game>> = OnceLock::new();

pub fn config_load(path: Option<PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
    let config_path = path.unwrap_or_else(|| {
        dirs::home_dir()
            .expect("Could not determine home directory")
            .join(".config/scmgr.toml")
    });

    let config = if !config_path.exists() {
        let default_config = config_schema::Game::default();
        let contents = toml::to_string_pretty(&default_config)?;
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&config_path, contents)?;
        default_config
    } else {
        let contents = fs::read_to_string(config_path)?;
        toml::from_str(&contents)?
    };

    CONFIG.set(RwLock::new(config))
        .map_err(|_| "Configuration already initialized")?;

    Ok(())
}

pub fn config_load_state() -> bool {
    CONFIG.get().is_some()
}
pub fn config_get() -> Result<RwLockReadGuard<'static, config_schema::Game>, Box<dyn std::error::Error>> {
    Ok(CONFIG.get().ok_or("Configuration not initialized")?.read()?)
}
pub fn config_get_mut() -> Result<RwLockWriteGuard<'static, config_schema::Game>, Box<dyn std::error::Error>> {
    Ok(CONFIG.get().ok_or("Configuration not initialized")?.write()?)
}