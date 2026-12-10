mod common;
use common::*;
use siren_player::{
    db::Repository,
    error::CatalogError,
    library::{
        LibraryCommand, LibraryEvent, LibraryHandle,
        catalog::{MonsterSirenCatalogReader, resource},
        fallback_scan,
    },
    model::*,
};
use std::{fs, sync::atomic::AtomicBool, time::Duration};

fn read(root: &std::path::Path) -> Result<Option<LibrarySnapshot>, CatalogError> {
    MonsterSirenCatalogReader::read(root, &LibrarySnapshot::default(), &AtomicBool::new(false))
}
#[test]
fn canonical_metadata_album_order_and_lyrics_are_authoritative() {
    let temp = fixture();
    let snapshot = read(temp.path()).unwrap().unwrap();
    assert_eq!(snapshot.tracks["A"].title, "Catalog A");
    assert_eq!(snapshot.tracks["A"].artists, vec!["权威歌手", "Second"]);
    assert_eq!(snapshot.albums["album"].songs, vec!["C", "A", "B"]);
    assert!(snapshot.tracks["A"].lyric_path.as_ref().unwrap().is_file());
    assert!(snapshot.tracks["A"].duration.is_some());
}
#[test]
fn embedded_tags_cannot_override_canonical_metadata() {
    use lofty::{
        prelude::{Accessor, TagExt},
        tag::{Tag, TagType},
    };
    let temp = fixture();
    let path = temp.path().join("Monster Siren/source/A.wav");
    let mut tag = Tag::new(TagType::RiffInfo);
    tag.set_title("Wrong embedded title".into());
    tag.set_artist("Wrong artist".into());
    tag.save_to_path(&path, lofty::config::WriteOptions::default())
        .unwrap();
    let snapshot = read(temp.path()).unwrap().unwrap();
    assert_eq!(snapshot.tracks["A"].title, "Catalog A");
    assert_eq!(snapshot.tracks["A"].artists[0], "权威歌手");
}
#[test]
fn missing_source_stays_visible_and_status_flags_do_not_gate_audio() {
    let temp = fixture();
    fs::remove_file(temp.path().join("Monster Siren/source/B.wav")).unwrap();
    let snapshot = read(temp.path()).unwrap().unwrap();
    assert!(!snapshot.tracks["B"].available);
    assert!(snapshot.tracks["A"].available);
    assert_eq!(snapshot.tracks.len(), 3);
}
#[test]
fn unchanged_fingerprint_reuses_duration_probe() {
    let temp = fixture();
    let mut previous = read(temp.path()).unwrap().unwrap();
    previous.tracks.get_mut("A").unwrap().duration = Some(Duration::from_secs(987));
    let snapshot = MonsterSirenCatalogReader::read(temp.path(), &previous, &AtomicBool::new(false))
        .unwrap()
        .unwrap();
    assert_eq!(
        snapshot.tracks["A"].duration,
        Some(Duration::from_secs(987))
    );
    fs::write(temp.path().join("Monster Siren/source/A.wav"), b"changed").unwrap();
    let snapshot = MonsterSirenCatalogReader::read(temp.path(), &previous, &AtomicBool::new(false))
        .unwrap()
        .unwrap();
    assert_ne!(
        snapshot.tracks["A"].duration,
        Some(Duration::from_secs(987))
    );
}
#[test]
fn missing_zero_byte_and_valid_empty_are_empty() {
    let temp = fixture();
    let path = temp.path().join("Monster Siren/data.json");
    for raw in ["", "[{},{},{},{}]"] {
        fs::write(&path, raw).unwrap();
        assert!(read(temp.path()).unwrap().is_none());
    }
    fs::remove_file(path).unwrap();
    assert!(read(temp.path()).unwrap().is_none());
}
#[test]
fn malformed_nonempty_including_whitespace_is_an_error() {
    let temp = fixture();
    for raw in ["garbage", " ", "{}", "[{},{}]"] {
        fs::write(temp.path().join("Monster Siren/data.json"), raw).unwrap();
        assert!(matches!(read(temp.path()), Err(CatalogError::Json(_))));
    }
}
#[test]
fn invalid_album_relations_are_rejected() {
    let temp = fixture();
    for mutation in 0..4 {
        let mut value = catalog_json();
        match mutation {
            0 => value[1]["album"]["songs"] = serde_json::json!(["A", "A", "B"]),
            1 => value[1]["album"]["songs"] = serde_json::json!(["A", "missing", "B"]),
            2 => value[0]["A"]["album_cid"] = "missing".into(),
            _ => value[1]["album"]["songs"] = serde_json::json!(["C", "B"]),
        }
        fs::write(
            temp.path().join("Monster Siren/data.json"),
            serde_json::to_vec(&value).unwrap(),
        )
        .unwrap();
        assert!(matches!(read(temp.path()), Err(CatalogError::Invalid(_))));
    }
}
#[test]
fn traversal_components_are_rejected_on_both_platforms() {
    for cid in [
        "../evil",
        "..",
        "",
        "a/b",
        "a\\b",
        "C:evil",
        "\u{1b}name",
        "name.",
    ] {
        assert!(resource(std::path::Path::new("source"), cid, "wav").is_err());
    }
    assert!(resource(std::path::Path::new("source"), "00123", "../../wav").is_err());
    assert!(resource(std::path::Path::new("source"), "00123", "flac").is_ok());
}
#[test]
fn duplicate_json_cid_keys_are_not_silently_overwritten() {
    let temp = fixture();
    let song = serde_json::to_string(&catalog_json()[0]["A"]).unwrap();
    let raw = format!("[{{\"A\":{song},\"A\":{song}}},{{}},{{}},{{}}]");
    fs::write(temp.path().join("Monster Siren/data.json"), raw).unwrap();
    assert!(matches!(read(temp.path()), Err(CatalogError::Json(_))));
}
#[test]
fn fallback_only_scans_direct_audio_children_and_skips_duplicate_cids() {
    let temp = fixture();
    let source = temp.path().join("Monster Siren/source");
    fs::write(source.join("A.flac"), b"invalid").unwrap();
    fs::create_dir_all(source.join("nested")).unwrap();
    fs::write(source.join("nested/hidden.wav"), wav()).unwrap();
    fs::write(source.join("readme.txt"), b"no track").unwrap();
    fs::write(
        temp.path().join("Monster Siren/lyric/orphan.lrc"),
        "[00:00]orphan",
    )
    .unwrap();
    let (snapshot, warnings) = fallback_scan::scan(temp.path(), &AtomicBool::new(false)).unwrap();
    assert_eq!(snapshot.mode, LibraryMode::Fallback);
    assert!(!snapshot.tracks.contains_key("A"));
    assert!(!snapshot.tracks.contains_key("hidden"));
    assert!(!snapshot.tracks.contains_key("orphan"));
    assert_eq!(snapshot.tracks["B"].title, "B");
    assert_eq!(snapshot.tracks["B"].artists, vec!["Unknown Artist"]);
    assert!(warnings.iter().any(|w| w.contains("CID conflict A")));
    assert_eq!(
        snapshot.tracks["B"]
            .lyric_path
            .as_ref()
            .unwrap()
            .file_name()
            .unwrap(),
        "B.lrc"
    );
}
#[test]
fn fallback_uses_tag_title_album_and_disc_track_order() {
    use lofty::{
        prelude::{Accessor, TagExt},
        tag::{Tag, TagType},
    };
    let temp = fixture();
    for (cid, n, title) in [("A", 3, "Zed"), ("B", 1, "First"), ("C", 2, "Middle")] {
        let mut tag = Tag::new(TagType::Id3v2);
        tag.set_title(title.into());
        tag.set_artist("Tag Artist".into());
        tag.set_album("Tag Album".into());
        tag.set_disk(1);
        tag.set_track(n);
        tag.save_to_path(
            temp.path().join(format!("Monster Siren/source/{cid}.wav")),
            lofty::config::WriteOptions::default(),
        )
        .unwrap();
    }
    let (snapshot, _) = fallback_scan::scan(temp.path(), &AtomicBool::new(false)).unwrap();
    let album = snapshot
        .albums
        .values()
        .find(|a| a.name == "Tag Album")
        .unwrap();
    assert_eq!(album.songs, vec!["B", "C", "A"]);
    assert_eq!(snapshot.tracks["A"].title, "Zed");
}
#[test]
fn missing_root_is_offline_and_cancel_is_respected() {
    let temp = tempfile::tempdir().unwrap();
    assert!(matches!(read(temp.path()), Err(CatalogError::Offline(_))));
    let temp = fixture();
    assert!(matches!(
        MonsterSirenCatalogReader::read(
            temp.path(),
            &LibrarySnapshot::default(),
            &AtomicBool::new(true)
        ),
        Err(CatalogError::Cancelled)
    ));
}
#[test]
fn library_worker_does_not_fallback_without_confirmation() {
    let temp = fixture();
    fs::write(temp.path().join("Monster Siren/data.json"), b"").unwrap();
    let database = temp.path().join("state.sqlite3");
    let mut worker = LibraryHandle::spawn(database).unwrap();
    worker
        .commands
        .send(LibraryCommand::Refresh {
            root: temp.path().into(),
            fallback: false,
        })
        .unwrap();
    assert!(matches!(
        worker.events.recv_timeout(Duration::from_secs(5)).unwrap(),
        LibraryEvent::Empty
    ));
    worker
        .commands
        .send(LibraryCommand::Refresh {
            root: temp.path().into(),
            fallback: true,
        })
        .unwrap();
    let event = worker.events.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(
        matches!(event,LibraryEvent::Snapshot {snapshot,..} if snapshot.mode==LibraryMode::Fallback && snapshot.tracks.len()==3)
    );
    worker.shutdown();
}
#[test]
fn worker_offline_uses_cache_but_malformed_catalog_reports_error() {
    let temp = fixture();
    let database = temp.path().join("state.sqlite3");
    let root = temp.path().join("unavailable");
    let mut db = Repository::open(&database).unwrap();
    db.save_cache(&root, &library()).unwrap();
    let mut worker = LibraryHandle::spawn(database).unwrap();
    worker
        .commands
        .send(LibraryCommand::Refresh {
            root: root.clone(),
            fallback: false,
        })
        .unwrap();
    assert!(
        matches!(worker.events.recv_timeout(Duration::from_secs(5)).unwrap(),LibraryEvent::Snapshot {snapshot,..} if snapshot.mode==LibraryMode::CachedOffline && snapshot.tracks.values().all(|t|!t.available))
    );
    fs::create_dir_all(root.join("Monster Siren")).unwrap();
    fs::write(root.join("Monster Siren/data.json"), b"malformed").unwrap();
    worker
        .commands
        .send(LibraryCommand::Refresh {
            root,
            fallback: false,
        })
        .unwrap();
    assert!(matches!(
        worker.events.recv_timeout(Duration::from_secs(5)).unwrap(),
        LibraryEvent::Error(_)
    ));
    worker.shutdown();
}
#[test]
fn real_rodio_decoder_reads_fixture_without_soundcard() {
    use rodio::{Decoder, Source};
    let temp = fixture();
    let file = fs::File::open(temp.path().join("Monster Siren/source/A.wav")).unwrap();
    let decoder = Decoder::try_from(file).unwrap();
    assert_eq!(decoder.total_duration(), Some(Duration::from_secs(1)));
    assert_eq!(decoder.count(), 8000);
}
