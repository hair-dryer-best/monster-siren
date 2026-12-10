use crate::{
    db::Repository,
    input::{Action, InputMode},
    library::{LibraryCommand, LibraryEvent},
    lyrics::Lyrics,
    model::*,
    player::{PlaybackState, PlayerCommand, PlayerEvent},
    search::SearchIndex,
    viewport::BrowserViewport,
};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    time::Instant,
};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Sources,
    Browser,
}
#[derive(Clone, Debug)]
pub enum TextInputKind {
    Create,
    Rename(i64),
}
#[derive(Clone, Debug)]
pub enum ConfirmKind {
    Fallback,
    DeletePlaylist(i64),
}
#[derive(Clone, Debug, Default)]
pub enum UiMode {
    #[default]
    Normal,
    Search,
    TextInput {
        kind: TextInputKind,
        text: String,
    },
    PlaylistPicker {
        cid: Cid,
        selected: usize,
    },
    Help {
        offset: usize,
    },
    Confirm {
        kind: ConfirmKind,
        yes: bool,
    },
}
pub enum Effect {
    Player(PlayerCommand),
    Library(LibraryCommand),
}

/// A single parent view is sufficient: Albums -> Album tracks. The identity
/// survives reordering; the row restores the previous visual focus position.
/// This is session-local navigation state, not a database/schema change.
#[derive(Clone, Debug)]
struct AlbumListPosition {
    cid: Cid,
    index: usize,
    row: usize,
}

/// Session-local position in a top-level Sources entry. A stable CID takes
/// precedence over the old index after edits; the visual row preserves context.
/// Playlist keys use their database ID, never their name or Sources list index.
#[derive(Clone, Debug)]
struct BrowserPosition {
    cid: Option<Cid>,
    index: usize,
    row: usize,
}

pub struct App {
    pub library: LibrarySnapshot,
    pub playback: PlaybackState,
    pub favorites: HashSet<Cid>,
    pub playlists: Vec<Playlist>,
    pub source_selected: usize,
    pub browser: BrowserMode,
    pub browser_selected: usize,
    pub browser_viewport: BrowserViewport,
    pub focus: Focus,
    pub mode: UiMode,
    pub query: String,
    pub visible: Vec<Cid>,
    pub lyrics: Lyrics,
    pub loading: bool,
    pub notice: String,
    pub error: Option<String>,
    pub quit: bool,
    pub now: Instant,
    pub selection_since: Instant,
    /// The modal selection has its own clock; browsing and playback do not reset it.
    pub picker_since: Instant,
    pub track_since: Instant,
    pub lyric_since: Instant,
    pub root: Option<PathBuf>,
    search: SearchIndex,
    restored: Option<RuntimeState>,
    fallback_confirmed: bool,
    pending_empty: bool,
    album_return: Option<AlbumListPosition>,
    source_positions: HashMap<BrowserMode, BrowserPosition>,
}

