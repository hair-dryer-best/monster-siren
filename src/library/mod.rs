pub mod catalog;
pub mod fallback_scan;
pub mod metadata;

use crate::{db::Repository, error::CatalogError, lyrics::Lyrics, model::*};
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
        fallback: bool,
    },
    Lyrics {
        path: Option<PathBuf>,
        generation: u64,
    },
    Shutdown,
}
pub enum LibraryEvent {
    Snapshot {
        snapshot: LibrarySnapshot,
        warnings: Vec<String>,
    },
    Empty,
    Error(String),
    Lyrics {
        lyrics: Lyrics,
        generation: u64,
    },
}
pub struct LibraryHandle {
    pub commands: Sender<LibraryCommand>,
    pub events: Receiver<LibraryEvent>,
    cancel: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl LibraryHandle {
    pub fn spawn(database: PathBuf) -> std::io::Result<Self> {
        let (commands, rx) = unbounded();
        let (tx, events) = unbounded();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let thread = thread::Builder::new()
            .name("siren-library".into())
            .spawn(move || {
                let mut repository = match Repository::open(&database) {
                    Ok(r) => r,
                    Err(e) => {
                        let _ = tx.send(LibraryEvent::Error(e.to_string()));
                        return;
                    }
                };
                let mut previous = LibrarySnapshot::default();
                let mut previous_root = None;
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
                        LibraryCommand::Refresh { root, fallback } => {
                            if previous_root.as_ref() != Some(&root) {
                                previous = match repository.load_cache(&root) {
                                    Ok(cache) => cache.unwrap_or_default(),
                                    Err(e) => {
                                        let _ = tx.send(LibraryEvent::Error(e.to_string()));
                                        LibrarySnapshot::default()
                                    }
                                };
                                previous_root = Some(root.clone());
                            }
                            let result = if fallback && root.join("Monster Siren").is_dir() {
                                fallback_scan::scan(&root, &flag).map(|(s, w)| (Some(s), w))
                            } else {
                                catalog::MonsterSirenCatalogReader::read(&root, &previous, &flag)
                                    .map(|s| (s, Vec::new()))
                            };
                            match result {
                                Ok((Some(snapshot), mut warnings)) => {
                                    if flag.load(Ordering::Relaxed) {
                                        break;
                                    }
                                    if let Err(e) = repository.save_cache(&root, &snapshot) {
                                        warnings
                                            .push(format!("Cache persistence unavailable: {e}"));
                                    }
                                    for warning in &warnings {
                                        tracing::warn!(%warning);
                                    }
                                    previous = snapshot.clone();
                                    let _ = tx.send(LibraryEvent::Snapshot { snapshot, warnings });
                                }
                                Ok((None, _)) => {
                                    let _ = tx.send(LibraryEvent::Empty);
                                }
                                Err(CatalogError::Offline(_)) => {
                                    let snapshot = previous.clone().offline();
                                    let _ = tx.send(LibraryEvent::Snapshot {
                                        snapshot,
                                        warnings: vec![format!(
                                            "Library offline — showing cached metadata: {}",
                                            root.display()
                                        )],
                                    });
                                }
                                Err(CatalogError::Cancelled) => break,
                                Err(e) => {
                                    tracing::error!(error=%e,"Library refresh failed");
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
