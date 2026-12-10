use super::scrolling_text::ScrollingText;
use crate::{
    app::App,
    config::{PLAYER_LYRIC_PADDING_ROWS, THEME},
};
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::Style,
    widgets::{Block, Borders, Gauge, Paragraph},
};
use std::time::Duration;

pub fn time(value: Option<Duration>) -> String {
    match value {
        Some(d) => format!("{:02}:{:02}", d.as_secs() / 60, d.as_secs() % 60),
        None => "--:--".into(),
    }
}
pub fn ratio(position: Duration, duration: Option<Duration>) -> f64 {
    duration
        .filter(|d| !d.is_zero())
        .map(|d| (position.as_secs_f64() / d.as_secs_f64()).clamp(0.0, 1.0))
        .unwrap_or(0.0)
}
pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(" Player ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(THEME.secondary));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let mode = app.playback.mode.label();
    let mode_width = 13.min(inner.width);
    let label = app
        .playback
        .current_cid
        .as_ref()
        .map(|cid| {
            let text = app
                .library
                .tracks
                .get(cid)
                .map(|t| format!("{} — {}", t.title, t.artists.join(" / ")))
                .unwrap_or_else(|| cid.clone());
            format!("{:?}: {text}", app.playback.status)
        })
        .unwrap_or_else(|| "No track selected".into());
    let label = ScrollingText::render(
        &label,
        inner.width.saturating_sub(mode_width + 1) as usize,
        app.now.duration_since(app.track_since),
        true,
    );
    frame.render_widget(
        Paragraph::new(label).style(Style::default().fg(THEME.playing)),
        Rect::new(inner.x, inner.y, inner.width.saturating_sub(mode_width), 1),
    );
    frame.render_widget(
        Paragraph::new(mode)
            .alignment(Alignment::Right)
            .style(Style::default().fg(THEME.secondary)),
        Rect::new(inner.right() - mode_width, inner.y, mode_width, 1),
    );
    for (i, text) in app
        .lyrics
        .window(app.playback.position)
        .into_iter()
        .enumerate()
    {
        let text = ScrollingText::render(
            text,
            inner.width.saturating_sub(2) as usize,
            app.now.duration_since(app.lyric_since),
            true,
        );
        let text = format!("{}{}", if i == 1 { "> " } else { "  " }, text);
        frame.render_widget(
            Paragraph::new(text)
                .alignment(Alignment::Center)
                .style(Style::default().fg(if i == 1 {
                    THEME.lyric_current
                } else {
                    THEME.lyric_inactive
                })),
            Rect::new(
                inner.x,
                inner.y + i as u16 + 1 + PLAYER_LYRIC_PADDING_ROWS,
                inner.width,
                1,
            ),
        );
    }
    let label = format!(
        "{} / {}   Vol {:3.0}%",
        time(Some(app.playback.position)),
        time(app.playback.duration),
        app.playback.volume * 100.0
    );
    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(THEME.progress))
        .ratio(ratio(app.playback.position, app.playback.duration))
        .label(label);
    frame.render_widget(
        gauge,
        Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, 1),
    );
}
