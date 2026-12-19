use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::RwLockReadGuard;
use portable_pty::CommandBuilder;
use crate::tools::pty;

// config
use crate::schema::config as config_schema;
use crate::config::{config_get, config_load_state};

// runners
use crate::runners;

// device info
use crate::device::{gpu_info};

pub async fn launch() -> Result<(), Box<dyn std::error::Error>> {
    if !config_load_state() {
        // the config isn't loaded and we shouldn't continue.
        return Err(std::io::Error::other("Configuration has not yet been loaded.").into())
    }

    let launch_config: RwLockReadGuard<config_schema::Game> = config_get()?;

    let mut env: HashMap<String, String> = HashMap::new();
    
    // global variables, these should be applied reguardless
    env.insert("WINEPREFIX".into(), launch_config.path.display().to_string());
    
    if gpu_info()?.iter().any(|gpu| gpu.vendor.eq_ignore_ascii_case("NVIDIA")) {
        // NVIDIA shader settings.
        let shader_size_raw = launch_config.graphics.shaders.cache_size
            .trim()
            .to_lowercase();

        let shader_size = if !shader_size_raw.is_empty() {
            let (value, multiplier) = match shader_size_raw.chars().last() {
                Some('g') => (&shader_size_raw[..shader_size_raw.len() - 1], 1024_f64.powi(3)),
                Some('m') => (&shader_size_raw[..shader_size_raw.len() - 1], 1024_f64.powi(2)),
                _ => ("", 0.0),
            };
            if multiplier != 0.0 {
                match value.parse::<f64>() {
                    Ok(size) if size.is_finite() && size >= 0.0 => {
                        Some((size * multiplier) as u64)
                    }
                    _ => None,
                }
            } else { None }
        } else { None };

        // Avoid clearing cache when restarting the game
        env.insert("__GL_SHADER_DISK_CACHE".into(), "1".into());
        env.insert("__GL_SHADER_DISK_CACHE_SKIP_CLEANUP".into(), "1".into());
        env.insert(
            "__GL_SHADER_DISK_CACHE_PATH".into(),
            launch_config.path.join("shader_cache").to_string_lossy().into_owned(),
        );

        // Prevent downloading AMD FSR drivers when we're clearly running a non-AMD GPU
        env.insert("PROTON_FSR4_UPGRADE".into(), "1".into());

        if let Some(size) = shader_size {
            env.insert("__GL_SHADER_DISK_CACHE_SIZE".into(), size.to_string());
        }
    }

    env.insert(
        "MESA_SHADER_CACHE_DIR".into(),
        launch_config.path.join("shader_cache").to_string_lossy().into_owned(),
    );
    env.insert(
        "MESA_SHADER_CACHE_MAX_SIZE".into(),
        launch_config.graphics.shaders.cache_size.clone(),
    );

    if launch_config.proton.enabled {
        todo!()
    }
    else {
        if launch_config.wine.dxvk_async { env.insert("DXVK_ASYNC".into(), "1".into()); };
        // TODO: add proper runner spec
    }

    let runner: PathBuf = runners::wine::wine_runner_path(&launch_config.path, &launch_config.wine.runner);
    let mut cmd = CommandBuilder::new(&runner);
    cmd.arg(r"C:\Program Files\Roberts Space Industries\RSI Launcher\RSI Launcher.exe");
    for (key, value) in env {
        cmd.env(key, value)
    }

    pty::execute(cmd)?;
    
    Ok(())
}