mod lrc;
use std::{fs, path::Path, time::Duration};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LyricLine {
    pub at: Duration,
    pub text: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lyrics {
    pub lines: Vec<LyricLine>,
}
impl Lyrics {
    pub fn parse(raw: &str) -> Result<Self, String> {
        lrc::parse(raw)
    }
    pub fn read(path: &Path) -> Result<Self, String> {
        let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
        Self::parse(&raw)
    }
    pub fn current_index(&self, position: Duration) -> Option<usize> {
        self.lines
            .partition_point(|line| line.at <= position)
            .checked_sub(1)
    }
    pub fn window(&self, position: Duration) -> [&str; 3] {
        if self.lines.is_empty() {
            return ["", "No lyrics", ""];
        }
        match self.current_index(position) {
            None => ["", "", self.lines[0].text.as_str()],
            Some(i) => [
                i.checked_sub(1)
                    .and_then(|i| self.lines.get(i))
                    .map(|l| l.text.as_str())
                    .unwrap_or(""),
                self.lines[i].text.as_str(),
                self.lines.get(i + 1).map(|l| l.text.as_str()).unwrap_or(""),
            ],
        }
    }
}
