pub type Cid = String;

/// 本地存储的数据的结构
/// Info 和 Status 负责不同的事情。
/// - Info 描述资源本身的信息：资源是否存在、文件格式是什么。
/// - Status 记录资源的下载结果：是否曾经成功下载，以及对应的 MD5。
///
/// 以歌词为例，现在定义的是：
/// SongStatus.lyric: Option<String>;
///
/// None 可能代表两种情况：
/// 1. 这首歌本来就没有歌词。
/// 2. 这首歌有歌词，但是还没下载成功。
///
/// 而通过 SongInfo.lyric_fmt: String，就能区分这些情况：
///
/// | 情况                 | SongInfo.lyric_fmt | SongStatus.lyric |
/// |:-----------------|:-------------------|:-----------------|
/// | 没有歌词         |     ""                 |     None             |
/// | 有歌词，下载失败 | "lrc"              |     None             |
/// | 有歌词，下载成功     | "lrc"              |     Some(md5)        |
pub mod local {
    use crate::atomic_write;
    use crate::data_structure::Cid;
    use crate::path_container::PathContainer;
    use anyhow::{Context, Result};
    use serde::{Deserialize, Serialize};
    use std::collections::HashMap;
    use std::convert::TryFrom;
    use std::fs;

    /// # A SongInfo example
    /// ```json
    /// "125042": {
    ///   "name": "Sanctuary Inside",
    ///   "artists": [
    ///     "塞壬唱片-MSR"
    ///   ],
    ///   "album_cid": "5194",
    ///   "mv_fmt": "",
    ///   "lyric_fmt": "lrc",
    ///   "source_fmt": "wav",
    ///   "mv_cover_fmt": ""
    /// }
    /// ```
    ///
    /// # 字段约定
    /// lyric_fmt 为空代表没有歌词
    ///
    /// mv_fmt, mv_cover_fmt 无资源，一般为空
    ///
    /// # 字段提示
    /// name, artists, album_cid, source_fmt 这些是每一首歌曲都有的
    ///
    /// lyric_fmt 有可能有
    ///
    /// mv_fmt, mv_cover_fmt 目前没有，保留
    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    pub struct SongInfo {
        pub name: String,
        pub artists: Vec<String>,
        pub album_cid: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        pub mv_fmt: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        pub lyric_fmt: String,
        pub source_fmt: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        pub mv_cover_fmt: String,
    }

    /// # An AlbumInfo example
    /// ```json
    /// "4503": {
    ///   "name": "促融共竞#1 OST",
    ///   "songs": [
    ///     "232248",
    ///     "697606"
    ///   ],
    ///   "intro": "致力于在罗德岛全体成员，以及外部合作伙伴间建立融洽关系。",
    ///   "belong": "arknights",
    ///   "cover_fmt": "png",
    ///   "cover_de_fmt": "png"
    /// }
    /// ```
    ///
    /// # 字段约定：
    /// 无，这些字段一定会同时有值
    ///
    /// # 字段提示
    /// name, songs, intro, belong, cover_fmt, cover_de_fmt 这些是每一个专辑都有的
    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    pub struct AlbumInfo {
        pub name: String,
        pub songs: Vec<Cid>,
        pub intro: String,
        pub belong: String,
        pub cover_fmt: String,
        pub cover_de_fmt: String,
    }

    /// # A SongStatus example
    /// ```json
    /// "514556": SongStatus {
    ///   mv: None,
    ///   lyric: None,
    ///   source: Some("f52e86553ce88c28df18ccac51f66041"),
    ///   mv_cover: None
    /// }
    /// ```
    ///
    /// # Option 状态定义
    /// 要严格遵守的约定是：
    /// - Status.xxx == None：文件未成功下载。
    /// - Status.xxx == Some(md5)：文件曾成功下载并通过校验。
    ///
    /// # 字段提示
    /// 对于某个歌曲来说
    /// - mv：目前没有下载途径，但是保留备用
    /// - lyric：部分歌曲有
    /// - source：一定有
    /// - mv_cover：目前没有下载途径，但是保留备用
    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    pub struct SongStatus {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub mv: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub lyric: Option<String>,
        pub source: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub mv_cover: Option<String>,
    }

    /// # An AlbumStatus example
    /// ```json
    /// "3899": AlbumStatus {
    ///   cover: None,
    ///   cover_de: None
    /// }
    /// ```
    ///
    ///
    /// # Option 状态定义
    /// 要严格遵守的约定是：
    /// - Status.xxx == None：文件未成功下载。
    /// - Status.xxx == Some(md5)：文件曾成功下载并通过校验。
    ///
    ///
    /// # 字段提示
    /// 对于每一个专辑，一定有相应的cover和cover_de
    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    pub struct AlbumStatus {
        pub cover: Option<String>,
        pub cover_de: Option<String>,
    }

    /// 表示从 data.json 文件反序列化得到的完整数据结构。
    ///
    ///
    /// # 数据布局
    /// 这是一个包含四个元素的元组结构体：
    /// - 元素 0: `HashMap<Cid, SongInfo>` - 歌曲基本信息
    /// - 元素 1: `HashMap<Cid, AlbumInfo>` - 专辑基本信息
    /// - 元素 2: `HashMap<Cid, SongStatus>` - 歌曲下载状态
    /// - 元素 3: `HashMap<Cid, AlbumStatus>` - 专辑下载状态
    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    pub struct DataJson(
        HashMap<Cid, SongInfo>,
        HashMap<Cid, AlbumInfo>,
        HashMap<Cid, SongStatus>,
        HashMap<Cid, AlbumStatus>,
    );

