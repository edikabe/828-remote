mod command;
mod preferences;
mod protocol;
mod ui;

use command::{
    Command as _, ControlAction, ControlCommand, ControlState, Direction, MAX_OUTPUT_TRIM,
    OutputSource,
};
use crossterm::event::{Event as TerminalEvent, EventStream, KeyCode, KeyEventKind, KeyModifiers};
use futures_util::{Sink, SinkExt, Stream, StreamExt};
use preferences::{load_last_selected_source, save_last_selected_source};
use protocol::{Event as DeviceEvent, decode_event, encode_action};
use std::{
    env,
    error::Error,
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

fn decode_key(code: KeyCode, modifiers: KeyModifiers, source: OutputSource) -> Option<KeyInput> {
    match code {
        KeyCode::Left => Some(KeyInput::SelectSource(source.previous())),
        KeyCode::Right => Some(KeyInput::SelectSource(source.next())),
        KeyCode::Up => Some(KeyInput::Command(ControlCommand::AdjustVolume {
            source,
            direction: Direction::Louder,
            step: if modifiers.contains(KeyModifiers::SHIFT) {
                3
            } else {
                1
            },
        })),
        KeyCode::Down => Some(KeyInput::Command(ControlCommand::AdjustVolume {
            source,
            direction: Direction::Quieter,
            step: if modifiers.contains(KeyModifiers::SHIFT) {
                3
            } else {
                1
            },
        })),
        KeyCode::Char('m' | 'M') => Some(KeyInput::Command(ControlCommand::ToggleMute(source))),
        KeyCode::Char('o' | 'O') => Some(KeyInput::Command(ControlCommand::ToggleMono(source))),
        KeyCode::Char('q') | KeyCode::Esc => Some(KeyInput::Quit),
        _ => None,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyInput {
    Command(ControlCommand),
    SelectSource(OutputSource),
    Quit,
}

struct RestoreTui;
impl Drop for RestoreTui {
    fn drop(&mut self) {
        ratatui::restore();
    }
}
fn trim_to_db(trim: u8) -> i16 {
    -(trim as i16)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TraceFormat {
    Raw,
    Events,
}

#[derive(Clone, Copy)]
enum Mode {
    Interactive,
    Trace(TraceFormat),
    Command(ControlCommand),
}

#[derive(Clone, Copy)]
struct HeldArrow {
    source: OutputSource,
    direction: Direction,
    started_at: Instant,
    last_event_at: Instant,
    saw_repeat: bool,
    next_tick_at: Instant,
}

impl HeldArrow {
    fn new(source: OutputSource, direction: Direction, now: Instant) -> Self {
        Self {
            source,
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

fn trace_format_option(argument: Option<&str>) -> Option<TraceFormat> {
    match argument {
        Some("--raw") => Some(TraceFormat::Raw),
        Some("--events") => Some(TraceFormat::Events),
        _ => None,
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
    let mut args = env::args().skip(1).peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--host" => host = args.next().ok_or("valeur manquante pour --host")?,
            "--port" => port = args.next().ok_or("valeur manquante pour --port")?.parse()?,
            "--serial" => serial = args.next().ok_or("valeur manquante pour --serial")?,
            "up" => {
                mode = Some(Mode::Command(ControlCommand::AdjustVolume {
                    source: OutputSource::Monitor,
                    direction: Direction::Louder,
                    step: 1,
                }))
            }
            "down" => {
                mode = Some(Mode::Command(ControlCommand::AdjustVolume {
                    source: OutputSource::Monitor,
                    direction: Direction::Quieter,
                    step: 1,
                }))
            }
            "mute" => {
                mode = Some(Mode::Command(ControlCommand::SetMute {
                    source: OutputSource::Monitor,
                    muted: true,
                }))
            }
            "unmute" => {
                mode = Some(Mode::Command(ControlCommand::SetMute {
                    source: OutputSource::Monitor,
                    muted: false,
                }))
            }
            "toggle-mono" => {
                mode = Some(Mode::Command(ControlCommand::ToggleMono(
                    OutputSource::Monitor,
                )))
            }
            "interactive" => mode = Some(Mode::Interactive),
            "trace" => {
                let format = match trace_format_option(args.peek().map(String::as_str)) {
                    Some(format) => {
                        args.next();
                        format
                    }
                    None => TraceFormat::Raw,
                };
                mode = Some(Mode::Trace(format));
            }
            "--help" | "-h" => {
                println!(
                    "Usage: remote-828 [--host HOST] [--port PORT] [--serial SERIAL] [interactive|trace [--raw|--events]|up|down|mute|unmute|toggle-mono]\nNo command starts interactive mode. The interactive carousel restores the last selected output (defaults to MONITOR). `trace` passively prints raw WebSocket frames; `trace --events` shows five-byte parameter-event candidates, including unknown IDs. ←/→ selects output; ↑/↓ adjusts its volume; Shift+↑/↓: ±3 dB; m toggles selected-output mute when its state is known; o toggles MONITOR mono; q/Esc quit.\nDefaults: {DEFAULT_HOST}:{DEFAULT_PORT}/{DEFAULT_SERIAL}\nEnvironment: MOTU_HOST, MOTU_PORT, MOTU_SERIAL (CLI options override these); MOTU_WS_URL overrides the full URL"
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
    let initial_source = match mode {
        Mode::Interactive => load_last_selected_source(),
        _ => OutputSource::Monitor,
    };
    let url = env::var("MOTU_WS_URL").unwrap_or_else(|_| format!("ws://{host}:{port}/{serial}"));
    println!("Connexion à CueMix 5 : {url}");
    let (mut socket, _) = connect_async(&url).await?;
    let mut state = ControlState::default();
    if let Some(source) = required_initial_volume(mode) {
        println!(
            "Connecté. Attente du volume {} (timeout 10 s)…",
            source.label()
        );
        timeout(Duration::from_secs(10), async {
            loop {
                match socket.next().await {
                    Some(Ok(Message::Binary(data))) => {
                        if let Some(event) = decode_event(&data) {
                            if let DeviceEvent::MonitorTrim(value) = event
                                && value > MAX_OUTPUT_TRIM
                            {
                                break Err(format!("valeur MONITOR inattendue : {value}"));
                            }
                            apply_event(&mut state, event);
                        }
                        if state.output(source).trim.is_some() {
                            break Ok(());
                        }
                    }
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
        .map_err(|_| {
            format!(
                "aucun état de volume {} reçu en 10 secondes; vérifiez CueMix 5 et l’adresse WebSocket",
                source.label()
            )
        })??;
    } else {
        println!("Connecté à CueMix 5.");
    }

    if needs_additional_initial_state(mode, &state) {
        let _ = timeout(Duration::from_millis(400), async {
            loop {
                if !needs_additional_initial_state(mode, &state) {
                    break;
                }
                match socket.next().await {
                    Some(Ok(Message::Binary(data))) => {
                        if let Some(event) = decode_event(&data) {
                            apply_event(&mut state, event);
                        }
                    }
                    Some(Ok(Message::Ping(data))) => {
                        if socket.send(Message::Pong(data)).await.is_err() {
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
        Mode::Interactive => run_interactive(socket, state, initial_source).await?,
        Mode::Trace(format) => run_trace(socket, format).await?,
        Mode::Command(command) => run_one_shot(socket, state, command).await?,
    }
    Ok(())
}

async fn run_trace<S>(mut socket: S, format: TraceFormat) -> Result<(), Box<dyn Error>>
where
    S: Stream<Item = Result<Message, tokio_tungstenite::tungstenite::Error>>
        + Sink<Message, Error = tokio_tungstenite::tungstenite::Error>
        + Unpin,
{
    match format {
        TraceFormat::Raw => {
            println!("Capture passive des trames WebSocket reçues; Ctrl+C pour arrêter.")
        }
        TraceFormat::Events => println!(
            "Capture passive des événements de paramètre candidats (5 octets); Ctrl+C pour arrêter."
        ),
    }
    while let Some(message) = socket.next().await {
        match message? {
            Message::Binary(data) => match format {
                TraceFormat::Raw => println!(
                    "RX BINARY ({} octets): {}",
                    data.len(),
                    format_binary_frame(&data)
                ),
                TraceFormat::Events => {
                    if let Some(event) = format_parameter_event(&data) {
                        println!("{event}");
                    }
                }
            },
            Message::Text(text) if matches!(format, TraceFormat::Raw) => {
                println!("RX TEXT: {text}")
            }
            Message::Text(_) => {}
            Message::Ping(data) => socket.send(Message::Pong(data)).await?,
            Message::Close(frame) => {
                println!("CueMix a fermé la connexion : {frame:?}");
                break;
            }
            _ => {}
        }
    }
    Ok(())
}

fn format_parameter_event(data: &[u8]) -> Option<String> {
    if data.len() != 5 {
        return None;
    }
    let id = format_binary_frame(&data[..4]).replace(' ', "");
    let value = data[4];
    let label = match decode_event(data) {
        Some(DeviceEvent::MonitorTrim(_)) => "MONITOR TRIM",
        Some(DeviceEvent::MonitorMono(_)) => "MONITOR MONO",
        Some(DeviceEvent::MonitorMute(_)) => "MONITOR MUTE",
        Some(DeviceEvent::Headphones1Trim(_)) => "POSSIBLE HEADPHONES #1 TRIM",
        Some(DeviceEvent::Headphones1Mute(_)) => "HEADPHONES #1 MUTE",
        Some(DeviceEvent::Headphones2Trim(_)) => "POSSIBLE HEADPHONES #2 TRIM",
        Some(DeviceEvent::Headphones2Mute(_)) => "HEADPHONES #2 MUTE",
        None => "UNKNOWN PARAMETER",
    };
    Some(format!("RX EVENT {label} [{id}] = 0x{value:02x}"))
}

fn format_binary_frame(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn required_initial_volume(mode: Mode) -> Option<OutputSource> {
    match mode {
        Mode::Interactive => Some(OutputSource::Monitor),
        Mode::Trace(_) => None,
        Mode::Command(ControlCommand::AdjustVolume { source, .. }) => Some(source),
        Mode::Command(_) => None,
    }
}

fn needs_additional_initial_state(mode: Mode, state: &ControlState) -> bool {
    match mode {
        Mode::Trace(_) => false,
        Mode::Interactive => {
            state.monitor.muted.is_none()
                || state.monitor.mono.is_none()
                || state.headphones1.trim.is_none()
                || state.headphones1.muted.is_none()
                || state.headphones2.trim.is_none()
                || state.headphones2.muted.is_none()
        }
        Mode::Command(ControlCommand::AdjustVolume { source, .. }) => {
            state.output(source).trim.is_none()
        }
        Mode::Command(ControlCommand::ToggleMute(source)) => state.output(source).muted.is_none(),
        Mode::Command(ControlCommand::ToggleMono(source)) => {
            source.supports_mono() && state.output(source).mono.is_none()
        }
        Mode::Command(ControlCommand::SetMute { .. }) => false,
    }
}

fn update_switch(state: &mut Option<bool>, value: u8) {
    match value {
        0 => *state = Some(false),
        1 => *state = Some(true),
        _ => {}
    }
}

fn apply_event(state: &mut ControlState, event: DeviceEvent) {
    match event {
        DeviceEvent::MonitorTrim(value) if value <= MAX_OUTPUT_TRIM => {
            state.monitor.trim = Some(value)
        }
        DeviceEvent::MonitorMono(value) => update_switch(&mut state.monitor.mono, value),
        DeviceEvent::MonitorMute(value) => update_switch(&mut state.monitor.muted, value),
        DeviceEvent::Headphones1Trim(value) if value <= MAX_OUTPUT_TRIM => {
            state.headphones1.trim = Some(value)
        }
        DeviceEvent::Headphones1Mute(value) => update_switch(&mut state.headphones1.muted, value),
        DeviceEvent::Headphones2Trim(value) if value <= MAX_OUTPUT_TRIM => {
            state.headphones2.trim = Some(value)
        }
        DeviceEvent::Headphones2Mute(value) => update_switch(&mut state.headphones2.muted, value),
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
        for frame in encode_action(action)? {
            socket.send(Message::Binary(frame.into())).await?;
        }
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
    let source = command_source(command);
    let previous_trim = state.output(source).trim.unwrap_or_default();
    let Some(action) = send_command(&mut socket, &mut state, command).await? else {
        let trim = state.output(source).trim.unwrap_or_default();
        println!("Limite atteinte (trim {trim}/100), aucune commande envoyée.");
        return Ok(());
    };

    let ControlAction::SetVolume {
        source,
        trim: target,
    } = action
    else {
        let status = match action {
            ControlAction::SetMute { source, muted } => {
                format!(
                    "{} mute {}",
                    source.label(),
                    if muted { "ON" } else { "OFF" }
                )
            }
            ControlAction::SetMono { source, mono } => {
                format!(
                    "{} mono {}",
                    source.label(),
                    if mono { "ON" } else { "OFF" }
                )
            }
            ControlAction::SetVolume { .. } => unreachable!(),
        };
        println!("Commande envoyée : {status}.");
        return Ok(());
    };

    let (mut sink, mut stream) = socket.split();
    println!(
        "Commande envoyée : {} trim {previous_trim} → {target}/100.",
        source.label()
    );
    let confirmation = timeout(Duration::from_secs(2), async {
        while let Some(message) = stream.next().await {
            match message? {
                Message::Binary(data) => {
                    if let Some(event) = decode_event(&data) {
                        let value =
                            match (source, event) {
                                (OutputSource::Monitor, DeviceEvent::MonitorTrim(value))
                                    if value <= MAX_OUTPUT_TRIM =>
                                {
                                    Some(value)
                                }
                                (
                                    OutputSource::Headphones1,
                                    DeviceEvent::Headphones1Trim(value),
                                ) if value <= MAX_OUTPUT_TRIM => Some(value),
                                (
                                    OutputSource::Headphones2,
                                    DeviceEvent::Headphones2Trim(value),
                                ) if value <= MAX_OUTPUT_TRIM => Some(value),
                                _ => None,
                            };
                        if let Some(value) = value
                            && value <= MAX_OUTPUT_TRIM
                            && value == target
                        {
                            return Ok::<Option<u8>, tokio_tungstenite::tungstenite::Error>(Some(
                                value,
                            ));
                        }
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
        Ok(Ok(Some(value))) => println!(
            "{} : {} dB (trim {value}/100).",
            source.label(),
            trim_to_db(value)
        ),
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
    initial_source: OutputSource,
) -> Result<(), Box<dyn Error>>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    let mut terminal = ratatui::init();
    let _restore_tui = RestoreTui;
    let mut events = EventStream::new();
    let (mut sink, mut stream) = socket.split();
    let mut hold_ticker = interval(HOLD_TICKER_INTERVAL);
    hold_ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);
    hold_ticker.tick().await;
    let mut selected_source = initial_source;
    let mut picker_open = false;
    let mut picker_source = selected_source;
    let mut held_arrow: Option<HeldArrow> = None;
    let mut notice: Option<(String, Instant)> = None;
    draw_tui(&mut terminal, &state, selected_source, None, None)?;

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
                                    .filter(|_| key.modifiers == KeyModifiers::NONE && !picker_open);
                                if let Some(direction) = plain_arrow {
                                    let is_repeat = held_arrow.is_some_and(|held| {
                                        held.source == selected_source
                                            && held.direction == direction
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
                                        let command = ControlCommand::AdjustVolume {
                                            source: selected_source,
                                            direction,
                                            step: 1,
                                        };
                                        if let Some(message) = command_notice(&state, command) {
                                            held_arrow = None;
                                            notice = Some((message, now + Duration::from_secs(2)));
                                        } else {
                                            notice = None;
                                            held_arrow = Some(HeldArrow::new(selected_source, direction, now));
                                            send_command(&mut sink, &mut state, command).await?;
                                        }
                                        draw_tui(
                                            &mut terminal,
                                            &state,
                                            selected_source,
                                            notice.as_ref().map(|(message, _)| message.as_str()),
                                            Some((picker_open, picker_source)),
                                        )?;
                                    }
                                } else if key.kind == KeyEventKind::Press {
                                    held_arrow = None;
                                    if picker_open {
                                        match key.code {
                                            KeyCode::Esc | KeyCode::Char(' ') => picker_open = false,
                                            KeyCode::Up | KeyCode::Left => picker_source = picker_source.previous(),
                                            KeyCode::Down | KeyCode::Right => picker_source = picker_source.next(),
                                            KeyCode::Enter => {
                                                selected_source = picker_source;
                                                picker_open = false;
                                                notice = save_last_selected_source(selected_source).err().map(|error| (format!("impossible d’enregistrer le panneau : {error}"), now + Duration::from_secs(2)));
                                            }
                                            _ => {}
                                        }
                                        draw_tui(&mut terminal, &state, selected_source, notice.as_ref().map(|(message, _)| message.as_str()), Some((picker_open, picker_source)))?;
                                        continue;
                                    }
                                    if key.code == KeyCode::Char(' ') {
                                        picker_open = true;
                                        picker_source = selected_source;
                                        draw_tui(&mut terminal, &state, selected_source, None, Some((true, picker_source)))?;
                                        continue;
                                    }
                                    match decode_key(key.code, key.modifiers, selected_source) {
                                        Some(KeyInput::Quit) => break,
                                        Some(KeyInput::SelectSource(source)) => {
                                            selected_source = source;
                                            notice = match save_last_selected_source(source) {
                                                Ok(()) => None,
                                                Err(error) => Some((
                                                    format!("impossible d’enregistrer le panneau : {error}"),
                                                    now + Duration::from_secs(2),
                                                )),
                                            };
                                            draw_tui(
                                                &mut terminal,
                                                &state,
                                                selected_source,
                                                notice.as_ref().map(|(message, _)| message.as_str()),
                                                Some((picker_open, picker_source)),
                                            )?;
                                        }
                                        Some(KeyInput::Command(command)) => {
                                            if let Some(message) = command_notice(&state, command) {
                                                notice = Some((message, now + Duration::from_secs(2)));
                                            } else {
                                                notice = None;
                                                send_command(&mut sink, &mut state, command).await?;
                                            }
                                            draw_tui(
                                                &mut terminal,
                                                &state,
                                                selected_source,
                                                notice.as_ref().map(|(message, _)| message.as_str()),
                                                Some((picker_open, picker_source)),
                                            )?;
                                        }
                                        None => {}
                                    }
                                }
                            }
                        }
                    }
                    Some(Ok(TerminalEvent::Resize(_, _))) => {
                        draw_tui(
                            &mut terminal,
                            &state,
                            selected_source,
                            notice.as_ref().map(|(message, _)| message.as_str()),
                            Some((picker_open, picker_source)),
                        )?;
                    }
                    Some(Ok(_)) => {}
                    Some(Err(error)) => return Err(Box::new(error)),
                    None => break,
                }
            }
            message = stream.next() => {
                match message {
                    Some(Ok(Message::Binary(data))) => {
                        if let Some(event) = decode_event(&data) {
                            apply_event(&mut state, event);
                        }
                        draw_tui(
                            &mut terminal,
                            &state,
                            selected_source,
                            notice.as_ref().map(|(message, _)| message.as_str()),
                            Some((picker_open, picker_source)),
                        )?;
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
                let mut redraw = false;
                if notice.as_ref().is_some_and(|(_, expires_at)| now >= *expires_at) {
                    notice = None;
                    redraw = true;
                }
                if held_arrow.is_some_and(|held| !held.is_active(now)) {
                    held_arrow = None;
                }
                let repeat_command = held_arrow.as_mut().and_then(|held| {
                    if held.saw_repeat && now >= held.next_tick_at {
                        let held_for = now.saturating_duration_since(held.started_at);
                        let step = hold_step(held_for);
                        held.next_tick_at = now + HOLD_REPEAT_INTERVAL;
                        Some(ControlCommand::AdjustVolume {
                            source: held.source,
                            direction: held.direction,
                            step,
                        })
                    } else {
                        None
                    }
                });
                if let Some(command) = repeat_command {
                    send_command(&mut sink, &mut state, command).await?;
                    redraw = true;
                }
                if redraw {
                    draw_tui(
                        &mut terminal,
                        &state,
                        selected_source,
                        notice.as_ref().map(|(message, _)| message.as_str()),
                        Some((picker_open, picker_source)),
                    )?;
                }
            }
        }
    }

    let _ = sink.close().await;
    Ok(())
}

fn command_source(command: ControlCommand) -> OutputSource {
    match command {
        ControlCommand::AdjustVolume { source, .. }
        | ControlCommand::SetMute { source, .. }
        | ControlCommand::ToggleMute(source)
        | ControlCommand::ToggleMono(source) => source,
    }
}

fn command_notice(state: &ControlState, command: ControlCommand) -> Option<String> {
    match command {
        ControlCommand::AdjustVolume { source, .. } if state.output(source).trim.is_none() => Some(
            format!("Volume {} inconnu : attente CueMix.", source.label()),
        ),
        ControlCommand::ToggleMute(source) if state.output(source).muted.is_none() => Some(
            format!("Mute {} inconnu : attendez l’état CueMix.", source.label()),
        ),
        ControlCommand::ToggleMono(source) if !source.supports_mono() => Some(format!(
            "Mono non disponible pour {} : paramètre CueMix non identifié.",
            source.label()
        )),
        ControlCommand::ToggleMono(source) if state.output(source).mono.is_none() => Some(format!(
            "Mono {} inconnu : attendez l’état CueMix.",
            source.label()
        )),
        _ => None,
    }
}

fn draw_tui(
    terminal: &mut ratatui::DefaultTerminal,
    state: &ControlState,
    source: OutputSource,
    notice: Option<&str>,
    picker: Option<(bool, OutputSource)>,
) -> Result<(), Box<dyn Error>> {
    let output = state.output(source);
    let db = output.trim.map(trim_to_db);
    terminal.draw(|frame| {
        ui::draw(frame, source, output, db, notice);
        if let Some((true, highlighted)) = picker {
            ui::draw_source_picker(frame, highlighted);
        }
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::command::OutputState;

    use super::*;

    #[test]
    fn raw_binary_frames_are_rendered_as_hex_for_trace_mode() {
        assert_eq!(
            format_binary_frame(&[0x04, 0x04, 0, 0x0a, 1]),
            "04 04 00 0a 01"
        );
    }

    #[test]
    fn trace_format_defaults_to_raw_and_accepts_explicit_modes() {
        assert_eq!(trace_format_option(None), None);
        assert_eq!(trace_format_option(Some("--raw")), Some(TraceFormat::Raw));
        assert_eq!(
            trace_format_option(Some("--events")),
            Some(TraceFormat::Events)
        );
        assert_eq!(trace_format_option(Some("--unknown")), None);
    }

    #[test]
    fn event_trace_labels_known_ids_keeps_unknown_ids_and_skips_other_frames() {
        assert_eq!(
            format_parameter_event(&[0x04, 0x04, 0, 0x0a, 1]).as_deref(),
            Some("RX EVENT HEADPHONES #1 MUTE [0404000a] = 0x01")
        );
        assert_eq!(
            format_parameter_event(&[0x04, 0x04, 0, 0x0c, 1]).as_deref(),
            Some("RX EVENT HEADPHONES #2 MUTE [0404000c] = 0x01")
        );
        assert_eq!(
            format_parameter_event(&[0x13, 0x88, 0, 0x0d, 25]).as_deref(),
            Some("RX EVENT POSSIBLE HEADPHONES #2 TRIM [1388000d] = 0x19")
        );
        assert_eq!(
            format_parameter_event(&[0xaa, 0xbb, 0xcc, 0xdd, 7]).as_deref(),
            Some("RX EVENT UNKNOWN PARAMETER [aabbccdd] = 0x07")
        );
        assert_eq!(format_parameter_event(&[0x04, 0x04, 0, 0x0a]), None);
        assert_eq!(format_parameter_event(&[0; 132]), None);
    }

    #[test]
    fn held_arrow_expires_after_keyboard_repeat_stops() {
        let started_at = Instant::now();
        let mut held = HeldArrow::new(OutputSource::Monitor, Direction::Louder, started_at);
        assert!(held.is_active(started_at + INITIAL_REPEAT_DELAY));
        assert!(!held.is_active(started_at + INITIAL_REPEAT_DELAY + Duration::from_millis(1)));

        held.observe_repeat(started_at + Duration::from_millis(300));
        assert!(held.is_active(started_at + Duration::from_millis(500)));
        assert!(!held.is_active(started_at + Duration::from_millis(600)));
    }

    #[test]
    fn initial_state_waits_only_for_the_mode_required_output_data() {
        let empty = ControlState::default();
        let trace_mode = Mode::Trace(TraceFormat::Raw);
        assert_eq!(required_initial_volume(trace_mode), None);
        assert!(!needs_additional_initial_state(trace_mode, &empty));
        assert_eq!(
            required_initial_volume(Mode::Interactive),
            Some(OutputSource::Monitor)
        );
        assert_eq!(
            required_initial_volume(Mode::Command(ControlCommand::AdjustVolume {
                source: OutputSource::Headphones1,
                direction: Direction::Louder,
                step: 1,
            })),
            Some(OutputSource::Headphones1)
        );
        assert_eq!(
            required_initial_volume(Mode::Command(ControlCommand::SetMute {
                source: OutputSource::Monitor,
                muted: true,
            })),
            None
        );
        assert!(!needs_additional_initial_state(
            Mode::Command(ControlCommand::SetMute {
                source: OutputSource::Monitor,
                muted: true,
            }),
            &empty
        ));
        assert!(needs_additional_initial_state(
            Mode::Command(ControlCommand::ToggleMono(OutputSource::Monitor)),
            &empty
        ));
        assert!(needs_additional_initial_state(Mode::Interactive, &empty));
        let known_without_headphones2_mute = ControlState {
            monitor: OutputState {
                muted: Some(false),
                mono: Some(false),
                ..OutputState::default()
            },
            headphones1: OutputState {
                trim: Some(40),
                muted: Some(false),
                ..OutputState::default()
            },
            headphones2: OutputState {
                trim: Some(35),
                ..OutputState::default()
            },
        };
        let mut fully_known = known_without_headphones2_mute;
        fully_known.headphones2.muted = Some(false);
        assert!(needs_additional_initial_state(
            Mode::Interactive,
            &known_without_headphones2_mute
        ));
        assert!(!needs_additional_initial_state(
            Mode::Interactive,
            &fully_known
        ));
        assert!(needs_additional_initial_state(
            Mode::Command(ControlCommand::ToggleMute(OutputSource::Headphones1)),
            &empty
        ));
    }

    #[test]
    fn events_update_only_the_matching_output_state() {
        let mut state = ControlState::default();
        apply_event(&mut state, DeviceEvent::MonitorTrim(57));
        apply_event(&mut state, DeviceEvent::MonitorMute(1));
        apply_event(&mut state, DeviceEvent::Headphones1Trim(31));
        apply_event(&mut state, DeviceEvent::Headphones1Mute(1));
        apply_event(&mut state, DeviceEvent::Headphones2Trim(22));
        apply_event(&mut state, DeviceEvent::Headphones2Mute(0));
        assert_eq!(state.monitor.trim, Some(57));
        assert_eq!(state.monitor.muted, Some(true));
        assert_eq!(state.headphones1.trim, Some(31));
        assert_eq!(state.headphones1.muted, Some(true));
        assert_eq!(state.headphones2.trim, Some(22));
        assert_eq!(state.headphones2.muted, Some(false));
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
    fn key_mapping_produces_shared_commands() {
        assert!(matches!(
            decode_key(KeyCode::Up, KeyModifiers::SHIFT, OutputSource::Monitor),
            Some(KeyInput::Command(ControlCommand::AdjustVolume {
                source: OutputSource::Monitor,
                direction: Direction::Louder,
                step: 3,
            }))
        ));
        assert!(matches!(
            decode_key(KeyCode::Down, KeyModifiers::NONE, OutputSource::Headphones1),
            Some(KeyInput::Command(ControlCommand::AdjustVolume {
                source: OutputSource::Headphones1,
                direction: Direction::Quieter,
                step: 1,
            }))
        ));
        assert!(matches!(
            decode_key(
                KeyCode::Char('m'),
                KeyModifiers::NONE,
                OutputSource::Headphones1
            ),
            Some(KeyInput::Command(ControlCommand::ToggleMute(
                OutputSource::Headphones1
            )))
        ));
        assert_eq!(
            decode_key(KeyCode::Right, KeyModifiers::NONE, OutputSource::Monitor),
            Some(KeyInput::SelectSource(OutputSource::Headphones1))
        );
        assert_eq!(
            decode_key(
                KeyCode::Right,
                KeyModifiers::NONE,
                OutputSource::Headphones1
            ),
            Some(KeyInput::SelectSource(OutputSource::Headphones2))
        );
        assert_eq!(
            decode_key(KeyCode::Left, KeyModifiers::NONE, OutputSource::Headphones2),
            Some(KeyInput::SelectSource(OutputSource::Headphones1))
        );
        assert_eq!(
            decode_key(KeyCode::Left, KeyModifiers::NONE, OutputSource::Headphones1),
            Some(KeyInput::SelectSource(OutputSource::Monitor))
        );
        assert_eq!(
            decode_key(KeyCode::Left, KeyModifiers::NONE, OutputSource::Monitor),
            Some(KeyInput::SelectSource(OutputSource::Headphones2))
        );
        assert_eq!(
            decode_key(
                KeyCode::Right,
                KeyModifiers::NONE,
                OutputSource::Headphones2
            ),
            Some(KeyInput::SelectSource(OutputSource::Monitor))
        );
    }
}
