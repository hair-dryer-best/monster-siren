mod common;
use common::*;
use siren_player::{
    db::Repository,
    error::CatalogError,
    library::{LibraryCommand, LibraryEvent, LibraryHandle, catalog::MonsterSirenCatalogReader},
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
    assert!(matches!(read(temp.path()), Err(CatalogError::Invalid(_))));
}
#[test]
fn malformed_nonempty_including_whitespace_is_an_error() {
    let temp = fixture();
    for raw in ["garbage", " ", "{}", "[{},{}]"] {
        fs::write(temp.path().join("Monster Siren/data.json"), raw).unwrap();
        assert!(matches!(read(temp.path()), Err(CatalogError::Invalid(_))));
    }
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
fn worker_offline_uses_cache_but_malformed_catalog_reports_error() {
    let temp = fixture();
    let database = temp.path().join("state.sqlite3");
    let root = temp.path().join("unavailable");
    let mut db = Repository::open(&database).unwrap();
    db.save_cache(&root, &library()).unwrap();
    let mut worker = LibraryHandle::spawn(database).unwrap();
    worker
        .commands
        .send(LibraryCommand::Refresh { root: root.clone() })
        .unwrap();
    assert!(
        matches!(worker.events.recv_timeout(Duration::from_secs(5)).unwrap(),LibraryEvent::Snapshot {snapshot,..} if snapshot.mode==LibraryMode::CachedOffline && snapshot.tracks.values().all(|t|!t.available))
    );
    fs::create_dir_all(root.join("Monster Siren")).unwrap();
    fs::write(root.join("Monster Siren/data.json"), b"malformed").unwrap();
    worker
        .commands
        .send(LibraryCommand::Refresh { root })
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
