use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::PathBuf, time::Duration};

pub type Cid = String;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileStamp {
    pub size: u64,
    pub modified_ns: Option<u128>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Track {
    pub cid: Cid,
    pub path: PathBuf,
    pub title: String,
    pub artists: Vec<String>,
    pub album_cid: Option<Cid>,
    pub duration: Option<Duration>,
    pub source_fmt: Option<String>,
    pub lyric_fmt: Option<String>,
    pub lyric_path: Option<PathBuf>,
    pub available: bool,
    pub stamp: Option<FileStamp>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Album {
    pub cid: Cid,
    pub name: String,
    pub songs: Vec<Cid>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LibraryMode {
    #[default]
    Canonical,
    Fallback,
    CachedOffline,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LibrarySnapshot {
    pub mode: LibraryMode,
    pub tracks: HashMap<Cid, Track>,
    pub albums: HashMap<Cid, Album>,
    pub library_order: Vec<Cid>,
}

impl LibrarySnapshot {
    pub fn sort_library(&mut self) {
        self.library_order = self.tracks.keys().cloned().collect();
        self.library_order.sort_by(|a, b| {
            let a = &self.tracks[a];
            let b = &self.tracks[b];
            (&a.title, &a.artists, &a.cid).cmp(&(&b.title, &b.artists, &b.cid))
        });
    }

    pub fn offline(mut self) -> Self {
        self.mode = LibraryMode::CachedOffline;
        for track in self.tracks.values_mut() {
            track.available = false;
        }
        self
    }

    pub fn album_name(&self, track: &Track) -> &str {
        track
            .album_cid
            .as_ref()
            .and_then(|cid| self.albums.get(cid))
            .map(|a| a.name.as_str())
            .unwrap_or("")
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlaybackSource {
    Library,
    Favorites,
    Playlist(i64),
    Album(Cid),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaybackContext {
    pub source: PlaybackSource,
    pub track_cids: Vec<Cid>,
    pub current_index: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlaybackMode {
    #[default]
    Sequential,
    RepeatOne,
    Shuffle,
}

impl PlaybackMode {
    pub fn cycle(self) -> Self {
        match self {
            Self::Sequential => Self::RepeatOne,
            Self::RepeatOne => Self::Shuffle,
            Self::Shuffle => Self::Sequential,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Sequential => "Sequential",
            Self::RepeatOne => "Repeat One",
            Self::Shuffle => "Shuffle",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlaybackStatus {
    #[default]
    Idle,
    Loading,
    Playing,
    Paused,
    Stopped,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BrowserMode {
    Tracks(PlaybackSource),
    Albums,
}

impl Default for BrowserMode {
    fn default() -> Self {
        Self::Tracks(PlaybackSource::Library)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RuntimeState {
    pub volume: f32,
    pub playback_mode: PlaybackMode,
    pub last_source: usize,
    pub browser: BrowserMode,
    pub browser_selected: usize,
    pub current_cid: Option<Cid>,
    pub playback_context: Option<PlaybackContext>,
}

impl Default for RuntimeState {
    fn default() -> Self {
        Self {
            volume: 0.75,
            playback_mode: PlaybackMode::Sequential,
            last_source: 0,
            browser: BrowserMode::default(),
            browser_selected: 0,
            current_cid: None,
            playback_context: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub tracks: Vec<Cid>,
}
