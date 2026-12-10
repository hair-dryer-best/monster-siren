//! lrc_rs is deliberately confined to this adapter. Parse isolated timed entries
//! so the domain can sort unordered files and preserve repeated time tags.
use super::{LyricLine, Lyrics};
use lrc_rs::SyncedLyrics;
use std::time::Duration;

pub fn parse(raw: &str) -> Result<Lyrics, String> {
    let raw = raw.trim_start_matches('\u{feff}');
    let mut lines = Vec::new();
    let mut offset = 0_i64;
    for raw_line in raw.lines() {
        let mut rest = raw_line.trim();
        if let Some(value) = rest
            .strip_prefix("[offset:")
            .and_then(|s| s.strip_suffix(']'))
        {
            offset = value
                .trim()
                .parse()
                .map_err(|_| "Invalid LRC offset".to_string())?;
            continue;
        }
        let mut tags = Vec::new();
        while rest.starts_with('[') {
            let Some(end) = rest.find(']') else {
                break;
            };
            let tag = &rest[..=end];
            if !tag.as_bytes().get(1).is_some_and(u8::is_ascii_digit) {
                break;
            }
            tags.push(tag);
            rest = &rest[end + 1..];
        }
        for tag in tags {
            let parsed = SyncedLyrics::parse(&format!("{tag}{rest}")).map_err(|e| e.to_string())?;
            for line in parsed.lines {
                lines.push(LyricLine {
                    at: line.timestamp,
                    text: line
                        .segments
                        .into_iter()
                        .map(|s| s.content)
                        .collect::<Vec<_>>()
                        .join(""),
                });
            }
        }
    }
    for line in &mut lines {
        line.at = if offset >= 0 {
            line.at.saturating_add(Duration::from_millis(offset as u64))
        } else {
            line.at
                .saturating_sub(Duration::from_millis(offset.unsigned_abs()))
        };
    }
    lines.sort_by_key(|l| l.at);
    Ok(Lyrics { lines })
}
