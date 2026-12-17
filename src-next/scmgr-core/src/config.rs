use crate::schema::config as config_schema;

use dirs;
use std::fs;
use std::path::PathBuf;
use std::sync::{LazyLock, RwLock};

pub static CONFIG: LazyLock<RwLock<config_schema::Game>> =
    LazyLock::new(|| RwLock::new(
        load_config(None).expect("Failed to load configuration")
    ));

pub fn load_config(path: Option<PathBuf>) -> Result<config_schema::Game, Box<dyn std::error::Error>> {
    let config_path = path.unwrap_or_else(|| {
        dirs::home_dir()
            .expect("Could not determine home directory")
            .join(".config/scmgr.toml")
    });
    if !config_path.exists() {
        let default_config = config_schema::Game::default();
        let contents = toml::to_string_pretty(&default_config)?;
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&config_path, contents)?;
        return Ok(default_config);
    }
    let contents = fs::read_to_string(config_path)?;
    let config = toml::from_str(&contents)?;
    Ok(config)
}