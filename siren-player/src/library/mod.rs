pub mod catalog;

use crate::{error::CatalogError, lyrics::Lyrics, model::*};
use crossbeam_channel::{Receiver, Sender, unbounded};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
};

pub enum LibraryCommand {
    Refresh {
        root: PathBuf,
    },
    Lyrics {
        path: Option<PathBuf>,
        generation: u64,
    },
    Shutdown,
}
pub enum LibraryEvent {
    Snapshot(LibrarySnapshot),
    Empty,
    Error(String),
    Lyrics { lyrics: Lyrics, generation: u64 },
}
pub struct LibraryHandle {
    pub commands: Sender<LibraryCommand>,
    pub events: Receiver<LibraryEvent>,
    cancel: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl LibraryHandle {
    pub fn spawn() -> std::io::Result<Self> {
        let (commands, rx) = unbounded();
        let (tx, events) = unbounded();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let thread = thread::Builder::new()
            .name("siren-library".into())
            .spawn(move || {
                while let Ok(command) = rx.recv() {
                    if flag.load(Ordering::Relaxed) {
                        break;
                    }
                    match command {
                        LibraryCommand::Shutdown => break,
                        LibraryCommand::Lyrics { path, generation } => {
                            let lyrics = path
                                .and_then(|p| match Lyrics::read(&p) {
                                    Ok(l) => Some(l),
                                    Err(e) => {
                                        tracing::warn!(path=%p.display(),%e,"No lyrics");
                                        None
                                    }
                                })
                                .unwrap_or_default();
                            let _ = tx.send(LibraryEvent::Lyrics { lyrics, generation });
                        }
                        LibraryCommand::Refresh { root } => {
                            match catalog::MonsterSirenCatalogReader::read(&root, &flag) {
                                Ok(Some(snapshot)) => {
                                    let _ = tx.send(LibraryEvent::Snapshot(snapshot));
                                }
                                Ok(None) => {
                                    let _ = tx.send(LibraryEvent::Empty);
                                }
                                Err(CatalogError::Cancelled) => break,
                                Err(e) => {
                                    let _ = tx.send(LibraryEvent::Error(e.to_string()));
                                }
                            }
                        }
                    }
                }
            })?;
        Ok(Self {
            commands,
            events,
            cancel,
            thread: Some(thread),
        })
    }
    pub fn shutdown(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        let _ = self.commands.send(LibraryCommand::Shutdown);
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            tracing::error!("Library worker panicked");
        }
    }
}
impl Drop for LibraryHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}
