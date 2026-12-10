mod common;
use common::*;
use crossbeam_channel::{Receiver, unbounded};
use rand::{SeedableRng, rngs::StdRng};
use siren_player::{
    error::PlayerError,
    model::*,
    player::{
        engine::{AudioBackend, Engine},
        shuffle::ShuffleState,
        *,
    },
};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Default)]
struct FakeAudio {
    path: PathBuf,
    paused: bool,
    position: Duration,
    volume: f32,
    empty: bool,
    loads: usize,
    fail_load: bool,
    fail_seek: bool,
    device_error: Option<String>,
}
impl AudioBackend for FakeAudio {
    fn load(&mut self, path: &Path, volume: f32) -> Result<Option<Duration>, PlayerError> {
        self.loads += 1;
        self.path = path.into();
        self.volume = volume;
        self.position = Duration::ZERO;
        self.paused = false;
        self.empty = false;
        if self.fail_load {
            Err(PlayerError::Decode("damaged fixture".into()))
        } else {
            Ok(Some(Duration::from_secs(10)))
        }
    }
    fn pause(&mut self, paused: bool) {
        self.paused = paused;
    }
    fn is_paused(&self) -> bool {
        self.paused
    }
    fn seek(&mut self, p: Duration) -> Result<(), PlayerError> {
        if self.fail_seek {
            Err(PlayerError::Seek("fatal seek".into()))
        } else {
            self.position = p;
            Ok(())
        }
    }
    fn set_volume(&mut self, v: f32) {
        self.volume = v;
    }
    fn position(&self) -> Duration {
        self.position
    }
    fn empty(&self) -> bool {
        self.empty
    }
    fn stop(&mut self) {
        self.empty = true;
    }
    fn take_device_error(&mut self) -> Option<String> {
        self.device_error.take()
    }
}
struct Harness {
    state: PlaybackState,
    library: LibrarySnapshot,
    engine: Engine<FakeAudio>,
    rx: Receiver<PlayerEvent>,
    errors: Vec<String>,
}
impl Harness {
    fn new() -> Self {
        let (tx, rx) = unbounded();
        Self {
            state: PlaybackState::with_rng(StdRng::seed_from_u64(42)),
            library: library(),
            engine: Engine::new(FakeAudio::default(), tx),
            rx,
            errors: Vec::new(),
        }
    }
    fn apply(&mut self, c: Option<PlayerCommand>) {
        if let Some(c) = c {
            self.engine.command(c);
        }
        self.drain();
    }
    fn drain(&mut self) {
        while let Ok(e) = self.rx.try_recv() {
            let (c, error) = self.state.event(e, &self.library);
            if let Some(e) = error {
                self.errors.push(e);
            }
            if let Some(c) = c {
                self.engine.command(c);
            }
        }
    }
    fn enter(&mut self, i: usize) {
        let c = self.state.enter(context(i), &self.library);
        self.apply(c);
    }
    fn next(&mut self) {
        let c = self.state.advance(false, &self.library);
        self.apply(c);
    }
    fn previous(&mut self) {
        let c = self.state.previous(&self.library);
        self.apply(c);
    }
    fn toggle(&mut self) {
        let c = self.state.toggle(&self.library);
        self.apply(c);
    }
    fn end(&mut self) {
        self.engine.backend.empty = true;
        self.engine.tick();
        self.drain();
    }
    fn cid(&self) -> &str {
        self.state.current_cid.as_deref().unwrap()
    }
}

