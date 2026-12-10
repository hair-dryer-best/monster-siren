use crate::config::SCROLL;
use std::time::Duration;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

pub fn sanitize_for_terminal(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            match chars.next() {
                Some('[') => {
                    for x in chars.by_ref() {
                        if ('@'..='~').contains(&x) {
                            break;
                        }
                    }
                }
                Some(']' | 'P' | 'X' | '^' | '_') => {
                    while let Some(x) = chars.next() {
                        if x == '\u{7}' {
                            break;
                        }
                        if x == '\u{1b}' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                _ => {}
            }
        } else if c == '\n' || c == '\r' || c == '\t' {
            out.push(' ');
        } else if !c.is_control() && !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}') {
            out.push(c);
        }
    }
    out
}

pub struct ScrollingText;
impl ScrollingText {
    pub fn truncate(text: &str, width: usize) -> String {
        let text = sanitize_for_terminal(text);
        if UnicodeWidthStr::width(text.as_str()) <= width {
            return text;
        }
        if width == 0 {
            return String::new();
        }
        let mut result = Self::viewport(&text, 0, width - 1);
        result.push('…');
        result
    }
    fn viewport(text: &str, start: usize, width: usize) -> String {
        let mut used = 0;
        let mut result = String::new();
        for g in text.graphemes(true).skip(start) {
            let n = UnicodeWidthStr::width(g);
            if used + n > width {
                break;
            }
            used += n;
            result.push_str(g);
        }
        result
    }
    pub fn render(text: &str, width: usize, elapsed: Duration, active: bool) -> String {
        if !active {
            return Self::truncate(text, width);
        }
        let text = sanitize_for_terminal(text);
        if width == 0 || UnicodeWidthStr::width(text.as_str()) <= width {
            return Self::viewport(&text, 0, width);
        }
        // A bounded ring of whole graphemes followed by a visible separator.
        // Borrow text rather than duplicating arbitrarily long metadata strings.
        let mut graphemes: Vec<_> = text.graphemes(true).collect();
        graphemes.extend(std::iter::repeat_n(" ", SCROLL.gap_spaces));
        let step = SCROLL.step_interval.as_millis().max(1);
        let ticks = elapsed.saturating_sub(SCROLL.initial_delay).as_millis() / step;
        // The active, overflowing text above guarantees at least one grapheme.
        // Modulo before narrowing also handles very long elapsed durations.
        let offset = (ticks % graphemes.len() as u128) as usize;
        let mut used = 0;
        let mut result = String::new();
        for g in graphemes
            .iter()
            .copied()
            .cycle()
            .skip(offset)
            .take(graphemes.len())
        {
            let n = UnicodeWidthStr::width(g);
            if n > width.saturating_sub(used) {
                break;
            }
            used += n;
            result.push_str(g);
        }
        result
    }
}
