pub mod engine;
pub mod shuffle;

use crate::model::*;
use rand::{SeedableRng, rngs::StdRng};
use shuffle::ShuffleState;
use std::{path::PathBuf, time::Duration};

#[derive(Clone, Debug)]
pub enum PlayerCommand {
    Load {
        cid: Cid,
        path: PathBuf,
        generation: u64,
    },
    TogglePause {
        generation: u64,
    },
    Pause {
        generation: u64,
    },
    Resume {
        generation: u64,
    },
    SeekAbsolute {
        generation: u64,
        position: Duration,
    },
    SetVolume(f32),
    Stop {
        generation: u64,
    },
    Shutdown,
}

#[derive(Clone, Debug)]
pub enum PlayerEvent {
    Loaded {
        generation: u64,
        duration: Option<Duration>,
    },
    Position {
        generation: u64,
        position: Duration,
        duration: Option<Duration>,
    },
    Status {
        generation: u64,
        status: PlaybackStatus,
    },
    Ended {
        generation: u64,
    },
    Error {
        generation: Option<u64>,
        message: String,
    },
}

impl PlayerEvent {
    pub fn generation(&self) -> Option<u64> {
        match self {
            Self::Loaded { generation, .. }
            | Self::Position { generation, .. }
            | Self::Status { generation, .. }
            | Self::Ended { generation } => Some(*generation),
            Self::Error { generation, .. } => *generation,
        }
    }
}

#[derive(Clone, Debug)]
pub struct HistoryEntry {
    pub cid: Cid,
    pub context: PlaybackContext,
}

/// Playback decisions are pure state transitions. Only the engine touches Rodio.
#[derive(Debug)]
pub struct PlaybackState {
    pub current_cid: Option<Cid>,
    pub generation: u64,
    pub status: PlaybackStatus,
    pub mode: PlaybackMode,
    pub position: Duration,
    pub duration: Option<Duration>,
    pub volume: f32,
    pub context: Option<PlaybackContext>,
    pub history: Vec<HistoryEntry>,
    shuffle: Option<ShuffleState>,
    rng: StdRng,
    // Commit history only once the next Loaded event confirms a successful switch.
    committed: Option<HistoryEntry>,
    pending_history: Option<HistoryEntry>,
}

impl Default for PlaybackState {
    fn default() -> Self {
        Self::with_rng(StdRng::from_os_rng())
    }
}

impl PlaybackState {
    pub fn with_rng(rng: StdRng) -> Self {
        Self {
            current_cid: None,
            generation: 0,
            status: PlaybackStatus::Idle,
            mode: PlaybackMode::Sequential,
            position: Duration::ZERO,
            duration: None,
            volume: 0.75,
            context: None,
            history: Vec::new(),
            shuffle: None,
            rng,
            committed: None,
            pending_history: None,
        }
    }
    pub fn restore(&mut self, state: &RuntimeState, library: &LibrarySnapshot) {
        self.volume = if state.volume.is_finite() {
            state.volume.clamp(0.0, 1.0)
        } else {
            0.75
        };
        self.mode = state.playback_mode;
        self.current_cid = state
            .current_cid
            .clone()
            .filter(|c| library.tracks.contains_key(c));
        self.context = state.playback_context.clone();
        if let (Some(cid), Some(context)) = (&self.current_cid, &mut self.context) {
            context
                .track_cids
                .retain(|c| library.tracks.contains_key(c));
            if let Some(index) = context.track_cids.iter().position(|c| c == cid) {
                context.current_index = index;
            } else {
                self.context = None;
            }
        } else {
            self.context = None;
        }
        self.position = Duration::ZERO;
        self.duration = self
            .current_cid
            .as_ref()
            .and_then(|c| library.tracks.get(c))
            .and_then(|t| t.duration);
        self.status = if self.current_cid.is_some() {
            PlaybackStatus::Stopped
        } else {
            PlaybackStatus::Idle
        };
        self.history.clear();
        self.committed = None;
        self.pending_history = None;
        self.reset_shuffle();
    }
    fn reset_shuffle(&mut self) {
        self.shuffle = match (&self.context, &self.current_cid, self.mode) {
            (Some(ctx), Some(cid), PlaybackMode::Shuffle) => {
                Some(ShuffleState::anchored(&ctx.track_cids, cid, &mut self.rng))
            }
            _ => None,
        };
    }
    pub fn cycle_mode(&mut self) {
        self.mode = self.mode.cycle();
        self.reset_shuffle();
    }

