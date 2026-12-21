mod common;

use ratatui::{Terminal, backend::TestBackend};
use siren_player::{app::App, config::LAYOUT, lyrics::Lyrics, ui};
use std::time::Duration;

// These are the intentional A/B differences, not inferred from production code.
const EXPECTED_CONTENT_ROWS: u16 = 7;
const EXPECTED_LYRICS_START: usize = 2;

fn player_rows(app: &mut App, width: u16, height: u16) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| {
            ui::prepare(app, frame.area());
            ui::draw(frame, app);
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    let first = height - LAYOUT.player_bar_height + 1;
    (first..height - 1)
        .map(|y| {
            (1..width - 1)
                .map(|x| {
                    let index = usize::from(y) * usize::from(width) + usize::from(x);
                    buffer.content[index].symbol()
                })
                .collect()
        })
        .collect()
}

fn assert_padding(rows: &[String], lyrics_start: usize) {
    for row in rows[1..lyrics_start]
        .iter()
        .chain(&rows[lyrics_start + 3..rows.len() - 1])
    {
        assert!(row.trim().is_empty());
    }
}

#[test]
fn player_has_the_exact_versioned_height_and_exactly_three_lyric_rows() {
    let mut app = common::app();
    app.lyrics =
        Lyrics::parse("[00:00.00]PREVIOUS\n[00:01.00]CURRENT\n[00:02.00]NEXT\n[00:03.00]HIDDEN")
            .unwrap();
    app.playback.position = Duration::from_secs(1);
    assert_eq!(LAYOUT.player_bar_height, EXPECTED_CONTENT_ROWS + 2);
    for (width, height) in [(LAYOUT.min_width, LAYOUT.min_height), (100, 28), (160, 48)] {
        let rows = player_rows(&mut app, width, height);
        assert_eq!(rows.len(), usize::from(EXPECTED_CONTENT_ROWS));
        assert!(rows[0].contains("No track selected"));
        assert!(rows[0].contains("Sequential"));
        let lyrics_start = EXPECTED_LYRICS_START;
        assert!(rows[lyrics_start].contains("PREVIOUS"));
        assert!(rows[lyrics_start + 1].contains("> CURRENT"));
        assert!(rows[lyrics_start + 2].contains("NEXT"));
        assert!(!rows.iter().any(|row| row.contains("HIDDEN")));
        assert!(rows.last().unwrap().contains("00:01 / --:--"));
        assert!(rows.last().unwrap().contains("Vol"));
        assert_padding(&rows, lyrics_start);
    }
}

#[test]
fn no_lyrics_stays_on_the_middle_lyric_row_without_consuming_padding() {
    let mut app = common::app();
    let rows = player_rows(&mut app, 100, 28);
    let lyrics_start = EXPECTED_LYRICS_START;
    assert!(rows[lyrics_start].trim().is_empty());
    assert!(rows[lyrics_start + 1].contains("> No lyrics"));
    assert!(rows[lyrics_start + 2].trim().is_empty());
    assert_padding(&rows, lyrics_start);
}

#[test]
fn long_unicode_lyrics_never_spill_into_other_content_rows() {
    let mut app = common::app();
    app.lyrics = Lyrics::parse(&format!(
        "[00:00.00]{}\n[00:01.00]{}\n[00:02.00]{}",
        "上中文e\u{301}👩‍💻".repeat(50),
        "中中文e\u{301}👩‍💻".repeat(50),
        "下中文e\u{301}👩‍💻".repeat(50),
    ))
    .unwrap();
    app.playback.position = Duration::from_secs(1);
    for elapsed in [0, 1000, 5000, 15000] {
        app.now = app.lyric_since + Duration::from_millis(elapsed);
        let rows = player_rows(&mut app, LAYOUT.min_width, LAYOUT.min_height);
        assert!(rows[0].contains("No track selected"));
        assert!(rows.last().unwrap().contains("Vol"));
        let lyrics_start = EXPECTED_LYRICS_START;
        assert_padding(&rows, lyrics_start);
    }
}
