#![allow(dead_code)]
use siren_player::{app::App, model::*};
use siren_common::path_container::PathContainer;
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    time::Duration,
};

pub fn library() -> LibrarySnapshot {
    let mut snapshot = LibrarySnapshot::default();
    for (cid, title) in [
        ("A", "Alpha"),
        ("B", "Blue 夜航"),
        ("C", "Calm"),
        ("D", "Deep 夜航"),
    ] {
        snapshot.tracks.insert(
            cid.into(),
            Track {
                cid: cid.into(),
                path: PathBuf::from(format!("{cid}.wav")),
                title: title.into(),
                artists: vec!["Artist".into(), "音乐人".into()],
                album_cid: Some("album".into()),
                duration: Some(Duration::from_secs(10)),
                source_fmt: Some("wav".into()),
                lyric_fmt: Some("lrc".into()),
                lyric_path: None,
                available: true,
                stamp: None,
            },
        );
    }
    snapshot.albums.insert(
        "album".into(),
        Album {
            cid: "album".into(),
            name: "Album 夜".into(),
            songs: vec!["C".into(), "A".into(), "B".into(), "D".into()],
        },
    );
    snapshot.sort_library();
    snapshot
}
pub fn context(current: usize) -> PlaybackContext {
    PlaybackContext {
        source: PlaybackSource::Library,
        track_cids: vec!["A".into(), "B".into(), "C".into(), "D".into()],
        current_index: current,
    }
}
pub fn app() -> App {
    let mut app = App::new(
        RuntimeState::default(),
        HashSet::new(),
        Vec::new(),
        Some(PathBuf::from("music")),
    );
    app.on_library(siren_player::library::LibraryEvent::Snapshot {
        snapshot: library(),
        warnings: Vec::new(),
    });
    app
}
pub fn catalog_json() -> serde_json::Value {
    let mut songs = HashMap::new();
    for cid in ["A", "B", "C"] {
        songs.insert(cid,serde_json::json!({"name":format!("Catalog {cid}"),"artists":["权威歌手","Second"],"album_cid":"album","mv_fmt":"","lyric_fmt":"lrc","source_fmt":"wav","mv_cover_fmt":""}));
    }
    serde_json::json!([songs,{"album":{"name":"Canonical Album","songs":["C","A","B"],"intro":"","belong":"","cover_fmt":"","cover_de_fmt":""}},{},{}])
}
pub fn fixture() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    let _ = PathContainer::from_root_and_init(temp.path()).unwrap();
    let base = temp.path().join("Monster Siren");
    std::fs::write(
        base.join("data.json"),
        serde_json::to_vec(&catalog_json()).unwrap(),
    )
    .unwrap();
    for cid in ["A", "B", "C"] {
        std::fs::write(base.join("source").join(format!("{cid}.wav")), wav()).unwrap();
    }
    std::fs::write(
        base.join("lyric/A.lrc"),
        "[00:00.00]第一行\n[00:01.00]第二行",
    )
    .unwrap();
    temp
}
pub fn wav() -> Vec<u8> {
    let rate = 8_000u32;
    let samples = 8_000u32;
    let length = samples * 2;
    let mut v = Vec::new();
    v.extend(b"RIFF");
    v.extend((36 + length).to_le_bytes());
    v.extend(b"WAVEfmt ");
    v.extend(16u32.to_le_bytes());
    v.extend(1u16.to_le_bytes());
    v.extend(1u16.to_le_bytes());
    v.extend(rate.to_le_bytes());
    v.extend((rate * 2).to_le_bytes());
    v.extend(2u16.to_le_bytes());
    v.extend(16u16.to_le_bytes());
    v.extend(b"data");
    v.extend(length.to_le_bytes());
    for i in 0..samples {
        let s = ((f64::from(i) * 440.0 * std::f64::consts::TAU / f64::from(rate)).sin() * 1_000.0)
            as i16;
        v.extend(s.to_le_bytes());
    }
    v
}
