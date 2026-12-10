use super::{PlayerCommand, PlayerEvent};
use crate::{config::TICK, error::PlayerError, model::PlaybackStatus};
use crossbeam_channel::{Receiver, Sender, unbounded};
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};
use std::{
    fs::File,
    path::Path,
    thread::{self, JoinHandle},
    time::Duration,
};

/// The only replaceable boundary: hardware in production, deterministic state in tests.
pub trait AudioBackend {
    fn load(&mut self, path: &Path, volume: f32) -> Result<Option<Duration>, PlayerError>;
    fn pause(&mut self, paused: bool);
    fn is_paused(&self) -> bool;
    fn seek(&mut self, position: Duration) -> Result<(), PlayerError>;
    fn set_volume(&mut self, volume: f32);
    fn position(&self) -> Duration;
    fn empty(&self) -> bool;
    fn stop(&mut self);
    fn take_device_error(&mut self) -> Option<String>;
}

#[derive(Default)]
pub struct RodioBackend {
    // Player is dropped before the output device. The device lives across loads.
    player: Option<Player>,
    output: Option<MixerDeviceSink>,
    device_errors: Option<Receiver<String>>,
}

impl AudioBackend for RodioBackend {
    fn load(&mut self, path: &Path, volume: f32) -> Result<Option<Duration>, PlayerError> {
        self.stop();
        let file = File::open(path)?;
        let decoder = Decoder::try_from(file).map_err(|e| PlayerError::Decode(e.to_string()))?;
        let duration = decoder.total_duration();
        if self.output.is_none() {
            let (tx, rx) = unbounded();
            let mut output = DeviceSinkBuilder::from_default_device()
                .map_err(|e| PlayerError::Device(e.to_string()))?
                .with_error_callback(move |e| {
                    let _ = tx.send(e.to_string());
                })
                .open_stream()
                .map_err(|e| PlayerError::Device(e.to_string()))?;
            output.log_on_drop(false);
            self.output = Some(output);
            self.device_errors = Some(rx);
        }
        let output = self
            .output
            .as_ref()
            .ok_or_else(|| PlayerError::Device("No default output".into()))?;
        let player = Player::connect_new(output.mixer());
        player.set_volume(volume);
        player.append(decoder);
        player.play();
        self.player = Some(player);
        Ok(duration)
    }
    fn pause(&mut self, paused: bool) {
        if let Some(p) = &self.player {
            if paused {
                p.pause();
            } else {
                p.play();
            }
        }
    }
    fn is_paused(&self) -> bool {
        self.player.as_ref().is_some_and(Player::is_paused)
    }
    fn seek(&mut self, position: Duration) -> Result<(), PlayerError> {
        if let Some(p) = &self.player {
            p.try_seek(position)
                .map_err(|e| PlayerError::Seek(e.to_string()))?;
        }
        Ok(())
    }
    fn set_volume(&mut self, volume: f32) {
        if let Some(p) = &self.player {
            p.set_volume(volume);
        }
    }
    fn position(&self) -> Duration {
        self.player
            .as_ref()
            .map(Player::get_pos)
            .unwrap_or_default()
    }
    fn empty(&self) -> bool {
        self.player.as_ref().is_none_or(Player::empty)
    }
    fn stop(&mut self) {
        if let Some(p) = self.player.take() {
            p.stop();
        }
    }
    fn take_device_error(&mut self) -> Option<String> {
        let message = self
            .device_errors
            .as_ref()
            .and_then(|rx| rx.try_recv().ok())?;
        self.stop();
        self.output = None;
        self.device_errors = None;
        Some(message)
    }
}

pub struct Engine<B: AudioBackend> {
    pub backend: B,
    generation: u64,
    volume: f32,
    duration: Option<Duration>,
    active: bool,
    events: Sender<PlayerEvent>,
}

