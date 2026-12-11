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
