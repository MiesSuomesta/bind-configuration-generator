use std::fs;
use anyhow::{Context, Result};

use crate::config::Config;

pub fn load_config(path: &str) -> Result<Config> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read config file: {}", path))?;

    let cfg: Config = toml::from_str(&content)
        .with_context(|| format!("Failed to parse TOML in {}", path))?;

    Ok(cfg)
}
