mod common;

use ratatui::{Terminal, backend::TestBackend};
use siren_player::{
    app::{App, Focus, UiMode},
    config::LAYOUT,
    db::Repository,
    input::Action,
    library::LibraryEvent,
    model::*,
    ui,
};
use std::collections::HashSet;

fn setup(count: usize) -> (App, Repository, Vec<i64>) {
    let template = common::library().tracks["A"].clone();
    let mut library = LibrarySnapshot::default();
    for index in 0..count {
        let mut track = template.clone();
        track.cid = format!("track-{index:03}");
        track.title = format!("Track {index:03}");
        track.album_cid = None;
        library.tracks.insert(track.cid.clone(), track);
    }
    library.sort_library();
    let db = Repository::memory().unwrap();
    let mut ids = Vec::new();
    for index in 0..3 {
        let id = db.create_playlist(&format!("Playlist {index}")).unwrap();
        let mut tracks = library.library_order.clone();
        if index == 1 {
            tracks.reverse();
        }
        for cid in tracks {
            db.add_track(id, &cid).unwrap();
        }
        ids.push(id);
    }
    let favorites = library.library_order.iter().cloned().collect::<HashSet<_>>();
    let mut app = App::new(
        RuntimeState::default(),
        favorites,
        db.playlists().unwrap(),
        None,
    );
    app.on_library(LibraryEvent::Snapshot {
        snapshot: library,
        warnings: Vec::new(),
    });
    app.set_browser_rows(12);
    (app, db, ids)
}

fn source(app: &mut App, db: &mut Repository, index: usize) {
    assert!(app.handle_action(Action::FocusLeft, db).is_empty());
    while app.source_selected < index {
        assert!(app.handle_action(Action::MoveDown, db).is_empty());
    }
    while app.source_selected > index {
        assert!(app.handle_action(Action::MoveUp, db).is_empty());
    }
    assert!(app.handle_action(Action::FocusRight, db).is_empty());
}

fn select(app: &mut App, db: &mut Repository, index: usize) {
    app.handle_action(Action::GoTop, db);
    for _ in 0..index {
        app.handle_action(Action::MoveDown, db);
    }
}

fn position(app: &App) -> (Option<Cid>, usize, usize) {
    (
        app.visible.get(app.browser_selected).cloned(),
        app.browser_selected,
        app.browser_viewport.offset(),
    )
}

fn assert_visible(app: &App) {
    if app.visible.is_empty() || app.browser_viewport.rows() == 0 {
        assert_eq!(app.browser_viewport.offset(), 0);
        return;
    }
    assert!(app.browser_selected < app.visible.len());
    assert!(app.browser_viewport.offset() <= app.browser_selected);
    assert!(app.browser_selected - app.browser_viewport.offset() < app.browser_viewport.rows());
    assert!(
        app.browser_viewport.offset()
            <= app.visible.len().saturating_sub(app.browser_viewport.rows())
    );
}

fn screen(app: &mut App) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(120, LAYOUT.player_bar_height + 15)).unwrap();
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
        .chunks(120)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect())
        .collect()
}

// Saving an unchanged name exercises the real App playlist reload path, after
// a test mutates an inactive playlist through the repository boundary.
fn reload_selected_playlist(app: &mut App, db: &mut Repository) {
    app.handle_action(Action::FocusLeft, db);
    app.handle_action(Action::RenamePlaylist, db);
    assert!(matches!(app.mode, UiMode::TextInput { .. }));
    app.handle_action(Action::Enter, db);
    assert!(app.error.is_none());
}

