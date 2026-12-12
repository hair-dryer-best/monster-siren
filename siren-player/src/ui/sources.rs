use super::scrolling_text::ScrollingText;
use crate::{
    app::{App, Focus},
    config::THEME,
};
use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    widgets::{Block, Borders, Paragraph},
};

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let focused = app.focus == Focus::Sources;
    let block = Block::default()
        .title(if focused {
            "Sources [ACTIVE]"
        } else {
            "Sources "
        })
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if focused {
            THEME.focused
        } else {
            THEME.secondary
        }));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let names = app.source_names();
    let mut rows = Vec::new();
    for (index, name) in names.into_iter().enumerate() {
        if index == 3 {
            rows.push((None, String::new()));
            rows.push((None, "Playlists".into()));
        }
        rows.push((Some(index), name));
    }
    if app.playlists.is_empty() {
        rows.push((None, String::new()));
        rows.push((None, "Playlists (c: create)".into()));
    }
    let visual_selected = app.source_selected + if app.source_selected >= 3 { 2 } else { 0 };
    let start = visual_selected.saturating_sub(inner.height.saturating_sub(1) as usize);
    for (row, (index, name)) in rows
        .iter()
        .skip(start)
        .take(inner.height as usize)
        .enumerate()
    {
        let selected = *index == Some(app.source_selected);
        let prefix = if selected { "> " } else { "  " };
        let text = ScrollingText::render(
            name,
            inner.width.saturating_sub(2) as usize,
            app.now.duration_since(app.selection_since),
            selected && focused,
        );
        let color = if selected {
            THEME.selected
        } else if index.is_none() {
            THEME.secondary
        } else {
            THEME.normal
        };
        frame.render_widget(
            Paragraph::new(format!("{prefix}{text}")).style(Style::default().fg(color)),
            Rect::new(inner.x, inner.y + row as u16, inner.width, 1),
        );
    }
}
