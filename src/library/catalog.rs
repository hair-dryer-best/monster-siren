use super::metadata;
use crate::{error::CatalogError, model::*};
use serde::{
    Deserialize, Deserializer,
    de::{MapAccess, Visitor},
};
use std::{
    collections::{HashMap, HashSet},
    fmt, fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

#[derive(Deserialize)]
#[allow(dead_code)] // External DTO fields are intentionally retained only at this boundary.
struct SongInfo {
    name: String,
    artists: Vec<String>,
    album_cid: String,
    mv_fmt: String,
    lyric_fmt: String,
    source_fmt: String,
    mv_cover_fmt: String,
}
#[derive(Deserialize)]
#[allow(dead_code)]
struct AlbumInfo {
    name: String,
    songs: Vec<Cid>,
    intro: String,
    belong: String,
    cover_fmt: String,
    cover_de_fmt: String,
}
#[derive(Deserialize)]
#[allow(dead_code)]
struct SongStatus {
    mv: bool,
    lyric: bool,
    source: bool,
    mv_cover: bool,
    source_md5: String,
    mission_accomplished: bool,
}
#[derive(Deserialize)]
#[allow(dead_code)]
struct AlbumStatus {
    cover: bool,
    cover_de: bool,
    mission_accomplished: bool,
}
#[derive(Deserialize)]
struct DataJson(
    #[serde(deserialize_with = "unique_map")] HashMap<Cid, SongInfo>,
    #[serde(deserialize_with = "unique_map")] HashMap<Cid, AlbumInfo>,
    #[serde(deserialize_with = "unique_map")] HashMap<Cid, SongStatus>,
    #[serde(deserialize_with = "unique_map")] HashMap<Cid, AlbumStatus>,
);

fn unique_map<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<HashMap<Cid, T>, D::Error> {
    struct Unique<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Unique<T> {
        type Value = HashMap<Cid, T>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "an object with unique CID keys")
        }
        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
            let mut result = HashMap::new();
            while let Some((cid, value)) = map.next_entry::<Cid, T>()? {
                if result.insert(cid.clone(), value).is_some() {
                    return Err(serde::de::Error::custom(format!("Duplicate CID {cid}")));
                }
            }
            Ok(result)
        }
    }
    deserializer.deserialize_map(Unique(std::marker::PhantomData))
}

/// Restrict only path components, never parse a CID as a business identifier.
pub fn validate_component(value: &str) -> Result<(), CatalogError> {
    if value.is_empty()
        || value == "."
        || value == ".."
        || value.ends_with([' ', '.'])
        || value
            .chars()
            .any(|c| c.is_control() || "/\\:<>\"|?*".contains(c))
    {
        return Err(CatalogError::Invalid(format!(
            "Unsafe filename component: {value:?}"
        )));
    }
    Ok(())
}
pub fn resource(base: &Path, cid: &str, format: &str) -> Result<PathBuf, CatalogError> {
    validate_component(cid)?;
    validate_component(format)?;
    Ok(base.join(format!("{cid}.{format}")))
}

pub struct MonsterSirenCatalogReader;
impl MonsterSirenCatalogReader {
    pub fn read(
        root: &Path,
        previous: &LibrarySnapshot,
        cancel: &AtomicBool,
    ) -> Result<Option<LibrarySnapshot>, CatalogError> {
        let base = root.join("Monster Siren");
        if !base.is_dir() {
            return Err(CatalogError::Offline(root.into()));
        }
        let path = base.join("data.json");
        let raw = match fs::read(&path) {
            Ok(raw) => raw,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(CatalogError::Io { path, source }),
        };
        if raw.is_empty() {
            return Ok(None);
        }
        let DataJson(songs, albums, statuses, _album_statuses) = serde_json::from_slice(&raw)?;
        if songs.is_empty() {
            return Ok(None);
        }
        let invalid = |s: String| CatalogError::Invalid(s);
        let mut membership = HashMap::new();
        for (album_cid, album) in &albums {
            validate_component(album_cid)?;
            let mut seen = HashSet::new();
            for cid in &album.songs {
                let song = songs.get(cid).ok_or_else(|| {
                    invalid(format!("Album {album_cid} references missing song {cid}"))
                })?;
                if !seen.insert(cid) {
                    return Err(invalid(format!("Album {album_cid} repeats song {cid}")));
                }
                if song.album_cid != *album_cid {
                    return Err(invalid(format!(
                        "Song {cid} and album {album_cid} disagree on membership"
                    )));
                }
                if membership.insert(cid, album_cid).is_some() {
                    return Err(invalid(format!("Song {cid} appears in multiple albums")));
                }
            }
        }
        for (cid, song) in &songs {
            validate_component(cid)?;
            if !song.album_cid.is_empty()
                && (!albums.contains_key(&song.album_cid)
                    || membership.get(cid) != Some(&&song.album_cid))
            {
                return Err(invalid(format!(
                    "Song {cid} has an inconsistent album relation: {}",
                    song.album_cid
                )));
            }
        }
        let mut snapshot = LibrarySnapshot::default();
        for (cid, song) in songs {
            if cancel.load(Ordering::Relaxed) {
                return Err(CatalogError::Cancelled);
            }
            let path = if song.source_fmt.is_empty() {
                base.join("source").join(&cid)
            } else {
                resource(&base.join("source"), &cid, &song.source_fmt)?
            };
            let stamp = metadata::stamp(&path);
            let lyric_path = if song.lyric_fmt.is_empty() {
                None
            } else {
                let lyric = resource(&base.join("lyric"), &cid, &song.lyric_fmt)?;
                if !lyric.is_file() && statuses.get(&cid).is_some_and(|s| s.lyric) {
                    tracing::warn!(%cid,"Catalog says lyrics exist, but file is missing");
                }
                Some(lyric)
            };
            let duration = metadata::duration(&path, &stamp, previous.tracks.get(&cid));
            let track = Track {
                cid: cid.clone(),
                path,
                title: song.name,
                artists: song.artists,
                album_cid: (!song.album_cid.is_empty()).then_some(song.album_cid),
                duration,
                source_fmt: (!song.source_fmt.is_empty()).then_some(song.source_fmt),
                lyric_fmt: (!song.lyric_fmt.is_empty()).then_some(song.lyric_fmt),
                lyric_path,
                available: stamp.is_some(),
                stamp,
            };
            snapshot.tracks.insert(cid, track);
        }
        snapshot.albums = albums
            .into_iter()
            .map(|(cid, a)| {
                (
                    cid.clone(),
                    Album {
                        cid,
                        name: a.name,
                        songs: a.songs,
                    },
                )
            })
            .collect();
        snapshot.sort_library();
        Ok(Some(snapshot))
    }
}