#[test]
fn playlist_round_trip_restores_selection_offset_and_the_entire_screen() {
    let (mut app, mut db, _) = setup(100);
    source(&mut app, &mut db, 3);
    select(&mut app, &mut db, 40);
    // Also cover a non-anchor row, not only the downward anchor.
    app.handle_action(Action::MoveUp, &mut db);
    app.handle_action(Action::MoveUp, &mut db);
    let before = screen(&mut app);
    assert_eq!(position(&app), (Some("track-038".into()), 38, 33));
    source(&mut app, &mut db, 4);
    select(&mut app, &mut db, 60);
    source(&mut app, &mut db, 3);
    assert_eq!(position(&app), (Some("track-038".into()), 38, 33));
    assert_eq!(app.focus, Focus::Browser);
    assert_eq!(screen(&mut app), before);
    app.handle_action(Action::MoveUp, &mut db);
    assert_eq!(app.browser_viewport.offset(), 33);
}

#[test]
fn each_playlist_has_independent_memory_even_with_shared_track_cids() {
    let (mut app, mut db, _) = setup(100);
    let mut expected = Vec::new();
    for (source_index, track_index) in [(3, 40), (4, 63), (5, 20)] {
        source(&mut app, &mut db, source_index);
        assert_eq!((app.browser_selected, app.browser_viewport.offset()), (0, 0));
        select(&mut app, &mut db, track_index);
        expected.push(position(&app));
    }
    for source_index in [3, 5, 4, 3, 4, 5] {
        source(&mut app, &mut db, source_index);
        assert_eq!(position(&app), expected[source_index - 3]);
    }
}

#[test]
fn library_and_favorites_follow_the_same_source_memory_rule() {
    let (mut app, mut db, _) = setup(100);
    source(&mut app, &mut db, 0);
    select(&mut app, &mut db, 40);
    let library = position(&app);
    source(&mut app, &mut db, 2);
    select(&mut app, &mut db, 70);
    let favorites = position(&app);
    source(&mut app, &mut db, 3);
    source(&mut app, &mut db, 0);
    assert_eq!(position(&app), library);
    source(&mut app, &mut db, 2);
    assert_eq!(position(&app), favorites);
}

#[test]
fn clamped_source_keys_do_not_reset_the_current_browser() {
    let (mut app, mut db, _) = setup(100);
    for index in [0, 5] {
        source(&mut app, &mut db, index);
        select(&mut app, &mut db, 40);
        let before = position(&app);
        app.handle_action(Action::FocusLeft, &mut db);
        let actions = if index == 0 {
            [Action::MoveUp, Action::GoTop]
        } else {
            [Action::MoveDown, Action::GoBottom]
        };
        for action in actions {
            app.handle_action(action, &mut db);
            assert_eq!(position(&app), before);
        }
        app.handle_action(Action::Enter, &mut db);
        assert_eq!(app.focus, Focus::Browser);
        assert_eq!(position(&app), before);
    }
}

#[test]
fn source_top_and_bottom_jumps_restore_their_own_views() {
    let (mut app, mut db, _) = setup(100);
    source(&mut app, &mut db, 0);
    select(&mut app, &mut db, 35);
    let first = position(&app);
    app.handle_action(Action::FocusLeft, &mut db);
    app.handle_action(Action::GoBottom, &mut db);
    app.handle_action(Action::Enter, &mut db);
    select(&mut app, &mut db, 80);
    let last = position(&app);
    app.handle_action(Action::FocusLeft, &mut db);
    app.handle_action(Action::GoTop, &mut db);
    assert_eq!(position(&app), first);
    app.handle_action(Action::GoBottom, &mut db);
    assert_eq!(position(&app), last);
}

#[test]
fn search_exit_then_source_round_trip_keeps_the_result_in_the_full_playlist() {
    let (mut app, mut db, _) = setup(100);
    source(&mut app, &mut db, 3);
    app.handle_action(Action::Search, &mut db);
    for ch in "040".chars() {
        app.handle_action(Action::Insert(ch), &mut db);
    }
    assert_eq!(app.visible[app.browser_selected], "track-040");
    app.handle_action(Action::Cancel, &mut db);
    let before = position(&app);
    assert_eq!(app.browser_selected, 40);
    source(&mut app, &mut db, 4);
    assert!(app.query.is_empty());
    assert_eq!(app.visible.len(), 100);
    source(&mut app, &mut db, 3);
    assert_eq!(position(&app), before);
}

