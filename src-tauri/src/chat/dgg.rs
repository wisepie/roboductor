use anyhow::Result;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast::Sender;
use tokio_tungstenite::connect_async;

const URL: [&str; 4] = [
    "wss://chat.destiny.gg/ws",
    "wss://chat.omniliberal.dev/ws",
    "wss://chat.strims.gg/ws",
    "wss://chat2.strims.gg/ws",
];

pub async fn connect(tx: Sender<DGGMSG>) -> Result<()> {
    let (stream, _) = connect_async(URL[0]).await?;
    let (_, mut read) = stream.split();

    while let Some(msg) = read.next().await {
        let msg = msg?;

        if !msg.is_text() {
            continue;
        }
        let msg = msg.into_text()?;

        if let Some((prefix, json)) = msg.split_once(" ") {
            if prefix == "MSG" {
                let json: DGGMSG = serde_json::from_str(json)?;

                tx.send(json)?;
            }
        }
    }

    Ok(())
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct DGGMSG {
    data: String,
    features: Vec<String>,
    nick: String,
    roles: Vec<String>,
}
#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use anyhow::Result;
    use tokio::{sync::broadcast, time::timeout};

    #[tokio::test]
    async fn test_dgg() -> Result<()> {
        rustls::crypto::aws_lc_rs::default_provider()
            .install_default()
            .ok();
        let (tx, mut rx) = broadcast::channel(10);
        let _handle = tokio::spawn(async move {
            let _result = timeout(Duration::from_secs(45), connect(tx)).await;
        });
        let x = rx.recv().await?;
        println!("{}: {}", x.nick, x.data);
        Ok(())
    }
}
