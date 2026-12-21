#[cfg(test)]
mod save_state_test {
    use siren_common::path_container::PathContainer;
    use siren_player::{model::Playlist, persistence::SavedState};
    use std::{collections::HashSet, fs};

    const DATA: &str = r#"
{
    "favorites": ["B", "C", "A"],
    "playlists": [
        {
            "id": 123456,
            "name": "playlist1",
            "tracks": ["A", "B", "C"]
        }
    ],
    "runtime": {
        "volume": 0.75,
        "playback_mode": "Sequential",
        "last_source": 0,
        "browser": {"Tracks": "Library"},
        "browser_selected": 0,
        "current_cid": null,
        "playback_context": null
    }
}
"#;

    fn get_path() -> (tempfile::TempDir, PathContainer) {
        let temp = tempfile::tempdir().unwrap();
        let path = PathContainer::from_root(temp.path());
        fs::create_dir_all(&path.monster_siren).unwrap();
        (temp, path)
    }

    fn get_test_saved_state() -> SavedState {
        SavedState {
            favorites: HashSet::from(["A", "B", "C"].map(str::to_owned)),
            playlists: vec![Playlist {
                id: 123456,
                name: "playlist1".to_string(),
                tracks: Vec::from(["A", "B", "C"].map(str::to_owned)),
            }]
            .into(),
            ..Default::default()
        }
    }

    #[test]
    fn read_missing_file() {
        let (_temp, path) = get_path();

        let state = SavedState::try_from(&path).unwrap();

        assert_eq!(state, SavedState::default());
        assert!(!path.state_json.exists());
    }

    #[test]
    fn read_empty_file() {
        let (_temp, path) = get_path();
        fs::write(&path.state_json, "").unwrap();

        let state = SavedState::try_from(&path).unwrap();

        assert_eq!(state, SavedState::default());
    }
    #[test]
    fn test_read() {
        let (_temp, path) = get_path();
        fs::write(&path.state_json, DATA).unwrap();
        let state = SavedState::try_from(&path).unwrap();
        assert_eq!(state, get_test_saved_state());
    }

    #[test]
    fn save_and_reload() {
        let (_temp, path) = get_path();
        let expected = get_test_saved_state();

        expected.save_to(&path).unwrap();

        let actual = SavedState::try_from(&path).unwrap();

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_deserialize_error() {
        let (_temp, path) = get_path();
        fs::write(&path.state_json, "aaaa").unwrap();
        assert!(SavedState::try_from(&path).is_err());
    }
}
