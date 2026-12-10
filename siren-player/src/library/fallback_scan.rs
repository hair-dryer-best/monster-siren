use super::{catalog::validate_component, metadata};
use crate::{error::CatalogError, model::*};
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

pub fn audio_extension(path: &Path) -> bool {
    path.extension().and_then(|s| s.to_str()).is_some_and(|s| {
        matches!(
            s.to_ascii_lowercase().as_str(),
            "mp3" | "flac" | "m4a" | "mp4" | "ogg" | "oga" | "opus" | "wav"
        )
    })
}
pub fn scan(
    root: &Path,
    cancel: &AtomicBool,
) -> Result<(LibrarySnapshot, Vec<String>), CatalogError> {
    let base = root.join("Monster Siren");
    let source = base.join("source");
    let read = fs::read_dir(&source).map_err(|e| CatalogError::Io {
        path: source.clone(),
        source: e,
    })?;
    let mut files: BTreeMap<Cid, Vec<PathBuf>> = BTreeMap::new();
    let mut warnings = Vec::new();
    for entry in read {
        if cancel.load(Ordering::Relaxed) {
            return Err(CatalogError::Cancelled);
        }
        let entry = entry.map_err(|e| CatalogError::Io {
            path: source.clone(),
            source: e,
        })?;
        let path = entry.path();
        if !path.is_file() || !audio_extension(&path) {
            continue;
        }
        let Some(cid) = path.file_stem().and_then(|s| s.to_str()) else {
            warnings.push(format!("Non-Unicode CID skipped: {}", path.display()));
            continue;
        };
        if let Err(e) = validate_component(cid) {
            warnings.push(e.to_string());
            continue;
        }
        files.entry(cid.into()).or_default().push(path);
    }
    let mut snapshot = LibrarySnapshot {
        mode: LibraryMode::Fallback,
        ..Default::default()
    };
    let mut order: HashMap<Cid, (u32, u32, String)> = HashMap::new();
    for (cid, paths) in files {
        if cancel.load(Ordering::Relaxed) {
            return Err(CatalogError::Cancelled);
        }
        if paths.len() != 1 {
            warnings.push(format!(
                "CID conflict {cid}: {} audio files; all skipped",
                paths.len()
            ));
            continue;
        }
        let path = &paths[0];
        let metadata = metadata::probe(path);
        let title = metadata.title.unwrap_or_else(|| cid.clone());
        let album_name = metadata.album.unwrap_or_else(|| "Unknown Album".into());
        // Fallback album identity stays local to this adapter and is stable by exact name.
        let album_cid = format!("fallback:{album_name}");
        snapshot
            .albums
            .entry(album_cid.clone())
            .or_insert_with(|| Album {
                cid: album_cid.clone(),
                name: album_name,
                songs: Vec::new(),
            })
            .songs
            .push(cid.clone());
        order.insert(cid.clone(), (metadata.disc, metadata.number, title.clone()));
        let stamp = metadata::stamp(path);
        snapshot.tracks.insert(
            cid.clone(),
            Track {
                cid: cid.clone(),
                path: path.clone(),
                title,
                artists: if metadata.artists.is_empty() {
                    vec!["Unknown Artist".into()]
                } else {
                    metadata.artists
                },
                album_cid: Some(album_cid),
                duration: metadata.duration,
                source_fmt: path.extension().and_then(|s| s.to_str()).map(String::from),
                lyric_fmt: Some("lrc".into()),
                lyric_path: Some(base.join("lyric").join(format!("{cid}.lrc"))),
                available: stamp.is_some(),
                stamp,
            },
        );
    }
    for album in snapshot.albums.values_mut() {
        album
            .songs
            .sort_by(|a, b| order[a].cmp(&order[b]).then(a.cmp(b)));
    }
    snapshot.sort_library();
    Ok((snapshot, warnings))
}
