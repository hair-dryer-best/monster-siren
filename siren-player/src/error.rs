use std::{io, path::PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("Library offline: {0}")]
    Offline(PathBuf),
    #[error("Cannot read {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("Catalog JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Catalog inconsistency: {0}")]
    Invalid(String),
    #[error("Library operation cancelled")]
    Cancelled,
}

#[derive(Debug, Error)]
pub enum PlayerError {
    #[error("Cannot open audio: {0}")]
    Io(#[from] io::Error),
    #[error("Cannot decode audio: {0}")]
    Decode(String),
    #[error("Audio output: {0}")]
    Device(String),
    #[error("Seek failed: {0}")]
    Seek(String),
}

#[derive(Debug, Error)]
pub enum DbError {
    #[error("Database: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("Stored state is invalid: {0}")]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Validation(String),
}

#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("Configuration I/O: {0}")]
    Io(#[from] io::Error),
    #[error("Configuration TOML: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("Cannot determine the application configuration directory")]
    NoProjectDirs,
}
