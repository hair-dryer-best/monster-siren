mod common;
use siren_common::data_structure::Cid;

use ratatui::{Terminal, backend::TestBackend};
use siren_player::{
    app::{App, Focus},
    config::LAYOUT,
    input::Action,
    library::LibraryEvent,
    model::*,
    ui,
};
use std::{collections::HashSet, path::PathBuf};

fn setup(count: usize) -> (App, Vec<u64>) {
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

    let ids = vec![1u64, 2, 3];

    let playlists = ids
        .iter()
        .enumerate()
        .map(|(index, &id)| {
            let mut tracks = library.library_order.clone();

            if index == 1 {
                tracks.reverse();
            }

            Playlist {
                id,
                name: format!("Playlist {index}"),
                tracks,
            }
        })
        .collect::<Vec<_>>()
        .into();

    let favorites = library
        .library_order
        .iter()
        .cloned()
        .collect::<HashSet<_>>();

    let mut app = App::new(
        RuntimeState::default(),
        favorites,
        playlists,
        PathBuf::from("music"),
    );

    app.on_library(LibraryEvent::Snapshot(library));
    app.set_browser_rows(12);

    (app, ids)
}

fn source(app: &mut App, index: usize) {
    assert!(app.handle_action(Action::FocusLeft).is_empty());
    while app.source_selected < index {
        assert!(app.handle_action(Action::MoveDown).is_empty());
    }
    while app.source_selected > index {
        assert!(app.handle_action(Action::MoveUp).is_empty());
    }
    assert!(app.handle_action(Action::FocusRight).is_empty());
}

