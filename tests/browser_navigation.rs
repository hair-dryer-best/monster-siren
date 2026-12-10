mod common;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use siren_player::{
    app::{App, Effect, Focus, UiMode},
    config::LAYOUT,
    db::Repository,
    input::{Action, InputResolver},
    library::LibraryEvent,
    model::*,
    player::PlayerCommand,
    ui,
};
use std::collections::HashSet;

fn library(album_count: usize, tracks_per_album: usize) -> LibrarySnapshot {
    let template = common::library().tracks["A"].clone();
    let mut library = LibrarySnapshot::default();
    for album_index in 0..album_count {
        let album_cid = format!("album-{album_index:03}");
        let mut songs = Vec::new();
        for track_index in 0..tracks_per_album {
            let mut track = template.clone();
            track.cid = format!("song-{album_index:03}-{track_index:03}");
            track.title = format!("Track {album_index:03}-{track_index:03}");
            track.album_cid = Some(album_cid.clone());
            songs.push(track.cid.clone());
            library.tracks.insert(track.cid.clone(), track);
        }
        library.albums.insert(
            album_cid.clone(),
            Album {
                cid: album_cid,
                name: format!("Album {album_index:03}"),
                songs,
            },
        );
    }
    library.sort_library();
    library
}

fn snapshot(app: &mut App, library: LibrarySnapshot) {
    app.on_library(LibraryEvent::Snapshot {
        snapshot: library,
        warnings: Vec::new(),
    });
}

fn setup(albums: bool, count: usize, tracks: usize) -> (App, Repository) {
    let mut app = App::new(RuntimeState::default(), HashSet::new(), Vec::new(), None);
    let mut db = Repository::memory().unwrap();
    snapshot(&mut app, library(count, tracks));
    if albums {
        app.handle_action(Action::MoveDown, &mut db);
    }
    app.handle_action(Action::FocusRight, &mut db);
    app.set_browser_rows(12);
    (app, db)
}

fn move_by(app: &mut App, db: &mut Repository, action: Action, count: usize) {
    for _ in 0..count {
        app.handle_action(action.clone(), db);
    }
}

fn screen(app: &mut App, width: u16, height: u16) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| {
            ui::prepare(app, frame.area());
            ui::draw(frame, app);
        })
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(width.max(1)))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect())
        .collect()
}

#[test]
fn long_track_list_follows_both_anchors_and_releases_at_ends() {
    let (mut app, mut db) = setup(false, 1, 100);
    for selected in 1usize..100 {
        app.handle_action(Action::MoveDown, &mut db);
        assert_eq!(app.browser_selected, selected);
        assert_eq!(app.browser_viewport.offset(), selected.saturating_sub(7).min(88));
    }
    app.handle_action(Action::MoveDown, &mut db);
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (99, 88));
    for selected in (0usize..99).rev() {
        app.handle_action(Action::MoveUp, &mut db);
        assert_eq!(app.browser_selected, selected);
        assert_eq!(app.browser_viewport.offset(), selected.saturating_sub(4).min(88));
    }
    app.handle_action(Action::MoveUp, &mut db);
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (0, 0));
}

#[test]
fn j_k_and_arrow_keys_use_the_same_scrolling_path() {
    let (mut app, mut db) = setup(false, 1, 100);
    let mut input = InputResolver::default();
    for code in [KeyCode::Char('j'), KeyCode::Down].into_iter().cycle().take(40) {
        let action = input
            .resolve(
                KeyEvent::new(code, KeyModifiers::NONE),
                app.input_mode(),
                app.now,
            )
            .unwrap();
        app.handle_action(action, &mut db);
    }
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (40, 33));
    for code in [KeyCode::Char('k'), KeyCode::Up].into_iter().cycle().take(40) {
        let action = input
            .resolve(
                KeyEvent::new(code, KeyModifiers::NONE),
                app.input_mode(),
                app.now,
            )
            .unwrap();
        app.handle_action(action, &mut db);
    }
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (0, 0));
}

