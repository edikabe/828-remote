mod command;
mod protocol;

use command::{
    Command as _, ControlAction, ControlCommand, ControlState, Direction, MAX_MONITOR_TRIM,
};
use crossterm::{
    event::{Event as TerminalEvent, EventStream, KeyCode, KeyEventKind, KeyModifiers},
    terminal::{disable_raw_mode, enable_raw_mode},
};
use futures_util::{Sink, SinkExt, StreamExt};
use protocol::{Event as DeviceEvent, decode_event, encode_action};
use std::{
    env,
    error::Error,
    io::{self, Write},
    time::{Duration, Instant},
};
use tokio::time::{MissedTickBehavior, interval, timeout};
use tokio_tungstenite::{connect_async, tungstenite::Message};

const DEFAULT_HOST: &str = "127.0.0.1";
const DEFAULT_PORT: u16 = 1281;
const DEFAULT_SERIAL: &str = "828E0000XX";
const HOLD_REPEAT_INTERVAL: Duration = Duration::from_millis(250);
const HOLD_TICKER_INTERVAL: Duration = Duration::from_millis(25);
const KEY_REPEAT_TIMEOUT: Duration = Duration::from_millis(250);
const INITIAL_REPEAT_DELAY: Duration = Duration::from_millis(750);

fn decode_key(code: KeyCode, modifiers: KeyModifiers) -> Option<KeyInput> {
    match code {
        KeyCode::Up => Some(KeyInput::Command(ControlCommand::AdjustMonitor(
            Direction::Louder,
            if modifiers.contains(KeyModifiers::SHIFT) {
                3
            } else {
                1
            },
        ))),
        KeyCode::Down => Some(KeyInput::Command(ControlCommand::AdjustMonitor(
            Direction::Quieter,
            if modifiers.contains(KeyModifiers::SHIFT) {
                3
            } else {
                1
            },
        ))),
        KeyCode::Char('m' | 'M') => Some(KeyInput::Command(ControlCommand::ToggleMute)),
        KeyCode::Char('o' | 'O') => Some(KeyInput::Command(ControlCommand::ToggleMono)),
        KeyCode::Char('q') | KeyCode::Esc => Some(KeyInput::Quit),
        _ => None,
    }
}
#[derive(Clone, Copy)]
enum KeyInput {
    Command(ControlCommand),
    Quit,
}

struct RawMode;
impl RawMode {
    fn enable() -> Result<Self, Box<dyn Error>> {
        enable_raw_mode()?;
        Ok(Self)
    }
}
impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
    }
}
fn trim_to_db(trim: u8) -> i16 {
    -(trim as i16)
}

#[derive(Clone, Copy)]
enum Mode {
    Interactive,
    Command(ControlCommand),
}

#[derive(Clone, Copy)]
struct HeldArrow {
    direction: Direction,
    started_at: Instant,
    last_event_at: Instant,
    saw_repeat: bool,
    next_tick_at: Instant,
}

impl HeldArrow {
    fn new(direction: Direction, now: Instant) -> Self {
        Self {
            direction,
            started_at: now,
            last_event_at: now,
            saw_repeat: false,
            next_tick_at: now + HOLD_REPEAT_INTERVAL,
        }
    }

    fn observe_repeat(&mut self, now: Instant) {
        self.last_event_at = now;
        self.saw_repeat = true;
    }

    fn is_active(self, now: Instant) -> bool {
        let since_last_event = now.saturating_duration_since(self.last_event_at);
        if self.saw_repeat {
            since_last_event <= KEY_REPEAT_TIMEOUT
        } else {
            now.saturating_duration_since(self.started_at) <= INITIAL_REPEAT_DELAY
        }
    }
}

fn arrow_direction(code: KeyCode) -> Option<Direction> {
    match code {
        KeyCode::Up => Some(Direction::Louder),
        KeyCode::Down => Some(Direction::Quieter),
        _ => None,
    }
}

