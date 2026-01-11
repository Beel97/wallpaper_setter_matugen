
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Config {
    pub wallpaper_dirs: Vec<PathBuf>,
}

pub fn get_config_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let project_dirs = directories::ProjectDirs::from("com", "YourName", "WallpaperSetter")
        .ok_or("Could not find project directories")?;
    let config_dir = project_dirs.config_dir();
    fs::create_dir_all(config_dir)?;
    Ok(config_dir.join("config.toml"))
}

pub fn load_config() -> Result<Config, Box<dyn std::error::Error>> {
    let config_path = get_config_path()?;
    let config: Config = if config_path.exists() {
        let toml_string = fs::read_to_string(config_path)?;
        toml::from_str(&toml_string)?
    } else {
        let default_config = Config::default();
        let toml_string = toml::to_string(&default_config)?;
        fs::write(&config_path, toml_string)?;
        default_config
    };

    Ok(config)
}

#[allow(dead_code)]
pub fn save_config(config: &Config) -> Result<(), Box<dyn std::error::Error>> {
    let config_path = get_config_path()?;
    let toml_string = toml::to_string(config)?;
    fs::write(config_path, toml_string)?;
    Ok(())
}

