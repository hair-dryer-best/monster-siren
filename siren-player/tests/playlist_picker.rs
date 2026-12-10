mod common;

use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Rect, style::Modifier};
use siren_player::{
    app::{App, Focus, UiMode},
    config::{LAYOUT, SCROLL, THEME},
    db::Repository,
    input::Action,
    ui::{self, scrolling_text::ScrollingText},
};
use std::time::Duration;

fn setup(count: usize, long: bool) -> (App, Repository) {
    let mut app = common::app();
    let db = Repository::memory().unwrap();
    for index in 0..count {
        let name = if long {
            format!("Playlist {index:02} {} END", "中文👩‍💻e\u{301}".repeat(30))
        } else {
            format!("Playlist {index:02}")
        };
        db.create_playlist(&name).unwrap();
    }
    app.playlists = db.playlists().unwrap();
    app.focus = Focus::Browser;
    (app, db)
}

fn screen(app: &mut App, width: u16, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| {
            ui::prepare(app, frame.area());
            ui::draw(frame, app);
        })
        .unwrap();
    terminal.backend().buffer().clone()
}

fn inner(width: u16, height: u16) -> Rect {
    let popup_width = (u32::from(width) * u32::from(LAYOUT.popup_width_percent) / 100) as u16;
    let popup_height = LAYOUT.popup_height.min(height);
    Rect::new(
        (width - popup_width) / 2 + 1,
        (height - popup_height) / 2 + 1,
        popup_width.saturating_sub(2),
        popup_height.saturating_sub(2),
    )
}

fn row_text(buffer: &Buffer, rect: Rect, row: u16) -> String {
    (rect.x..rect.right())
        .map(|x| buffer[(x, rect.y + row)].symbol())
        .collect()
}

#[test]
fn selected_playlist_has_both_arrow_and_highlight_after_scrolling() {
    for (width, height) in [(72, 16), (100, 24), (160, 48)] {
        let (mut app, mut db) = setup(20, false);
        app.handle_action(Action::AddToPlaylist, &mut db);
        for selected in 0..20usize {
            let buffer = screen(&mut app, width, height);
            let rect = inner(width, height);
            let visible = rect.height.saturating_sub(3) as usize;
            let start = selected.saturating_sub(visible - 1);
            for row in 0..visible {
                let active = start + row == selected;
                let marker = &buffer[(rect.x, rect.y + row as u16)];
                let label = &buffer[(rect.x + 2, rect.y + row as u16)];
                assert_eq!(marker.symbol(), if active { ">" } else { " " });
                for cell in [marker, label] {
                    assert_eq!(cell.fg, if active { THEME.selected } else { THEME.normal });
                    assert_eq!(cell.modifier.contains(Modifier::BOLD), active);
                }
                assert!(row_text(&buffer, rect, row as u16).contains(
                    &format!("Playlist {:02}", start + row)
                ));
            }
            assert!(row_text(&buffer, rect, rect.height - 2).contains("Enter: add"));
            app.handle_action(Action::MoveDown, &mut db);
        }
    }
}

#[test]
fn long_names_never_wrap_over_the_next_row_or_the_footer() {
    for (width, height) in [(72, 16), (100, 24), (160, 48)] {
        let (mut app, mut db) = setup(12, true);
        app.handle_action(Action::AddToPlaylist, &mut db);
        for _ in 0..10 {
            app.handle_action(Action::MoveDown, &mut db);
        }
        for step in [0, 1, 25, 80, 130] {
            app.now = app.picker_since + SCROLL.initial_delay + SCROLL.step_interval * step;
            let buffer = screen(&mut app, width, height);
            let rect = inner(width, height);
            let visible = rect.height.saturating_sub(3);
            for row in 0..visible {
                assert_eq!(buffer[(rect.x - 1, rect.y + row)].symbol(), "│");
                assert_eq!(buffer[(rect.right(), rect.y + row)].symbol(), "│");
                let selected = row == visible - 1;
                assert_eq!(
                    buffer[(rect.x, rect.y + row)].symbol(),
                    if selected { ">" } else { " " }
                );
                if !selected {
                    assert!(row_text(&buffer, rect, row).contains('…'));
                }
            }
            assert!(row_text(&buffer, rect, rect.height - 3).trim().is_empty());
            assert!(row_text(&buffer, rect, rect.height - 2).contains("Esc: cancel"));
        }
    }
}

