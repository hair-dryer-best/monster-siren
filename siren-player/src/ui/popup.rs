use super::scrolling_text::{ScrollingText, sanitize_for_terminal};
use crate::{
    app::{App, ConfirmKind, TextInputKind, UiMode},
    config::{LAYOUT, THEME},
    input::keymap,
};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

pub fn draw(frame: &mut Frame, app: &App) {
    let (title, body, color, offset) = if let Some(error) = &app.error {
        (
            "Error",
            Text::from(format!(
                "{}\n\nEnter / Esc to close",
                sanitize_for_terminal(error)
            )),
            THEME.error,
            0,
        )
    } else {
        match &app.mode {
            UiMode::Normal | UiMode::Search => return,
            UiMode::TextInput { kind, text } => (
                match kind {
                    TextInputKind::Create => "Create playlist",
                    TextInputKind::Rename(_) => "Rename playlist",
                },
                Text::from(format!(
                    "{}▏\n\nEnter: save   Esc: cancel   Ctrl+U: clear",
                    ScrollingText::render(
                        text,
                        (frame
                            .area()
                            .width
                            .saturating_mul(LAYOUT.popup_width_percent)
                            / 100u16)
                            .saturating_sub(6) as usize,
                        app.now.duration_since(app.selection_since),
                        true
                    )
                )),
                THEME.focused,
                0,
            ),
            UiMode::Confirm { kind, yes } => {
                let question = match kind {
                    ConfirmKind::Fallback => {
                        "当前 Catalog 中没有歌曲。\n是否扫描 source/ 目录？".into()
                    }
                    ConfirmKind::DeletePlaylist(id) => format!(
                        "Delete playlist “{}”?",
                        sanitize_for_terminal(
                            &app.playlists
                                .iter()
                                .find(|p| p.id == *id)
                                .map(|p| p.name.clone())
                                .unwrap_or_default()
                        )
                    ),
                };
                // 与 sources 面板 / playlist picker 保持一致：选中 = selected，未选中 = normal。
                let normal_style = Style::default().fg(THEME.normal);
                let selected_style = Style::default().fg(THEME.selected);
                let (yes_style, no_style) = if *yes {
                    (selected_style, normal_style)
                } else {
                    (normal_style, selected_style)
                };
                let (yes_prefix, no_prefix) = if *yes { ("> ", "  ") } else { ("  ", "> ") };
                let mut lines: Vec<Line<'static>> = question
                    .lines()
                    .map(|line| Line::raw(line.to_owned()))
                    .collect();
                lines.push(Line::raw(""));
                lines.push(Line::from(vec![
                    Span::styled(yes_prefix, yes_style),
                    Span::styled("Yes", yes_style),
                    Span::raw("      "),
                    Span::styled(no_prefix, no_style),
                    Span::styled("No", no_style),
                ]));
                lines.push(Line::raw(""));
                lines.push(Line::raw("y / n · h / l: choose · Enter: confirm · Esc: No"));
                ("Confirm", Text::from(lines), THEME.warning, 0)
                // (
                //     "Confirm",
                //     format!(
                //         "{question}\n\n{}Yes      {}No\n\ny / n · h / l: choose · Enter: confirm · Esc: No",
                //         if *yes { "> " } else { "  " },
                //         if *yes { "  " } else { "> " }
                //     ),
                //     THEME.warning,
                //     0,
                // )
            }
            UiMode::PlaylistPicker { selected, .. } => {
                draw_playlist_picker(frame, app, *selected);
                return;
            }
            UiMode::Help { offset } => {
                let mut lines = vec![
                    "gg                Go to top".into(),
                    "Ctrl+C            Quit in every mode".into(),
                    "Input: Ctrl+U clear; q inserts text; Esc cancels".into(),
                ];
                lines.extend(
                    keymap::BINDINGS
                        .iter()
                        .map(|b| format!("{:<18}{}", b.label, b.description)),
                );
                lines.push("j / k: scroll help     ? / Esc: close".into());
                (
                    "Help — j / k to scroll, ? / Esc to close",
                    Text::from(lines.join("\n")),
                    THEME.focused,
                    *offset as u16,
                )
            }
        }
    };
    let area = popup_area(
        frame.area(),
        matches!(app.mode, UiMode::Help { .. }) && app.error.is_none(),
    );
    frame.render_widget(Clear, area);
    let popup = Paragraph::new(body)
        .block(
            Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(color)),
        )
        .style(Style::default().fg(THEME.normal))
        .wrap(Wrap { trim: false })
        .scroll((offset, 0));
    frame.render_widget(popup, area);
}

fn popup_area(all: Rect, full_height: bool) -> Rect {
    let width = (u32::from(all.width) * u32::from(LAYOUT.popup_width_percent) / 100)
        .min(u32::from(all.width)) as u16;
    let height = if full_height {
        all.height.saturating_sub(2)
    } else {
        LAYOUT.popup_height.min(all.height)
    };
    Rect::new(
        all.x + (all.width - width) / 2,
        all.y + (all.height - height) / 2,
        width,
        height,
    )
}

fn draw_playlist_picker(frame: &mut Frame, app: &App, selected: usize) {
    let area = popup_area(frame.area(), false);
    let block = Block::default()
        .title("Add to playlist")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(THEME.focused));
    let inner = block.inner(area);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);
    // Keep the original seven rows at the default popup height. Measure against
    // the actual inner area so long names cannot wrap and displace the highlight.
    let visible = inner.height.saturating_sub(3) as usize;
    let start = selected.saturating_sub(visible.saturating_sub(1));
    for (row, (index, playlist)) in app
        .playlists
        .iter()
        .enumerate()
        .skip(start)
        .take(visible)
        .enumerate()
    {
        let active = index == selected;
        let label = ScrollingText::render(
            &playlist.name,
            inner.width.saturating_sub(2) as usize,
            app.now.saturating_duration_since(app.picker_since),
            active,
        );
        let prefix = if active { "> " } else { "  " };
        let style = if active {
            Style::default()
                .fg(THEME.selected)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(THEME.normal)
        };
        frame.render_widget(
            Paragraph::new(format!("{prefix}{label}")).style(style),
            Rect::new(inner.x, inner.y + row as u16, inner.width, 1),
        );
    }
    if app.playlists.is_empty() && visible > 0 {
        frame.render_widget(
            Paragraph::new(ScrollingText::truncate("No playlists", inner.width as usize))
            .style(Style::default().fg(THEME.secondary)),
            Rect::new(inner.x, inner.y, inner.width, 1),
        );
    }
    if inner.height >= 2 {
        frame.render_widget(
            Paragraph::new(ScrollingText::truncate(
                "j / k: select   Enter: add   Esc: cancel",
                inner.width as usize,
            ))
            .style(Style::default().fg(THEME.normal)),
            Rect::new(inner.x, inner.y + inner.height - 2, inner.width, 1),
        );
    }
}
