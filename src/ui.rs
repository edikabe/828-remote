use std::f64::consts::PI;

use crate::command::ControlState;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction as LayoutDirection, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols::Marker,
    text::{Line, Span},
    widgets::{
        Block, BorderType, Borders, Paragraph,
        canvas::{Canvas, Circle, Line as CanvasLine},
    },
};

const BACKGROUND: Color = Color::Rgb(12, 17, 26);
const PANEL: Color = Color::Rgb(20, 28, 40);
const BORDER: Color = Color::Rgb(58, 76, 94);
const CYAN: Color = Color::Rgb(73, 220, 228);
const GREEN: Color = Color::Rgb(105, 235, 170);
const AMBER: Color = Color::Rgb(255, 190, 80);
const RED: Color = Color::Rgb(255, 105, 115);
const TEXT: Color = Color::Rgb(225, 235, 245);
const MUTED_TEXT: Color = Color::Rgb(137, 155, 175);

#[derive(Clone, Copy)]
enum SwitchKind {
    Mute,
    Mono,
}

pub fn draw(frame: &mut Frame<'_>, state: ControlState, db: i16, notice: Option<&str>) {
    let area = frame.area();
    frame.render_widget(
        Block::default().style(Style::default().bg(BACKGROUND)),
        area,
    );

    if area.width < 34 || area.height < 16 {
        draw_too_small(frame, area, state, db, notice);
        return;
    }

    let wide = area.width >= 78 && area.height >= 18;
    let max_height = if wide { 18 } else { 21 };
    let app_width = area.width.min(100);
    let app_height = area.height.min(max_height);
    let app_area = Rect::new(
        area.x + area.width.saturating_sub(app_width) / 2,
        area.y + area.height.saturating_sub(app_height) / 2,
        app_width,
        app_height,
    );

    let [header, body, footer] = Layout::default()
        .direction(LayoutDirection::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(3),
        ])
        .areas(app_area);

    draw_header(frame, header, db);
    if wide {
        draw_wide_body(frame, body, state);
    } else {
        draw_narrow_body(frame, body, state);
    }
    draw_footer(frame, footer, notice);
}

fn draw_header(frame: &mut Frame<'_>, area: Rect, db: i16) {
    let title = Line::from(vec![
        Span::styled(
            "MOTU 828  •  VOLUME   ",
            Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("{db} dB"),
            Style::default().fg(GREEN).add_modifier(Modifier::BOLD),
        ),
    ]);
    frame.render_widget(
        Paragraph::new(title)
            .alignment(Alignment::Center)
            .block(panel_block("828 REMOTE")),
        area,
    );
}

fn draw_wide_body(frame: &mut Frame<'_>, area: Rect, state: ControlState) {
    let [mute, center, mono] = Layout::default()
        .direction(LayoutDirection::Horizontal)
        .constraints([
            Constraint::Length(18),
            Constraint::Min(34),
            Constraint::Length(18),
        ])
        .areas(area);

    draw_switch(frame, mute, SwitchKind::Mute, state.muted);
    draw_knob(frame, center, state.trim);
    draw_switch(frame, mono, SwitchKind::Mono, state.mono);
}

fn draw_narrow_body(frame: &mut Frame<'_>, area: Rect, state: ControlState) {
    let switches_height = area.height.min(3);
    let knob_height = area.height.saturating_sub(switches_height).min(12);
    let [knob, switches] = Layout::default()
        .direction(LayoutDirection::Vertical)
        .constraints([
            Constraint::Length(knob_height),
            Constraint::Length(switches_height),
        ])
        .areas(area);

    draw_knob(frame, knob, state.trim);
    let [mute, mono] = Layout::default()
        .direction(LayoutDirection::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .areas(switches);
    draw_switch(frame, mute, SwitchKind::Mute, state.muted);
    draw_switch(frame, mono, SwitchKind::Mono, state.mono);
}

fn draw_knob(frame: &mut Frame<'_>, area: Rect, trim: u8) {
    let knob_area = area;
    let inner_width = f64::from(knob_area.width.saturating_sub(2).max(1));
    let inner_height = f64::from(knob_area.height.saturating_sub(2).max(1));
    // Braille cells are twice as wide as they are tall in dot coordinates.
    let x_half = (inner_width / (2.0 * inner_height)).max(0.8);
    let loudness = 1.0 - f64::from(trim) / 100.0;
    let angle = (-0.75 + 1.5 * loudness) * PI;
    let ring = Circle {
        x: 0.0,
        y: 0.0,
        radius: 0.70,
        color: BORDER,
    };
    let needle = CanvasLine::new(0.0, 0.0, 0.52 * angle.cos(), 0.52 * angle.sin(), CYAN);
    let hub = Circle {
        x: 0.0,
        y: 0.0,
        radius: 0.09,
        color: TEXT,
    };

    frame.render_widget(
        Canvas::default()
            .block(panel_block("VOLUME • ↑ plus fort / ↓ moins fort"))
            .marker(Marker::Braille)
            .x_bounds([-x_half, x_half])
            .y_bounds([-1.0, 1.0])
            .paint(|context| {
                context.draw(&ring);
                context.draw(&needle);
                context.draw(&hub);
            }),
        knob_area,
    );
}

fn draw_switch(frame: &mut Frame<'_>, area: Rect, kind: SwitchKind, state: Option<bool>) {
    let (title, value, detail, color) = match (kind, state) {
        (SwitchKind::Mute, Some(true)) => ("MUTE", "ON", "MUET", RED),
        (SwitchKind::Mute, Some(false)) => ("MUTE", "OFF", "SON ACTIF", GREEN),
        (SwitchKind::Mute, None) => ("MUTE", "?", "ÉTAT INCONNU", AMBER),
        (SwitchKind::Mono, Some(true)) => ("MONO", "ON", "MONO", AMBER),
        (SwitchKind::Mono, Some(false)) => ("MONO", "OFF", "STÉRÉO", CYAN),
        (SwitchKind::Mono, None) => ("MONO", "?", "ÉTAT INCONNU", AMBER),
    };

    let block = panel_block(title);
    if area.height < 5 {
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                value,
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            )))
            .alignment(Alignment::Center)
            .block(block),
            area,
        );
        return;
    }

    let inner = block.inner(area);
    frame.render_widget(block, area);
    let status_height = inner.height.min(2);
    let status_area = Rect::new(
        inner.x,
        inner.y + inner.height.saturating_sub(status_height) / 2,
        inner.width,
        status_height,
    );
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(Span::styled(
                value,
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                detail,
                Style::default().fg(MUTED_TEXT).add_modifier(Modifier::BOLD),
            )),
        ])
        .alignment(Alignment::Center),
        status_area,
    );
}