#[test]
fn rename_does_not_invalidate_a_playlist_bookmark() {
    let (mut app, mut db, ids) = setup(100);
    source(&mut app, &mut db, 3);
    select(&mut app, &mut db, 40);
    let before = position(&app);
    source(&mut app, &mut db, 4);
    db.rename_playlist(ids[0], "Renamed 夜航").unwrap();
    reload_selected_playlist(&mut app, &mut db);
    source(&mut app, &mut db, 3);
    assert_eq!(app.browser_title(), "Renamed 夜航");
    assert_eq!(position(&app), before);
}

#[test]
fn playlist_reordering_restores_the_cid_and_previous_visual_row() {
    let (mut app, mut db, ids) = setup(100);
    source(&mut app, &mut db, 3);
    select(&mut app, &mut db, 40);
    source(&mut app, &mut db, 4);
    for _ in 0..3 {
        db.move_track(ids[0], "track-040", -1).unwrap();
    }
    reload_selected_playlist(&mut app, &mut db);
    source(&mut app, &mut db, 3);
    assert_eq!(position(&app), (Some("track-040".into()), 37, 30));
}

#[test]
fn removing_an_earlier_track_keeps_the_selected_identity_and_row() {
    let (mut app, mut db, ids) = setup(100);
    source(&mut app, &mut db, 3);
    select(&mut app, &mut db, 40);
    source(&mut app, &mut db, 4);
    db.remove_track(ids[0], "track-010").unwrap();
    reload_selected_playlist(&mut app, &mut db);
    source(&mut app, &mut db, 3);
    assert_eq!(position(&app), (Some("track-040".into()), 39, 32));
}

#[test]
fn removing_the_selected_track_uses_a_valid_nearby_index() {
    for index in [40, 99] {
        let (mut app, mut db, ids) = setup(100);
        source(&mut app, &mut db, 3);
        select(&mut app, &mut db, index);
        let cid = app.visible[index].clone();
        source(&mut app, &mut db, 4);
        db.remove_track(ids[0], &cid).unwrap();
        reload_selected_playlist(&mut app, &mut db);
        source(&mut app, &mut db, 3);
        assert_eq!(app.browser_selected, index.min(98));
        assert_ne!(app.visible[app.browser_selected], cid);
        assert_visible(&app);
    }
}

#[test]
fn catalog_refresh_filters_missing_cids_before_restoring_an_inactive_playlist() {
    let (mut app, mut db, _) = setup(100);
    source(&mut app, &mut db, 3);
    select(&mut app, &mut db, 40);
    source(&mut app, &mut db, 4);
    let mut library = app.library.clone();
    library.tracks.remove("track-010");
    library.sort_library();
    app.on_library(LibraryEvent::Snapshot {
        snapshot: library,
        warnings: Vec::new(),
    });
    source(&mut app, &mut db, 3);
    assert_eq!(position(&app), (Some("track-040".into()), 39, 32));
}

#[test]
fn shrinking_the_terminal_while_away_keeps_the_remembered_song_visible() {
    let (mut app, mut db, _) = setup(100);
    source(&mut app, &mut db, 3);
    select(&mut app, &mut db, 40);
    source(&mut app, &mut db, 4);
    app.set_browser_rows(4);
    source(&mut app, &mut db, 3);
    assert_eq!(position(&app), (Some("track-040".into()), 40, 37));
    assert_visible(&app);
    app.set_browser_rows(20);
    assert_visible(&app);
}

#[test]
fn empty_short_and_last_page_bookmarks_never_overscroll() {
    for count in [0usize, 1, 5, 12, 13, 100] {
        let (mut app, mut db, _) = setup(count);
        source(&mut app, &mut db, 3);
        app.handle_action(Action::GoBottom, &mut db);
        let before = position(&app);
        source(&mut app, &mut db, 4);
        source(&mut app, &mut db, 3);
        assert_eq!(position(&app), before);
        assert_visible(&app);
    }
}

