use std::f64::consts::PI;

use crate::command::{OutputSource, OutputState};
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

#[derive(Clone, Copy)]
enum SwitchValue {
    On,
    Off,
    Unknown,
    Unavailable,
}

pub fn draw(
    frame: &mut Frame<'_>,
    source: OutputSource,
    state: &OutputState,
    db: Option<i16>,
    notice: Option<&str>,
) {
    let area = frame.area();
    frame.render_widget(
        Block::default().style(Style::default().bg(BACKGROUND)),
        area,
    );

    if area.width < 34 || area.height < 16 {
        draw_too_small(frame, area, source, state, db, notice);
        return;
    }

    let wide = area.width >= 78 && area.height >= 18;
    let multiline_legend = notice.is_none() && area.width < 43;
    let max_height = if wide {
        18
    } else if multiline_legend {
        22
    } else {
        21
    };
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
            Constraint::Length(if multiline_legend { 5 } else { 3 }),
        ])
        .areas(app_area);

    draw_header(frame, header, source, db);
    if wide {
        draw_wide_body(frame, body, source, state);
    } else {
        draw_narrow_body(frame, body, source, state);
    }
    draw_footer(frame, footer, notice);
}

fn draw_header(frame: &mut Frame<'_>, area: Rect, source: OutputSource, db: Option<i16>) {
    let db_label = db.map_or_else(|| "— dB".to_owned(), |value| format!("{value} dB"));
    let title = Line::from(vec![
        Span::styled("←  ", Style::default().fg(CYAN)),
        Span::styled(
            source.label(),
            Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
        ),
        Span::styled("  →   VOLUME   ", Style::default().fg(MUTED_TEXT)),
        Span::styled(
            db_label,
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

fn draw_wide_body(frame: &mut Frame<'_>, area: Rect, source: OutputSource, state: &OutputState) {
    let [mute, center, mono] = Layout::default()
        .direction(LayoutDirection::Horizontal)
        .constraints([
            Constraint::Length(18),
            Constraint::Min(34),
            Constraint::Length(18),
        ])
        .areas(area);

    draw_switch(
        frame,
        mute,
        SwitchKind::Mute,
        switch_value(state.muted, false),
    );
    draw_knob(frame, center, state.trim);
    draw_switch(
        frame,
        mono,
        SwitchKind::Mono,
        switch_value(state.mono, !source.supports_mono()),
    );
}

fn draw_narrow_body(frame: &mut Frame<'_>, area: Rect, source: OutputSource, state: &OutputState) {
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
    draw_switch(
        frame,
        mute,
        SwitchKind::Mute,
        switch_value(state.muted, false),
    );
    draw_switch(
        frame,
        mono,
        SwitchKind::Mono,
        switch_value(state.mono, !source.supports_mono()),
    );
}

fn switch_value(value: Option<bool>, unavailable: bool) -> SwitchValue {
    if unavailable {
        SwitchValue::Unavailable
    } else {
        match value {
            Some(true) => SwitchValue::On,
            Some(false) => SwitchValue::Off,
            None => SwitchValue::Unknown,
        }
    }
}

fn draw_knob(frame: &mut Frame<'_>, area: Rect, trim: Option<u8>) {
    let inner_width = f64::from(area.width.saturating_sub(2).max(1));
    let inner_height = f64::from(area.height.saturating_sub(2).max(1));
    // Braille cells are twice as wide as they are tall in dot coordinates.
    let x_half = (inner_width / (2.0 * inner_height)).max(0.8);
    let ring = Circle {
        x: 0.0,
        y: 0.0,
        radius: 0.70,
        color: BORDER,
    };
    let hub = Circle {
        x: 0.0,
        y: 0.0,
        radius: 0.09,
        color: TEXT,
    };
    let needle = trim.map(|trim| {
        let loudness = 1.0 - f64::from(trim) / 100.0;
        let angle = (-0.75 + 1.5 * loudness) * PI;
        CanvasLine::new(0.0, 0.0, 0.52 * angle.cos(), 0.52 * angle.sin(), CYAN)
    });
    let title = if trim.is_some() {
        "VOLUME • ↑ plus fort / ↓ moins fort"
    } else {
        "VOLUME • en attente de CueMix"
    };

    frame.render_widget(
        Canvas::default()
            .block(panel_block(title))
            .marker(Marker::Braille)
            .x_bounds([-x_half, x_half])
            .y_bounds([-1.0, 1.0])
            .paint(|context| {
                context.draw(&ring);
                if let Some(needle) = &needle {
                    context.draw(needle);
                }
                context.draw(&hub);
            }),
        area,
    );
}

fn draw_switch(frame: &mut Frame<'_>, area: Rect, kind: SwitchKind, state: SwitchValue) {
    let (title, value, detail, color) = match (kind, state) {
        (SwitchKind::Mute, SwitchValue::On) => ("MUTE", "ON", "MUET", RED),
        (SwitchKind::Mute, SwitchValue::Off) => ("MUTE", "OFF", "SON ACTIF", GREEN),
        (SwitchKind::Mute, SwitchValue::Unknown) => ("MUTE", "?", "ÉTAT INCONNU", AMBER),
        (SwitchKind::Mono, SwitchValue::On) => ("MONO", "ON", "MONO", AMBER),
        (SwitchKind::Mono, SwitchValue::Off) => ("MONO", "OFF", "STÉRÉO", CYAN),
        (SwitchKind::Mono, SwitchValue::Unknown) => ("MONO", "?", "ÉTAT INCONNU", AMBER),
        (SwitchKind::Mono, SwitchValue::Unavailable) => {
            ("MONO", "N/A", "NON DISPONIBLE", MUTED_TEXT)
        }
        (SwitchKind::Mute, SwitchValue::Unavailable) => {
            ("MUTE", "N/A", "NON DISPONIBLE", MUTED_TEXT)
        }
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

fn command_legend(width: u16) -> Vec<Line<'static>> {
    match width {
        86.. => vec![Line::from(
            "←/→ panneau   ↑/↓ volume   Maj+↑/↓ ±3 dB   m mute   o mono   q quitter",
        )],
        56.. => vec![Line::from(
            "←/→ choix  ↑/↓ vol  Maj±3dB  m mute  o mono  q sortir",
        )],
        43.. => vec![Line::from("←→ écran ↑↓ vol Maj±3 m mute o mono q fin")],
        _ => vec![
            Line::from("←/→ panneau"),
            Line::from("↑/↓ volume  Maj ±3 dB"),
            Line::from("m mute  o mono  q quitter"),
        ],
    }
}

fn draw_footer(frame: &mut Frame<'_>, area: Rect, notice: Option<&str>) {
    let color = if notice.is_some() { AMBER } else { MUTED_TEXT };
    let paragraph = match notice {
        Some(text) => Paragraph::new(text),
        None => Paragraph::new(command_legend(area.width)),
    };
    frame.render_widget(
        paragraph
            .style(Style::default().fg(color))
            .alignment(Alignment::Center)
            .block(panel_block("COMMANDES")),
        area,
    );
}

fn draw_too_small(
    frame: &mut Frame<'_>,
    area: Rect,
    source: OutputSource,
    state: &OutputState,
    db: Option<i16>,
    notice: Option<&str>,
) {
    let mute = switch_label(state.muted);
    let mono = if source.supports_mono() {
        switch_label(state.mono)
    } else {
        "N/A"
    };
    let db_label = db.map_or_else(|| "— dB".to_owned(), |value| format!("{value} dB"));
    let help_or_notice = match notice {
        Some(message) => Line::from(Span::styled(
            message,
            Style::default().fg(AMBER).add_modifier(Modifier::BOLD),
        )),
        None => Line::from(Span::styled(
            "←/→ panel  ↑/↓ volume  m mute  o mono  q quitter",
            Style::default().fg(MUTED_TEXT),
        )),
    };
    let lines = vec![
        Line::from(vec![
            Span::styled(source.label(), Style::default().fg(TEXT)),
            Span::raw("  "),
            Span::styled(
                db_label,
                Style::default().fg(GREEN).add_modifier(Modifier::BOLD),
            ),
        ]),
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

    fn rendered_text(width: u16, height: u16, source: OutputSource, state: OutputState) -> String {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).expect("test terminal should initialize");
        terminal
            .draw(|frame| {
                draw(
                    frame,
                    source,
                    &state,
                    state.trim.map(|trim| -(trim as i16)),
                    None,
                )
            })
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
    fn command_legend_fits_the_footer_at_responsive_widths() {
        for width in [34, 43, 56, 65, 86, 100] {
            let lines = command_legend(width);
            assert!(!lines.is_empty());
            for line in lines {
                let line_width = line
                    .spans
                    .iter()
                    .map(|span| span.content.chars().count())
                    .sum::<usize>();
                assert!(line_width <= usize::from(width - 2));
            }
        }
        assert_eq!(command_legend(34).len(), 3);
    }

    #[test]
    fn medium_width_layout_shows_the_complete_command_legend() {
        let text = rendered_text(65, 24, OutputSource::Monitor, OutputState::default());
        for control in [
            "←/→ choix",
            "↑/↓ vol",
            "Maj±3dB",
            "m mute",
            "o mono",
            "q sortir",
        ] {
            assert!(text.contains(control), "missing legend item: {control}");
        }
    }

    #[test]
    fn tall_terminal_uses_a_centered_compact_app_panel() {
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).expect("test terminal should initialize");
        let state = OutputState {
            trim: Some(59),
            muted: Some(false),
            mono: Some(true),
        };
        terminal
            .draw(|frame| draw(frame, OutputSource::Monitor, &state, Some(-59), None))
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
        assert_eq!(row_with("828 REMOTE"), 6);
        assert_eq!(row_with("plus fort"), 9);
        assert_eq!(row_with("COMMANDES"), 21);
    }

    #[test]
    fn wide_monitor_layout_shows_db_and_both_switches() {
        let state = OutputState {
            trim: Some(59),
            muted: Some(true),
            mono: Some(false),
        };
        let text = rendered_text(100, 30, OutputSource::Monitor, state);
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
    fn headphones_panel_scopes_state_and_marks_mono_unavailable() {
        let state = OutputState {
            trim: Some(32),
            muted: Some(false),
            mono: None,
        };
        let text = rendered_text(56, 20, OutputSource::Headphones1, state);
        assert!(text.contains("HEADPHONES #1"));
        assert!(text.contains("-32 dB"));
        assert!(text.contains("MUTE"));
        assert!(text.contains("OFF"));
        assert!(text.contains("MONO"));
        assert!(text.contains("N/A"));
        assert!(!text.contains("MONO ?"));
    }

    #[test]
    fn unknown_headphones_trim_shows_pending_state() {
        let text = rendered_text(56, 20, OutputSource::Headphones1, OutputState::default());
        assert!(text.contains("— dB"));
        assert!(text.contains("en attente de CueMix"));
        assert!(text.contains("MUTE"));
        assert!(text.contains("?"));
    }

    #[test]
    fn short_terminal_uses_the_compact_vertical_layout() {
        let state = OutputState {
            trim: Some(20),
            muted: Some(false),
            mono: Some(true),
        };
        let text = rendered_text(90, 16, OutputSource::Monitor, state);
        assert!(text.contains("MONITOR"));
        assert!(text.contains("-20 dB"));
        assert!(text.contains("MUTE"));
    }

    #[test]
    fn very_small_terminal_uses_a_compact_readout() {
        let state = OutputState::default();
        let text = rendered_text(30, 8, OutputSource::Headphones1, state);
        assert!(text.contains("HEADPHONES #1"));
        assert!(text.contains("— dB"));
        assert!(text.contains("MUTE ?"));
        assert!(text.contains("MONO N/A"));
    }
}
