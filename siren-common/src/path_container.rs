use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct PathContainer {
    pub monster_siren: PathBuf, // Monster Siren/                 主目录，包含所有需要的文件
    pub log: PathBuf,           // Monster Siren/log              log存放点
    pub cover: PathBuf,         // Monster Siren/cover            正方形专辑封面
    pub lyric: PathBuf,         // Monster Siren/lyric            歌词
    pub source: PathBuf,        // Monster Siren/source           歌曲源文件文件夹
    pub cover_de: PathBuf,      // Monster Siren/coverDe          长方形专辑封面
    pub data_json: PathBuf,     // Monster Siren/data.json        歌曲/专辑信息,歌曲/专辑下载状态
    pub state_json: PathBuf,    // Monster Siren/state.json
}

impl PathContainer {
    /// 根据根目录创建 PathContainer，不做任何初始化
    pub fn from_root<P: Into<PathBuf>>(root: P) -> Self {
        let monster_siren = root.into().join("Monster Siren");
        Self {
            log: monster_siren.join("log"),
            cover: monster_siren.join("cover"),
            lyric: monster_siren.join("lyric"),
            source: monster_siren.join("source"),
            cover_de: monster_siren.join("coverDe"),
            data_json: monster_siren.join("data.json"),
            state_json: monster_siren.join("state.json"),
            monster_siren,
        }
    }
}
