use anyhow::Result;
use serde::Deserialize;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::time::{sleep, Duration};

pub struct MPV {
    child: Child,
    stream: ipc::IpcStream,
    path: String,
}
impl MPV {
    pub async fn spawn(id: &str) -> Result<Self> {
        let path = ipc::generate_ipc_path(id);
        let args = [
            "--idle=yes",
            "--fs",
            "--force-window",
            "--force-media-title=MPV",
            "--no-osc",
            "--osd-level=1",
            &format!("--input-ipc-server={}", path),
        ];
        let child = Command::new("mpv").kill_on_drop(true).args(args).spawn()?;
        sleep(Duration::from_secs(1)).await;
        let stream = ipc::connect_ipc(&path).await?;
        Ok(Self {
            child,
            stream,
            path,
        })
    }
    async fn send_command(&mut self, args: &[&str]) -> Result<()> {
        let cmd = serde_json::json!({
            "command": args,
        });

        let mut cmd = cmd.to_string();
        cmd.push('\n');
        self.stream.write_all(cmd.as_bytes()).await?;
        Ok(())
    }
    pub async fn load_file(&mut self, path: &str, mode: Option<&str>) -> Result<()> {
        self.send_command(&["loadfile", path, mode.unwrap_or("replace")])
            .await
    }
    pub async fn pause(&mut self) -> Result<()> {
        self.send_command(&["set_property", "pause", "yes"]).await
    }
    pub async fn resume(&mut self) -> Result<()> {
        self.send_command(&["set_property", "pause", "no"]).await
    }
    pub async fn wait_for_end(&mut self) -> Result<()> {
        let mut reader = BufReader::new(&mut self.stream);
        let mut line = String::new();

        loop {
            line.clear();

            let bytes = reader.read_line(&mut line).await?;
            if bytes == 0 {
                break;
            }

            match serde_json::from_str::<serde_json::Value>(&line) {
                Ok(event) => {
                    // Navigate the JSON safely: check if "event" exists and equals "end-file"
                    if event.get("event").and_then(|v| v.as_str()) == Some("end-file") {
                        println!("[MPV] Video finished");
                        break;
                    }
                }
                Err(e) => {
                    println!("[MPV] Failed to parse event: {}", e);
                }
            }
        }
        Ok(())
    }
    pub async fn get_property(&self, prop: &str) -> Result<serde_json::Value> {
        let mut stream = ipc::connect_ipc(&self.path).await?;

        let payload = serde_json::json!({
            "command": ["get_property", prop]
        });

        let mut cmd = payload.to_string();
        cmd.push('\n');
        stream.write_all(cmd.as_bytes()).await?;

        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        reader.read_line(&mut line).await?;

        let resp: serde_json::Value = serde_json::from_str(&line)?;

        Ok(resp["data"].clone())
    }
    pub async fn list_subs(&self) -> Result<Vec<MpvTrack>> {
        let data = self.get_property("track-list").await?;

        let tracks: Vec<MpvTrack> = serde_json::from_value(data)?;

        let subs = tracks
            .into_iter()
            .filter(|t| t.track_type == "sub")
            .collect();
        Ok(subs)
    }
    pub async fn list_audio(&self) -> Result<Vec<MpvTrack>> {
        let data = self.get_property("track-list").await?;
        let tracks: Vec<MpvTrack> = serde_json::from_value(data)?;

        let audio = tracks
            .into_iter()
            .filter(|t| t.track_type == "audio")
            .collect();
        Ok(audio)
    }
    pub async fn select_first_english_sub(&mut self) -> Result<()> {
        let data = self.get_property("track-list").await?;
        let tracks: Vec<MpvTrack> = serde_json::from_value(data)?;

        let mut first_sub_id = None;

        for track in tracks {
            if track.track_type == "sub" {
                if first_sub_id.is_none() {
                    first_sub_id = Some(track.id);
                }

                if let Some(lang) = &track.lang {
                    if lang.to_lowercase().starts_with("en") {
                        self.select_subs(track.id).await?;
                        return Ok(());
                    }
                }
            }
        }

        if let Some(id) = first_sub_id {
            self.select_subs(id).await?;
        }

        Ok(())
    }
    pub async fn select_subs(&mut self, num: i64) -> Result<()> {
        let id = num.to_string();
        self.send_command(&["set_property", "sid", &id]).await?;
        Ok(())
    }
}
#[derive(Debug, Deserialize)]
pub struct MpvTrack {
    pub id: i64,
    #[serde(rename = "type")]
    pub track_type: String,
    pub lang: Option<String>,
}

#[cfg(target_os = "linux")]
pub mod ipc {
    use tokio::net::UnixStream;

    pub type IpcStream = UnixStream;

    pub fn generate_ipc_path(id: &str) -> String {
        format!("/tmp/mpvsocket_{}", id)
    }

    pub async fn connect_ipc(path: &str) -> std::io::Result<IpcStream> {
        UnixStream::connect(path).await
    }
}
#[cfg(target_os = "windows")]
pub mod ipc {
    use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient};

    pub type IpcStream = NamedPipeClient;

    pub fn generate_ipc_path(id: &str) -> String {
        format!(r"\\.\pipe\mpvsocket_{}", id)
    }

    pub async fn connect_ipc(path: &str) -> std::io::Result<IpcStream> {
        ClientOptions::new().open(path)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use std::env;
    use tokio::time::{sleep, Duration};

    #[tokio::test]
    async fn test_launch() -> Result<()> {
        dotenvy::dotenv().ok();

        let path = env::var("TEST_FILE")?;

        let mut mpv = MPV::spawn("en").await?;
        mpv.load_file(&path, None).await?;

        mpv.pause().await?;

        sleep(Duration::from_secs(4)).await;
        mpv.resume().await?;
        mpv.wait_for_end().await?;

        Ok(())
    }
    #[tokio::test]
    async fn test_en_subs() -> Result<()> {
        dotenvy::dotenv().ok();
        let path = env::var("TEST_SUB")?;

        let mut mpv = MPV::spawn("en_sub").await?;
        mpv.load_file(&path, None).await?;
        sleep(Duration::from_secs(1)).await;
        mpv.select_first_english_sub().await?;

        sleep(Duration::from_secs(5)).await;

        Ok(())
    }
}
