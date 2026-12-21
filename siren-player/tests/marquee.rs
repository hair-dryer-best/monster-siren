use siren_player::{
    config::SCROLL,
    ui::scrolling_text::{ScrollingText, sanitize_for_terminal},
};
use std::time::Duration;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

fn at_step(step: u32) -> Duration {
    SCROLL.initial_delay + SCROLL.step_interval * step
}

#[test]
fn initial_pause_happens_once_and_the_first_step_keeps_the_existing_speed() {
    for elapsed in [
        Duration::ZERO,
        SCROLL.initial_delay,
        at_step(1) - Duration::from_millis(1),
    ] {
        assert_eq!(ScrollingText::render("ABCDEFG", 5, elapsed, true), "ABCDE");
    }
    assert_eq!(
        ScrollingText::render("ABCDEFG", 5, at_step(1), true),
        "BCDEF"
    );
    assert_eq!(
        ScrollingText::render("ABCDEFG", 5, at_step(10), true),
        "ABCDE"
    );
    // No new 800 ms pause at the beginning of the second or third revolution.
    assert_eq!(
        ScrollingText::render("ABCDEFG", 5, at_step(11), true),
        "BCDEF"
    );
    assert_eq!(
        ScrollingText::render("ABCDEFG", 5, at_step(21), true),
        "BCDEF"
    );
}

#[test]
fn tail_and_head_share_the_viewport_with_exactly_three_spaces_between_them() {
    assert_eq!(SCROLL.gap_spaces, 3);
    let frames = [
        "ABCDE", "BCDEF", "CDEFG", "DEFG ", "EFG  ", "FG   ", "G   A", "   AB", "  ABC", " ABCD",
        "ABCDE",
    ];
    for (step, expected) in frames.into_iter().enumerate() {
        assert_eq!(
            ScrollingText::render("ABCDEFG", 5, at_step(step as u32), true),
            expected,
            "step {step}"
        );
    }
}

#[test]
fn ascii_frames_are_continuous_across_many_complete_revolutions() {
    let text = "ABCDEFGHIJK";
    let ring = format!("{text}{}", " ".repeat(SCROLL.gap_spaces));
    let bytes = ring.as_bytes();
    for width in 1..text.len() {
        for step in 0..1000usize {
            let expected: String = (0..width)
                .map(|column| char::from(bytes[(step + column) % bytes.len()]))
                .collect();
            assert_eq!(
                ScrollingText::render(text, width, at_step(step as u32), true),
                expected
            );
        }
    }
}

#[test]
fn inactive_fitting_empty_and_zero_width_text_do_not_start_a_marquee() {
    for elapsed in [Duration::ZERO, Duration::from_secs(30), Duration::MAX] {
        assert_eq!(ScrollingText::render("abcdef", 3, elapsed, false), "ab…");
        assert_eq!(ScrollingText::render("中文", 4, elapsed, true), "中文");
        assert_eq!(ScrollingText::render("abc", 3, elapsed, true), "abc");
        assert_eq!(ScrollingText::render("", 10, elapsed, true), "");
        assert_eq!(ScrollingText::render("long text", 0, elapsed, true), "");
    }
}

#[test]
fn cjk_combining_emoji_and_fullwidth_characters_stay_whole_at_the_loop_boundary() {
    let text = "中e\u{301}👩‍💻🇨🇳ＡXYZ";
    let ring = format!("{text}{}", " ".repeat(SCROLL.gap_spaces));
    let doubled = ring.repeat(2);
    let allowed: Vec<_> = ring.graphemes(true).collect();
    for width in 0..20 {
        for step in 0..200 {
            let output = ScrollingText::render(text, width, at_step(step), true);
            assert!(UnicodeWidthStr::width(output.as_str()) <= width);
            assert!(output.graphemes(true).all(|g| allowed.contains(&g)));
            assert!(!output.starts_with('\u{301}'));
            assert!(!output.starts_with('\u{200d}'));
            assert!(doubled.contains(output.as_str()));
        }
    }
}

#[test]
fn a_grapheme_wider_than_the_viewport_is_never_split_or_replaced_by_half_an_emoji() {
    let text = "👩‍💻中文AB";
    for step in 0..100 {
        let output = ScrollingText::render(text, 1, at_step(step), true);
        assert!(matches!(output.as_str(), "" | " " | "A" | "B"));
    }
}

#[test]
fn a_full_gap_frame_in_a_narrow_viewport_continues_into_the_head() {
    assert_eq!(ScrollingText::render("abcdef", 3, at_step(6), true), "   ");
    assert_eq!(ScrollingText::render("abcdef", 3, at_step(7), true), "  a");
    assert_eq!(ScrollingText::render("abcdef", 3, at_step(8), true), " ab");
    assert_eq!(ScrollingText::render("abcdef", 3, at_step(9), true), "abc");
    assert_eq!(ScrollingText::render("abcdef", 3, at_step(10), true), "bcd");
}

#[test]
fn terminal_sanitization_is_applied_before_measuring_and_repeating_text() {
    let dirty = "中文\u{1b}[2J\u{1b}]0;evil\u{7}e\u{301}👩‍💻\n\t\u{202e}end";
    let clean = sanitize_for_terminal(dirty);
    for width in 0..30 {
        for step in 0..100 {
            let output = ScrollingText::render(dirty, width, at_step(step), true);
            assert_eq!(
                output,
                ScrollingText::render(&clean, width, at_step(step), true)
            );
            assert!(!output.chars().any(char::is_control));
            assert!(!output.contains('\u{202e}'));
        }
    }
}

#[test]
fn very_large_elapsed_duration_is_reduced_before_narrowing_the_offset() {
    let elapsed = Duration::MAX;
    let ring = b"abcdef   ";
    let ticks = elapsed.saturating_sub(SCROLL.initial_delay).as_millis()
        / SCROLL.step_interval.as_millis().max(1);
    let offset = (ticks % ring.len() as u128) as usize;
    let expected: String = (0..3)
        .map(|column| char::from(ring[(offset + column) % ring.len()]))
        .collect();
    assert_eq!(ScrollingText::render("abcdef", 3, elapsed, true), expected);
}