fn hold_step(held_for: Duration) -> u8 {
    if held_for < Duration::from_secs(1) {
        1
    } else if held_for < Duration::from_secs(3) {
        2
    } else if held_for < Duration::from_secs(5) {
        3
    } else {
        5
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut host = env::var("MOTU_HOST").unwrap_or_else(|_| DEFAULT_HOST.to_owned());
    let mut port = env::var("MOTU_PORT")
        .unwrap_or_else(|_| DEFAULT_PORT.to_string())
        .parse::<u16>()?;
    let mut serial = env::var("MOTU_SERIAL").unwrap_or_else(|_| DEFAULT_SERIAL.to_owned());
    let mut mode = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--host" => host = args.next().ok_or("valeur manquante pour --host")?,
            "--port" => port = args.next().ok_or("valeur manquante pour --port")?.parse()?,
            "--serial" => serial = args.next().ok_or("valeur manquante pour --serial")?,
            "up" => {
                mode = Some(Mode::Command(ControlCommand::AdjustMonitor(
                    Direction::Louder,
                    1,
                )))
            }
            "down" => {
                mode = Some(Mode::Command(ControlCommand::AdjustMonitor(
                    Direction::Quieter,
                    1,
                )))
            }
            "mute" => mode = Some(Mode::Command(ControlCommand::SetMute(true))),
            "unmute" => mode = Some(Mode::Command(ControlCommand::SetMute(false))),
            "toggle-mono" => mode = Some(Mode::Command(ControlCommand::ToggleMono)),
            "interactive" => mode = Some(Mode::Interactive),
            "--help" | "-h" => {
                println!(
                    "Usage: remote-828 [--host HOST] [--port PORT] [--serial SERIAL] [interactive|up|down|mute|unmute|toggle-mono]\nNo command starts interactive mode. ↑/↓: ±1 dB; Shift+↑/↓: ±3 dB; m toggles mute; o toggles monitor mono; q/Esc quit.\nDefaults: {DEFAULT_HOST}:{DEFAULT_PORT}/{DEFAULT_SERIAL}\nEnvironment: MOTU_HOST, MOTU_PORT, MOTU_SERIAL (CLI options override these); MOTU_WS_URL overrides the full URL"
                );
                return Ok(());
            }
            _ => {
                return Err(
                    format!("argument inconnu : {arg}; utilisez --help pour l’aide").into(),
                );
            }
        }
    }
    if host.is_empty() || host.contains('/') || serial.is_empty() || serial.contains('/') {
        return Err("host et numéro de série doivent être renseignés sans slash".into());
    }
    let mode = mode.unwrap_or(Mode::Interactive);
    let url = env::var("MOTU_WS_URL").unwrap_or_else(|_| format!("ws://{host}:{port}/{serial}"));
    println!("Connexion à CueMix 5 : {url}");
    let (mut socket, _) = connect_async(&url).await?;
    println!("Connecté. Attente de l’état MONITOR (timeout 10 s)…");
    let mut state = ControlState {
        trim: 0,
        muted: None,
        mono: None,
    };
    state.trim = timeout(Duration::from_secs(10), async {
        loop {
            match socket.next().await {
                Some(Ok(Message::Binary(data))) => match decode_event(&data) {
                    Some(DeviceEvent::MonitorTrim(value)) if value <= MAX_MONITOR_TRIM => {
                        break Ok(value);
                    }
                    Some(DeviceEvent::MonitorTrim(value)) => {
                        break Err(format!("valeur MONITOR inattendue : {value}"));
                    }
                    Some(DeviceEvent::MonitorMono(value)) => update_switch(&mut state.mono, value),
                    Some(DeviceEvent::MonitorMute(value)) => update_switch(&mut state.muted, value),
                    _ => {}
                },
                Some(Ok(Message::Ping(data))) => {
                    if let Err(e) = socket.send(Message::Pong(data)).await {
                        break Err(e.to_string());
                    }
                }
                Some(Ok(Message::Close(frame))) => {
                    break Err(format!("CueMix a fermé la connexion : {frame:?}"));
                }
                Some(Ok(_)) => {}
                Some(Err(e)) => break Err(e.to_string()),
                None => break Err("connexion WebSocket fermée".to_owned()),
            }
        }
    })
    .await
    .map_err(
        |_| "aucun état MONITOR reçu en 10 secondes; vérifiez CueMix 5 et l’adresse WebSocket",
    )??;
    if state.muted.is_none() || state.mono.is_none() {
        let _ = timeout(Duration::from_millis(300), async {
            loop {
                if state.muted.is_some() && state.mono.is_some() {
                    break;
                }
                match socket.next().await {
                    Some(Ok(Message::Binary(data))) => match decode_event(&data) {
                        Some(DeviceEvent::MonitorMono(v)) => update_switch(&mut state.mono, v),
                        Some(DeviceEvent::MonitorMute(v)) => update_switch(&mut state.muted, v),
                        _ => {}
                    },
                    Some(Ok(Message::Ping(d))) => {
                        if socket.send(Message::Pong(d)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(_)) => {}
                    Some(Err(_)) | None => break,
                }
            }
        })
        .await;
    }
    match mode {
        Mode::Interactive => run_interactive(socket, state).await?,
        Mode::Command(command) => run_one_shot(socket, state, command).await?,
    }
    Ok(())
}
fn update_switch(state: &mut Option<bool>, value: u8) {
    match value {
        0 => *state = Some(false),
        1 => *state = Some(true),
        _ => {}
    }
}