fn draw_footer(frame: &mut Frame<'_>, area: Rect, notice: Option<&str>) {
    let text = notice.unwrap_or("↑/↓ volume   Maj+↑/↓ ±3 dB   M mute   O mono   Q quitter");
    let color = if notice.is_some() { AMBER } else { MUTED_TEXT };
    frame.render_widget(
        Paragraph::new(text)
            .style(Style::default().fg(color))
            .alignment(Alignment::Center)
            .block(panel_block("COMMANDES")),
        area,
    );
}

fn draw_too_small(
    frame: &mut Frame<'_>,
    area: Rect,
    state: ControlState,
    db: i16,
    notice: Option<&str>,
) {
    let mute = switch_label(state.muted);
    let mono = switch_label(state.mono);
    let help_or_notice = match notice {
        Some(message) => Line::from(Span::styled(
            message,
            Style::default().fg(AMBER).add_modifier(Modifier::BOLD),
        )),
        None => Line::from(Span::styled(
            "↑/↓ volume  m mute  o mono  q quitter",
            Style::default().fg(MUTED_TEXT),
        )),
    };
    let lines = vec![
        Line::from(Span::styled(
            format!("{db} dB"),
            Style::default().fg(GREEN).add_modifier(Modifier::BOLD),
        )),
        Line::from(format!("MUTE {mute}   MONO {mono}")),
        help_or_notice,
    ];
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .block(panel_block("828 REMOTE")),
        area,
    );
}

fn switch_label(state: Option<bool>) -> &'static str {
    match state {
        Some(true) => "ON",
        Some(false) => "OFF",
        None => "?",
    }
}

fn panel_block(title: &'static str) -> Block<'static> {
    Block::default()
        .title(title)
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(BORDER))
        .style(Style::default().bg(PANEL))
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    use super::*;

    fn rendered_text(width: u16, height: u16, state: ControlState) -> String {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).expect("test terminal should initialize");
        terminal
            .draw(|frame| draw(frame, state, -(state.trim as i16), None))
            .expect("test frame should render");
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect()
    }

    #[test]
    fn tall_terminal_uses_a_centered_compact_app_panel() {
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).expect("test terminal should initialize");
        terminal
            .draw(|frame| {
                draw(
                    frame,
                    ControlState {
                        trim: 59,
                        muted: Some(false),
                        mono: Some(true),
                    },
                    -59,
                    None,
                )
            })
            .expect("test frame should render");

        let buffer = terminal.backend().buffer();
        let row_with = |needle: &str| {
            buffer
                .content()
                .chunks(100)
                .position(|row| {
                    row.iter()
                        .map(|cell| cell.symbol())
                        .collect::<String>()
                        .contains(needle)
                })
                .expect("expected text should be visible")
        };
        let header_row = row_with("828 REMOTE");
        let knob_row = row_with("plus fort");
        let footer_row = row_with("COMMANDES");

        assert_eq!(header_row, 6);
        assert_eq!(knob_row, 9);
        assert_eq!(footer_row, 21);
    }

    #[test]
    fn wide_layout_shows_db_readout_and_both_switches() {
        let text = rendered_text(
            100,
            30,
            ControlState {
                trim: 59,
                muted: Some(true),
                mono: Some(false),
            },
        );
        assert!(text.contains("-59 dB"));
        assert!(text.contains("MUTE"));
        assert!(text.contains("ON"));
        assert!(text.contains("STÉRÉO"));
        assert!(
            text.chars()
                .any(|symbol| ('\u{2800}'..='\u{28ff}').contains(&symbol))
        );
    }

    #[test]
    fn narrow_layout_preserves_unknown_switch_state() {
        let text = rendered_text(
            56,
            20,
            ControlState {
                trim: 59,
                muted: None,
                mono: Some(false),
            },
        );
        assert!(text.contains("-59 dB"));
        assert!(text.contains("MUTE"));
        assert!(text.contains("?"));
        assert!(text.contains("OFF"));
        assert!(!text.contains("MUTE ?"));
        assert!(!text.contains("MONO OFF"));
    }

    #[test]
    fn short_terminal_uses_the_compact_vertical_layout() {
        let text = rendered_text(
            90,
            16,
            ControlState {
                trim: 20,
                muted: Some(false),
                mono: Some(true),
            },
        );
        assert!(text.contains("-20 dB"));
        assert!(text.contains("MUTE"));
        assert!(text.contains("MONO"));
    }

    #[test]
    fn very_small_terminal_uses_a_compact_readout() {
        let text = rendered_text(
            30,
            8,
            ControlState {
                trim: 100,
                muted: None,
                mono: None,
            },
        );
        assert!(text.contains("-100 dB"));
        assert!(text.contains("MUTE ?"));
        assert!(text.contains("MONO ?"));
    }
}