#[test]
fn deleting_an_earlier_playlist_preserves_sidebar_identity_and_browser_selection() {
    let (mut app, mut db, ids) = setup(100);
    source(&mut app, &mut db, 4);
    select(&mut app, &mut db, 40);
    let before = position(&app);
    db.delete_playlist(ids[0]).unwrap();
    reload_selected_playlist(&mut app, &mut db);
    assert_eq!(app.source_selected, 3);
    assert_eq!(app.browser, BrowserMode::Tracks(PlaybackSource::Playlist(ids[1])));
    assert_eq!(position(&app), before);
    source(&mut app, &mut db, 4);
    source(&mut app, &mut db, 3);
    assert_eq!(position(&app), before);
}

#[test]
fn deleting_current_playlist_restores_library_instead_of_inheriting_a_playlist_row() {
    let (mut app, mut db, _) = setup(100);
    source(&mut app, &mut db, 0);
    select(&mut app, &mut db, 30);
    let before = position(&app);
    source(&mut app, &mut db, 5);
    select(&mut app, &mut db, 70);
    app.handle_action(Action::DeletePlaylist, &mut db);
    app.handle_action(Action::ConfirmYes, &mut db);
    assert_eq!(app.source_selected, 0);
    assert_eq!(app.browser, BrowserMode::default());
    assert_eq!(position(&app), before);
}

#[test]
fn a_new_playlist_cannot_inherit_a_deleted_playlists_reused_id() {
    let (mut app, mut db, ids) = setup(100);
    source(&mut app, &mut db, 5);
    select(&mut app, &mut db, 40);
    // Save the bookmark before deletion, then return to delete that source.
    source(&mut app, &mut db, 4);
    source(&mut app, &mut db, 5);
    app.handle_action(Action::DeletePlaylist, &mut db);
    app.handle_action(Action::ConfirmYes, &mut db);
    let new_id = db.create_playlist("New playlist").unwrap();
    assert_eq!(new_id, ids[2]);
    for cid in &app.library.library_order {
        db.add_track(new_id, cid).unwrap();
    }
    source(&mut app, &mut db, 3);
    reload_selected_playlist(&mut app, &mut db);
    source(&mut app, &mut db, 5);
    assert_eq!(app.browser_title(), "New playlist");
    assert_eq!(position(&app), (Some("track-000".into()), 0, 0));
}

#[test]
fn repeated_source_switches_do_not_mutate_playback_or_emit_audio_commands() {
    let (mut app, mut db, _) = setup(100);
    app.playback.context = Some(PlaybackContext {
        source: PlaybackSource::Library,
        track_cids: app.library.library_order.clone(),
        current_index: 25,
    });
    app.playback.current_cid = Some("track-025".into());
    app.playback.status = PlaybackStatus::Paused;
    let context = app.playback.context.clone();
    let generation = app.playback.generation;
    for index in [3, 4, 0, 2, 5, 4, 3] {
        source(&mut app, &mut db, index);
        select(&mut app, &mut db, 40);
    }
    assert_eq!(app.playback.context, context);
    assert_eq!(app.playback.current_cid.as_deref(), Some("track-025"));
    assert_eq!(app.playback.status, PlaybackStatus::Paused);
    assert_eq!(app.playback.generation, generation);
}

#[test]
fn source_bookmarks_do_not_change_the_runtime_state_wire_format() {
    let (mut app, mut db, _) = setup(100);
    source(&mut app, &mut db, 3);
    select(&mut app, &mut db, 40);
    source(&mut app, &mut db, 4);
    let value = serde_json::to_value(app.runtime_state()).unwrap();
    let mut keys: Vec<_> = value.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, [
        "browser", "browser_selected", "current_cid", "last_source",
        "playback_context", "playback_mode", "volume",
    ]);
}