async fn send_command<S>(
    socket: &mut S,
    state: &mut ControlState,
    command: ControlCommand,
) -> Result<Option<ControlAction>, Box<dyn Error>>
where
    S: Sink<Message> + Unpin,
    S::Error: Error + 'static,
{
    let action = command.apply(state)?;
    if let Some(action) = action {
        socket
            .send(Message::Binary(encode_action(action).into()))
            .await?;
    }
    Ok(action)
}

async fn run_one_shot<S>(
    mut socket: tokio_tungstenite::WebSocketStream<S>,
    mut state: ControlState,
    command: ControlCommand,
) -> Result<(), Box<dyn Error>>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    let previous_trim = state.trim;
    let Some(action) = send_command(&mut socket, &mut state, command).await? else {
        println!(
            "Limite atteinte (trim {}/100), aucune commande envoyée.",
            state.trim
        );
        return Ok(());
    };

    let ControlAction::SetMonitorTrim(target) = action else {
        let status = match action {
            ControlAction::SetMute(true) => "Mute ON",
            ControlAction::SetMute(false) => "Mute OFF",
            ControlAction::SetMono(true) => "Monitor mono ON",
            ControlAction::SetMono(false) => "Monitor mono OFF",
            ControlAction::SetMonitorTrim(_) => unreachable!(),
        };
        println!("Commande envoyée : {status}.");
        return Ok(());
    };

    let (mut sink, mut stream) = socket.split();
    println!("Commande envoyée : trim {previous_trim} → {target}/100.");
    let confirmation = timeout(Duration::from_secs(2), async {
        while let Some(message) = stream.next().await {
            match message? {
                Message::Binary(data) => {
                    if let Some(DeviceEvent::MonitorTrim(value)) = decode_event(&data) {
                        return Ok::<Option<u8>, tokio_tungstenite::tungstenite::Error>(Some(
                            value,
                        ));
                    }
                }
                Message::Ping(data) => sink.send(Message::Pong(data)).await?,
                Message::Close(_) => return Ok(None),
                _ => {}
            }
        }
        Ok(None)
    })
    .await;
    match confirmation {
        Ok(Ok(Some(value))) => println!("Monitor : {} dB (trim {value}/100).", trim_to_db(value)),
        Ok(Ok(None)) | Err(_) => {
            println!("Pas de confirmation reçue (commande envoyée tout de même).")
        }
        Ok(Err(error)) => eprintln!("Erreur en attente de confirmation : {error}"),
    }
    Ok(())
}

