use anyhow::{Context, Result};
use keyring_core::Entry;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const SERVICE: &str = "roboductor";

#[derive(Serialize, Deserialize, Default)]
pub struct Config {
    path: PathBuf,
    google_creds_path: Option<String>,
    radarr: Option<RadarrConfig>,
    obs: Option<ObsConfig>,
    #[serde(skip)]
    dinkdonk_api_key: Option<String>,
    #[serde(skip)]
    dgg_auth_token: Option<String>,
}
impl Config {
    pub fn load_config(path: &PathBuf) -> Self {
        let mut config: Config = std::fs::read_to_string(path)
            .map(|x| serde_json::from_str(&x).unwrap_or_default())
            .unwrap_or_default();
        config.load_secrets();
        config.path = path.clone();

        config
    }
    pub fn load_secrets(&mut self) {
        if let Some(ref mut radarr) = self.radarr {
            radarr.api_key = Self::get_secret("radarr_api_key");
        }
    }
    pub fn save_file(&self) -> Result<()> {
        std::fs::write(&self.path, serde_json::to_string_pretty(&self)?)?;
        Ok(())
    }
    fn secret_keys() -> &'static [&'static str] {
        &["dinkdonk_api_key", "dgg_auth_token", "radarr_api_key"]
    }
    fn get_secret(key: &str) -> Option<String> {
        Entry::new(SERVICE, key)
            .ok()
            .and_then(|entry| entry.get_password().ok())
    }
    pub fn store_secret(key: &str, value: &str) -> Result<()> {
        Entry::new(SERVICE, key)?
            .set_password(value)
            .context("Error when saving secret")
    }

    pub fn delete_secret(key: &str) -> Result<()> {
        Entry::new(SERVICE, key)?
            .delete_credential()
            .context("Error while deleting secret")
    }
}

#[derive(Deserialize, Serialize, Default)]
pub struct RadarrConfig {
    url: String,
    port: Option<u64>,
    #[serde(skip)]
    api_key: Option<String>,
}
#[derive(Deserialize, Serialize, Default)]
pub struct ObsConfig {
    port: u16,
    #[serde(skip)]
    password: Option<String>,
}
