use anyhow::Result;
use reqwest::Client;

use crate::media::base::{build_client, build_url};

pub struct Radarr {
    client: Client,
    base_url: String,
}
impl Radarr {
    pub fn new(url: &str, port: Option<u64>, api_key: &str) -> Result<Self> {
        Ok(Self {
            client: build_client(api_key)?,
            base_url: build_url(url, port),
        })
    }
    pub async fn test_connection(&self) -> Result<()> {
        let url = format!("{}/api/v3/system/status", self.base_url);

        let response = self.client.get(&url).send().await?;

        response.error_for_status()?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use std::env;

    #[tokio::test]
    pub async fn test_radarr() -> Result<()> {
        dotenvy::dotenv().ok();

        let url = env::var("RADARR_URL")?;
        let port = env::var("RADARR_PORT").ok().and_then(|s| s.parse().ok());
        let api_key = env::var("RADARR_API")?;

        let radarr = Radarr::new(&url, port, &api_key)?;
        radarr.test_connection().await?;

        Ok(())
    }
}
