mod common;
use common::*;
use siren_player::{
    error::CatalogError,
    library::{LibraryCommand, LibraryEvent, LibraryHandle, catalog::MonsterSirenCatalogReader},
    model::*,
};
use std::{fs, sync::atomic::AtomicBool, time::Duration};

fn read(root: &std::path::Path) -> Result<Option<LibrarySnapshot>, CatalogError> {
    MonsterSirenCatalogReader::read(root, &AtomicBool::new(false))
}
#[test]
fn canonical_metadata_album_order_and_lyrics_are_authoritative() {
    let temp = fixture();
    let snapshot = read(temp.path()).unwrap().unwrap();
    assert_eq!(snapshot.tracks["A"].title, "Catalog A");
    assert_eq!(snapshot.tracks["A"].artists, vec!["权威歌手", "Second"]);
    assert_eq!(snapshot.albums["album"].songs, vec!["C", "A", "B"]);
    assert!(snapshot.tracks["A"].lyric_path.as_ref().unwrap().is_file());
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
        assert!(matches!(read(temp.path()), Err(CatalogError::Invalid(_))));
    }
}
#[test]
fn missing_root_is_offline_and_cancel_is_respected() {
    let temp = tempfile::tempdir().unwrap();
    assert!(matches!(read(temp.path()), Err(CatalogError::Offline(_))));
    let temp = fixture();
    assert!(matches!(
        MonsterSirenCatalogReader::read(temp.path(), &AtomicBool::new(true)),
        Err(CatalogError::Cancelled)
    ));
}
#[test]
fn library_worker_handles_valid_missing_malformed_and_empty_catalog() {
    let temp = fixture();
    let data_path = temp.path().join("Monster Siren/data.json");
    let original_data = fs::read(&data_path).unwrap();

    let mut worker = LibraryHandle::spawn().unwrap();

    let refresh = |root: &std::path::Path| {
        worker
            .commands
            .send(LibraryCommand::Refresh {
                root: root.to_path_buf(),
            })
            .unwrap();

        worker.events.recv_timeout(Duration::from_secs(5)).unwrap()
    };

    // 正常加载
    assert!(matches!(
        refresh(temp.path()),
        LibraryEvent::Snapshot(snapshot)
            if snapshot.tracks.len() == 3
    ));

    // 曲库目录不存在
    assert!(matches!(
        refresh(&temp.path().join("unavailable")),
        LibraryEvent::Error(_)
    ));

    // data.json 损坏
    fs::write(&data_path, "malformed").unwrap();
    assert!(matches!(refresh(temp.path()), LibraryEvent::Error(_)));

    // 空曲库
    fs::write(&data_path, "").unwrap();
    assert!(matches!(refresh(temp.path()), LibraryEvent::Empty));

    // 恢复正常数据，验证出现错误后工作线程仍然能够运行
    fs::write(&data_path, original_data).unwrap();
    assert!(matches!(
        refresh(temp.path()),
        LibraryEvent::Snapshot(snapshot)
            if snapshot.tracks.len() == 3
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
