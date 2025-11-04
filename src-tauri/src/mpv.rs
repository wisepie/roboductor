use anyhow::Result;
use std::process::{Child, Command};
use std::thread;
use std::time::Duration;
use tokio::io::AsyncWriteExt;

//TODO: Implement Windows pipes version of this module. UDS should work with MacOS
#[cfg(not(target_os = "windows"))]
pub mod mpv_ipc {
    use tokio::net::UnixStream;

    pub type Stream = UnixStream;

    pub async fn connect(path: &str) -> Result<UnixStream, std::io::Error> {
        UnixStream::connect(path).await
    }
    pub fn generate_path(identifier: &str) -> String {
        format!("/tmp/mpvsocket_{}", identifier)
    }
}

pub struct Mpv {
    child: Child,
    stream: mpv_ipc::Stream,
}
impl Mpv {
    pub async fn spawn() -> Result<Self> {
        //TODO: Add generate_path function to mpv_ipc and replace this path variable
        let path = mpv_ipc::generate_path("en");
        let args = [
            "--idle=yes",
            "--fs",
            "--force-window",
            "--force-media-title=MPV",
            "--no-osc",
            "--osd-level=1",
            &format!("--input-ipc-server={}", path),
            "--no-terminal",
        ];

        let mut command;
        if cfg!(target_os = "windows") {
            command = Command::new("cmd");
            command.arg("/C start mpv");
        } else {
            command = Command::new("mpv");
        }

        let child = command.args(args).spawn().expect("Error launching mpv");

        thread::sleep(Duration::from_secs(1));
        let stream = mpv_ipc::connect(&path).await?;
        Ok(Self { child, stream })
    }
    pub async fn send_command(&mut self, command: serde_json::Value) -> Result<()> {
        let mut cmd = command.to_string();
        cmd.push('\n');
        self.stream.write_all(cmd.as_bytes()).await?;
        Ok(())
    }
    pub async fn load_file(&mut self, path: &str) -> Result<()> {
        self.send_command(serde_json::json!({
            "command": ["loadfile", path]
        }))
        .await
    }
}
#[tauri::command]
pub async fn spawn_mpv() -> Result<(), String> {
    Mpv::spawn().await.unwrap();
    Ok(())
}
