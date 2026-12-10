mod common;
use common::*;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use siren_player::{
    app::{App, Effect, Focus, UiMode},
    db::Repository,
    input::{Action, InputMode, InputResolver},
    library::LibraryEvent,
    lyrics::Lyrics,
    model::*,
    player::{PlayerCommand, PlayerEvent},
    search::SearchIndex,
    settings::Settings,
    ui::{
        self,
        scrolling_text::{ScrollingText, sanitize_for_terminal},
    },
};
use std::{
    collections::HashSet,
    time::{Duration, Instant},
};
use unicode_width::UnicodeWidthStr;

fn render(app: &App, w: u16, h: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| ui::draw(f, app)).unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect::<String>()
}
fn enter(app: &mut App, db: &mut Repository) {
    let effects = app.handle_action(Action::Enter, db);
    for effect in effects {
        if let Effect::Player(PlayerCommand::Load { generation, .. }) = effect {
            app.on_player(PlayerEvent::Loaded {
                generation,
                duration: Some(Duration::from_secs(10)),
            });
        }
    }
}

#[test]
fn search_is_fuzzy_multifield_unicode_case_insensitive_and_no_accent_folding() {
    let mut search = SearchIndex::default();
    search.replace([
        ("A".into(), "Long TITLE Composer 夜航".into()),
        ("B".into(), "Café Album".into()),
    ]);
    assert_eq!(search.filter("ttl 夜航"), vec!["A"]);
    assert_eq!(search.filter("title composer"), vec!["A"]);
    assert!(search.filter("cafe").is_empty());
    assert_eq!(search.filter("Café"), vec!["B"]);
    assert!(search.filter("^Long").is_empty());
}
#[test]
fn search_enter_keeps_unfiltered_playlist_context() {
    let mut db = Repository::memory().unwrap();
    let id = db.create_playlist("Test").unwrap();
    for cid in ["A", "B", "C", "D"] {
        db.add_track(id, cid).unwrap();
    }
    let mut app = app();
    app.playlists = db.playlists().unwrap();
    app.browser = BrowserMode::Tracks(PlaybackSource::Playlist(id));
    app.focus = Focus::Browser;
    app.rebuild_view();
    app.handle_action(Action::Search, &mut db);
    for c in "夜航".chars() {
        app.handle_action(Action::Insert(c), &mut db);
    }
    assert_eq!(app.visible, vec!["B", "D"]);
    app.handle_action(Action::MoveDown, &mut db);
    enter(&mut app, &mut db);
    assert_eq!(app.playback.current_cid.as_deref(), Some("D"));
    assert_eq!(
        app.playback.context.as_ref().unwrap().track_cids,
        vec!["A", "B", "C", "D"]
    );
    assert_eq!(app.playback.context.as_ref().unwrap().current_index, 3);
    assert!(app.query.is_empty());
    assert!(matches!(app.mode, UiMode::Normal));
    assert_eq!(app.visible.len(), 4);
}
#[test]
fn playlist_reorder_remove_and_favorite_changes_do_not_mutate_playback_snapshot() {
    let mut db = Repository::memory().unwrap();
    let id = db.create_playlist("Test").unwrap();
    for cid in ["A", "B", "C"] {
        db.add_track(id, cid).unwrap();
    }
    let mut app = app();
    app.playlists = db.playlists().unwrap();
    app.browser = BrowserMode::Tracks(PlaybackSource::Playlist(id));
    app.focus = Focus::Browser;
    app.rebuild_view();
    enter(&mut app, &mut db);
    app.handle_action(Action::MovePlaylistTrackDown, &mut db);
    app.handle_action(Action::ToggleFavorite, &mut db);
    app.handle_action(Action::RemoveFromPlaylist, &mut db);
    assert_eq!(
        app.playback.context.as_ref().unwrap().track_cids,
        vec!["A", "B", "C"]
    );
    assert_eq!(app.visible, vec!["B", "C"]);
    enter(&mut app, &mut db);
    assert_eq!(
        app.playback.context.as_ref().unwrap().track_cids,
        vec!["B", "C"]
    );
}
#[test]
fn albums_keep_canonical_order_and_escape_returns_to_list() {
    let mut app = app();
    let mut db = Repository::memory().unwrap();
    assert_eq!(app.focus, Focus::Sources);
    app.handle_action(Action::MoveDown, &mut db);
    assert!(matches!(app.browser, BrowserMode::Albums));
    app.handle_action(Action::FocusRight, &mut db);
    app.handle_action(Action::Enter, &mut db);
    assert_eq!(app.visible, vec!["C", "A", "B", "D"]);
    app.handle_action(Action::Cancel, &mut db);
    assert!(matches!(app.browser, BrowserMode::Albums));
}
#[test]
fn empty_catalog_prompts_and_defaults_to_no() {
    let mut app = app();
    let mut db = Repository::memory().unwrap();
    app.on_library(LibraryEvent::Empty);
    assert!(matches!(app.mode, UiMode::Confirm { yes: false, .. }));
    assert!(app.handle_action(Action::Enter, &mut db).is_empty());
    assert!(!app.loading);
    app.on_library(LibraryEvent::Empty);
    let effects = app.handle_action(Action::ConfirmYes, &mut db);
    assert!(effects.iter().any(|e| matches!(
        e,
        Effect::Library(siren_player::library::LibraryCommand::Refresh { fallback: true, .. })
    )));
}
#[test]
fn malformed_catalog_does_not_offer_fallback_or_autoplay() {
    let mut app = app();
    app.on_library(LibraryEvent::Error("Catalog error".into()));
    assert!(app.error.is_some());
    assert!(matches!(app.mode, UiMode::Normal));
    assert_eq!(app.playback.status, PlaybackStatus::Idle);
}
#[test]
fn playlist_create_rename_delete_and_picker_are_wired() {
    let mut app = app();
    let mut db = Repository::memory().unwrap();
    app.handle_action(Action::CreatePlaylist, &mut db);
    for c in "Evening".chars() {
        app.handle_action(Action::Insert(c), &mut db);
    }
    app.handle_action(Action::Enter, &mut db);
    assert_eq!(app.playlists[0].name, "Evening");
    app.source_selected = 3;
    app.handle_action(Action::RenamePlaylist, &mut db);
    app.handle_action(Action::ClearInput, &mut db);
    app.handle_action(Action::Insert('夜'), &mut db);
    app.handle_action(Action::Enter, &mut db);
    assert_eq!(app.playlists[0].name, "夜");
    app.focus = Focus::Browser;
    app.handle_action(Action::AddToPlaylist, &mut db);
    assert!(matches!(app.mode, UiMode::PlaylistPicker { .. }));
    app.handle_action(Action::Enter, &mut db);
    assert_eq!(app.playlists[0].tracks, vec!["A"]);
    app.focus = Focus::Sources;
    app.handle_action(Action::DeletePlaylist, &mut db);
    assert!(matches!(app.mode, UiMode::Confirm { .. }));
    app.handle_action(Action::ConfirmYes, &mut db);
    assert!(app.playlists.is_empty());
}
#[test]
fn validation_error_keeps_text_input_until_explicit_retry() {
    let mut app = app();
    let mut db = Repository::memory().unwrap();
    app.handle_action(Action::CreatePlaylist, &mut db);
    app.handle_action(Action::Enter, &mut db);
    assert!(app.error.is_some());
    app.handle_action(Action::Enter, &mut db);
    assert!(matches!(app.mode, UiMode::TextInput { .. }));
    app.handle_action(Action::Insert('q'), &mut db);
    app.handle_action(Action::Enter, &mut db);
    assert_eq!(app.playlists[0].name, "q");
    assert!(!app.quit);
}
#[test]
fn input_modes_treat_q_as_text_and_ctrl_c_is_global() {
    let now = Instant::now();
    for mode in [InputMode::Search, InputMode::TextInput] {
        let mut input = InputResolver::default();
        assert_eq!(
            input.resolve(
                KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE),
                mode,
                now
            ),
            Some(Action::Insert('q'))
        );
    }
    for mode in [
        InputMode::Normal,
        InputMode::Search,
        InputMode::TextInput,
        InputMode::PlaylistPicker,
        InputMode::Help,
        InputMode::Confirm,
        InputMode::Error,
    ] {
        let mut input = InputResolver::default();
        assert_eq!(
            input.resolve(
                KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
                mode,
                now
            ),
            Some(Action::Quit)
        );
    }
}
#[test]
fn key_release_is_ignored_and_gg_expires_or_cancels() {
    let mut input = InputResolver::default();
    let now = Instant::now();
    let g = KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE);
    assert_eq!(input.resolve(g, InputMode::Normal, now), None);
    assert_eq!(
        input.resolve(g, InputMode::Normal, now + Duration::from_millis(100)),
        Some(Action::GoTop)
    );
    assert_eq!(input.resolve(g, InputMode::Normal, now), None);
    assert_eq!(
        input.resolve(g, InputMode::Normal, now + Duration::from_secs(1)),
        None
    );
    let mut key = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
    key.kind = KeyEventKind::Release;
    assert_eq!(input.resolve(key, InputMode::Normal, now), None);
    input.resolve(
        KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE),
        InputMode::Normal,
        now,
    );
    assert_eq!(input.resolve(g, InputMode::Normal, now), None);
}
#[test]
fn lrc_sorts_multi_timestamps_and_applies_signed_offset() {
    let lyrics = Lyrics::parse("[offset:+250]\n[00:02.00]后\n[00:01.00][00:03.00]前").unwrap();
    assert_eq!(
        lyrics
            .lines
            .iter()
            .map(|l| l.at.as_millis())
            .collect::<Vec<_>>(),
        vec![1250, 2250, 3250]
    );
    assert_eq!(
        lyrics.window(Duration::from_millis(2250)),
        ["前", "后", "前"]
    );
    assert_eq!(lyrics.current_index(Duration::ZERO), None);
    let negative = Lyrics::parse("[offset:-250]\n[00:00.10]早").unwrap();
    assert_eq!(negative.lines[0].at, Duration::ZERO);
}
#[test]
fn lyrics_empty_invalid_and_boundary_windows_are_defined() {
    assert_eq!(
        Lyrics::default().window(Duration::ZERO),
        ["", "No lyrics", ""]
    );
    assert!(Lyrics::parse("[offset:bad]").is_err());
    let l = Lyrics::parse("[00:01.00]A\n[00:02.00]B").unwrap();
    assert_eq!(l.window(Duration::ZERO), ["", "", "A"]);
    assert_eq!(l.window(Duration::from_secs(1)), ["", "A", "B"]);
    assert_eq!(l.window(Duration::from_secs(9)), ["A", "B", ""]);
}
#[test]
fn stale_lyrics_are_ignored() {
    let mut app = app();
    app.playback.generation = 11;
    app.on_library(LibraryEvent::Lyrics {
        lyrics: Lyrics::parse("[00:00.00]Old").unwrap(),
        generation: 10,
    });
    assert!(app.lyrics.lines.is_empty());
}
#[test]
fn sanitizer_removes_escape_sequences_control_and_bidi_but_keeps_unicode() {
    let text = "中文\u{1b}[2J\u{1b}]0;evil\u{7}e\u{301}👩‍💻\n\t\u{202e}";
    let clean = sanitize_for_terminal(text);
    assert_eq!(clean, "中文e\u{301}👩‍💻  ");
    assert!(!clean.contains('\u{1b}'));
}
#[test]
fn unicode_truncation_and_marquee_keep_graphemes_and_viewport_width() {
    let text = "中文e\u{301}👩‍💻全角Ａ很长文本";
    for width in 0..20 {
        for ms in [0, 800, 1000, 1600, 5000, 9000] {
            let s = ScrollingText::render(text, width, Duration::from_millis(ms), true);
            assert!(UnicodeWidthStr::width(s.as_str()) <= width);
            assert!(!s.starts_with('\u{301}'));
        }
        assert!(UnicodeWidthStr::width(ScrollingText::truncate(text, width).as_str()) <= width);
    }
    assert_eq!(
        ScrollingText::render("abcdef", 3, Duration::from_millis(500), true),
        "abc"
    );
    assert_eq!(
        ScrollingText::render("abcdef", 3, Duration::from_millis(1000), true),
        "bcd"
    );
    assert_eq!(
        ScrollingText::render("abcdef", 3, Duration::from_millis(2000), true),
        "   "
    );
    assert_eq!(
        ScrollingText::render("abcdef", 3, Duration::from_millis(2200), true),
        "  a"
    );
    assert_eq!(
        ScrollingText::render("abcdef", 3, Duration::from_secs(8), false),
        "ab…"
    );
}
#[test]
fn ui_renders_sources_browser_player_and_exactly_three_lyric_rows() {
    let mut app = app();
    app.lyrics =
        Lyrics::parse("[00:00.00]PREVIOUS\n[00:01.00]CURRENT\n[00:02.00]NEXT\n[00:03.00]HIDDEN")
            .unwrap();
    app.playback.position = Duration::from_secs(1);
    let screen = render(&app, 100, 28);
    for text in [
        "Sources",
        "Library",
        "Albums",
        "Favorites",
        "Player",
        "PREVIOUS",
        "> CURRENT",
        "NEXT",
    ] {
        assert!(screen.contains(text), "missing {text}");
    }
    assert!(!screen.contains("HIDDEN"));
}
#[test]
fn ui_handles_small_sizes_and_returns_to_normal_after_resize() {
    let app = app();
    for (w, h) in [(0, 0), (1, 1), (10, 4), (71, 16), (72, 15)] {
        let text = render(&app, w, h);
        if w >= 20 {
            assert!(text.contains("Terminal too small"));
        }
    }
    let text = render(&app, 72, 16);
    assert!(text.contains("Player"));
    assert!(!text.contains("Terminal too small"));
}
#[test]
fn ui_search_help_error_picker_and_long_metadata_render_without_control_bytes() {
    let mut app = app();
    app.library.tracks.get_mut("A").unwrap().title = "中文👩‍💻e\u{301}".repeat(100) + "\u{1b}[2J";
    app.rebuild_view();
    app.focus = Focus::Browser;
    let mut db = Repository::memory().unwrap();
    app.handle_action(Action::Search, &mut db);
    assert!(render(&app, 100, 24).contains("/"));
    app.handle_action(Action::Cancel, &mut db);
    app.handle_action(Action::Help, &mut db);
    let help = render(&app, 100, 40);
    assert!(help.contains("Ctrl+C"));
    assert!(help.contains("Seek -5 seconds"));
    app.handle_action(Action::Cancel, &mut db);
    app.show_error("Bad \u{1b}[2Jfile".into());
    let error = render(&app, 72, 16);
    assert!(error.contains("Error"));
    assert!(!error.contains('\u{1b}'));
}
#[test]
fn settings_missing_creates_sample_and_malformed_never_overwrites() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("config.toml");
    assert!(Settings::load(&path).unwrap().library_root.is_none());
    let malformed = "library_root=[broken";
    std::fs::write(&path, malformed).unwrap();
    assert!(Settings::load(&path).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), malformed);
    std::fs::write(&path, "library_rooot = 'typo'").unwrap();
    assert!(Settings::load(&path).is_err());
    std::fs::write(&path, "library_root = 'D:/Music'").unwrap();
    assert_eq!(
        Settings::load(&path).unwrap().library_root.unwrap(),
        std::path::PathBuf::from("D:/Music")
    );
}
#[test]
fn search_filters_only_favorites_or_current_album() {
    let mut app = app();
    app.favorites = HashSet::from(["D".into()]);
    app.browser = BrowserMode::Tracks(PlaybackSource::Favorites);
    app.rebuild_view();
    assert_eq!(app.visible, vec!["D"]);
    app.browser = BrowserMode::Tracks(PlaybackSource::Album("album".into()));
    app.rebuild_view();
    assert_eq!(app.visible, vec!["C", "A", "B", "D"]);
}