#[test]
fn top_and_bottom_jumps_and_short_or_empty_lists_remain_well_defined() {
    for count in [0, 1, 5, 12, 13, 100] {
        let (mut app, mut db) = setup(false, 1, count);
        app.handle_action(Action::GoBottom, &mut db);
        assert_eq!(app.browser_selected, count.saturating_sub(1));
        assert_eq!(app.browser_viewport.offset(), count.saturating_sub(12));
        move_by(&mut app, &mut db, Action::MoveUp, count + 2);
        assert_eq!((app.browser_selected, app.browser_viewport.offset()), (0, 0));
        app.handle_action(Action::GoBottom, &mut db);
        app.handle_action(Action::GoTop, &mut db);
        assert_eq!((app.browser_selected, app.browser_viewport.offset()), (0, 0));
    }
}

#[test]
fn returning_from_album_restores_the_entire_parent_screen() {
    let (mut app, mut db) = setup(true, 100, 32);
    let height = 12 + LAYOUT.player_bar_height + 3;
    move_by(&mut app, &mut db, Action::MoveDown, 40);
    let before = screen(&mut app, 120, height);
    assert_eq!(app.browser_viewport.offset(), 33);
    app.handle_action(Action::Enter, &mut db);
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (0, 0));
    app.handle_action(Action::GoBottom, &mut db);
    screen(&mut app, 120, height);
    app.handle_action(Action::Cancel, &mut db);
    let after = screen(&mut app, 120, height);
    assert_eq!(app.visible[app.browser_selected], "album-040");
    assert_eq!(app.focus, Focus::Browser);
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (40, 33));
    assert_eq!(before, after);
}

#[test]
fn return_does_not_reanchor_a_selection_inside_the_band() {
    let (mut app, mut db) = setup(true, 100, 32);
    move_by(&mut app, &mut db, Action::MoveDown, 40);
    move_by(&mut app, &mut db, Action::MoveUp, 2);
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (38, 33));
    app.handle_action(Action::Enter, &mut db);
    app.handle_action(Action::Cancel, &mut db);
    app.set_browser_rows(12);
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (38, 33));
    app.handle_action(Action::MoveUp, &mut db);
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (37, 33));
}

#[test]
fn returning_from_the_last_album_keeps_the_last_page_full() {
    let (mut app, mut db) = setup(true, 100, 1);
    app.handle_action(Action::GoBottom, &mut db);
    app.handle_action(Action::Enter, &mut db);
    app.handle_action(Action::Cancel, &mut db);
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (99, 88));
}

#[test]
fn repeated_album_round_trips_do_not_reuse_an_old_parent_position() {
    let (mut app, mut db) = setup(true, 100, 32);
    for selected in [40, 60, 20, 0, 99] {
        app.handle_action(Action::GoTop, &mut db);
        move_by(&mut app, &mut db, Action::MoveDown, selected);
        let before = (app.browser_selected, app.browser_viewport);
        app.handle_action(Action::Enter, &mut db);
        app.handle_action(Action::GoBottom, &mut db);
        app.handle_action(Action::Cancel, &mut db);
        assert_eq!((app.browser_selected, app.browser_viewport), before);
    }
}

#[test]
fn album_search_enter_returns_to_the_same_identity_in_the_full_list() {
    let (mut app, mut db) = setup(true, 100, 32);
    app.library.albums.get_mut("album-040").unwrap().name = "Album 040 UniqueNeedle".into();
    app.rebuild_view();
    app.handle_action(Action::Search, &mut db);
    for ch in "UniqueNeedle".chars() {
        app.handle_action(Action::Insert(ch), &mut db);
    }
    assert_eq!(app.visible, vec!["album-040"]);
    app.handle_action(Action::Enter, &mut db);
    assert!(app.query.is_empty());
    assert!(matches!(app.mode, UiMode::Normal));
    app.handle_action(Action::Cancel, &mut db);
    assert_eq!(app.visible.len(), 100);
    assert_eq!(app.visible[app.browser_selected], "album-040");
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (40, 40));
    assert!(app.query.is_empty());
    assert!(matches!(app.mode, UiMode::Normal));
}

