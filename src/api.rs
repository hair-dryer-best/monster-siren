use anyhow::Context;
use crate::data_structure::{Cid, receive};
use crate::request;
pub struct Api;

impl Api {
    /// # Errors
    /// 此函数返回的错误已经包含了充分的上下文信息，无需再包裹额外的 context。
    pub async fn song(cid: &Cid) -> anyhow::Result<receive::SongDetail> {
        let url = format!("https://monster-siren.hypergryph.com/api/song/{cid}");
        request::get_json(&url).await.with_context(|| format!("获取歌曲 {} 信息", cid))
    }
    
    /// # Errors
    /// 此函数返回的错误已经包含了充分的上下文信息，无需再包裹额外的 context。
    pub async fn album(cid: &Cid) -> anyhow::Result<receive::AlbumDetail> {
        let url = format!("https://monster-siren.hypergryph.com/api/album/{cid}/detail");
        request::get_json(&url).await.with_context(|| format!("获取专辑 {} 信息", cid))
    }

    /// # Errors
    /// 此函数返回的错误已经包含了充分的上下文信息，无需再包裹额外的 context。
    pub async fn all_song() -> anyhow::Result<receive::SongList> {
        let url = "https://monster-siren.hypergryph.com/api/songs";
        request::get_json(url).await.context("获取所有歌曲信息")
    }

    /// # Errors
    /// 此函数返回的错误已经包含了充分的上下文信息，无需再包裹额外的 context。
    pub async fn all_album() -> anyhow::Result<receive::AlbumList> {
        let url = "https://monster-siren.hypergryph.com/api/albums";
        request::get_json(url).await.context("获取所有专辑信息")
    }
}
