use anyhow::{anyhow, bail};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct PathContainer(
    PathBuf, // cover
    PathBuf, // lyric
    PathBuf, // source
    PathBuf, // coverDe
    PathBuf, // data.json
    PathBuf, // like.json
);

impl PathContainer {
    /// 从根目录创建 PathContainer，并初始化所有必要的目录和文件
    pub fn from_root<P: Into<PathBuf>>(root: P) -> anyhow::Result<Self> {
        let root: PathBuf = root.into();
        let monster_siren = root.join("Monster Siren");

        // 检查根目录是否存在
        if !root.exists() {
            bail!("保存目录 {} 不存在", root.display());
        }

        // 创建 Monster Siren 目录（如果不存在）
        if !monster_siren.exists() {
            fs::create_dir(&monster_siren)
                .map_err(|e| anyhow!("创建目录{}失败: {}", monster_siren.display(), e))?;
        }

        // 定义所有子目录和文件路径
        let lyric = monster_siren.join("lyric");
        let cover = monster_siren.join("cover");
        let source = monster_siren.join("source");
        let cover_de = monster_siren.join("coverDe");
        let data_json = monster_siren.join("data.json");
        let like_json = monster_siren.join("like.json");

        // 创建所有必要的目录
        for dir in [&lyric, &cover, &source, &cover_de] {
            if !dir.exists() {
                fs::create_dir(dir).map_err(|e| anyhow!("创建目录{}失败: {}", dir.display(), e))?;
            }
        }

        // 创建必要的文件
        for file in [&data_json] {
            if !file.exists() {
                fs::File::create(file)
                    .map_err(|e| anyhow!("创建文件{}失败: {}", file.display(), e))?;
            }
        }

        Ok(Self(cover, lyric, source, cover_de, data_json, like_json))
    }

    // Getter 方法
    pub fn cover(&self) -> &Path {
        &self.0
    }
    pub fn lyric(&self) -> &Path {
        &self.1
    }
    pub fn source(&self) -> &Path {
        &self.2
    }
    pub fn cover_de(&self) -> &Path {
        &self.3
    }
    pub fn data_json(&self) -> &Path {
        &self.4
    }
    pub fn like_json(&self) -> &Path {
        &self.5
    }
}
