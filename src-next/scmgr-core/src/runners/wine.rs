use std::path::{Path, PathBuf};

pub fn wine_runner_path(gamedir: &Path, runner: &String) -> PathBuf {
    gamedir.join("wine_runners").join(runner).join("bin").join("wine")
}