#[test]
fn sequential_end_stops_without_wrapping() {
    let mut h = Harness::new();
    h.enter(3);
    h.end();
    assert_eq!(h.cid(), "D");
    assert_eq!(h.state.status, PlaybackStatus::Stopped);
    assert_eq!(h.engine.backend.loads, 1);
}
#[test]
fn sequential_natural_advance() {
    let mut h = Harness::new();
    h.enter(0);
    h.end();
    assert_eq!(h.cid(), "B");
    assert_eq!(h.state.status, PlaybackStatus::Playing);
}
#[test]
fn repeat_one_natural_restarts_without_duplicate_history() {
    let mut h = Harness::new();
    h.enter(0);
    h.state.cycle_mode();
    h.end();
    h.end();
    assert_eq!(h.cid(), "A");
    assert_eq!(h.engine.backend.loads, 3);
    assert!(h.state.history.is_empty());
}
#[test]
fn repeat_one_manual_next_uses_context() {
    let mut h = Harness::new();
    h.enter(0);
    h.state.cycle_mode();
    h.next();
    assert_eq!(h.cid(), "B");
    h.enter(3);
    h.next();
    assert_eq!(h.state.status, PlaybackStatus::Stopped);
}
#[test]
fn previous_uses_successful_history_and_can_go_back_twice() {
    let mut h = Harness::new();
    h.enter(0);
    h.enter(1);
    h.enter(3);
    h.previous();
    assert_eq!(h.cid(), "B");
    h.previous();
    assert_eq!(h.cid(), "A");
    h.previous();
    assert_eq!(h.cid(), "A");
}
#[test]
fn previous_restores_historical_context() {
    let mut h = Harness::new();
    h.enter(0);
    h.enter(1);
    let mut custom = context(0);
    custom.source = PlaybackSource::Playlist(8);
    custom.track_cids = vec!["D".into(), "C".into()];
    let c = h.state.enter(custom, &h.library);
    h.apply(c);
    h.previous();
    assert_eq!(
        h.state.context.as_ref().unwrap().source,
        PlaybackSource::Library
    );
    h.next();
    assert_eq!(h.cid(), "C");
}
#[test]
fn enter_same_cid_restarts_but_does_not_push_history() {
    let mut h = Harness::new();
    h.enter(0);
    h.engine.backend.position = Duration::from_secs(7);
    h.enter(0);
    assert_eq!(h.engine.backend.loads, 2);
    assert!(h.state.history.is_empty());
    assert_eq!(h.engine.backend.position, Duration::ZERO);
}
#[test]
fn paused_next_starts_playing_at_zero() {
    let mut h = Harness::new();
    h.enter(0);
    h.toggle();
    assert_eq!(h.state.status, PlaybackStatus::Paused);
    h.next();
    assert_eq!(h.cid(), "B");
    assert_eq!(h.state.status, PlaybackStatus::Playing);
    assert_eq!(h.state.position, Duration::ZERO);
}
#[test]
fn paused_previous_and_enter_resume_new_track() {
    let mut h = Harness::new();
    h.enter(0);
    h.enter(1);
    h.toggle();
    h.previous();
    assert_eq!(h.state.status, PlaybackStatus::Playing);
    h.toggle();
    h.enter(2);
    assert_eq!(h.state.status, PlaybackStatus::Playing);
}
#[test]
fn pause_resume_do_not_reload() {
    let mut h = Harness::new();
    h.enter(0);
    h.toggle();
    h.toggle();
    assert_eq!(h.engine.backend.loads, 1);
    assert_eq!(h.state.status, PlaybackStatus::Playing);
}
#[test]
fn seek_is_backend_position_and_preserves_pause() {
    let mut h = Harness::new();
    h.enter(0);
    h.toggle();
    let c = h.state.seek(true);
    h.apply(c);
    assert_eq!(h.engine.backend.position, Duration::from_secs(5));
    assert_eq!(h.state.position, Duration::from_secs(5));
    assert_eq!(h.state.status, PlaybackStatus::Paused);
    let c = h.state.seek(false);
    h.apply(c);
    assert_eq!(h.state.position, Duration::ZERO);
}
#[test]
fn seek_clamps_both_ends() {
    let mut h = Harness::new();
    h.enter(0);
    h.state.position = Duration::from_secs(9);
    let c = h.state.seek(true);
    h.apply(c);
    assert_eq!(h.state.position, Duration::from_secs(10));
    h.state.position = Duration::from_secs(1);
    let c = h.state.seek(false);
    h.apply(c);
    assert_eq!(h.state.position, Duration::ZERO);
}
#[test]
fn ui_ticks_never_invent_audio_position() {
    let mut h = Harness::new();
    h.enter(0);
    for _ in 0..30 {
        h.engine.tick();
        h.drain();
    }
    assert_eq!(h.state.position, Duration::ZERO);
    h.engine.backend.position = Duration::from_secs(3);
    h.engine.tick();
    h.drain();
    assert_eq!(h.state.position, Duration::from_secs(3));
}
#[test]
fn invalid_auto_next_stops_and_does_not_skip() {
    let mut h = Harness::new();
    h.enter(0);
    h.engine.backend.fail_load = true;
    h.end();
    assert_eq!(h.cid(), "B");
    assert_eq!(h.state.status, PlaybackStatus::Stopped);
    assert_eq!(h.state.position, Duration::ZERO);
    assert_eq!(h.engine.backend.loads, 2);
    assert_eq!(h.errors.len(), 1);
    h.engine.tick();
    h.drain();
    assert_eq!(h.engine.backend.loads, 2);
    assert!(h.state.history.is_empty());
}
#[test]
fn failed_switch_is_not_a_history_entry() {
    let mut h = Harness::new();
    h.enter(0);
    h.engine.backend.fail_load = true;
    h.enter(1);
    h.engine.backend.fail_load = false;
    h.enter(3);
    h.previous();
    assert_eq!(h.cid(), "A");
}
#[test]
fn fatal_seek_and_device_loss_stop_without_reconnection() {
    let mut h = Harness::new();
    h.enter(0);
    h.engine.backend.fail_seek = true;
    let c = h.state.seek(true);
    h.apply(c);
    assert_eq!(h.state.status, PlaybackStatus::Stopped);
    h.engine.backend.fail_seek = false;
    h.toggle();
    h.engine.backend.device_error = Some("lost device".into());
    h.engine.tick();
    h.drain();
    assert_eq!(h.state.status, PlaybackStatus::Stopped);
    let loads = h.engine.backend.loads;
    h.engine.tick();
    h.drain();
    assert_eq!(h.engine.backend.loads, loads);
    h.toggle();
    assert_eq!(h.state.status, PlaybackStatus::Playing);
}
#[test]
fn stale_generation_cannot_change_current_status_or_position() {
    let mut h = Harness::new();
    h.state.generation = 9;
    h.enter(0);
    let old = h.state.generation;
    h.enter(1);
    assert_eq!(h.state.generation, 11);
    for e in [
        PlayerEvent::Ended { generation: old },
        PlayerEvent::Loaded {
            generation: old,
            duration: None,
        },
        PlayerEvent::Position {
            generation: old,
            position: Duration::from_secs(9),
            duration: None,
        },
        PlayerEvent::Status {
            generation: old,
            status: PlaybackStatus::Paused,
        },
        PlayerEvent::Error {
            generation: Some(old),
            message: "old".into(),
        },
    ] {
        let (c, error) = h.state.event(e, &h.library);
        assert!(c.is_none() && error.is_none());
    }
    assert_eq!(h.cid(), "B");
    assert_eq!(h.state.status, PlaybackStatus::Playing);
    assert_eq!(h.state.position, Duration::ZERO);
}
#[test]
fn rapid_loads_only_commit_latest_success() {
    let mut h = Harness::new();
    let a = h.state.enter(context(0), &h.library).unwrap();
    h.engine.command(a);
    let b = h.state.enter(context(1), &h.library).unwrap();
    h.engine.command(b);
    h.drain();
    assert_eq!(h.cid(), "B");
    assert!(h.state.history.is_empty());
}
#[test]
fn stale_engine_seek_and_pause_are_ignored() {
    let mut h = Harness::new();
    h.enter(0);
    let old = h.state.generation;
    h.enter(1);
    h.engine.command(PlayerCommand::SeekAbsolute {
        generation: old,
        position: Duration::from_secs(8),
    });
    h.engine.command(PlayerCommand::Pause { generation: old });
    assert!(!h.engine.backend.paused);
    assert_eq!(h.engine.backend.position, Duration::ZERO);
}
#[test]
fn end_is_emitted_only_once() {
    let (tx, rx) = unbounded();
    let mut engine = Engine::new(FakeAudio::default(), tx);
    engine.command(PlayerCommand::Load {
        cid: "A".into(),
        path: "A.wav".into(),
        generation: 1,
    });
    engine.backend.empty = true;
    engine.tick();
    engine.tick();
    assert_eq!(
        rx.try_iter()
            .filter(|e| matches!(e, PlayerEvent::Ended { .. }))
            .count(),
        1
    );
}
#[test]
fn restored_session_is_stopped_at_zero_without_history() {
    let mut h = Harness::new();
    let state = RuntimeState {
        current_cid: Some("B".into()),
        playback_context: Some(context(1)),
        volume: 0.3,
        ..Default::default()
    };
    h.state.restore(&state, &h.library);
    assert_eq!(h.state.status, PlaybackStatus::Stopped);
    assert_eq!(h.engine.backend.loads, 0);
    assert!(h.state.history.is_empty());
    assert_eq!(h.state.position, Duration::ZERO);
    h.toggle();
    assert_eq!(h.state.status, PlaybackStatus::Playing);
}
#[test]
fn restored_context_filters_missing_ids_in_order() {
    let mut h = Harness::new();
    let mut ctx = context(1);
    ctx.track_cids.insert(0, "missing".into());
    h.state.restore(
        &RuntimeState {
            current_cid: Some("B".into()),
            playback_context: Some(ctx),
            ..Default::default()
        },
        &h.library,
    );
    let ctx = h.state.context.as_ref().unwrap();
    assert_eq!(ctx.track_cids, vec!["A", "B", "C", "D"]);
    assert_eq!(ctx.current_index, 1);
}
#[test]
fn missing_restored_current_clears_context_and_space_is_noop() {
    let mut h = Harness::new();
    h.state.restore(
        &RuntimeState {
            current_cid: Some("gone".into()),
            playback_context: Some(context(0)),
            ..Default::default()
        },
        &h.library,
    );
    assert_eq!(h.state.status, PlaybackStatus::Idle);
    assert!(h.state.context.is_none());
    h.toggle();
    assert_eq!(h.engine.backend.loads, 0);
}
#[test]
fn mode_switch_does_not_reload_current_track() {
    let mut h = Harness::new();
    h.enter(0);
    for _ in 0..6 {
        h.state.cycle_mode();
    }
    assert_eq!(h.engine.backend.loads, 1);
}
#[test]
fn shuffle_rounds_are_permutations_without_adjacent_repeat() {
    let ids = context(0).track_cids;
    let mut rng = StdRng::seed_from_u64(12);
    let mut shuffle = ShuffleState::anchored(&ids, "A", &mut rng);
    let mut current = "A".to_string();
    let mut first = HashSet::from([current.clone()]);
    for _ in 1..ids.len() {
        current = shuffle.advance(&ids, &current, &mut rng).unwrap();
        assert!(first.insert(current.clone()));
    }
    for _ in 0..30 {
        let previous = current;
        let mut round = HashSet::new();
        current = shuffle.advance(&ids, &previous, &mut rng).unwrap();
        assert_ne!(current, previous);
        round.insert(current.clone());
        for _ in 1..ids.len() {
            current = shuffle.advance(&ids, &current, &mut rng).unwrap();
            assert!(round.insert(current.clone()));
        }
        assert_eq!(round.len(), ids.len());
    }
}
#[test]
fn shuffle_one_track_and_history_remain_defined() {
    let ids = vec!["A".into()];
    let mut rng = StdRng::seed_from_u64(1);
    let mut shuffle = ShuffleState::anchored(&ids, "A", &mut rng);
    for _ in 0..8 {
        assert_eq!(shuffle.advance(&ids, "A", &mut rng).as_deref(), Some("A"));
    }
    let mut h = Harness::new();
    h.enter(0);
    h.state.cycle_mode();
    h.state.cycle_mode();
    h.next();
    h.previous();
    assert_eq!(h.cid(), "A");
}
#[test]
fn volume_clamps_without_system_audio() {
    let mut h = Harness::new();
    h.apply(Some(PlayerCommand::SetVolume(2.0)));
    assert_eq!(h.engine.backend.volume, 1.0);
    h.apply(Some(PlayerCommand::SetVolume(-2.0)));
    assert_eq!(h.engine.backend.volume, 0.0);
}