impl App {
    pub fn new(
        state: RuntimeState,
        favorites: HashSet<Cid>,
        playlists: Vec<Playlist>,
        root: Option<PathBuf>,
    ) -> Self {
        let now = Instant::now();
        let mut playback = PlaybackState::default();
        playback.volume = if state.volume.is_finite() {
            state.volume.clamp(0.0, 1.0)
        } else {
            0.75
        };
        playback.mode = state.playback_mode;
        let mut app = Self {
            library: LibrarySnapshot::default(),
            playback,
            favorites,
            playlists,
            source_selected: state.last_source,
            browser: state.browser.clone(),
            browser_selected: state.browser_selected,
            browser_viewport: BrowserViewport::default(),
            focus: Focus::Sources,
            mode: UiMode::Normal,
            query: String::new(),
            visible: Vec::new(),
            lyrics: Lyrics::default(),
            loading: false,
            notice: String::new(),
            error: None,
            quit: false,
            now,
            selection_since: now,
            picker_since: now,
            track_since: now,
            lyric_since: now,
            root,
            search: SearchIndex::default(),
            restored: Some(state),
            fallback_confirmed: false,
            pending_empty: false,
            album_return: None,
            source_positions: HashMap::new(),
        };
        app.fix_browser();
        app
    }
    pub fn input_mode(&self) -> InputMode {
        if self.error.is_some() {
            return InputMode::Error;
        }
        match self.mode {
            UiMode::Normal => InputMode::Normal,
            UiMode::Search => InputMode::Search,
            UiMode::TextInput { .. } => InputMode::TextInput,
            UiMode::PlaylistPicker { .. } => InputMode::PlaylistPicker,
            UiMode::Help { .. } => InputMode::Help,
            UiMode::Confirm { .. } => InputMode::Confirm,
        }
    }
    pub fn source_names(&self) -> Vec<String> {
        let mut names = vec!["Library".into(), "Albums".into(), "Favorites".into()];
        names.extend(self.playlists.iter().map(|p| p.name.clone()));
        names
    }
    fn source_browser(&self, index: usize) -> BrowserMode {
        match index {
            0 => BrowserMode::Tracks(PlaybackSource::Library),
            1 => BrowserMode::Albums,
            2 => BrowserMode::Tracks(PlaybackSource::Favorites),
            i => self
                .playlists
                .get(i.saturating_sub(3))
                .map(|p| BrowserMode::Tracks(PlaybackSource::Playlist(p.id)))
                .unwrap_or_default(),
        }
    }
    pub fn browser_title(&self) -> String {
        match &self.browser {
            BrowserMode::Albums => "Albums".into(),
            BrowserMode::Tracks(PlaybackSource::Library) => "Library".into(),
            BrowserMode::Tracks(PlaybackSource::Favorites) => "Favorites".into(),
            BrowserMode::Tracks(PlaybackSource::Playlist(id)) => self
                .playlists
                .iter()
                .find(|p| p.id == *id)
                .map(|p| p.name.clone())
                .unwrap_or_else(|| "Playlist".into()),
            BrowserMode::Tracks(PlaybackSource::Album(cid)) => self
                .library
                .albums
                .get(cid)
                .map(|a| a.name.clone())
                .unwrap_or_else(|| "Album".into()),
        }
    }
    pub fn original_ids(&self) -> Vec<Cid> {
        match &self.browser {
            BrowserMode::Albums => {
                let mut ids: Vec<_> = self.library.albums.keys().cloned().collect();
                ids.sort_by(|a, b| {
                    self.library.albums[a]
                        .name
                        .cmp(&self.library.albums[b].name)
                        .then(a.cmp(b))
                });
                ids
            }
            BrowserMode::Tracks(PlaybackSource::Library) => self.library.library_order.clone(),
            BrowserMode::Tracks(PlaybackSource::Favorites) => self
                .library
                .library_order
                .iter()
                .filter(|c| self.favorites.contains(*c))
                .cloned()
                .collect(),
            BrowserMode::Tracks(PlaybackSource::Playlist(id)) => self
                .playlists
                .iter()
                .find(|p| p.id == *id)
                .map(|p| {
                    p.tracks
                        .iter()
                        .filter(|c| self.library.tracks.contains_key(*c))
                        .cloned()
                        .collect()
                })
                .unwrap_or_default(),
            BrowserMode::Tracks(PlaybackSource::Album(cid)) => self
                .library
                .albums
                .get(cid)
                .map(|a| a.songs.clone())
                .unwrap_or_default(),
        }
    }
    pub fn selected_track(&self) -> Option<Cid> {
        if self.focus != Focus::Browser || matches!(self.browser, BrowserMode::Albums) {
            return None;
        }
        self.visible.get(self.browser_selected).cloned()
    }
    fn selected_playlist(&self) -> Option<i64> {
        if self.focus == Focus::Sources {
            self.playlists
                .get(self.source_selected.checked_sub(3)?)
                .map(|p| p.id)
        } else if let BrowserMode::Tracks(PlaybackSource::Playlist(id)) = self.browser {
            Some(id)
        } else {
            None
        }
    }
    fn fix_browser(&mut self) {
        self.source_selected = self.source_selected.min(self.playlists.len() + 2);
        if matches!(&self.browser,BrowserMode::Tracks(PlaybackSource::Playlist(id)) if !self.playlists.iter().any(|p|p.id==*id))
        {
            self.source_selected = 0;
            self.activate_source(BrowserMode::default());
        }
    }
    fn remember_source_position(&mut self) {
        let (source, position) = match &self.browser {
            BrowserMode::Tracks(PlaybackSource::Album(cid)) => {
                // Sources -> Albums still opens the album list, not album tracks.
                // Remember its parent position even when leaving from a child.
                let position = self
                    .album_return
                    .as_ref()
                    .map(|saved| BrowserPosition {
                        cid: Some(saved.cid.clone()),
                        index: saved.index,
                        row: saved.row,
                    })
                    .unwrap_or_else(|| BrowserPosition {
                        cid: Some(cid.clone()),
                        index: 0,
                        row: 0,
                    });
                (BrowserMode::Albums, position)
            }
            source => (
                source.clone(),
                BrowserPosition {
                    cid: self.visible.get(self.browser_selected).cloned(),
                    index: self.browser_selected,
                    row: self
                        .browser_selected
                        .saturating_sub(self.browser_viewport.offset()),
                },
            ),
        };
        self.source_positions.insert(source, position);
    }

