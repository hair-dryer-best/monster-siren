//! 本地存储的数据的结构
//! Info 和 DownloadStatus 负责不同的事情。
//! - Info 描述资源本身的信息：资源是否存在、文件格式是什么。
//! - Status 记录资源的下载结果：是否曾经成功下载，以及对应的 MD5。
//!
//! 以歌词为例，现在定义的是：
//! SongStatus::lyric: Option<Md5Digest>;
//!
//! 如果没有其他标识，可能有两种情况会出现None：
//! 1. 这首歌本来就没有歌词。
//! 2. 这首歌有歌词，但是还没下载成功。
//!
//! 而通过 SongInfo::lyric: bool，就能区分这些情况：
//!
//! | 情况             | SongInfo::has_lyric | SongStatus::lyric |
//! |:----------------|:---------------------|:------------------|
//! | 没有歌词         | false               | None               |
//! | 有歌词，下载失败  | true                | None               |
//! | 有歌词，下载成功  | true                | Some(md5)          |
//!
//! 还有一个非常重要的点，下载时会先保存Info，如果info保存失败，则不下载该歌曲/专辑
//! 首先，is_album_complete只靠Status来判断下载完成，如果info保存失败，但是status中认为成功，这个album下次也不会更新
//! 另外，我认为没有数据时，音频也没有意义。

use crate::data_structure::{AlbumCid, SongCid};
use crate::path_container::PathContainer;
use crate::{atomic_write, atomic_write_sync};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_with::{hex::Hex, serde_as};
use std::collections::HashMap;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceFormat {
    Wav,
    Mp3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CoverFormat {
    Jpg,
    Png,
}

impl Display for SourceFormat {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mp3 => write!(f, "mp3"),
            Self::Wav => write!(f, "wav"),
        }
    }
}

impl Display for CoverFormat {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Jpg => write!(f, "jpg"),
            Self::Png => write!(f, "png"),
        }
    }
}

impl FromStr for SourceFormat {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "wav" => Ok(Self::Wav),
            "mp3" => Ok(Self::Mp3),
            _ => anyhow::bail!("不支持的音频格式: {s}"),
        }
    }
}

impl FromStr for CoverFormat {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "jpg" => Ok(Self::Jpg),
            "png" => Ok(Self::Png),
            _ => anyhow::bail!("不支持的图片格式: {s}"),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SongInfo {
    pub name: String,
    pub artists: Vec<String>,
    pub has_lyric: bool,
    pub album_cid: AlbumCid,
    pub source_format: SourceFormat,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AlbumInfo {
    pub name: String,
    pub songs: Vec<SongCid>,
    pub belong: String,
    pub introduction: String,
    pub square_cover_format: CoverFormat,
    pub landscape_cover_format: CoverFormat,
}

#[serde_as]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Md5Digest(#[serde_as(as = "Hex")] pub [u8; 16]);

impl Display for Md5Digest {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for b in self.0 {
            write!(f, "{b:02x}")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct SongStatus {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lyric: Option<Md5Digest>,
    pub source: Option<Md5Digest>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct AlbumStatus {
    pub square_cover: Option<Md5Digest>,
    pub landscape_cover: Option<Md5Digest>,
}

macro_rules! impl_try_from_and_save {
    ($ty:ty, $path_field:ident) => {
        impl $ty {
            pub fn save(&self) -> Result<()> {
                let json = serde_json::to_vec_pretty(self)?;
                atomic_write_sync(&self.json_path, &json)
            }
            pub async fn async_save(&self) -> Result<()> {
                let json = serde_json::to_vec_pretty(self)?;
                atomic_write(&self.json_path, json).await
            }
            fn from_path(json_path: &Path) -> Result<Self> {
                let mut res = match fs::read_to_string(json_path) {
                    Ok(content) if content.trim().is_empty() => Self::default(),
                    Ok(content) => serde_json::from_str(&content)
                        .with_context(|| format!("{json_path:?}反序列化失败"))?,
                    Err(e) if e.kind() == ErrorKind::NotFound => Self::default(),
                    Err(e) => return Err(e).with_context(|| format!("{json_path:?}读取失败")),
                };

                res.json_path = json_path.to_path_buf();
                Ok(res)
            }
        }
        impl TryFrom<&PathContainer> for $ty {
            type Error = anyhow::Error;

            fn try_from(path: &PathContainer) -> Result<Self> {
                Self::from_path(&path.$path_field)
            }
        }
    };
}

/// info.json的数据结构
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct InfoJson {
    pub songs: HashMap<SongCid, SongInfo>,
    pub albums: HashMap<AlbumCid, AlbumInfo>,
    #[serde(skip)]
    json_path: PathBuf,
}

/// download_status.json的数据结构
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct DownloadStatusJson {
    pub songs: HashMap<SongCid, SongStatus>,
    pub albums: HashMap<AlbumCid, AlbumStatus>,
    #[serde(skip)]
    json_path: PathBuf,
}

impl_try_from_and_save!(InfoJson, info_json);
impl_try_from_and_save!(DownloadStatusJson, download_status_json);

/// 用于在下载时判断是否完成
/// 如果要精确校验要用verification.rs
pub fn is_song_complete(info: Option<&SongInfo>, status: Option<&SongStatus>) -> bool {
    match (info, status) {
        (Some(info), Some(status)) => {
            status.source.is_some() && (!info.has_lyric || status.lyric.is_some())
        }
        _ => false,
    }
}

/// 用于在下载时判断是否完成
/// 如果要精确校验要用verification.rs
pub fn is_album_complete(status: Option<&AlbumStatus>) -> bool {
    matches!(
        status,
        Some(status) if status.square_cover.is_some() && status.landscape_cover.is_some()
    )
}