async fn run_interactive<S>(
    socket: tokio_tungstenite::WebSocketStream<S>,
    mut state: ControlState,
) -> Result<(), Box<dyn Error>>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    let raw_mode = RawMode::enable()?;
    let mut events = EventStream::new();
    let (mut sink, mut stream) = socket.split();
    let mut hold_ticker = interval(HOLD_TICKER_INTERVAL);
    hold_ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);
    hold_ticker.tick().await;
    let mut held_arrow: Option<HeldArrow> = None;
    println!("↑/↓ +/-1 dB (maintenir: accélère)\nMaj+↑/↓ +/-3 dB; m mute; o mono\nq/Esc: quitter");
    render_status(state)?;

    loop {
        tokio::select! {
            event = events.next() => {
                match event {
                    Some(Ok(TerminalEvent::Key(key))) => {
                        let now = Instant::now();
                        match key.kind {
                            KeyEventKind::Release => {
                                let released_arrow = arrow_direction(key.code);
                                if held_arrow.is_some_and(|held| Some(held.direction) == released_arrow) {
                                    held_arrow = None;
                                }
                            }
                            KeyEventKind::Press | KeyEventKind::Repeat => {
                                let plain_arrow = arrow_direction(key.code)
                                    .filter(|_| key.modifiers == KeyModifiers::NONE);
                                if let Some(direction) = plain_arrow {
                                    let is_repeat = held_arrow.is_some_and(|held| {
                                        held.direction == direction
                                            && (key.kind == KeyEventKind::Repeat
                                                || if held.saw_repeat {
                                                    now.saturating_duration_since(held.last_event_at)
                                                        <= KEY_REPEAT_TIMEOUT
                                                } else {
                                                    now.saturating_duration_since(held.started_at)
                                                        <= INITIAL_REPEAT_DELAY
                                                })
                                    });
                                    if is_repeat {
                                        if let Some(held) = held_arrow.as_mut() {
                                            held.observe_repeat(now);
                                        }
                                    } else {
                                        held_arrow = Some(HeldArrow::new(direction, now));
                                        send_command(
                                            &mut sink,
                                            &mut state,
                                            ControlCommand::AdjustMonitor(direction, 1),
                                        )
                                        .await?;
                                        render_status(state)?;
                                    }
                                } else if key.kind == KeyEventKind::Press {
                                    held_arrow = None;
                                    match decode_key(key.code, key.modifiers) {
                                        Some(KeyInput::Quit) => break,
                                        Some(KeyInput::Command(command)) => {
                                            let unknown_state_notice = match command {
                                                ControlCommand::ToggleMute if state.muted.is_none() => Some("Mute inconnu : changez le mute dans CueMix pour synchroniser l’état."),
                                                ControlCommand::ToggleMono if state.mono.is_none() => Some("MONO inconnu : changez le réglage dans CueMix pour synchroniser l’état."),
                                                _ => None,
                                            };
                                            if let Some(notice) = unknown_state_notice {
                                                unknown_notice(notice).await?;
                                            } else {
                                                send_command(&mut sink, &mut state, command).await?;
                                            }
                                            render_status(state)?;
                                        }
                                        None => {}
                                    }
                                }
                            }
                        }
                    }
                    Some(Ok(TerminalEvent::Resize(_, _))) => render_status(state)?,
                    Some(Ok(_)) => {}
                    Some(Err(error)) => return Err(Box::new(error)),
                    None => break,
                }
            }
            message = stream.next() => {
                match message {
                    Some(Ok(Message::Binary(data))) => {
                        match decode_event(&data) {
                            Some(DeviceEvent::MonitorTrim(value)) if value <= MAX_MONITOR_TRIM => state.trim = value,
                            Some(DeviceEvent::MonitorMono(value)) => update_switch(&mut state.mono, value),
                            Some(DeviceEvent::MonitorMute(value)) => update_switch(&mut state.muted, value),
                            _ => {}
                        }
                        render_status(state)?;
                    }
                    Some(Ok(Message::Ping(data))) => sink.send(Message::Pong(data)).await?,
                    Some(Ok(Message::Close(frame))) => {
                        eprintln!("CueMix a fermé la connexion : {frame:?}");
                        break;
                    }
                    Some(Ok(_)) => {}
                    Some(Err(error)) => return Err(Box::new(error)),
                    None => break,
                }
            }
            _ = hold_ticker.tick() => {
                let now = Instant::now();
                if held_arrow.is_some_and(|held| !held.is_active(now)) {
                    held_arrow = None;
                }
                let repeat_command = held_arrow.as_mut().and_then(|held| {
                    if held.saw_repeat && now >= held.next_tick_at {
                        let held_for = now.saturating_duration_since(held.started_at);
                        let step = hold_step(held_for);
                        held.next_tick_at = now + HOLD_REPEAT_INTERVAL;
                        Some(ControlCommand::AdjustMonitor(held.direction, step))
                    } else {
                        None
                    }
                });
                if let Some(command) = repeat_command {
                    send_command(&mut sink, &mut state, command).await?;
                    render_status(state)?;
                }
            }
        }
    }

    let _ = sink.close().await;
    drop(raw_mode);
    println!("\nMode interactif terminé.");
    Ok(())
}
async fn unknown_notice(message: &str) -> io::Result<()> {
    write_terminal_line(message)?;
    tokio::time::sleep(Duration::from_secs(2)).await;
    Ok(())
}
fn status_text(state: ControlState) -> String {
    let status = |value| match value {
        Some(true) => "ON",
        Some(false) => "OFF",
        None => "?",
    };
    format!(
        "MONITOR: {}dB | Mute {} | Mono {}",
        trim_to_db(state.trim),
        status(state.muted),
        status(state.mono)
    )
}
fn compact_status_text(state: ControlState) -> String {
    let status = |value| match value {
        Some(true) => "ON",
        Some(false) => "OFF",
        None => "?",
    };
    format!(
        "MON: {}dB | M:{} O:{}",
        trim_to_db(state.trim),
        status(state.muted),
        status(state.mono)
    )
}
fn minimal_status_text(state: ControlState) -> String {
    let status = |value| match value {
        Some(true) => "ON",
        Some(false) => "OFF",
        None => "?",
    };
    format!(
        "MON {}dB M:{} O:{}",
        trim_to_db(state.trim),
        status(state.muted),
        status(state.mono)
    )
}
fn status_line(state: ControlState, width: u16) -> String {
    let available = usize::from(width.saturating_sub(1));
    let full = status_text(state);
    let compact = compact_status_text(state);
    let minimal = minimal_status_text(state);
    let text = if full.chars().count() <= available {
        full
    } else if compact.chars().count() <= available {
        compact
    } else {
        minimal
    };
    fit_terminal_line(&text, width)
}
fn fit_terminal_line(text: &str, width: u16) -> String {
    text.chars()
        .take(usize::from(width.saturating_sub(1)))
        .collect()
}
fn write_terminal_line(text: &str) -> io::Result<()> {
    let width = crossterm::terminal::size()?.0;
    print!("\r\x1b[2K{}", fit_terminal_line(text, width));
    io::stdout().flush()
}
fn render_status(state: ControlState) -> io::Result<()> {
    let width = crossterm::terminal::size()?.0;
    print!("\r\x1b[2K{}", status_line(state, width));
    io::stdout().flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn held_arrow_expires_after_keyboard_repeat_stops() {
        let started_at = Instant::now();
        let mut held = HeldArrow::new(Direction::Louder, started_at);
        assert!(held.is_active(started_at + INITIAL_REPEAT_DELAY));
        assert!(!held.is_active(started_at + INITIAL_REPEAT_DELAY + Duration::from_millis(1)));

        held.observe_repeat(started_at + Duration::from_millis(300));
        assert!(held.is_active(started_at + Duration::from_millis(500)));
        assert!(!held.is_active(started_at + Duration::from_millis(600)));
    }

    #[test]
    fn hold_step_accelerates_at_the_requested_time_boundaries() {
        assert_eq!(HOLD_REPEAT_INTERVAL, Duration::from_millis(250));
        assert_eq!(hold_step(Duration::from_millis(999)), 1);
        assert_eq!(hold_step(Duration::from_secs(1)), 2);
        assert_eq!(hold_step(Duration::from_millis(2_999)), 2);
        assert_eq!(hold_step(Duration::from_secs(3)), 3);
        assert_eq!(hold_step(Duration::from_millis(4_999)), 3);
        assert_eq!(hold_step(Duration::from_secs(5)), 5);
    }

    #[test]
    fn status_line_is_clipped_before_terminal_autowrap() {
        let state = ControlState {
            trim: 59,
            muted: Some(true),
            mono: Some(true),
        };
        assert!(!status_text(state).contains("/100"));
        assert!(!compact_status_text(state).contains("/100"));
        for width in [1, 20, 24, 40, 52, 80] {
            let visible = status_line(state, width);
            assert!(visible.chars().count() < usize::from(width));
            assert!(!visible.contains('\n'));
        }
        assert!(status_line(state, 25).contains("M:ON O:ON"));
        assert!(status_line(state, 40).contains("Mute ON | Mono ON"));
    }

    #[test]
    fn key_mapping_produces_shared_commands() {
        assert!(matches!(
            decode_key(KeyCode::Up, KeyModifiers::SHIFT),
            Some(KeyInput::Command(ControlCommand::AdjustMonitor(
                Direction::Louder,
                3
            )))
        ));
        assert!(matches!(
            decode_key(KeyCode::Down, KeyModifiers::NONE),
            Some(KeyInput::Command(ControlCommand::AdjustMonitor(
                Direction::Quieter,
                1
            )))
        ));
        assert!(matches!(
            decode_key(KeyCode::Char('m'), KeyModifiers::NONE),
            Some(KeyInput::Command(ControlCommand::ToggleMute))
        ));
    }
}