#[test]
fn search_cancel_inside_album_does_not_consume_the_parent_bookmark() {
    let (mut app, mut db) = setup(true, 100, 32);
    move_by(&mut app, &mut db, Action::MoveDown, 40);
    app.handle_action(Action::Enter, &mut db);
    app.handle_action(Action::Search, &mut db);
    app.handle_action(Action::Insert('T'), &mut db);
    app.handle_action(Action::Cancel, &mut db);
    assert_eq!(app.browser, BrowserMode::Tracks(PlaybackSource::Album("album-040".into())));
    app.handle_action(Action::Cancel, &mut db);
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (40, 33));
}

#[test]
fn search_empty_matches_clear_the_viewport_and_cancel_reveals_the_selection() {
    let (mut app, mut db) = setup(false, 1, 100);
    move_by(&mut app, &mut db, Action::MoveDown, 40);
    app.handle_action(Action::Search, &mut db);
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (0, 0));
    for ch in "no_match_xyz".chars() {
        app.handle_action(Action::Insert(ch), &mut db);
    }
    assert!(app.visible.is_empty());
    app.handle_action(Action::MoveDown, &mut db);
    app.handle_action(Action::MoveUp, &mut db);
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (0, 0));
    app.handle_action(Action::Cancel, &mut db);
    assert_eq!(app.visible.len(), 100);
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (0, 0));
}

#[test]
fn selecting_a_different_source_restores_the_album_parent_bookmark() {
    let (mut app, mut db) = setup(true, 100, 32);
    move_by(&mut app, &mut db, Action::MoveDown, 40);
    app.handle_action(Action::Enter, &mut db);
    app.handle_action(Action::FocusLeft, &mut db);
    app.handle_action(Action::MoveDown, &mut db);
    assert_eq!(app.browser, BrowserMode::Tracks(PlaybackSource::Favorites));
    assert_eq!(app.browser_viewport.offset(), 0);
    app.handle_action(Action::MoveUp, &mut db);
    app.handle_action(Action::FocusRight, &mut db);
    move_by(&mut app, &mut db, Action::MoveDown, 3);
    app.handle_action(Action::Enter, &mut db);
    app.handle_action(Action::Cancel, &mut db);
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (43, 36));
}

#[test]
fn focus_changes_help_and_idle_preparation_do_not_scroll_the_browser() {
    let (mut app, mut db) = setup(true, 100, 32);
    move_by(&mut app, &mut db, Action::MoveDown, 40);
    let before = app.browser_viewport;
    app.handle_action(Action::FocusLeft, &mut db);
    app.handle_action(Action::FocusRight, &mut db);
    app.handle_action(Action::Help, &mut db);
    app.handle_action(Action::MoveDown, &mut db);
    app.handle_action(Action::Cancel, &mut db);
    for _ in 0..10 {
        app.set_browser_rows(12);
    }
    assert_eq!(app.browser_selected, 40);
    assert_eq!(app.browser_viewport, before);
}

#[test]
fn library_refresh_reorders_albums_but_return_preserves_identity_and_visual_row() {
    let (mut app, mut db) = setup(true, 100, 32);
    move_by(&mut app, &mut db, Action::MoveDown, 40);
    let row = app.browser_selected - app.browser_viewport.offset();
    app.handle_action(Action::Enter, &mut db);
    let mut updated = app.library.clone();
    updated.albums.get_mut("album-040").unwrap().name = "Album 060 moved".into();
    snapshot(&mut app, updated);
    app.handle_action(Action::Cancel, &mut db);
    assert_eq!(app.visible[app.browser_selected], "album-040");
    assert_ne!(app.browser_selected, 40);
    assert_eq!(app.browser_selected - app.browser_viewport.offset(), row);
}

#[test]
fn disappearance_of_the_open_album_restores_the_nearest_parent_item() {
    let (mut app, mut db) = setup(true, 100, 32);
    move_by(&mut app, &mut db, Action::MoveDown, 40);
    app.handle_action(Action::Enter, &mut db);
    let mut updated = app.library.clone();
    updated.albums.remove("album-040");
    snapshot(&mut app, updated);
    assert_eq!(app.browser, BrowserMode::Albums);
    assert_eq!(app.visible[app.browser_selected], "album-041");
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (40, 33));
    assert!(app.error.is_none());
}

