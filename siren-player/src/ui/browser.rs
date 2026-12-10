use super::scrolling_text::ScrollingText;
use crate::{
    app::{App, Focus, UiMode},
    config::{LAYOUT, THEME},
    model::BrowserMode,
};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    widgets::{Block, Borders, Paragraph},
};

/// Usable item rows exclude the two borders and the Browser footer.
pub(super) fn visible_rows(area: Rect) -> usize {
    area.height.saturating_sub(3) as usize
}

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let focused = app.focus == Focus::Browser;
    let title = format!(
        " {} · {} ",
        ScrollingText::truncate(&app.browser_title(), area.width.saturating_sub(14) as usize),
        app.visible.len()
    );
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if focused {
            THEME.focused
        } else {
            THEME.secondary
        }));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let rows = visible_rows(area);
    let start = app
        .browser_viewport
        .visible_offset(app.browser_selected, app.visible.len(), rows);
    for (row, cid) in app.visible.iter().skip(start).take(rows).enumerate() {
        let selected = start + row == app.browser_selected;
        let selected_prefix = if selected { ">" } else { " " };
        let row_area = Rect::new(inner.x, inner.y + row as u16, inner.width, 1);
        let elapsed = app.now.duration_since(app.selection_since);
        if matches!(app.browser, BrowserMode::Albums) {
            if let Some(album) = app.library.albums.get(cid) {
                let label = ScrollingText::render(
                    &album.name,
                    inner.width.saturating_sub(2) as usize,
                    elapsed,
                    focused && selected,
                );
                frame.render_widget(
                    Paragraph::new(format!("{selected_prefix} {label}")).style(
                        Style::default().fg(if selected {
                            THEME.selected
                        } else {
                            THEME.normal
                        }),
                    ),
                    row_area,
                );
            }
            continue;
        }
        let Some(track) = app.library.tracks.get(cid) else {
            continue;
        };
        let playing = app.playback.current_cid.as_ref() == Some(cid);
        let prefix = format!(
            "{selected_prefix}{}{}{} ",
            if playing { "*" } else { " " },
            if app.favorites.contains(cid) {
                "+"
            } else {
                " "
            },
            if track.available { " " } else { "!" }
        );
        let color = if selected {
            THEME.selected
        } else if !track.available {
            THEME.unavailable
        } else if playing {
            THEME.playing
        } else {
            THEME.normal
        };
        let prefix_width = 5.min(row_area.width);
        frame.render_widget(
            Paragraph::new(prefix).style(Style::default().fg(color)),
            Rect::new(row_area.x, row_area.y, prefix_width, 1),
        );
        let body = Rect::new(
            row_area.x + prefix_width,
            row_area.y,
            row_area.width.saturating_sub(prefix_width),
            1,
        );
        let columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(LAYOUT.track_title_width_percent),
                Constraint::Percentage(100 - LAYOUT.track_title_width_percent),
            ])
            .split(body);
        let title = ScrollingText::render(
            &track.title,
            columns[0].width.saturating_sub(1) as usize,
            elapsed,
            focused && selected,
        );
        let artists = ScrollingText::render(
            &track.artists.join(" / "),
            columns[1].width as usize,
            elapsed,
            focused && selected,
        );
        frame.render_widget(
            Paragraph::new(title).style(Style::default().fg(color)),
            columns[0],
        );
        frame.render_widget(
            Paragraph::new(artists).style(Style::default().fg(color)),
            columns[1],
        );
    }
    if app.visible.is_empty() {
        let message = if app.loading {
            "Loading library…"
        } else if !app.query.is_empty() {
            "No matches"
        } else {
            "No tracks"
        };
        frame.render_widget(
            Paragraph::new(message).style(Style::default().fg(THEME.secondary)),
            Rect::new(
                inner.x,
                inner.y,
                inner.width,
                inner.height.saturating_sub(1),
            ),
        );
    }
    let footer = if matches!(app.mode, UiMode::Search) {
        format!("/{}  [Up/Down · Enter · Esc]", app.query)
    } else if app.loading {
        "Loading library…".into()
    } else if !app.notice.is_empty() {
        app.notice.clone()
    } else {
        "/: search  ?: help  * current  + favorite  ! unavailable".into()
    };
    frame.render_widget(
        Paragraph::new(ScrollingText::truncate(&footer, inner.width as usize)).style(
            Style::default().fg(if app.notice.is_empty() {
                THEME.secondary
            } else {
                THEME.warning
            }),
        ),
        Rect::new(
            inner.x,
            inner.y + inner.height.saturating_sub(1),
            inner.width,
            1,
        ),
    );
}
