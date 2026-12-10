mod common;
use common::*;
use siren_player::{db::Repository, model::*};

#[test]
fn main_and_worker_connections_do_not_lose_committed_user_state() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("state.sqlite3");
    let main = Repository::open(&path).unwrap();
    let mut worker = Repository::open(&path).unwrap();
    let id = main.create_playlist("Main").unwrap();
    worker.save_cache(temp.path(), &library()).unwrap();
    main.add_track(id, "A").unwrap();
    main.save_state(&RuntimeState {
        current_cid: Some("A".into()),
        ..Default::default()
    })
    .unwrap();
    drop(worker);
    main.checkpoint().unwrap();
    let copy = temp.path().join("checkpoint-copy.sqlite3");
    std::fs::copy(&path, &copy).unwrap();
    assert_eq!(
        Repository::open(&copy)
            .unwrap()
            .load_state()
            .unwrap()
            .current_cid
            .as_deref(),
        Some("A")
    );
    drop(main);
    let reopened = Repository::open(&path).unwrap();
    assert_eq!(reopened.playlists().unwrap()[0].tracks, vec!["A"]);
    assert_eq!(
        reopened.load_state().unwrap().current_cid.as_deref(),
        Some("A")
    );
}

#[test]
fn migration_is_idempotent_and_persistent() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("state.sqlite3");
    {
        let db = Repository::open(&path).unwrap();
        db.create_playlist("Saved").unwrap();
    }
    let db = Repository::open(&path).unwrap();
    assert_eq!(db.playlists().unwrap()[0].name, "Saved");
    let c = rusqlite::Connection::open(path).unwrap();
    assert_eq!(
        c.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
}
#[test]
fn new_schema_is_rejected_without_deleting_database() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("state.sqlite3");
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.pragma_update(None, "user_version", 2).unwrap();
    drop(conn);
    assert!(Repository::open(&path).is_err());
    assert!(path.is_file());
}
#[test]
fn corrupt_database_is_preserved() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("state.sqlite3");
    std::fs::write(&path, b"corrupt data").unwrap();
    assert!(Repository::open(&path).is_err());
    assert_eq!(std::fs::read(path).unwrap(), b"corrupt data");
}
#[test]
fn favorites_toggle_and_survive_reopen() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("state.sqlite3");
    let mut db = Repository::open(&path).unwrap();
    assert!(db.toggle_favorite("A").unwrap());
    assert!(!db.toggle_favorite("A").unwrap());
    assert!(db.toggle_favorite("B").unwrap());
    drop(db);
    assert!(
        Repository::open(&path)
            .unwrap()
            .favorites()
            .unwrap()
            .contains("B")
    );
}
#[test]
fn playlist_crud_uniqueness_order_and_cascade() {
    let mut db = Repository::memory().unwrap();
    assert!(db.create_playlist(" ").is_err());
    let id = db.create_playlist(" Walk ").unwrap();
    assert!(db.create_playlist("Walk").is_err());
    assert!(db.add_track(id, "A").unwrap());
    assert!(db.add_track(id, "B").unwrap());
    assert!(db.add_track(id, "C").unwrap());
    assert!(!db.add_track(id, "B").unwrap());
    db.move_track(id, "C", -1).unwrap();
    assert_eq!(db.playlists().unwrap()[0].tracks, vec!["A", "C", "B"]);
    db.remove_track(id, "A").unwrap();
    db.move_track(id, "C", 1).unwrap();
    assert_eq!(db.playlists().unwrap()[0].tracks, vec!["B", "C"]);
    db.rename_playlist(id, "Ride").unwrap();
    assert_eq!(db.playlists().unwrap()[0].name, "Ride");
    db.delete_playlist(id).unwrap();
    assert!(db.playlists().unwrap().is_empty());
    let next = db.create_playlist("Next").unwrap();
    assert!(db.playlists().unwrap()[0].tracks.is_empty());
    assert!(db.add_track(next, "C").unwrap());
}
#[test]
fn playlist_rename_checks_duplicates_and_reorder_edges() {
    let mut db = Repository::memory().unwrap();
    let a = db.create_playlist("A").unwrap();
    let b = db.create_playlist("B").unwrap();
    assert!(db.rename_playlist(a, "B").is_err());
    db.rename_playlist(a, "A").unwrap();
    db.add_track(b, "track").unwrap();
    db.move_track(b, "track", -1).unwrap();
    db.move_track(b, "track", 1).unwrap();
    assert_eq!(db.playlists().unwrap()[1].tracks, vec!["track"]);
}
#[test]
fn runtime_round_trip_has_no_position_history_search_or_bag() {
    let db = Repository::memory().unwrap();
    let state = RuntimeState {
        volume: 0.25,
        playback_mode: PlaybackMode::Shuffle,
        current_cid: Some("B".into()),
        playback_context: Some(context(1)),
        last_source: 2,
        browser_selected: 3,
        ..Default::default()
    };
    db.save_state(&state).unwrap();
    let loaded = db.load_state().unwrap();
    assert_eq!(loaded.current_cid, state.current_cid);
    assert_eq!(loaded.playback_context, state.playback_context);
    assert_eq!(loaded.volume, 0.25);
    let value = serde_json::to_value(loaded).unwrap();
    for key in ["position", "history", "shuffle", "query"] {
        assert!(value.get(key).is_none());
    }
}
#[test]
fn derived_cache_round_trip_is_scoped_to_root_and_keeps_album_order() {
    let mut db = Repository::memory().unwrap();
    let root = std::path::Path::new("first-root");
    let snapshot = library();
    db.save_cache(root, &snapshot).unwrap();
    assert!(
        db.load_cache(std::path::Path::new("second-root"))
            .unwrap()
            .is_none()
    );
    let cache = db.load_cache(root).unwrap().unwrap();
    assert_eq!(cache.albums["album"].songs, vec!["C", "A", "B", "D"]);
    assert_eq!(cache.tracks["A"].artists, vec!["Artist", "音乐人"]);
    let offline = cache.offline();
    assert!(offline.tracks.values().all(|t| !t.available));
    assert_eq!(offline.mode, LibraryMode::CachedOffline);
}
#[test]
fn cache_replacement_removes_old_derived_entries() {
    let mut db = Repository::memory().unwrap();
    let root = std::path::Path::new("root");
    db.save_cache(root, &library()).unwrap();
    db.save_cache(root, &LibrarySnapshot::default()).unwrap();
    assert!(db.load_cache(root).unwrap().unwrap().tracks.is_empty());
}
