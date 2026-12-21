use siren_player::model::{Playlist, Playlists};

// 创建、重复名称、重命名、删除、允许空名称
#[test]
fn playlist_lifecycle() {
    let mut playlists = vec![];
    for i in 0..10 {
        playlists.push(Playlist {
            id: i,
            name: format!("name{i}"),
            tracks: vec![],
        })
    }
    let mut playlists: Playlists = playlists.into();
    // 创建
    assert!(!playlists.create_playlist("name1"));
    assert!(playlists.create_playlist("name10"));
    assert_eq!(playlists[10].name, "name10");

    // 允许空名称，并验证 trim 生效
    assert!(playlists.create_playlist("      "));
    assert_eq!(playlists[11].name, "");
    assert!(!playlists.create_playlist(""));

    // 重命名
    assert!(!playlists.rename_playlist(1, "name2"));
    assert_eq!(playlists[1].name, "name1");

    assert!(playlists.rename_playlist(1, "new_name"));
    assert_eq!(playlists[1].name, "new_name");

    // 重命名为自己的名称也是合法操作
    assert!(playlists.rename_playlist(1, "new_name"));

    // 删除
    playlists.delete_playlist(0);
    assert!(playlists.get_by_id(0).is_none());
    assert_eq!(playlists[0].id, 1);
}

// 添加歌曲、拒绝重复歌曲、移除歌曲
#[test]
fn track_management() {
    let mut playlists: Playlists = vec![Playlist {
        id: 1,
        name: "".into(),
        tracks: vec![],
    }]
    .into();
    assert!(playlists.add_track(1, &"A".into())); // 正常情况
    assert!(!playlists.add_track(1, &"A".into())); // 重复添加
    assert_eq!(playlists[0].tracks, ["A"]);

    playlists.remove_track(1, &"A".into());
    assert!(playlists[0].tracks.is_empty()); // 删除
}

// 上移、下移、到达首尾时保持不变
#[test]
fn track_reordering() {
    let mut playlists: Playlists = vec![Playlist {
        id: 1,
        name: "".into(),
        tracks: Vec::from(["A", "B", "C"].map(str::to_owned)),
    }]
    .into();
    playlists.move_track(1, &"A".into(), -1);
    assert_eq!(playlists[0].tracks, ["A", "B", "C"]);
    playlists.move_track(1, &"C".into(), 1);
    assert_eq!(playlists[0].tracks, ["A", "B", "C"]);
    playlists.move_track(1, &"A".into(), 1);
    assert_eq!(playlists[0].tracks, ["B", "A", "C"]);
    playlists.move_track(1, &"A".into(), -1);
    assert_eq!(playlists[0].tracks, ["A", "B", "C"]);
}
