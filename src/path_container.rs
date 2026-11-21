use anyhow::{anyhow, bail, Result};
use std::fs;
use std::path::{Path, PathBuf};

const MONSTER_SIREN_DIR_NAME: &str = "Monster Siren";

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
    /// 根据根目录创建 PathContainer，并初始化所有必要的目录和文件
    ///
    /// # Preconditions
    ///
    /// 调用者必须保证 `root` 目录已经存在。
    ///
    /// # Errors
    ///
    /// 此函数返回的错误已经包含了充分的上下文信息，无需再包裹额外的 context。
    pub fn from_root<P: Into<PathBuf>>(root: P) -> Result<Self> {

        // 我不希望当我目录写错时给我建一个垃圾目录
        // 检查根目录是否存在，如果不存在，先自己建好
        let root: PathBuf = root.into();
        if !root.exists() {
            bail!("保存目录 {} 不存在", root.display());
        }

        // 但是我可以接受创建 `MONSTER_SIREN_DIR_NAME` 目录，
        // 因为这个结果是可预测的，不会是其他名字。
        // 创建 `MONSTER_SIREN_DIR_NAME` 目录
        let monster_siren = root.join(MONSTER_SIREN_DIR_NAME);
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

        // 创建所有目录
        for dir in [&lyric, &cover, &source, &cover_de] {
            if !dir.exists() {
                fs::create_dir(dir).map_err(|e| anyhow!("创建目录{}失败: {}", dir.display(), e))?;
            }
        }

        // 创建所有文件
        for file in [&data_json, &like_json] {
            if !file.exists() {
                fs::File::create(file)
                    .map_err(|e| anyhow!("创建文件{}失败: {}", file.display(), e))?;
            }
        }

        Ok(Self(cover, lyric, source, cover_de, data_json, like_json))
    }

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