    pub fn enter(
        &mut self,
        context: PlaybackContext,
        library: &LibrarySnapshot,
    ) -> Option<PlayerCommand> {
        let cid = context.track_cids.get(context.current_index)?.clone();
        self.begin(cid, Some(context), library, true, true)
    }
    fn begin(
        &mut self,
        cid: Cid,
        context: Option<PlaybackContext>,
        library: &LibrarySnapshot,
        record: bool,
        reset: bool,
    ) -> Option<PlayerCommand> {
        self.pending_history = if record {
            self.committed.clone().filter(|old| old.cid != cid)
        } else {
            None
        };
        self.current_cid = Some(cid.clone());
        self.context = context;
        self.generation = self.generation.wrapping_add(1);
        self.status = PlaybackStatus::Loading;
        self.position = Duration::ZERO;
        self.duration = library.tracks.get(&cid).and_then(|t| t.duration);
        if reset {
            self.reset_shuffle();
        }
        // Snapshot entries can outlive a refresh. An empty path produces the ordinary
        // file-open error for a missing catalog entry, without skipping another song.
        let path = library
            .tracks
            .get(&cid)
            .map(|t| t.path.clone())
            .unwrap_or_default();
        Some(PlayerCommand::Load {
            cid,
            path,
            generation: self.generation,
        })
    }
    pub fn toggle(&mut self, library: &LibrarySnapshot) -> Option<PlayerCommand> {
        match self.status {
            PlaybackStatus::Stopped => self.begin(
                self.current_cid.clone()?,
                self.context.clone(),
                library,
                true,
                true,
            ),
            PlaybackStatus::Playing | PlaybackStatus::Paused => Some(PlayerCommand::TogglePause {
                generation: self.generation,
            }),
            _ => None,
        }
    }
    pub fn advance(&mut self, natural: bool, library: &LibrarySnapshot) -> Option<PlayerCommand> {
        let current = self.current_cid.clone()?;
        if natural && self.mode == PlaybackMode::RepeatOne {
            return self.begin(current, self.context.clone(), library, true, false);
        }
        let Some(mut ctx) = self.context.clone() else {
            return self.stop();
        };
        let next = if self.mode == PlaybackMode::Shuffle {
            if self.shuffle.is_none() {
                self.reset_shuffle();
            }
            self.shuffle
                .as_mut()
                .and_then(|s| s.advance(&ctx.track_cids, &current, &mut self.rng))
        } else {
            ctx.track_cids
                .get(ctx.current_index.saturating_add(1))
                .cloned()
        };
        if let Some(cid) = next {
            ctx.current_index = ctx.track_cids.iter().position(|c| c == &cid)?;
            self.begin(cid, Some(ctx), library, true, false)
        } else {
            self.stop()
        }
    }
    pub fn previous(&mut self, library: &LibrarySnapshot) -> Option<PlayerCommand> {
        let entry = self.history.pop()?;
        self.begin(entry.cid, Some(entry.context), library, false, true)
    }
    fn stop(&mut self) -> Option<PlayerCommand> {
        self.status = PlaybackStatus::Stopped;
        self.pending_history = None;
        // Invalidate any queued Position/Ended events, including a load in flight.
        self.generation = self.generation.wrapping_add(1);
        Some(PlayerCommand::Stop {
            generation: self.generation,
        })
    }
    pub fn seek(&self, forward: bool) -> Option<PlayerCommand> {
        if !matches!(
            self.status,
            PlaybackStatus::Playing | PlaybackStatus::Paused
        ) {
            return None;
        }
        let delta = Duration::from_secs(5);
        let mut position = if forward {
            self.position.saturating_add(delta)
        } else {
            self.position.saturating_sub(delta)
        };
        if let Some(duration) = self.duration {
            position = position.min(duration);
        }
        Some(PlayerCommand::SeekAbsolute {
            generation: self.generation,
            position,
        })
    }
    pub fn event(
        &mut self,
        event: PlayerEvent,
        library: &LibrarySnapshot,
    ) -> (Option<PlayerCommand>, Option<String>) {
        if event.generation().is_some_and(|g| g != self.generation) {
            return (None, None);
        }
        match event {
            PlayerEvent::Loaded { duration, .. } => {
                if let Some(entry) = self.pending_history.take() {
                    self.history.push(entry);
                }
                self.committed = self
                    .current_cid
                    .clone()
                    .zip(self.context.clone())
                    .map(|(cid, context)| HistoryEntry { cid, context });
                self.status = PlaybackStatus::Playing;
                self.position = Duration::ZERO;
                self.duration = duration.or(self.duration);
            }
            PlayerEvent::Position {
                position, duration, ..
            } => {
                self.position = position;
                self.duration = duration.or(self.duration);
            }
            PlayerEvent::Status { status, .. } => self.status = status,
            PlayerEvent::Ended { .. } => {
                if self.status == PlaybackStatus::Playing {
                    return (self.advance(true, library), None);
                }
            }
            PlayerEvent::Error { message, .. } => {
                self.status = PlaybackStatus::Stopped;
                self.position = Duration::ZERO;
                self.pending_history = None;
                return (None, Some(message));
            }
        }
        (None, None)
    }
}