fn select(app: &mut App, index: usize) {
    app.handle_action(Action::GoTop);
    for _ in 0..index {
        app.handle_action(Action::MoveDown);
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
            <= app
                .visible
                .len()
                .saturating_sub(app.browser_viewport.rows())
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

#[test]
fn playlist_round_trip_restores_selection_offset_and_the_entire_screen() {
    let (mut app, _) = setup(100);
    source(&mut app, 3);
    select(&mut app, 40);
    // Also cover a non-anchor row, not only the downward anchor.
    app.handle_action(Action::MoveUp);
    app.handle_action(Action::MoveUp);
    let before = screen(&mut app);
    assert_eq!(position(&app), (Some("track-038".into()), 38, 33));
    source(&mut app, 4);
    select(&mut app, 60);
    source(&mut app, 3);
    assert_eq!(position(&app), (Some("track-038".into()), 38, 33));
    assert_eq!(app.focus, Focus::Browser);
    assert_eq!(screen(&mut app), before);
    app.handle_action(Action::MoveUp);
    assert_eq!(app.browser_viewport.offset(), 33);
}

#[test]
fn each_playlist_has_independent_memory_even_with_shared_track_cids() {
    let (mut app, _) = setup(100);
    let mut expected = Vec::new();
    for (source_index, track_index) in [(3, 40), (4, 63), (5, 20)] {
        source(&mut app, source_index);
        assert_eq!(
            (app.browser_selected, app.browser_viewport.offset()),
            (0, 0)
        );
        select(&mut app, track_index);
        expected.push(position(&app));
    }
    for source_index in [3, 5, 4, 3, 4, 5] {
        source(&mut app, source_index);
        assert_eq!(position(&app), expected[source_index - 3]);
    }
}

#[test]
fn library_and_favorites_follow_the_same_source_memory_rule() {
    let (mut app, _) = setup(100);
    source(&mut app, 0);
    select(&mut app, 40);
    let library = position(&app);
    source(&mut app, 2);
    select(&mut app, 70);
    let favorites = position(&app);
    source(&mut app, 3);
    source(&mut app, 0);
    assert_eq!(position(&app), library);
    source(&mut app, 2);
    assert_eq!(position(&app), favorites);
}

#[test]
fn clamped_source_keys_do_not_reset_the_current_browser() {
    let (mut app, _) = setup(100);
    for index in [0, 5] {
        source(&mut app, index);
        select(&mut app, 40);
        let before = position(&app);
        app.handle_action(Action::FocusLeft);
        let actions = if index == 0 {
            [Action::MoveUp, Action::GoTop]
        } else {
            [Action::MoveDown, Action::GoBottom]
        };
        for action in actions {
            app.handle_action(action);
            assert_eq!(position(&app), before);
        }
        app.handle_action(Action::Enter);
        assert_eq!(app.focus, Focus::Browser);
        assert_eq!(position(&app), before);
    }
}

#[test]
fn source_top_and_bottom_jumps_restore_their_own_views() {
    let (mut app, _) = setup(100);
    source(&mut app, 0);
    select(&mut app, 35);
    let first = position(&app);
    app.handle_action(Action::FocusLeft);
    app.handle_action(Action::GoBottom);
    app.handle_action(Action::Enter);
    select(&mut app, 80);
    let last = position(&app);
    app.handle_action(Action::FocusLeft);
    app.handle_action(Action::GoTop);
    assert_eq!(position(&app), first);
    app.handle_action(Action::GoBottom);
    assert_eq!(position(&app), last);
}

#[test]
fn search_exit_then_source_round_trip_keeps_the_result_in_the_full_playlist() {
    let (mut app, _) = setup(100);
    source(&mut app, 3);
    app.handle_action(Action::Search);
    for ch in "040".chars() {
        app.handle_action(Action::Insert(ch));
    }
    assert_eq!(app.visible[app.browser_selected], "track-040");
    app.handle_action(Action::Cancel);
    let before = position(&app);
    assert_eq!(app.browser_selected, 40);
    source(&mut app, 4);
    assert!(app.query.is_empty());
    assert_eq!(app.visible.len(), 100);
    source(&mut app, 3);
    assert_eq!(position(&app), before);
}

#[test]
fn rename_does_not_invalidate_a_playlist_bookmark() {
    let (mut app, ids) = setup(100);
    source(&mut app, 3);
    select(&mut app, 40);
    let before = position(&app);
    source(&mut app, 4);
    assert!(app.playlists.rename_playlist(ids[0], "Renamed 夜航"));
    source(&mut app, 3);
    assert_eq!(app.browser_title(), "Renamed 夜航");
    assert_eq!(position(&app), before);
}

#[test]
fn playlist_reordering_restores_the_cid_and_previous_visual_row() {
    let (mut app, ids) = setup(100);
    source(&mut app, 3);
    select(&mut app, 40);
    source(&mut app, 4);
    for _ in 0..3 {
        app.playlists
            .move_track(ids[0], &"track-040".to_string(), -1);
    }
    source(&mut app, 3);
    assert_eq!(position(&app), (Some("track-040".into()), 37, 30));
}

#[test]
fn removing_an_earlier_track_keeps_the_selected_identity_and_row() {
    let (mut app, ids) = setup(100);
    source(&mut app, 3);
    select(&mut app, 40);
    source(&mut app, 4);
    app.playlists.remove_track(ids[0], &"track-010".to_string());
    source(&mut app, 3);
    assert_eq!(position(&app), (Some("track-040".into()), 39, 32));
}

#[test]
fn removing_the_selected_track_uses_a_valid_nearby_index() {
    for index in [40, 99] {
        let (mut app, ids) = setup(100);
        source(&mut app, 3);
        select(&mut app, index);
        let cid = app.visible[index].clone();
        source(&mut app, 4);
        app.playlists.remove_track(ids[0], &cid);
        source(&mut app, 3);
        assert_eq!(app.browser_selected, index.min(98));
        assert_ne!(app.visible[app.browser_selected], cid);
        assert_visible(&app);
    }
}

#[test]
fn catalog_refresh_filters_missing_cids_before_restoring_an_inactive_playlist() {
    let (mut app, _) = setup(100);
    source(&mut app, 3);
    select(&mut app, 40);
    source(&mut app, 4);
    let mut library = app.library.clone();
    library.tracks.remove("track-010");
    library.sort_library();
    app.on_library(LibraryEvent::Snapshot(library));
    source(&mut app, 3);
    assert_eq!(position(&app), (Some("track-040".into()), 39, 32));
}

#[test]
fn shrinking_the_terminal_while_away_keeps_the_remembered_song_visible() {
    let (mut app, _) = setup(100);
    source(&mut app, 3);
    select(&mut app, 40);
    source(&mut app, 4);
    app.set_browser_rows(4);
    source(&mut app, 3);
    assert_eq!(position(&app), (Some("track-040".into()), 40, 37));
    assert_visible(&app);
    app.set_browser_rows(20);
    assert_visible(&app);
}

#[test]
fn empty_short_and_last_page_bookmarks_never_overscroll() {
    for count in [0usize, 1, 5, 12, 13, 100] {
        let (mut app, _) = setup(count);
        source(&mut app, 3);
        app.handle_action(Action::GoBottom);
        let before = position(&app);
        source(&mut app, 4);
        source(&mut app, 3);
        assert_eq!(position(&app), before);
        assert_visible(&app);
    }
}

#[test]
fn deleting_an_earlier_playlist_preserves_sidebar_identity_and_browser_selection() {
    let (mut app, ids) = setup(100);

    // 记住第二个歌单的位置
    source(&mut app, 4);
    select(&mut app, 40);
    let before = position(&app);

    // 切换到第一个歌单并删除
    source(&mut app, 3);
    app.handle_action(Action::DeletePlaylist);
    app.handle_action(Action::ConfirmYes);

    // 原来的第二个歌单现在位于第一个歌单的位置
    source(&mut app, 3);

    assert_eq!(app.source_selected, 3);
    assert_eq!(
        app.browser,
        BrowserMode::Tracks(PlaybackSource::Playlist(ids[1]))
    );
    assert_eq!(position(&app), before);

    source(&mut app, 4);
    source(&mut app, 3);
    assert_eq!(position(&app), before);
}

#[test]
fn deleting_current_playlist_restores_library_instead_of_inheriting_a_playlist_row() {
    let (mut app, _) = setup(100);
    source(&mut app, 0);
    select(&mut app, 30);
    let before = position(&app);
    source(&mut app, 5);
    select(&mut app, 70);
    app.handle_action(Action::DeletePlaylist);
    app.handle_action(Action::ConfirmYes);
    assert_eq!(app.source_selected, 0);
    assert_eq!(app.browser, BrowserMode::default());
    assert_eq!(position(&app), before);
}

#[test]
fn a_new_playlist_cannot_inherit_a_deleted_playlists_reused_id() {
    let (mut app, ids) = setup(100);

    source(&mut app, 5);
    select(&mut app, 40);

    // 保存浏览位置后再删除这个歌单
    source(&mut app, 4);
    source(&mut app, 5);

    app.handle_action(Action::DeletePlaylist);
    app.handle_action(Action::ConfirmYes);

    // 主动构造一个使用相同 ID 的新歌单
    let mut playlists = app.playlists.to_vec();

    playlists.push(Playlist {
        id: ids[2],
        name: "New playlist".into(),
        tracks: app.library.library_order.clone(),
    });

    app.playlists = playlists.into();

    source(&mut app, 5);

    assert_eq!(app.browser_title(), "New playlist");
    assert_eq!(position(&app), (Some("track-000".into()), 0, 0));
}

#[test]
fn repeated_source_switches_do_not_mutate_playback_or_emit_audio_commands() {
    let (mut app, _) = setup(100);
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
        source(&mut app, index);
        select(&mut app, 40);
    }
    assert_eq!(app.playback.context, context);
    assert_eq!(app.playback.current_cid.as_deref(), Some("track-025"));
    assert_eq!(app.playback.status, PlaybackStatus::Paused);
    assert_eq!(app.playback.generation, generation);
}

#[test]
fn source_bookmarks_do_not_change_the_runtime_state_wire_format() {
    let (mut app, _) = setup(100);
    source(&mut app, 3);
    select(&mut app, 40);
    source(&mut app, 4);
    let value = serde_json::to_value(app.runtime_state()).unwrap();
    let mut keys: Vec<_> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "browser",
            "browser_selected",
            "current_cid",
            "last_source",
            "playback_context",
            "playback_mode",
            "volume",
        ]
    );
}
