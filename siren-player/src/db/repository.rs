use super::migrations;
use crate::{error::DbError, model::*};
use rusqlite::{Connection, OptionalExtension, params};
use std::{collections::HashSet, path::Path};

pub struct Repository {
    conn: Connection,
}

impl Repository {
    pub fn open(path: &Path) -> Result<Self, DbError> {
        let mut conn = Connection::open(path)?;
        migrations::migrate(&mut conn)?;
        Ok(Self { conn })
    }
    pub fn memory() -> Result<Self, DbError> {
        let mut conn = Connection::open_in_memory()?;
        migrations::migrate(&mut conn)?;
        Ok(Self { conn })
    }
    pub fn favorites(&self) -> Result<HashSet<Cid>, DbError> {
        Ok(self
            .conn
            .prepare("SELECT cid FROM favorites")?
            .query_map([], |r| r.get(0))?
            .collect::<Result<_, _>>()?)
    }
    pub fn toggle_favorite(&mut self, cid: &str) -> Result<bool, DbError> {
        let tx = self.conn.transaction()?;
        let removed = tx.execute("DELETE FROM favorites WHERE cid=?1", [cid])?;
        if removed == 0 {
            tx.execute("INSERT INTO favorites(cid) VALUES(?1)", [cid])?;
        }
        tx.commit()?;
        Ok(removed == 0)
    }
    pub fn playlists(&self) -> Result<Vec<Playlist>, DbError> {
        let mut rows = self
            .conn
            .prepare("SELECT id, name FROM playlists ORDER BY id")?
            .query_map([], |r| {
                Ok(Playlist {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    tracks: Vec::new(),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut entries = self.conn.prepare(
            "SELECT cid FROM playlist_tracks WHERE playlist_id=?1 ORDER BY position, cid",
        )?;
        for list in &mut rows {
            list.tracks = entries
                .query_map([list.id], |r| r.get(0))?
                .collect::<Result<_, _>>()?;
        }
        Ok(rows)
    }
    fn validate_name(&self, name: &str, except: Option<i64>) -> Result<String, DbError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(DbError::Validation("Playlist name cannot be empty".into()));
        }
        let exists: bool = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM playlists WHERE name=?1 AND (?2 IS NULL OR id != ?2))",
            params![name, except],
            |r| r.get(0),
        )?;
        if exists {
            return Err(DbError::Validation(
                "A playlist with that name already exists".into(),
            ));
        }
        Ok(name.into())
    }
    pub fn create_playlist(&self, name: &str) -> Result<i64, DbError> {
        let name = self.validate_name(name, None)?;
        self.conn.execute(
            "INSERT INTO playlists(name, created_at) VALUES(?1, unixepoch())",
            [name],
        )?;
        Ok(self.conn.last_insert_rowid())
    }
    pub fn rename_playlist(&self, id: i64, name: &str) -> Result<(), DbError> {
        let name = self.validate_name(name, Some(id))?;
        self.conn.execute(
            "UPDATE playlists SET name=?1 WHERE id=?2",
            params![name, id],
        )?;
        Ok(())
    }
    pub fn delete_playlist(&self, id: i64) -> Result<(), DbError> {
        self.conn
            .execute("DELETE FROM playlists WHERE id=?1", [id])?;
        Ok(())
    }
    pub fn add_track(&self, id: i64, cid: &str) -> Result<bool, DbError> {
        Ok(self.conn.execute("INSERT INTO playlist_tracks(playlist_id,cid,position) SELECT ?1,?2,COALESCE(MAX(position)+1,0) FROM playlist_tracks WHERE playlist_id=?1 ON CONFLICT(playlist_id,cid) DO NOTHING", params![id, cid])? > 0)
    }
    pub fn remove_track(&mut self, id: i64, cid: &str) -> Result<(), DbError> {
        let tx = self.conn.transaction()?;
        let pos: Option<i64> = tx
            .query_row(
                "SELECT position FROM playlist_tracks WHERE playlist_id=?1 AND cid=?2",
                params![id, cid],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(pos) = pos {
            tx.execute(
                "DELETE FROM playlist_tracks WHERE playlist_id=?1 AND cid=?2",
                params![id, cid],
            )?;
            tx.execute("UPDATE playlist_tracks SET position=position-1 WHERE playlist_id=?1 AND position>?2", params![id,pos])?;
        }
        tx.commit()?;
        Ok(())
    }
    pub fn move_track(&mut self, id: i64, cid: &str, delta: i64) -> Result<(), DbError> {
        let tx = self.conn.transaction()?;
        let pos: Option<i64> = tx
            .query_row(
                "SELECT position FROM playlist_tracks WHERE playlist_id=?1 AND cid=?2",
                params![id, cid],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(pos) = pos {
            let next = pos + delta.signum();
            let other: Option<String> = tx
                .query_row(
                    "SELECT cid FROM playlist_tracks WHERE playlist_id=?1 AND position=?2",
                    params![id, next],
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(other) = other {
                tx.execute(
                    "UPDATE playlist_tracks SET position=?3 WHERE playlist_id=?1 AND cid=?2",
                    params![id, other, pos],
                )?;
                tx.execute(
                    "UPDATE playlist_tracks SET position=?3 WHERE playlist_id=?1 AND cid=?2",
                    params![id, cid, next],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }
    pub fn load_state(&self) -> Result<RuntimeState, DbError> {
        let raw: Option<String> = self
            .conn
            .query_row("SELECT json FROM runtime_state WHERE id=1", [], |r| {
                r.get(0)
            })
            .optional()?;
        match raw {
            Some(raw) => Ok(serde_json::from_str(&raw)?),
            None => Ok(RuntimeState::default()),
        }
    }
    pub fn save_state(&self, state: &RuntimeState) -> Result<(), DbError> {
        self.conn.execute("INSERT INTO runtime_state(id,json) VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET json=excluded.json", [serde_json::to_string(state)?])?;
        Ok(())
    }
    /// After the library connection is closed, explicitly move committed WAL data
    /// into the main database before normal exit. Never remove database files.
    pub fn checkpoint(&self) -> Result<(), DbError> {
        let busy: i64 = self
            .conn
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| r.get(0))?;
        if busy != 0 {
            return Err(DbError::Validation(
                "Database is busy during final checkpoint; committed WAL data was preserved".into(),
            ));
        }
        Ok(())
    }
    /// Called only on the library worker's own connection: never in draw or the audio thread.
    pub fn save_cache(&mut self, root: &Path, snapshot: &LibrarySnapshot) -> Result<(), DbError> {
        let tx = self.conn.transaction()?;
        tx.execute_batch("DELETE FROM cached_album_tracks; DELETE FROM cached_albums; DELETE FROM cached_tracks;")?;
        {
            let mut insert = tx.prepare("INSERT INTO cached_tracks(cid,json) VALUES(?1,?2)")?;
            for track in snapshot.tracks.values() {
                insert.execute(params![track.cid, serde_json::to_string(track)?])?;
            }
            let mut album = tx.prepare("INSERT INTO cached_albums(cid,name) VALUES(?1,?2)")?;
            let mut entry = tx.prepare(
                "INSERT INTO cached_album_tracks(album_cid,cid,position) VALUES(?1,?2,?3)",
            )?;
            for a in snapshot.albums.values() {
                album.execute(params![a.cid, a.name])?;
                for (i, cid) in a.songs.iter().enumerate() {
                    entry.execute(params![a.cid, cid, i as i64])?;
                }
            }
        }
        tx.execute("INSERT INTO cache_meta(id,root_json,mode_json) VALUES(1,?1,?2) ON CONFLICT(id) DO UPDATE SET root_json=excluded.root_json, mode_json=excluded.mode_json", params![serde_json::to_string(root)?,serde_json::to_string(&snapshot.mode)?])?;
        tx.commit()?;
        Ok(())
    }
    pub fn load_cache(&self, root: &Path) -> Result<Option<LibrarySnapshot>, DbError> {
        let meta: Option<(String, String)> = self
            .conn
            .query_row(
                "SELECT root_json,mode_json FROM cache_meta WHERE id=1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((saved_root, mode)) = meta else {
            return Ok(None);
        };
        if serde_json::from_str::<std::path::PathBuf>(&saved_root)? != root {
            return Ok(None);
        }
        let mut snapshot = LibrarySnapshot {
            mode: serde_json::from_str(&mode)?,
            ..Default::default()
        };
        let raw = self
            .conn
            .prepare("SELECT json FROM cached_tracks")?
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        for raw in raw {
            let t: Track = serde_json::from_str(&raw)?;
            snapshot.tracks.insert(t.cid.clone(), t);
        }
        let albums = self
            .conn
            .prepare("SELECT cid,name FROM cached_albums")?
            .query_map([], |r| {
                Ok(Album {
                    cid: r.get(0)?,
                    name: r.get(1)?,
                    songs: Vec::new(),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut entries = self
            .conn
            .prepare("SELECT cid FROM cached_album_tracks WHERE album_cid=?1 ORDER BY position")?;
        for mut album in albums {
            album.songs = entries
                .query_map([&album.cid], |r| r.get(0))?
                .collect::<Result<_, _>>()?;
            snapshot.albums.insert(album.cid.clone(), album);
        }
        snapshot.sort_library();
        Ok(Some(snapshot))
    }
}
