use serde::{Deserialize, Serialize};
use siren_common::data_structure::Cid;
use std::{collections::HashMap, ops::Deref, path::PathBuf};

#[derive(Clone, Debug)]
pub struct Track {
    pub cid: Cid,
    pub path: PathBuf,
    pub title: String,
    pub artists: Vec<String>,
    pub album_cid: Option<Cid>,
    pub lyric_path: Option<PathBuf>,
    pub available: bool,
}

#[derive(Clone, Debug)]
pub struct Album {
    pub cid: Cid,
    pub name: String,
    pub songs: Vec<Cid>,
}

#[derive(Clone, Debug, Default)]
pub struct LibrarySnapshot {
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
    Playlist(u64),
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Playlist {
    pub id: u64,
    pub name: String, // 歌单名可以为空，这不会造成什么影响
    pub tracks: Vec<Cid>,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Playlists {
    playlists: Vec<Playlist>,
}

impl Playlists {
    pub fn get_by_id(&self, id: u64) -> Option<&Playlist> {
        self.playlists.iter().find(|p| p.id == id)
    }
    fn find_by_id(&self, id: u64) -> Option<usize> {
        self.playlists.iter().position(|p| p.id == id)
    }
    fn contains_id(&self, id: u64) -> bool {
        self.playlists.iter().any(|p| p.id == id)
    }
    fn contains_name(&self, name: &str) -> bool {
        self.playlists.iter().any(|p| p.name == name)
    }
    // 使用一个歌单名创建一个歌单，名字重复时返回false
    pub fn create_playlist(&mut self, name: &str) -> bool {
        let name = name.trim();
        if self.contains_name(name) {
            return false;
        }
        let id = loop {
            let id: u64 = rand::random();
            if !self.contains_id(id) {
                break id;
            }
        };
        self.playlists.push(Playlist {
            id,
            name: name.to_owned(),
            tracks: vec![],
        });
        true
    }
    // 根据id给歌单一个新名字，与除自己以外歌单重复时返回false
    pub fn rename_playlist(&mut self, id: u64, name: &str) -> bool {
        let Some(position) = self.find_by_id(id) else {
            return false;
        };

        let name = name.trim();

        if self.playlists[position].name == name {
            return true;
        }
        if self.contains_name(name) {
            return false;
        }
        self.playlists[position].name = name.to_owned();

        true
    }
    pub fn delete_playlist(&mut self, id: u64) {
        if let Some(position) = self.find_by_id(id) {
            self.playlists.remove(position);
        }
    }
    pub fn add_track(&mut self, id: u64, cid: &Cid) -> bool {
        let Some(position) = self.find_by_id(id) else {
            return false;
        };

        let tracks = &mut self.playlists[position].tracks;
        if tracks.contains(cid) {
            return false;
        }

        tracks.push(cid.clone());
        true
    }
    pub fn remove_track(&mut self, id: u64, cid: &Cid) {
        if let Some(position) = self.find_by_id(id) {
            let tracks = &mut self.playlists[position].tracks;
            if let Some(position) = tracks.iter().position(|p| p == cid) {
                tracks.remove(position);
            }
        }
    }
    pub fn move_track(&mut self, id: u64, cid: &Cid, delta: isize) {
        let Some(position) = self.find_by_id(id) else {
            return;
        };

        let tracks = &mut self.playlists[position].tracks;

        let Some(current) = tracks.iter().position(|p| p == cid) else {
            return;
        };

        let Some(next) = current.checked_add_signed(delta.signum()) else {
            return;
        };

        if next < tracks.len() {
            tracks.swap(current, next);
        }
    }
}

impl From<Vec<Playlist>> for Playlists {
    fn from(playlists: Vec<Playlist>) -> Self {
        Self { playlists }
    }
}

impl Deref for Playlists {
    type Target = [Playlist];

    fn deref(&self) -> &Self::Target {
        &self.playlists
    }
}
