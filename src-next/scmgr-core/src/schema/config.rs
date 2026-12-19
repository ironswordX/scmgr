use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Game {
    pub path: PathBuf,
    pub gamemode: bool,
    pub wine: GameWine,
    pub proton: GameProton,
    pub graphics: GameGraphics,
}
impl Default for Game {
    fn default() -> Self {
        Self {
            path: "~/Games/star-citizen/".into(),
            gamemode: false,
            wine: GameWine::default(),
            proton: GameProton::default(),
            graphics: GameGraphics::default(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GameWine {
    pub runner: String,
    pub dxvk_async: bool,
}
impl Default for GameWine {
    fn default() -> Self {
        Self {
            runner: "lug-wine".into(),
            dxvk_async: false,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GameProton {
    pub enabled: bool,
    pub runner: String,
    pub fixes: String,
    pub sync: String,
    pub renderer: GameProtonRenderer,
}
impl Default for GameProton {
    fn default() -> Self {
        Self {
            enabled: false,
            runner: String::new(),
            fixes: "starcitizen".into(),
            sync: "ntsync".into(),
            renderer: GameProtonRenderer::default(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GameProtonRenderer {
    pub opengl: bool,
}
impl Default for GameProtonRenderer {
    fn default() -> Self {
        Self { opengl: false }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GameGraphics {
    pub shaders: GameGraphicsShaders,
}
impl Default for GameGraphics {
    fn default() -> Self {
        Self {
            shaders: GameGraphicsShaders::default(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GameGraphicsShaders {
    pub cache_size: String,
}
impl Default for GameGraphicsShaders {
    fn default() -> Self {
        Self {
            cache_size: "10G".into(),
        }
    }
}