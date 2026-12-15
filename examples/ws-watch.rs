use futures_util::{StreamExt, future::try_join_all};
use std::error::Error;
use tokio_tungstenite::{connect_async, tungstenite::Message};

async fn listen(id: usize) -> Result<(), Box<dyn Error>> {
    let (mut socket, _) = connect_async("ws://127.0.0.1:8280/ws/watch").await?;
    while let Some(frame) = socket.next().await {
        match frame? {
            Message::Text(text) => {
                let mut volumes: serde_json::Map<String, serde_json::Value> =
                    serde_json::from_str(&text)?;
                for db in volumes.values_mut() {
                    if *db == -100 {
                        *db = "-∞".into();
                    }
                }
                println!("[WS {id:02}] {}", serde_json::to_string(&volumes)?);
            }
            Message::Close(_) => break,
            _ => {}
        }
    }
    Err(format!("WS {id:02} : connexion fermée").into())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    try_join_all((1..=10).map(listen)).await?;
    Ok(())
}