    fn activate_source(&mut self, source: BrowserMode) {
        let saved = self.source_positions.get(&source).cloned();
        self.browser = source;
        self.browser_selected = 0;
        self.browser_viewport.reset();
        self.album_return = None;
        // Never transfer a CID or filter from one source to another. In
        // particular, the same track may occupy different rows in two playlists.
        self.visible.clear();
        self.query.clear();
        self.rebuild_view();
        if let Some(saved) = saved {
            self.browser_selected = saved
                .cid
                .as_ref()
                .and_then(|cid| self.visible.iter().position(|candidate| candidate == cid))
                .unwrap_or(saved.index)
                .min(self.visible.len().saturating_sub(1));
            self.browser_viewport.restore_row(
                self.browser_selected,
                saved.row,
                self.visible.len(),
            );
        }
    }

    /// Called with the actual list capacity before drawing, never with border
    /// or footer rows. Rendering itself remains read-only.
    pub fn set_browser_rows(&mut self, rows: usize) {
        self.browser_viewport
            .resize(rows, self.browser_selected, self.visible.len());
    }
    fn return_to_albums(&mut self) {
        let BrowserMode::Tracks(PlaybackSource::Album(current_album)) = &self.browser else {
            return;
        };
        let current_album = current_album.clone();
        let saved = self.album_return.take();
        let (cid, index, row) = saved
            .map(|position| (position.cid, position.index, position.row))
            .unwrap_or((current_album, 0, 0));
        self.browser = BrowserMode::Albums;
        self.browser_selected = 0;
        self.browser_viewport.reset();
        // Do not let a track CID (which may equal an album CID) accidentally
        // become the parent selection during rebuild_view.
        self.visible.clear();
        self.query.clear();
        if matches!(self.mode, UiMode::Search) {
            self.mode = UiMode::Normal;
        }
        self.rebuild_view();
        self.browser_selected = self
            .visible
            .iter()
            .position(|candidate| candidate == &cid)
            .unwrap_or(index)
            .min(self.visible.len().saturating_sub(1));
        self.browser_viewport
            .restore_row(self.browser_selected, row, self.visible.len());
    }
    pub fn rebuild_view(&mut self) {
        let selected = self.visible.get(self.browser_selected).cloned();
        let items = self
            .original_ids()
            .into_iter()
            .map(|cid| {
                let text = if matches!(self.browser, BrowserMode::Albums) {
                    self.library
                        .albums
                        .get(&cid)
                        .map(|a| a.name.clone())
                        .unwrap_or_default()
                } else {
                    self.library
                        .tracks
                        .get(&cid)
                        .map(|t| {
                            format!(
                                "{} {} {}",
                                t.title,
                                t.artists.join(" "),
                                self.library.album_name(t)
                            )
                        })
                        .unwrap_or_default()
                };
                (cid, text)
            })
            .collect::<Vec<_>>();
        self.search.replace(items);
        self.visible = self.search.filter(&self.query);
        self.browser_selected = selected
            .and_then(|id| self.visible.iter().position(|c| c == &id))
            .unwrap_or(self.browser_selected)
            .min(self.visible.len().saturating_sub(1));
        self.browser_viewport
            .reveal(self.browser_selected, self.visible.len());
        self.selection_since = self.now;
    }
    fn filter(&mut self) {
        self.visible = self.search.filter(&self.query);
        self.browser_selected = 0;
        self.browser_viewport.reset();
        self.selection_since = self.now;
    }
    fn close_search(&mut self) {
        self.query.clear();
        self.mode = UiMode::Normal;
        self.rebuild_view();
    }
    fn player_effect(&mut self, command: Option<PlayerCommand>) -> Vec<Effect> {
        let Some(command) = command else {
            return Vec::new();
        };
        let mut effects = Vec::new();
        if let PlayerCommand::Load {
            generation,
            ref cid,
            ..
        } = command
        {
            self.lyrics = Lyrics::default();
            self.track_since = self.now;
            self.lyric_since = self.now;
            let path = self
                .library
                .tracks
                .get(cid)
                .and_then(|t| t.lyric_path.clone());
            effects.push(Effect::Library(LibraryCommand::Lyrics { path, generation }));
        }
        effects.push(Effect::Player(command));
        effects
    }
    pub fn refresh(&mut self) -> Vec<Effect> {
        if self.loading {
            return Vec::new();
        }
        let Some(root) = self.root.clone() else {
            return Vec::new();
        };
        self.loading = true;
        self.notice = "Loading library…".into();
        vec![Effect::Library(LibraryCommand::Refresh {
            root,
            fallback: self.fallback_confirmed,
        })]
    }
    pub fn on_library(&mut self, event: LibraryEvent) -> Vec<Effect> {
        match event {
            LibraryEvent::Snapshot { snapshot, warnings } => {
                self.loading = false;
                self.notice = warnings.join(" | ");
                self.library = snapshot;
                if let Some(state) = self.restored.take() {
                    self.playback.restore(&state, &self.library);
                    if state.current_cid.is_some() && self.playback.current_cid.is_none() {
                        tracing::warn!("Restored current CID is no longer in the library");
                    }
                }
                self.fix_browser();
                if matches!(&self.browser,BrowserMode::Tracks(PlaybackSource::Album(cid)) if !self.library.albums.contains_key(cid))
                {
                    self.return_to_albums();
                } else {
                    self.rebuild_view();
                }
                let path = self
                    .playback
                    .current_cid
                    .as_ref()
                    .and_then(|c| self.library.tracks.get(c))
                    .and_then(|t| t.lyric_path.clone());
                return vec![
                    Effect::Player(PlayerCommand::SetVolume(self.playback.volume)),
                    Effect::Library(LibraryCommand::Lyrics {
                        path,
                        generation: self.playback.generation,
                    }),
                ];
            }
            LibraryEvent::Empty => {
                self.loading = false;
                self.library = LibrarySnapshot::default();
                self.rebuild_view();
                if let Some(state) = self.restored.take() {
                    self.playback.restore(&state, &self.library);
                }
                self.notice = "No tracks".into();
                self.pending_empty = true;
                self.maybe_confirm_empty();
            }
            LibraryEvent::Error(message) => {
                self.loading = false;
                self.notice = "Library refresh failed — press r after fixing the catalog".into();
                self.show_error(message);
            }
            LibraryEvent::Lyrics { lyrics, generation } => {
                if generation == self.playback.generation {
                    self.lyrics = lyrics;
                    self.lyric_since = self.now;
                }
            }
        }
        Vec::new()
    }
    pub fn on_player(&mut self, event: PlayerEvent) -> Vec<Effect> {
        let old_line = self.lyrics.current_index(self.playback.position);
        let (command, error) = self.playback.event(event, &self.library);
        if let Some(error) = error {
            self.show_error(error);
        }
        if old_line != self.lyrics.current_index(self.playback.position) {
            self.lyric_since = self.now;
        }
        self.player_effect(command)
    }
    pub fn show_error(&mut self, message: String) {
        tracing::error!(%message);
        self.error = Some(message);
    }
    fn maybe_confirm_empty(&mut self) {
        if self.pending_empty && matches!(self.mode, UiMode::Normal) && self.error.is_none() {
            self.pending_empty = false;
            self.mode = UiMode::Confirm {
                kind: ConfirmKind::Fallback,
                yes: false,
            };
        }
    }
    fn reload_playlists(&mut self, db: &Repository) {
        let selected_source = self.source_browser(self.source_selected);
        match db.playlists() {
            Ok(p) => {
                self.playlists = p;
                // Remove deleted IDs before SQLite can reuse one for a new list.
                let playlists = &self.playlists;
                self.source_positions.retain(|source, _| match source {
                    BrowserMode::Tracks(PlaybackSource::Playlist(id)) => {
                        playlists.iter().any(|playlist| playlist.id == *id)
                    }
                    _ => true,
                });
                if let BrowserMode::Tracks(PlaybackSource::Playlist(id)) = selected_source
                    && let Some(index) = self.playlists.iter().position(|p| p.id == id)
                {
                    self.source_selected = index + 3;
                }
                self.fix_browser();
                self.rebuild_view();
            }
            Err(e) => self.show_error(e.to_string()),
        }
    }
    pub fn handle_action(&mut self, action: Action, db: &mut Repository) -> Vec<Effect> {
        if action == Action::Quit {
            self.quit = true;
            return Vec::new();
        }
        if self.error.is_some() {
            if matches!(action, Action::Enter | Action::Cancel) {
                self.error = None;
                self.maybe_confirm_empty();
            }
            return Vec::new();
        }
        match self.mode.clone() {
            UiMode::TextInput { kind, mut text } => {
                match action {
                    Action::Insert(c) => text.push(c),
                    Action::Backspace => pop_grapheme(&mut text),
                    Action::ClearInput => text.clear(),
                    Action::Cancel => {
                        self.mode = UiMode::Normal;
                        self.maybe_confirm_empty();
                        return Vec::new();
                    }
                    Action::Enter => {
                        let result = match kind {
                            TextInputKind::Create => db.create_playlist(&text).map(|_| ()),
                            TextInputKind::Rename(id) => db.rename_playlist(id, &text),
                        };
                        match result {
                            Ok(()) => {
                                self.mode = UiMode::Normal;
                                self.reload_playlists(db);
                                self.maybe_confirm_empty();
                            }
                            Err(e) => self.show_error(e.to_string()),
                        }
                        return Vec::new();
                    }
                    _ => {}
                }
                self.mode = UiMode::TextInput { kind, text };
                return Vec::new();
            }
            UiMode::Confirm { kind, mut yes } => {
                let decide = match action {
                    Action::ConfirmYes => Some(true),
                    Action::ConfirmNo | Action::Cancel => Some(false),
                    Action::Enter => Some(yes),
                    Action::FocusLeft => {
                        yes = true;
                        None
                    }
                    Action::FocusRight => {
                        yes = false;
                        None
                    }
                    _ => None,
                };
                if let Some(accept) = decide {
                    self.mode = UiMode::Normal;
                    if accept {
                        match kind {
                            ConfirmKind::Fallback => {
                                self.fallback_confirmed = true;
                                return self.refresh();
                            }
                            ConfirmKind::DeletePlaylist(id) => {
                                if let Err(e) = db.delete_playlist(id) {
                                    self.show_error(e.to_string());
                                }
                                self.reload_playlists(db);
                            }
                        }
                    }
                    self.maybe_confirm_empty();
                } else {
                    self.mode = UiMode::Confirm { kind, yes };
                }
                return Vec::new();
            }
            UiMode::PlaylistPicker { cid, mut selected } => {
                let previous = selected;
                match action {
                    Action::MoveUp => selected = selected.saturating_sub(1),
                    Action::MoveDown => {
                        selected = selected
                            .saturating_add(1)
                            .min(self.playlists.len().saturating_sub(1))
                    }
                    Action::Cancel => {
                        self.mode = UiMode::Normal;
                        self.maybe_confirm_empty();
                        return Vec::new();
                    }
                    Action::Enter => {
                        if let Some(p) = self.playlists.get(selected) {
                            match db.add_track(p.id, &cid) {
                                Ok(true) => self.notice = "Track added to playlist".into(),
                                Ok(false) => {
                                    self.notice = "Track is already in that playlist".into()
                                }
                                Err(e) => self.show_error(e.to_string()),
                            }
                            self.reload_playlists(db);
                        }
                        self.mode = UiMode::Normal;
                        self.maybe_confirm_empty();
                        return Vec::new();
                    }
                    _ => {}
                }
                if selected != previous {
                    self.picker_since = self.now;
                }
                self.mode = UiMode::PlaylistPicker { cid, selected };
                return Vec::new();
            }
            UiMode::Help { mut offset } => {
                match action {
                    Action::Cancel | Action::Help => {
                        self.mode = UiMode::Normal;
                        self.maybe_confirm_empty();
                        return Vec::new();
                    }
                    Action::MoveDown => {
                        offset = (offset + 1).min(crate::input::keymap::BINDINGS.len() + 3)
                    }
                    Action::MoveUp => offset = offset.saturating_sub(1),
                    Action::GoTop => offset = 0,
                    Action::GoBottom => offset = crate::input::keymap::BINDINGS.len(),
                    _ => {}
                }
                self.mode = UiMode::Help { offset };
                return Vec::new();
            }
            UiMode::Search => match action {
                Action::Insert(c) => {
                    self.query.push(c);
                    self.filter();
                    return Vec::new();
                }
                Action::Backspace => {
                    pop_grapheme(&mut self.query);
                    self.filter();
                    return Vec::new();
                }
                Action::ClearInput => {
                    self.query.clear();
                    self.filter();
                    return Vec::new();
                }
                Action::Cancel => {
                    self.close_search();
                    self.maybe_confirm_empty();
                    return Vec::new();
                }
                _ => {}
            },
            UiMode::Normal => {}
        }
        let command = match action {
            Action::MoveDown | Action::MoveUp | Action::GoTop | Action::GoBottom => {
                let sources = self.focus == Focus::Sources;
                let len = if sources {
                    self.playlists.len() + 3
                } else {
                    self.visible.len()
                };
                let selected = if sources {
                    &mut self.source_selected
                } else {
                    &mut self.browser_selected
                };
                let previous = *selected;
                *selected = match action {
                    Action::MoveDown => selected.saturating_add(1).min(len.saturating_sub(1)),
                    Action::MoveUp => selected.saturating_sub(1),
                    Action::GoTop => 0,
                    _ => len.saturating_sub(1),
                };
                if sources {
                    // A clamped j/k or gg/G on the same source is not a visit.
                    if self.source_selected != previous {
                        self.remember_source_position();
                        self.activate_source(self.source_browser(self.source_selected));
                    }
                } else {
                    match action {
                        Action::GoTop => self.browser_viewport.reset(),
                        Action::GoBottom => self.browser_viewport.restore_row(
                            self.browser_selected,
                            self.browser_viewport.rows().saturating_sub(1),
                            len,
                        ),
                        _ => self.browser_viewport.follow(previous, self.browser_selected, len),
                    }
                }
                self.selection_since = self.now;
                None
            }
            Action::FocusLeft => {
                self.focus = Focus::Sources;
                self.selection_since = self.now;
                None
            }
            Action::FocusRight => {
                self.focus = Focus::Browser;
                self.selection_since = self.now;
                None
            }
            Action::Enter => {
                if self.focus == Focus::Sources {
                    self.focus = Focus::Browser;
                    self.selection_since = self.now;
                    None
                } else if let Some(cid) = self.visible.get(self.browser_selected).cloned() {
                    if matches!(self.browser, BrowserMode::Albums) {
                        self.album_return = Some(AlbumListPosition {
                            index: self
                                .original_ids()
                                .iter()
                                .position(|candidate| candidate == &cid)
                                .unwrap_or(self.browser_selected),
                            row: self
                                .browser_selected
                                .saturating_sub(self.browser_viewport.offset()),
                            cid: cid.clone(),
                        });
                        self.browser = BrowserMode::Tracks(PlaybackSource::Album(cid));
                        self.browser_selected = 0;
                        self.browser_viewport.reset();
                        self.visible.clear();
                        self.close_search();
                        None
                    } else {
                        let ids = self.original_ids();
                        let selected = ids.iter().position(|c| c == &cid);
                        let source = if let BrowserMode::Tracks(source) = &self.browser {
                            Some(source.clone())
                        } else {
                            None
                        };
                        let command = selected.zip(source).and_then(|(current_index, source)| {
                            self.playback.enter(
                                PlaybackContext {
                                    source,
                                    track_cids: ids,
                                    current_index,
                                },
                                &self.library,
                            )
                        });
                        self.close_search();
                        command
                    }
                } else {
                    self.close_search();
                    None
                }
            }
            Action::Cancel => {
                self.return_to_albums();
                None
            }
            Action::Search => {
                self.focus = Focus::Browser;
                self.mode = UiMode::Search;
                self.query.clear();
                self.filter();
                None
            }
            Action::TogglePause => self.playback.toggle(&self.library),
            Action::Next => self.playback.advance(false, &self.library),
            Action::Previous => self.playback.previous(&self.library),
            Action::SeekBackward => self.playback.seek(false),
            Action::SeekForward => self.playback.seek(true),
            Action::VolumeDown | Action::VolumeUp => {
                let step = if action == Action::VolumeUp {
                    0.05
                } else {
                    -0.05
                };
                self.playback.volume = (self.playback.volume + step).clamp(0.0, 1.0);
                Some(PlayerCommand::SetVolume(self.playback.volume))
            }
            Action::CyclePlaybackMode => {
                self.playback.cycle_mode();
                None
            }
            Action::ToggleFavorite => {
                if let Some(cid) = self.selected_track() {
                    match db.toggle_favorite(&cid) {
                        Ok(true) => {
                            self.favorites.insert(cid);
                        }
                        Ok(false) => {
                            self.favorites.remove(&cid);
                        }
                        Err(e) => self.show_error(e.to_string()),
                    }
                    self.rebuild_view();
                }
                None
            }
            Action::CreatePlaylist => {
                self.mode = UiMode::TextInput {
                    kind: TextInputKind::Create,
                    text: String::new(),
                };
                None
            }
            Action::RenamePlaylist => {
                if let Some(id) = self.selected_playlist()
                    && let Some(p) = self.playlists.iter().find(|p| p.id == id)
                {
                    self.mode = UiMode::TextInput {
                        kind: TextInputKind::Rename(id),
                        text: p.name.clone(),
                    };
                }
                None
            }
            Action::DeletePlaylist => {
                if let Some(id) = self.selected_playlist() {
                    self.mode = UiMode::Confirm {
                        kind: ConfirmKind::DeletePlaylist(id),
                        yes: false,
                    };
                }
                None
            }
            Action::AddToPlaylist => {
                if let Some(cid) = self.selected_track() {
                    if self.playlists.is_empty() {
                        self.notice = "Create a playlist first with c".into();
                    } else {
                        self.picker_since = self.now;
                        self.mode = UiMode::PlaylistPicker { cid, selected: 0 };
                    }
                }
                None
            }
            Action::RemoveFromPlaylist
            | Action::MovePlaylistTrackUp
            | Action::MovePlaylistTrackDown => {
                if let (Some(id), Some(cid)) = (self.selected_playlist(), self.selected_track()) {
                    let result = match action {
                        Action::RemoveFromPlaylist => db.remove_track(id, &cid),
                        Action::MovePlaylistTrackUp => db.move_track(id, &cid, -1),
                        _ => db.move_track(id, &cid, 1),
                    };
                    if let Err(e) = result {
                        self.show_error(e.to_string());
                    }
                    self.reload_playlists(db);
                }
                None
            }
            Action::RefreshLibrary => return self.refresh(),
            Action::Help => {
                self.mode = UiMode::Help { offset: 0 };
                None
            }
            _ => None,
        };
        self.maybe_confirm_empty();
        self.player_effect(command)
    }
    pub fn runtime_state(&self) -> RuntimeState {
        RuntimeState {
            volume: self.playback.volume,
            playback_mode: self.playback.mode,
            last_source: self.source_selected,
            browser: self.browser.clone(),
            browser_selected: self.browser_selected,
            current_cid: self
                .restored
                .as_ref()
                .and_then(|s| s.current_cid.clone())
                .or_else(|| self.playback.current_cid.clone()),
            playback_context: self
                .restored
                .as_ref()
                .and_then(|s| s.playback_context.clone())
                .or_else(|| self.playback.context.clone()),
        }
    }
}
fn pop_grapheme(text: &mut String) {
    if let Some((index, _)) = text.grapheme_indices(true).next_back() {
        text.truncate(index);
    }
}
