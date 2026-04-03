pub type Cid = String;

/// 本地存储的数据的结构
pub mod local {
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
    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    pub struct SongInfo {
        pub name: String,
        pub artists: Vec<String>,
        pub album_cid: String,
        pub mv_fmt: String,
        pub lyric_fmt: String,
        pub source_fmt: String,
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
    /// "697692": {
    ///    "mv": false,
    ///    "lyric": false,
    ///    "source": true,
    ///    "mv_cover": false,
    ///    "source_md5": "9d1ac57fb7a3128d61391f3206b5943a",
    ///    "mission_accomplished": true
    /// }
    /// ```
    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    pub struct SongStatus {
        pub mv: bool,
        pub lyric: bool,
        pub source: bool,
        pub mv_cover: bool,
        pub source_md5: String,
        pub mission_accomplished: bool,
    }

    /// # An AlbumStatus example
    /// ```json
    /// "4527": {
    ///   "cover": true,
    ///   "cover_de": true,
    ///   "mission_accomplished": true
    /// }
    /// ```
    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    pub struct AlbumStatus {
        pub cover: bool,
        pub cover_de: bool,
        pub mission_accomplished: bool,
    }

    /// 表示从 data.json 文件反序列化得到的完整数据结构。
    ///
    /// # 数据布局
    /// 这是一个包含四个元素的元组结构体：
    /// - 元素 0: `HashMap<Cid, SongInfo>` - 歌曲基本信息
    /// - 元素 1: `HashMap<Cid, AlbumInfo>` - 专辑基本信息
    /// - 元素 2: `HashMap<Cid, SongStatus>` - 歌曲下载状态
    /// - 元素 3: `HashMap<Cid, AlbumStatus>` - 专辑下载状态
    ///
    /// # 示例用法
    /// ``` rust
    /// use std::fs::read_to_string;
    /// let json_str: String = read_to_string("data.json")?;
    /// let data: DataJson = serde_json::from_str(&json_str)?;
    /// ```
    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    pub struct DataJson(
        HashMap<Cid, SongInfo>,
        HashMap<Cid, AlbumInfo>,
        HashMap<Cid, SongStatus>,
        HashMap<Cid, AlbumStatus>,
    );

    impl DataJson {
        pub fn to_json_string_pretty(&self) -> Result<String> {
            serde_json::to_string_pretty(self).context("JSON美化序列化失败")
        }
        pub fn save_to(self: &Self, path: &PathContainer) -> Result<()> {
            let json_path = path.data_json();

            // 1. 将 DataJson 实例序列化为 JSON 字符串
            let json_str = self.to_json_string_pretty().context("序列化失败")?;

            // 2. 将 JSON 字符串写入文件
            fs::write(json_path, json_str).context("序列化成功，写入文件失败")?;

            Ok(())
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

        fn try_from(path: &PathContainer) -> Result<Self, Self::Error> {
            let json_path = path.data_json();
            // 1. 读取文件内容 + 处理IO错误（? 向上传递错误）
            let content = fs::read_to_string(json_path).context("读取JSON文件失败")?;
            // 2. 判断是否为空文件，分支处理
            match content.is_empty() {
                // 空文件 → 返回Default实例
                true => Ok(DataJson::default()),
                // 非空 → 反序列化 + 补充反序列化错误上下文
                false => serde_json::from_str(&content).context("JSON反序列化失败"),
            }
        }
    }

    #[derive(Debug, Clone, Default, Serialize, Deserialize)]
    pub struct LikeJson(pub Vec<Cid>);

    // impl LikeJson {
    //     /// 将数据美化格式化为 JSON 字符串
    //     pub fn to_json_string_pretty(&self) -> Result<String> {
    //         serde_json::to_string_pretty(self).context("JSON 美化序列化失败")
    //     }
    //
    //     /// 将数据保存到指定的路径（通过 PathContainer 获取 like.json 的完整路径）
    //     pub fn save_to(&self, path: &PathContainer) -> Result<()> {
    //         let json_path = path.data_json();  // 假设 data_json() 返回 like.json 的路径
    //         let json_str = self.to_json_string_pretty().context("序列化失败")?;
    //         fs::write(json_path, json_str).context("写入文件失败")?;
    //         Ok(())
    //     }
    //
    //     /// 获取 CID 列表的可变引用，用于修改数据
    //     pub fn cids_mut(&mut self) -> &mut Vec<Cid> {
    //         &mut self.0
    //     }
    //
    //     /// 获取 CID 列表的不可变引用
    //     pub fn cids(&self) -> &Vec<Cid> {
    //         &self.0
    //     }
    // }

    /// 从 PathContainer 尝试构造 LikeJson（读取文件并反序列化）
    impl TryFrom<&PathContainer> for LikeJson {
        type Error = anyhow::Error;

        fn try_from(path: &PathContainer) -> Result<Self> {
            let json_path = path.like_json();
            let content = fs::read_to_string(json_path).context("读取 JSON 文件失败")?;

            match content.is_empty() {
                true => Ok(LikeJson::default()),          // 空文件返回默认空列表
                false => serde_json::from_str(&content).context("JSON 反序列化失败"),
            }
        }
    }
}

/// 通过API获得的数据的结构
pub mod receive {
    use serde::{Deserialize, Serialize};

    /// 塞壬唱片api响应数据结构
    /// ```json
    /// {
    ///   "code": 0,
    ///   "msg": "",
    ///   "data": SongInfo | AlbumInfo | AllSongsInfo | AllAlbumsInfo
    /// }
    /// ```
    #[derive(Debug, Serialize, Deserialize)]
    pub struct ApiResponse<DataType> {
        pub code: i32,
        pub msg: String,
        pub data: DataType,
    }

    /// 获取单个歌曲信息的data结构
    /// ```json
    /// {
    ///   "cid": "461128",
    ///   "name": "The After (Instrumental)",
    ///   "albumCid": "6651",
    ///   "sourceUrl": "https://xxx.wav",
    ///   "lyricUrl": null,
    ///   "mvUrl": null,
    ///   "mvCoverUrl": null,
    ///   "artists": [
    ///     "塞壬唱片-MSR"
    ///   ]
    /// }
    /// ```
    #[derive(Debug, Serialize, Deserialize)]
    pub struct SongDetail {
        pub cid: String,
        pub name: String,
        #[serde(rename = "albumCid")]
        pub album_cid: String,
        #[serde(rename = "sourceUrl")]
        pub source_url: String,
        #[serde(rename = "lyricUrl")]
        pub lyric_url: Option<String>,
        #[serde(rename = "mvUrl")]
        pub mv_url: Option<String>,
        #[serde(rename = "mvCoverUrl")]
        pub mv_cover_url: Option<String>,
        pub artists: Vec<String>,
    }

    /// 获取单个album时表示album里的歌曲的song的结构
    /// ```json
    /// {
    ///   "cid": "125042",
    ///   "name": "Sanctuary Inside",
    ///   "artistes": [
    ///     "塞壬唱片-MSR"
    ///   ]
    /// }
    /// ```
    #[derive(Debug, Serialize, Deserialize)]
    pub struct AlbumSong {
        pub cid: String,
        pub name: String,
        pub artistes: Vec<String>,
    }

    /// 获取单个专辑信息的data结构
    /// ```json
    /// {
    ///   "cid": "5194",
    ///   "name": "Sanctuary Inside",
    ///   "intro": "在圣堂的唱诗声里，铳焰焚尽噩梦的迷雾，\n我的羽翼之下，是浸透暖阳的栖木。",
    ///   "belong": "arknights",
    ///   "coverUrl": "https://xxx.png",
    ///   "coverDeUrl": "https://xxx.png",
    ///   "songs": [
    ///     {
    ///       "cid": "125042",
    ///       "name": "Sanctuary Inside",
    ///       "artistes": [
    ///         "塞壬唱片-MSR"
    ///       ]
    ///     },
    ///     {
    ///       "cid": "880300",
    ///       "name": "Sanctuary Inside (Instrumental)",
    ///       "artistes": [
    ///         "塞壬唱片-MSR"
    ///       ]
    ///     }
    ///   ]
    /// }
    /// ```
    #[derive(Debug, Serialize, Deserialize)]
    pub struct AlbumDetail {
        pub cid: String,
        pub name: String,
        pub intro: String,
        pub belong: String,
        #[serde(rename = "coverUrl")]
        pub cover_url: String,
        #[serde(rename = "coverDeUrl")]
        pub cover_de_url: String,
        pub songs: Vec<AlbumSong>,
    }

    /// ```json
    /// {
    ///   "cid": "232220",
    ///   "name": "Theoretical Simulation",
    ///   "albumCid": "7764",
    ///   "artists": [
    ///     "塞壬唱片-MSR"
    ///   ]
    /// }
    /// ```
    #[derive(Debug, Serialize, Deserialize)]
    pub struct SongListItem {
        pub cid: String,
        pub name: String,
        #[serde(rename = "albumCid")]
        pub album_cid: String,
        pub artists: Vec<String>,
    }

    /// ```json
    /// {
    ///   "list": [
    ///     {
    ///       "cid": "232220",
    ///       "name": "Theoretical Simulation",
    ///       "albumCid": "7764",
    ///       "artists": [
    ///         "塞壬唱片-MSR"
    ///       ]
    ///     },
    ///     {...},
    ///     {...},
    ///     {...}
    ///   ]
    /// }
    /// ```
    #[derive(Debug, Serialize, Deserialize)]
    pub struct SongList {
        pub list: Vec<SongListItem>,
    }

    /// ```json
    /// {
    ///    "cid": "3886",
    ///    "name": "Secret Escape",
    ///    "coverUrl": "https://web.hycdn.cn/siren/pic/20251121/7bcc152e62b7951e0ecff7b349b5fdab.png",
    ///    "artistes": [
    ///      "塞壬唱片-MSR"
    ///    ]
    /// }
    /// ```
    #[derive(Debug, Serialize, Deserialize)]
    pub struct AlbumListItem {
        pub cid: String,
        pub name: String,
        #[serde(rename = "coverUrl")]
        pub cover_url: String,
        pub artistes: Vec<String>,
    }

    /// 获取所有专辑信息 返回的json结构为
    /// ```json
    /// [
    ///   {
    ///      "cid": "3886",
    ///      "name": "Secret Escape",
    ///      "coverUrl": "https://xxx.png",
    ///      "artistes": [
    ///        "塞壬唱片-MSR"
    ///      ]
    ///   }
    ///   {...},
    ///   {...},
    ///   {...}
    /// ]
    /// ```
    pub type AlbumList = Vec<AlbumListItem>;
}
