use futures_util::{SinkExt, StreamExt};
use std::{process::Command, time::Duration};
use tokio::{net::TcpListener, time::timeout};
use tokio_tungstenite::{accept_async, tungstenite::Message};

#[tokio::test]
async fn volume_commands_target_each_output() {
    for (name, initial_ids, output_ids) in [
        (
            "monitors12",
            vec![[0x13, 0x93, 0, 0]],
            vec![[0x13, 0x93, 0, 0]],
        ),
        (
            "headphones1",
            vec![[0x13, 0x88, 0, 15]],
            vec![[0x13, 0x88, 0, 15], [0x13, 0x88, 0, 11]],
        ),
        (
            "headphones2",
            vec![[0x13, 0x88, 0, 13]],
            vec![[0x13, 0x88, 0, 13], [0x13, 0x88, 0, 9]],
        ),
        (
            "line34",
            vec![[0x13, 0x88, 0, 1], [0x13, 0x88, 0, 3]],
            vec![[0x13, 0x88, 0, 1], [0x13, 0x88, 0, 3]],
        ),
        (
            "line56",
            vec![[0x13, 0x88, 0, 5], [0x13, 0x88, 0, 7]],
            vec![[0x13, 0x88, 0, 5], [0x13, 0x88, 0, 7]],
        ),
        (
            "line78",
            vec![[0x13, 0x88, 0, 6], [0x13, 0x88, 0, 4]],
            vec![[0x13, 0x88, 0, 6], [0x13, 0x88, 0, 4]],
        ),
        (
            "line910",
            vec![[0x13, 0x88, 0, 2], [0x13, 0x88, 0, 0]],
            vec![[0x13, 0x88, 0, 2], [0x13, 0x88, 0, 0]],
        ),
        (
            "line12",
            vec![[0x13, 0x88, 0, 12], [0x13, 0x88, 0, 8]],
            vec![[0x13, 0x88, 0, 12], [0x13, 0x88, 0, 8]],
        ),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        let child = tokio::task::spawn_blocking(move || {
            Command::new(env!("CARGO_BIN_EXE_remote-828"))
                .args(["up", "--output", name])
                .env("MOTU_WS_URL", url)
                .output()
                .unwrap()
        });
        let (socket, _) = timeout(Duration::from_secs(5), listener.accept())
            .await
            .unwrap()
            .unwrap();
        let mut ws = accept_async(socket).await.unwrap();
        for id in &initial_ids {
            ws.send(Message::Binary([id.as_slice(), &[20]].concat().into()))
                .await
                .unwrap();
        }
        for id in &output_ids {
            let msg = timeout(Duration::from_secs(5), ws.next())
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            assert_eq!(
                msg.into_data().as_ref(),
                [id.as_slice(), &[0, 1, 19]].concat(),
                "{name}"
            );
        }
        let output = timeout(Duration::from_secs(1), child)
            .await
            .unwrap()
            .unwrap();
        assert!(
            output.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[tokio::test]
async fn mute_targets_each_supported_output() {
    for (name, id) in [
        ("monitors12", [0x13, 0x9b, 0, 0]),
        ("headphones1", [4, 4, 0, 10]),
        ("headphones2", [4, 4, 0, 12]),
        ("line34", [4, 4, 0, 2]),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        let child = tokio::task::spawn_blocking(move || {
            Command::new(env!("CARGO_BIN_EXE_remote-828"))
                .args(["--output", name, "mute"])
                .env("MOTU_WS_URL", url)
                .output()
                .unwrap()
        });
        let (socket, _) = timeout(Duration::from_secs(5), listener.accept())
            .await
            .unwrap()
            .unwrap();
        let mut ws = accept_async(socket).await.unwrap();
        let msg = timeout(Duration::from_secs(5), ws.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert_eq!(
            msg.into_data().as_ref(),
            [id.as_slice(), &[0, 1, 1]].concat(),
            "{name}"
        );
        let output = timeout(Duration::from_secs(5), child)
            .await
            .unwrap()
            .unwrap();
        assert!(output.status.success(), "{name}");
    }
}

#[tokio::test]
async fn mono_and_toggle_mute_send_the_requested_values() {
    for (command, output, id, initial, expected) in [
        ("mono-on", None, [0x13, 0x9a, 0, 0], None, 1),
        ("mono-off", None, [0x13, 0x9a, 0, 0], None, 0),
        ("toggle-mute", Some("line34"), [4, 4, 0, 2], Some(0), 1),
        ("toggle-mute", Some("line34"), [4, 4, 0, 2], Some(1), 0),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        let child = tokio::task::spawn_blocking(move || {
            let mut process = Command::new(env!("CARGO_BIN_EXE_remote-828"));
            process.arg(command).env("MOTU_WS_URL", url);
            if let Some(output) = output {
                process.args(["--output", output]);
            }
            process.output().unwrap()
        });
        let (socket, _) = timeout(Duration::from_secs(5), listener.accept())
            .await
            .unwrap()
            .unwrap();
        let mut ws = accept_async(socket).await.unwrap();
        if let Some(value) = initial {
            ws.send(Message::Binary([id.as_slice(), &[value]].concat().into()))
                .await
                .unwrap();
        }
        let msg = timeout(Duration::from_secs(5), ws.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert_eq!(
            msg.into_data().as_ref(),
            [id.as_slice(), &[0, 1, expected]].concat(),
            "{command}"
        );
        assert!(
            timeout(Duration::from_secs(5), child)
                .await
                .unwrap()
                .unwrap()
                .status
                .success()
        );
    }
}

#[tokio::test]
async fn toggle_mute_does_not_write_when_state_is_unknown() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let child = tokio::task::spawn_blocking(move || {
        Command::new(env!("CARGO_BIN_EXE_remote-828"))
            .args(["toggle-mute", "--output", "line34"])
            .env("MOTU_WS_URL", url)
            .output()
            .unwrap()
    });
    let (socket, _) = timeout(Duration::from_secs(5), listener.accept())
        .await
        .unwrap()
        .unwrap();
    let mut ws = accept_async(socket).await.unwrap();
    let result = timeout(Duration::from_secs(3), child)
        .await
        .unwrap()
        .unwrap();
    assert!(!result.status.success());
    assert!(!matches!(ws.next().await, Some(Ok(Message::Binary(_)))));
}

#[test]
fn invalid_and_unsupported_outputs_are_rejected_before_connection() {
    for (command, output) in [
        ("up", "invalid"),
        ("mute", "line56"),
        ("unmute", "line78"),
        ("mute", "line910"),
        ("toggle-mute", "line56"),
        ("mute", "line12"),
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_remote-828"))
            .args([command, "--output", output])
            .env("MOTU_WS_URL", "ws://127.0.0.1:1")
            .output()
            .unwrap();
        assert!(!result.status.success());
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(
            error.contains(if output == "invalid" {
                "Unknown output"
            } else {
                "mute non disponible"
            }),
            "{error}"
        );
    }
}