#[test]
fn disappearance_of_all_albums_leaves_a_safe_empty_parent_view() {
    let (mut app, mut db) = setup(true, 100, 32);
    move_by(&mut app, &mut db, Action::MoveDown, 40);
    app.handle_action(Action::Enter, &mut db);
    snapshot(&mut app, LibrarySnapshot::default());
    assert_eq!(app.browser, BrowserMode::Albums);
    assert!(app.visible.is_empty());
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (0, 0));
    app.handle_action(Action::MoveUp, &mut db);
    app.handle_action(Action::MoveDown, &mut db);
    app.handle_action(Action::Enter, &mut db);
    app.handle_action(Action::Cancel, &mut db);
    assert!(app.error.is_none());
}

#[test]
fn returning_after_resize_keeps_the_album_visible_without_overscroll() {
    let (mut app, mut db) = setup(true, 100, 32);
    move_by(&mut app, &mut db, Action::MoveDown, 40);
    app.handle_action(Action::Enter, &mut db);
    screen(&mut app, LAYOUT.min_width, LAYOUT.min_height);
    let rows = app.browser_viewport.rows();
    assert!(rows < 8);
    app.handle_action(Action::Cancel, &mut db);
    assert_eq!(app.visible[app.browser_selected], "album-040");
    assert_eq!(app.browser_selected - app.browser_viewport.offset(), rows - 1);
    assert!(app.browser_viewport.offset() <= app.visible.len().saturating_sub(rows));
}

#[test]
fn too_small_terminal_does_not_erase_the_last_usable_viewport() {
    let (mut app, mut db) = setup(true, 100, 32);
    let height = 12 + LAYOUT.player_bar_height + 3;
    move_by(&mut app, &mut db, Action::MoveDown, 40);
    let before = screen(&mut app, 120, height);
    let viewport = app.browser_viewport;
    for (width, height) in [(0, 0), (1, 1), (71, 16), (120, 15)] {
        screen(&mut app, width, height);
        assert_eq!(app.browser_viewport, viewport);
    }
    assert_eq!(screen(&mut app, 120, height), before);
}

#[test]
fn startup_inside_an_album_can_return_by_identity_without_a_saved_parent() {
    let state = RuntimeState {
        last_source: 1,
        browser: BrowserMode::Tracks(PlaybackSource::Album("album-040".into())),
        browser_selected: 5,
        ..RuntimeState::default()
    };
    let mut app = App::new(state, HashSet::new(), Vec::new(), None);
    let mut db = Repository::memory().unwrap();
    snapshot(&mut app, library(100, 32));
    app.set_browser_rows(12);
    app.handle_action(Action::FocusRight, &mut db);
    app.handle_action(Action::Cancel, &mut db);
    assert_eq!(app.visible[app.browser_selected], "album-040");
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (40, 40));
}

#[test]
fn a_track_cid_equal_to_another_album_cid_does_not_override_the_return_target() {
    let (mut app, mut db) = setup(true, 100, 32);
    let mut track = app.library.tracks["song-040-000"].clone();
    track.cid = "album-000".into();
    app.library.tracks.insert(track.cid.clone(), track);
    app.library.albums.get_mut("album-040").unwrap().songs = vec!["album-000".into()];
    app.rebuild_view();
    move_by(&mut app, &mut db, Action::MoveDown, 40);
    app.handle_action(Action::Enter, &mut db);
    assert_eq!(app.visible, vec!["album-000"]);
    app.handle_action(Action::Cancel, &mut db);
    assert_eq!(app.visible[app.browser_selected], "album-040");
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (40, 33));
}

#[test]
fn playing_a_child_track_does_not_change_the_parent_bookmark_or_context() {
    let (mut app, mut db) = setup(true, 100, 32);
    move_by(&mut app, &mut db, Action::MoveDown, 40);
    app.handle_action(Action::Enter, &mut db);
    move_by(&mut app, &mut db, Action::MoveDown, 20);
    let effects = app.handle_action(Action::Enter, &mut db);
    assert!(effects.iter().any(|effect| matches!(
        effect,
        Effect::Player(PlayerCommand::Load { cid, .. }) if cid == "song-040-020"
    )));
    let context = app.playback.context.clone();
    app.handle_action(Action::Cancel, &mut db);
    assert_eq!(app.playback.context, context);
    assert_eq!(app.playback.current_cid.as_deref(), Some("song-040-020"));
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (40, 33));
}

