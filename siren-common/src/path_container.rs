use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct PathContainer {
    pub monster_siren: PathBuf, // Monster Siren/                      主目录，包含所有需要的文件
    pub log: PathBuf,           // Monster Siren/log                   log存放点
    pub lyric: PathBuf,         // Monster Siren/lyric                 歌词
    pub source: PathBuf,        // Monster Siren/source                歌曲源文件文件夹
    pub info_json: PathBuf,     // Monster Siren/info.json             歌曲/专辑信息
    pub state_json: PathBuf,    // Monster Siren/state.json
    pub square_cover: PathBuf,  // Monster Siren/cover                 正方形专辑封面
    pub landscape_cover: PathBuf, // Monster Siren/coverDe               长方形专辑封面
    pub download_status_json: PathBuf, // Monster Siren/download_status.json  歌曲/专辑下载状态
}

impl PathContainer {
    /// 根据根目录创建 PathContainer，不做任何初始化
    pub fn from_root<P: Into<PathBuf>>(root: P) -> Self {
        let monster_siren = root.into().join("Monster Siren");
        Self {
            log: monster_siren.join("log"),
            lyric: monster_siren.join("lyric"),
            source: monster_siren.join("source"),
            info_json: monster_siren.join("info.json"),
            state_json: monster_siren.join("state.json"),
            square_cover: monster_siren.join("square_cover"),
            landscape_cover: monster_siren.join("landscape_cover"),
            download_status_json: monster_siren.join("download_status.json"),
            monster_siren,
        }
    }
}
