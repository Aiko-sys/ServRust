use config::{Config, File};
use serde::Deserialize;

use crate::PROD_MODE;

#[derive(Debug, Deserialize)]
pub struct Settings {
    pub network: NetworkSettings,
}

#[derive(Debug, Deserialize)]
pub struct NetworkSettings {
    pub ip_range: String,
}

impl Settings {
    pub fn new() -> Self {
        let path = if PROD_MODE {
            "/etc/covil/core/Config.toml" 
        } else {
            "Config.toml"
        };
        Config::builder()
            .add_source(File::with_name(path))
            .build()
            .unwrap()
            .try_deserialize()
            .unwrap()
    }
}