#[test]
fn viewport_preparation_uses_actual_list_rows_for_each_supported_size() {
    let (mut app, mut db) = setup(false, 1, 100);
    move_by(&mut app, &mut db, Action::MoveDown, 40);
    for height in [LAYOUT.min_height, 24, 40, 100] {
        let lines = screen(&mut app, 120, height);
        let rows = usize::from(height - LAYOUT.player_bar_height - 3);
        assert_eq!(app.browser_viewport.rows(), rows);
        assert!(app.browser_selected >= app.browser_viewport.offset());
        assert!(app.browser_selected - app.browser_viewport.offset() < rows);
        assert!(lines.iter().any(|line| line.contains("Track 000-040")));
    }
}

#[test]
fn library_favorites_playlist_and_album_tracks_share_the_same_viewport_behavior() {
    let (mut app, mut db) = setup(false, 1, 100);
    let playlist = db.create_playlist("Long playlist").unwrap();
    for cid in &app.visible {
        db.add_track(playlist, cid).unwrap();
    }
    app.playlists = db.playlists().unwrap();
    app.favorites = app.visible.iter().cloned().collect();
    for source in [
        PlaybackSource::Library,
        PlaybackSource::Favorites,
        PlaybackSource::Playlist(playlist),
        PlaybackSource::Album("album-000".into()),
    ] {
        app.browser = BrowserMode::Tracks(source);
        app.browser_selected = 0;
        app.browser_viewport.reset();
        app.visible.clear();
        app.rebuild_view();
        move_by(&mut app, &mut db, Action::MoveDown, 40);
        assert_eq!((app.browser_selected, app.browser_viewport.offset()), (40, 33));
        move_by(&mut app, &mut db, Action::MoveUp, 10);
        assert_eq!((app.browser_selected, app.browser_viewport.offset()), (30, 26));
    }
}

#[test]
fn removing_favorites_while_scrolled_clamps_the_viewport_as_the_list_shrinks() {
    let (mut app, mut db) = setup(false, 1, 100);
    for cid in &app.visible {
        db.toggle_favorite(cid).unwrap();
    }
    app.favorites = db.favorites().unwrap();
    app.browser = BrowserMode::Tracks(PlaybackSource::Favorites);
    app.rebuild_view();
    app.handle_action(Action::GoBottom, &mut db);
    for remaining in (0usize..100).rev() {
        app.handle_action(Action::ToggleFavorite, &mut db);
        assert_eq!(app.visible.len(), remaining);
        assert_eq!(app.browser_selected, remaining.saturating_sub(1));
        assert_eq!(app.browser_viewport.offset(), remaining.saturating_sub(12));
        assert!(app.error.is_none());
    }
}

#[test]
fn playlist_reorder_keeps_the_selected_track_visible_and_removal_clamps_the_tail() {
    let (mut app, mut db) = setup(false, 1, 100);
    let playlist = db.create_playlist("Long playlist").unwrap();
    for cid in &app.visible {
        db.add_track(playlist, cid).unwrap();
    }
    app.playlists = db.playlists().unwrap();
    app.browser = BrowserMode::Tracks(PlaybackSource::Playlist(playlist));
    app.rebuild_view();
    move_by(&mut app, &mut db, Action::MoveDown, 40);
    let cid = app.selected_track();
    move_by(&mut app, &mut db, Action::MovePlaylistTrackDown, 30);
    assert_eq!(app.selected_track(), cid);
    assert!(app.browser_selected - app.browser_viewport.offset() < 12);
    app.handle_action(Action::GoBottom, &mut db);
    app.handle_action(Action::RemoveFromPlaylist, &mut db);
    assert_eq!((app.browser_selected, app.browser_viewport.offset()), (98, 87));
    assert!(app.error.is_none());
}
