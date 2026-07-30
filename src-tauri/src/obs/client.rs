use anyhow::{Context, Result};
use obws::{responses::scenes::Scenes, Client};
use tokio::process::Command;
use tokio::time::{sleep, Duration};

//TODO: Add videoplayer and waiting scene fields and a type default ("no subs, subs, dub")
pub struct OBS {
    obs: Client,
    port: u16,
    password: Option<String>,
}
impl OBS {
    pub async fn connect(port: u16, password: Option<String>) -> Result<Self> {
        match Client::connect("localhost", port, password.as_deref()).await {
            Ok(obs) => Ok(Self {
                obs,
                port,
                password,
            }),
            Err(_) => {
                println!("Failed to connect to OBS websocket, attempting to launch OBS instance");
                let mut args = vec![format!("--websocket_port={}", port)];

                if let Some(pass) = &password {
                    args.push(format!("--websocket_password={}", pass));
                }
                Command::new("flatpak")
                    .arg("run")
                    .arg("com.obsproject.Studio")
                    .args(args)
                    .spawn()
                    .context("Failed to launch OBS")?;

                sleep(Duration::from_secs(5)).await;

                let obs = Client::connect("localhost", port, password.as_deref())
                    .await
                    .context("Failed to connect to OBS WebSocket after launch")?;

                Ok(Self {
                    obs,
                    port,
                    password,
                })
            }
        }
    }
    pub async fn connect_default() -> Result<Self> {
        let port: u16 = 4455;
        let password: Option<String> = None;
        match OBS::connect(port, password.clone()).await {
            Ok(obs) => Ok(obs),
            Err(e) => Err(e.into()),
        }
    }
    pub async fn switch_scene(&self, scene_name: &str) -> Result<()> {
        self.obs
            .scenes()
            .set_current_program_scene(scene_name)
            .await?;
        Ok(())
    }
    pub async fn start_streaming(&self) -> Result<()> {
        self.obs.streaming().start().await?;

        Ok(())
    }

    pub async fn stop_streaming(&self) -> Result<()> {
        self.obs.streaming().stop().await?;
        Ok(())
    }

    pub async fn get_scenes(&self) -> Result<Scenes> {
        let scenes = self.obs.scenes().list().await?;
        Ok(scenes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[tokio::test]
    pub async fn test_obs() -> Result<()> {
        dotenvy::dotenv().ok();

        let port: u16 = env::var("OBS_PORT")?.parse()?;
        let password = env::var("OBS_PASS").unwrap_or("".into());
        let obs = OBS::connect(port, Some(password)).await?;
        let x = obs.get_scenes().await?;
        x.scenes.iter().for_each(|x| println!("{}", x.index));
        Ok(())
    }
}