#[test]
fn picker_clock_resets_on_open_and_actual_selection_changes_only() {
    let (mut app, mut db) = setup(2, true);
    let browser_clock = app.selection_since;
    let track_clock = app.track_since;
    let lyric_clock = app.lyric_since;
    app.now += Duration::from_secs(20);
    app.handle_action(Action::AddToPlaylist, &mut db);
    assert_eq!(app.picker_since, app.now);
    let opened = app.picker_since;
    app.now += Duration::from_secs(1);
    app.handle_action(Action::MoveUp, &mut db);
    assert_eq!(app.picker_since, opened);
    app.handle_action(Action::MoveDown, &mut db);
    let moved = app.picker_since;
    assert_eq!(moved, app.now);
    app.now += Duration::from_secs(1);
    app.handle_action(Action::MoveDown, &mut db);
    assert_eq!(app.picker_since, moved);
    assert_eq!(app.selection_since, browser_clock);
    assert_eq!(app.track_since, track_clock);
    assert_eq!(app.lyric_since, lyric_clock);
    app.handle_action(Action::Cancel, &mut db);
    app.handle_action(Action::AddToPlaylist, &mut db);
    assert_eq!(app.picker_since, app.now);
}

#[test]
fn highlighted_destination_is_the_playlist_that_receives_the_original_track() {
    let (mut app, mut db) = setup(12, false);
    app.handle_action(Action::MoveDown, &mut db);
    let original = app.selected_track().unwrap();
    let selection = app.browser_selected;
    app.handle_action(Action::AddToPlaylist, &mut db);
    for _ in 0..10 {
        app.handle_action(Action::MoveDown, &mut db);
    }
    assert_eq!(app.browser_selected, selection);
    app.handle_action(Action::Enter, &mut db);
    assert!(matches!(app.mode, UiMode::Normal));
    assert_eq!(app.selected_track().as_ref(), Some(&original));
    for (index, playlist) in db.playlists().unwrap().iter().enumerate() {
        if index == 10 {
            assert_eq!(playlist.tracks, vec![original.clone()]);
        } else {
            assert!(playlist.tracks.is_empty());
        }
    }
    // Duplicate add still follows the original nonfatal behavior.
    app.handle_action(Action::AddToPlaylist, &mut db);
    for _ in 0..10 {
        app.handle_action(Action::MoveDown, &mut db);
    }
    app.handle_action(Action::Enter, &mut db);
    assert_eq!(app.notice, "Track is already in that playlist");
    assert_eq!(db.playlists().unwrap()[10].tracks.len(), 1);
}

#[test]
fn cancel_and_error_overlays_never_add_to_a_playlist_or_move_the_browser() {
    let (mut app, mut db) = setup(3, false);
    app.handle_action(Action::MoveDown, &mut db);
    let before = app.browser_selected;
    app.handle_action(Action::AddToPlaylist, &mut db);
    app.handle_action(Action::MoveDown, &mut db);
    app.show_error("Test error".into());
    app.handle_action(Action::MoveDown, &mut db);
    assert!(matches!(app.mode, UiMode::PlaylistPicker { selected: 1, .. }));
    let buffer = screen(&mut app, 100, 24);
    let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
    assert!(text.contains("Test error"));
    assert!(!text.contains("Add to playlist"));
    app.handle_action(Action::Cancel, &mut db);
    assert!(matches!(app.mode, UiMode::PlaylistPicker { selected: 1, .. }));
    app.handle_action(Action::Cancel, &mut db);
    assert!(matches!(app.mode, UiMode::Normal));
    assert_eq!(app.browser_selected, before);
    assert!(db.playlists().unwrap().iter().all(|p| p.tracks.is_empty()));
}

#[test]
fn empty_picker_and_terminal_resize_remain_safe() {
    let (mut app, mut db) = setup(0, false);
    app.handle_action(Action::AddToPlaylist, &mut db);
    assert!(matches!(app.mode, UiMode::Normal));
    assert_eq!(app.notice, "Create a playlist first with c");
    app.mode = UiMode::PlaylistPicker { cid: "A".into(), selected: 0 };
    for (width, height) in [(0, 0), (1, 1), (71, 16), (72, 16), (120, 32)] {
        screen(&mut app, width, height);
    }
    let buffer = screen(&mut app, 72, 16);
    let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
    assert!(text.contains("No playlists"));
    app.handle_action(Action::MoveDown, &mut db);
    app.handle_action(Action::MoveUp, &mut db);
    app.handle_action(Action::Enter, &mut db);
    assert!(matches!(app.mode, UiMode::Normal));
    assert!(app.error.is_none());
}

#[test]
fn selected_picker_label_uses_the_same_continuous_marquee_as_other_widgets() {
    let (mut app, mut db) = setup(2, false);
    app.playlists[0].name = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".repeat(4);
    app.handle_action(Action::AddToPlaylist, &mut db);
    let rect = inner(100, 24);
    let name_width = rect.width.saturating_sub(2) as usize;
    // At this offset the tail, three-space gap and the head are all visible.
    app.now = app.picker_since + SCROLL.initial_delay + SCROLL.step_interval * 100;
    let buffer = screen(&mut app, 100, 24);
    let expected = ScrollingText::render(
        &app.playlists[0].name,
        name_width,
        app.now.duration_since(app.picker_since),
        true,
    );
    assert!(expected.contains("WXYZ   ABC"));
    assert_eq!(row_text(&buffer, rect, 0), format!("> {expected}"));
    assert!(row_text(&buffer, rect, 1).contains("Playlist 01"));
}
