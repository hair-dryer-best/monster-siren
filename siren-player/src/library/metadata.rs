use crate::model::{FileStamp, Track};
use lofty::{config::ParseOptions, file::AudioFile, probe::Probe};
use std::{
    fs,
    path::Path,
    time::{Duration, UNIX_EPOCH},
};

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
pub fn duration(
    path: &Path,
    stamp: &Option<FileStamp>,
    previous: Option<&Track>,
) -> Option<Duration> {
    stamp.as_ref()?;
    if let Some(old) = previous.filter(|t| t.path == path && &t.stamp == stamp) {
        return old.duration;
    }
    let options = ParseOptions::new().read_tags(false);
    Probe::open(path)
        .and_then(|p| Ok(p.guess_file_type()?))
        .and_then(|p| p.options(options).read())
        .map(|file| file.properties().duration())
        .ok()
}