    impl DataJson {
        pub fn to_json_string_pretty(&self) -> Result<String> {
            serde_json::to_string_pretty(self).context("json美化序列化失败")
        }

        pub async fn save_to(&self, path: &PathContainer) -> Result<()> {
            let json_path = path.data_json();

            // 1. 将 DataJson 实例序列化为 json 字符串
            // 里面已有.context("json美化序列化失败")
            let json_str = self.to_json_string_pretty()?;

            // 2. 将 json 字符串写入文件
            // 里面已有.with_context(|| format!("原子写入 {} 失败", file_path.display()))
            atomic_write(json_path, json_str).await?;

            Ok(())
        }

        /// 用于在下载时判断是否完成
        /// 如果要精确校验要用verification.rs
        pub fn is_song_complete(&self, cid: &Cid) -> bool {
            let info = self.song_info().get(cid);
            let status = self.song_status().get(cid);
            matches!(
                (info, status),
                (Some(info), Some(status)) if status.source.is_some() && (info.lyric_fmt.is_empty() || status.lyric.is_some())
            )
        }

        /// 用于在下载时判断是否完成
        /// 如果要精确校验要用verification.rs
        pub fn is_album_complete(&self, cid: &Cid) -> bool {
            let status = self.album_status().get(cid);
            matches!(
                status,
                Some(status) if status.cover.is_some() && status.cover_de.is_some()
            )
        }

        pub fn song_info(&self) -> &HashMap<Cid, SongInfo> {
            &self.0
        }
        pub fn album_info(&self) -> &HashMap<Cid, AlbumInfo> {
            &self.1
        }
        pub fn song_status(&self) -> &HashMap<Cid, SongStatus> {
            &self.2
        }
        pub fn album_status(&self) -> &HashMap<Cid, AlbumStatus> {
            &self.3
        }
        pub fn song_info_mut(&mut self) -> &mut HashMap<Cid, SongInfo> {
            &mut self.0
        }
        pub fn album_info_mut(&mut self) -> &mut HashMap<Cid, AlbumInfo> {
            &mut self.1
        }
        pub fn song_status_mut(&mut self) -> &mut HashMap<Cid, SongStatus> {
            &mut self.2
        }
        pub fn album_status_mut(&mut self) -> &mut HashMap<Cid, AlbumStatus> {
            &mut self.3
        }
    }

    impl TryFrom<&PathContainer> for DataJson {
        type Error = anyhow::Error;

        /// data.json只用最开始读取一遍，它不读完其他活都没法干，所以不要async
        fn try_from(path: &PathContainer) -> Result<Self> {
            let json_path = path.data_json();
            let content = fs::read_to_string(json_path)
                .with_context(|| format!("{}读取失败", json_path.display()))?;

            match content.is_empty() {
                true => Ok(DataJson::default()),
                false => serde_json::from_str(&content)
                    .with_context(|| format!("{}反序列化失败", json_path.display())),
            }
        }
    }

    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    pub struct LikeJson(pub Vec<Cid>);

    impl LikeJson {
        /// 将数据美化格式化为 json 字符串
        ///
        /// # Errors
        /// 此函数返回的错误已经包含了充分的上下文信息，无需再包裹额外的 context。
        pub fn to_json_string_pretty(&self) -> serde_json::Result<String> {
            serde_json::to_string_pretty(self)
        }

        /// 将数据保存到指定的路径（通过 PathContainer 获取 like.json 的完整路径）
        ///
        /// # Errors
        /// 此函数返回的错误已经包含了充分的上下文信息，无需再包裹额外的 context。
        pub async fn save_to(&self, path: &PathContainer) -> Result<()> {
            let json_path = path.like_json();

            // 纯内存操作，不太可能失败，内部已包含上下文，直接 ? 即可
            let json_str = self.to_json_string_pretty()?;

            // I/O 操作，属于运行期可能失败的常态，必须带上具体路径
            atomic_write(json_path, json_str)
                .await
                .with_context(|| format!("写入文件 {} 失败", json_path.display()))?;
            Ok(())
        }

        /// 获取 CID 列表的可变引用，用于修改数据
        pub fn cids_mut(&mut self) -> &mut Vec<Cid> {
            &mut self.0
        }

        /// 获取 CID 列表的不可变引用
        pub fn cids(&self) -> &Vec<Cid> {
            &self.0
        }
    }

    /// 从 PathContainer 尝试构造 LikeJson（读取文件并反序列化）
    impl TryFrom<&PathContainer> for LikeJson {
        type Error = anyhow::Error;

        /// # Errors
        /// 此函数返回的错误已经包含了充分的上下文信息，无需再包裹额外的 context。
        fn try_from(path: &PathContainer) -> Result<Self> {
            let json_path = path.like_json();
            let content = fs::read_to_string(json_path)
                .with_context(|| format!("{}读取失败", json_path.display()))?;

            match content.is_empty() {
                true => Ok(LikeJson::default()), // 空文件返回默认空列表
                false => serde_json::from_str(&content)
                    .with_context(|| format!("{}反序列化失败", json_path.display())),
            }
        }
    }
}

#[test]
fn read_and_parser() -> anyhow::Result<()> {
    use crate::data_structure::local::DataJson;
    use crate::path_container::PathContainer;

    let root = tempfile::tempdir()?;
    let path = PathContainer::from_root_and_init(root.path())?;

    let data = DataJson::try_from(&path)?;

    assert!(data.song_info().is_empty());
    assert!(data.album_info().is_empty());
    assert!(data.song_status().is_empty());
    assert!(data.album_status().is_empty());

    Ok(())
}
