CREATE TABLE favorites (cid TEXT PRIMARY KEY);
CREATE TABLE playlists (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    created_at INTEGER NOT NULL
);
CREATE TABLE playlist_tracks (
    playlist_id INTEGER NOT NULL,
    cid TEXT NOT NULL,
    position INTEGER NOT NULL CHECK(position >= 0),
    PRIMARY KEY (playlist_id, cid),
    FOREIGN KEY (playlist_id) REFERENCES playlists(id) ON DELETE CASCADE
);
CREATE INDEX idx_playlist_tracks_position ON playlist_tracks(playlist_id, position);
CREATE TABLE runtime_state (id INTEGER PRIMARY KEY CHECK(id=1), json TEXT NOT NULL);
-- JSON is a derived representation of one Track, including the metadata fingerprint.
CREATE TABLE cached_tracks (cid TEXT PRIMARY KEY, json TEXT NOT NULL);
CREATE TABLE cached_albums (cid TEXT PRIMARY KEY, name TEXT NOT NULL);
CREATE TABLE cached_album_tracks (
    album_cid TEXT NOT NULL,
    cid TEXT NOT NULL,
    position INTEGER NOT NULL,
    PRIMARY KEY (album_cid, cid),
    FOREIGN KEY (album_cid) REFERENCES cached_albums(cid) ON DELETE CASCADE
);
CREATE TABLE cache_meta (id INTEGER PRIMARY KEY CHECK(id=1), root_json TEXT NOT NULL, mode_json TEXT NOT NULL);
