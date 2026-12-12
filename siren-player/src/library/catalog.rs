use super::metadata;
use crate::{error::CatalogError, model::*};

use siren_common::data_structure::local::*;
use siren_common::path_container::PathContainer;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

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
        // 现在只有两处需要转换，先使用 map_err()，没必要为了这两处调用专门增加全局错误转换规则
        let path =
            PathContainer::from_root(root).map_err(|e| CatalogError::Invalid(format!("{e:#}")))?;
        let data =
            DataJson::try_from(&path).map_err(|e| CatalogError::Invalid(format!("{e:#}")))?;
        let songs = data.song_info();
        let albums = data.album_info();
        if songs.is_empty() {
            return Ok(None);
        }
        let mut snapshot = LibrarySnapshot::default();
        // 把已下载的歌曲转换为Track
        for (cid, song) in songs {
            if cancel.load(Ordering::Relaxed) {
                return Err(CatalogError::Cancelled);
            }
            let source_path = path.source().join(format!("{cid}.{}", song.source_fmt));
            let stamp = metadata::stamp(&source_path);
            let lyric_path = if song.lyric_fmt.is_empty() {
                None
            } else {
                Some(path.lyric().join(format!("{cid}.{}", song.lyric_fmt)))
            };
            let duration = metadata::duration(&source_path, &stamp, previous.tracks.get(cid));
            let track = Track {
                cid: cid.clone(),
                path: source_path,
                title: song.name.clone(),
                artists: song.artists.clone(),
                album_cid: (!song.album_cid.is_empty()).then(|| song.album_cid.clone()),
                duration,
                source_fmt: (!song.source_fmt.is_empty()).then(|| song.source_fmt.clone()),
                lyric_fmt: (!song.lyric_fmt.is_empty()).then(|| song.lyric_fmt.clone()),
                lyric_path,
                available: stamp.is_some(),
                stamp,
            };
            snapshot.tracks.insert(cid.clone(), track);
        }
        snapshot.albums = albums
            .iter()
            .map(|(cid, a)| {
                (
                    cid.clone(),
                    Album {
                        cid: cid.clone(),
                        name: a.name.clone(),
                        songs: a
                            .songs
                            .iter()
                            .filter(|cid| songs.contains_key(*cid))
                            .cloned()
                            .collect(),
                    },
                )
            })
            .collect();
        snapshot.sort_library();
        Ok(Some(snapshot))
    }
}
