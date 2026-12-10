use crate::model::{FileStamp, Track};
use lofty::{
    file::{AudioFile, TaggedFileExt},
    prelude::Accessor,
    probe::Probe,
};
use std::{
    fs,
    path::Path,
    time::{Duration, UNIX_EPOCH},
};

#[derive(Default)]
pub struct Metadata {
    pub title: Option<String>,
    pub artists: Vec<String>,
    pub album: Option<String>,
    pub disc: u32,
    pub number: u32,
    pub duration: Option<Duration>,
}

pub fn stamp(path: &Path) -> Option<FileStamp> {
    let metadata = fs::metadata(path).ok().filter(|m| m.is_file())?;
    Some(FileStamp {
        size: metadata.len(),
        modified_ns: metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_nanos()),
    })
}
pub fn probe(path: &Path) -> Metadata {
    let read = Probe::open(path)
        .and_then(|p| Ok(p.guess_file_type()?))
        .and_then(|p| p.read());
    match read {
        Ok(file) => {
            let mut result = Metadata {
                duration: Some(file.properties().duration()),
                ..Default::default()
            };
            if let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) {
                result.title = tag
                    .title()
                    .map(|x| x.into_owned())
                    .filter(|s| !s.is_empty());
                if let Some(artist) = tag.artist().filter(|s| !s.is_empty()) {
                    result.artists.push(artist.into_owned());
                }
                result.album = tag
                    .album()
                    .map(|x| x.into_owned())
                    .filter(|s| !s.is_empty());
                result.disc = tag.disk().unwrap_or(0);
                result.number = tag.track().unwrap_or(0);
            }
            result
        }
        Err(error) => {
            tracing::warn!(path=%path.display(),%error,"Metadata probe failed; decoder remains authoritative");
            Metadata::default()
        }
    }
}
pub fn duration(
    path: &Path,
    stamp: &Option<FileStamp>,
    previous: Option<&Track>,
) -> Option<Duration> {
    stamp.as_ref()?;
    if let Some(old) = previous.filter(|t| t.path == path && &t.stamp == stamp) {
        return old.duration;
    }
    probe(path).duration
}
