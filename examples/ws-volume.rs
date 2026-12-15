use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::{env, error::Error, time::Duration};
use tokio::time::{sleep, timeout};
use tokio_tungstenite::{connect_async, tungstenite::Message};

const USAGE: &str = "mise run ws:once set|adjust sortie dB\n\
mise run ws:loop set sortie début fin [pause_ms]\n\
mise run ws:loop adjust sortie delta répétitions [pause_ms]";
const TIMEOUT: Duration = Duration::from_secs(5);

fn levels(action: &str, db: i16, last: Option<i16>) -> Result<Vec<i16>, &'static str> {
    match action {
        "adjust" if db != 0 && (-100..=100).contains(&db) => {
            let count = last.unwrap_or(1);
            if !(1..=100).contains(&count) {
                return Err("1 à 100 répétitions");
            }
            Ok(vec![db; count as usize])
        }
        "set" if (-100..=0).contains(&db) => {
            let end = last.unwrap_or(db);
            if !(-100..=0).contains(&end) {
                return Err("Cible hors plage (-100 à 0 dB)");
            }
            let step = (end - db).signum();
            Ok((0..=(end - db).abs()).map(|i| db + i * step).collect())
        }
        _ => Err(USAGE),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [mode, action, output, db, rest @ ..] = args.as_slice() else {
        return Err(USAGE.into());
    };
    if !matches!((mode.as_str(), rest.len()), ("once", 0) | ("loop", 1..=2))
        || !matches!(
            output.as_str(),
            "monitors12"
                | "headphones1"
                | "headphones2"
                | "line34"
                | "line56"
                | "line78"
                | "line910"
        )
    {
        return Err(USAGE.into());
    }
    let values = levels(
        action,
        db.parse()?,
        rest.first().map(|n| n.parse()).transpose()?,
    )?;
    let pause = rest
        .get(1)
        .map(|n| n.parse::<u64>())
        .transpose()?
        .unwrap_or(0);
    if pause > 60000 {
        return Err("Pause maximale : 60000 ms".into());
    }
    let (mut socket, _) = timeout(TIMEOUT, connect_async("ws://127.0.0.1:8280/ws")).await??;
    let mut pending = Vec::new();
    for (i, db) in values.iter().enumerate() {
        let id = i + 1;
        let request = json!({"id":id, "action":action, "output":output, "db":db});
        let label = if action == "set" && *db == -100 {
            "-∞".to_owned()
        } else {
            db.to_string()
        };
        println!("→ [{id}] {action} {output} db={label}");
        timeout(
            TIMEOUT,
            socket.send(Message::Text(request.to_string().into())),
        )
        .await??;
        pending.push(id);
        if action == "set" && pause == 0 && id < values.len() {
            continue;
        }
        while !pending.is_empty() {
            let frame = timeout(TIMEOUT, socket.next())
                .await?
                .ok_or("Connexion fermée")??;
            let Message::Text(text) = frame else {
                if frame.is_close() {
                    return Err("Connexion fermée".into());
                }
                continue;
            };
            println!("← {text}");
            let reply: Value = serde_json::from_str(&text)?;
            let index = pending
                .iter()
                .position(|&id| reply["id"] == id)
                .ok_or("Réponse inattendue")?;
            pending.swap_remove(index);
            if !matches!(
                reply["status"].as_str(),
                Some("sent" | "unchanged" | "limit" | "superseded")
            ) {
                return Err("Commande refusée".into());
            }
        }
        if pause > 0 && id < values.len() {
            sleep(Duration::from_millis(pause)).await;
        }
    }
    socket.close(None).await?;
    Ok(())
}

#[test]
fn validates_entire_sequence_before_connecting() {
    assert_eq!(levels("set", -60, Some(-62)).unwrap(), [-60, -61, -62]);
    assert_eq!(levels("set", -62, Some(-60)).unwrap(), [-62, -61, -60]);
    assert_eq!(levels("set", -60, None).unwrap(), [-60]);
    assert_eq!(levels("adjust", -1, Some(2)).unwrap(), [-1, -1]);
    assert!(levels("set", -60, Some(1)).is_err());
    assert!(levels("adjust", 0, None).is_err());
    assert!(levels("adjust", 1, Some(101)).is_err());
}