impl<B: AudioBackend> Engine<B> {
    pub fn new(backend: B, events: Sender<PlayerEvent>) -> Self {
        Self {
            backend,
            events,
            generation: 0,
            volume: 0.75,
            duration: None,
            active: false,
        }
    }
    fn send(&self, event: PlayerEvent) {
        let _ = self.events.send(event);
    }
    fn fail(&mut self, error: impl ToString) {
        self.backend.stop();
        self.active = false;
        let message = error.to_string();
        tracing::error!(generation=self.generation,%message,"Playback failed");
        self.send(PlayerEvent::Error {
            generation: Some(self.generation),
            message,
        });
    }
    /// Returns false only for shutdown. Generation is also checked at the engine boundary.
    pub fn command(&mut self, command: PlayerCommand) -> bool {
        match command {
            PlayerCommand::Load {
                path, generation, ..
            } => {
                self.generation = generation;
                self.active = false;
                // Surface a lost old device before opening the user's explicit next attempt.
                let _ = self.backend.take_device_error();
                match self.backend.load(&path, self.volume) {
                    Ok(duration) => {
                        self.duration = duration;
                        self.active = true;
                        self.send(PlayerEvent::Loaded {
                            generation,
                            duration,
                        });
                    }
                    Err(e) => self.fail(format!("{}: {e}", path.display())),
                }
            }
            PlayerCommand::TogglePause { generation }
                if generation == self.generation && self.active =>
            {
                self.backend.pause(!self.backend.is_paused());
                self.send_status();
            }
            PlayerCommand::Pause { generation } if generation == self.generation && self.active => {
                self.backend.pause(true);
                self.send_status();
            }
            PlayerCommand::Resume { generation }
                if generation == self.generation && self.active =>
            {
                self.backend.pause(false);
                self.send_status();
            }
            PlayerCommand::SeekAbsolute {
                generation,
                position,
            } if generation == self.generation && self.active => {
                let target = self.duration.map_or(position, |d| position.min(d));
                if let Err(e) = self.backend.seek(target) {
                    self.fail(e);
                } else {
                    self.send_position();
                }
            }
            PlayerCommand::SetVolume(volume) => {
                self.volume = if volume.is_finite() {
                    volume.clamp(0.0, 1.0)
                } else {
                    0.75
                };
                self.backend.set_volume(self.volume);
            }
            PlayerCommand::Stop { generation } => {
                self.generation = generation;
                self.backend.stop();
                self.active = false;
            }
            PlayerCommand::Shutdown => {
                self.backend.stop();
                return false;
            }
            _ => {}
        }
        true
    }
    fn send_status(&self) {
        self.send(PlayerEvent::Status {
            generation: self.generation,
            status: if self.backend.is_paused() {
                PlaybackStatus::Paused
            } else {
                PlaybackStatus::Playing
            },
        });
    }
    fn send_position(&self) {
        self.send(PlayerEvent::Position {
            generation: self.generation,
            position: self.backend.position(),
            duration: self.duration,
        });
    }
    pub fn tick(&mut self) {
        if let Some(error) = self.backend.take_device_error() {
            self.fail(PlayerError::Device(error));
            return;
        }
        if self.active {
            self.send_position();
            if !self.backend.is_paused() && self.backend.empty() {
                self.active = false;
                self.send(PlayerEvent::Ended {
                    generation: self.generation,
                });
            }
        }
    }
}

pub struct PlayerHandle {
    pub commands: Sender<PlayerCommand>,
    pub events: Receiver<PlayerEvent>,
    thread: Option<JoinHandle<()>>,
}
impl PlayerHandle {
    pub fn spawn() -> std::io::Result<Self> {
        let (commands, rx) = unbounded();
        let (tx, events) = unbounded();
        let thread=thread::Builder::new().name("siren-audio".into()).spawn(move || {
            let mut engine=Engine::new(RodioBackend::default(),tx);
            let ticks=crossbeam_channel::tick(TICK);
            loop {
                crossbeam_channel::select! {
                    recv(rx)->message=>match message { Ok(c)=>if !engine.command(c) {break;},Err(_)=>break },
                    recv(ticks)->_=>engine.tick(),
                }
            }
        })?;
        Ok(Self {
            commands,
            events,
            thread: Some(thread),
        })
    }
    pub fn shutdown(&mut self) {
        let _ = self.commands.send(PlayerCommand::Shutdown);
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            tracing::error!("Audio worker panicked");
        }
    }
}
impl Drop for PlayerHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}
