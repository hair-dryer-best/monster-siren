use crate::data_structure::{Cid, receive};
use crate::error::ApiError;
use crate::request;
pub struct Api {}

impl Api {
    pub async fn song(cid: &Cid) -> Result<receive::SongDetail, ApiError> {
        let url = format!("https://monster-siren.hypergryph.com/api/song/{cid}");
        request::get_json(&url).await
    }

    pub async fn album(cid: &Cid) -> Result<receive::AlbumDetail, ApiError> {
        let url = format!("https://monster-siren.hypergryph.com/api/album/{cid}/detail");
        request::get_json(&url).await
    }

    pub async fn all_song() -> Result<receive::SongList, ApiError> {
        let url = "https://monster-siren.hypergryph.com/api/songs";
        request::get_json(url).await
    }

    pub async fn all_album() -> Result<receive::AlbumList, ApiError> {
        let url = "https://monster-siren.hypergryph.com/api/albums";
        request::get_json(url).await
    }
}
