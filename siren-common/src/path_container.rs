use anyhow::{Context, Result, bail, ensure};
use std::fs;
use std::path::{Path, PathBuf};

const MONSTER_SIREN_DIR_NAME: &str = "Monster Siren";
const COVER_DIR_NAME: &str = "cover";
const LYRIC_DIR_NAME: &str = "lyric";
const SOURCE_DIR_NAME: &str = "source";
const COVER_DE_DIR_NAME: &str = "coverDe";
const DATA_JSON_FILE_NAME: &str = "data.json";
const LIKE_JSON_FILE_NAME: &str = "like.json";

#[derive(Debug, Clone)]
pub struct PathContainer {
    cover: PathBuf,
    lyric: PathBuf,
    source: PathBuf,
    cover_de: PathBuf,
    data_json: PathBuf,
    like_json: PathBuf,
}

impl PathContainer {
    /// 根据根目录创建 PathContainer，并初始化所有必要的目录和文件
    ///
    /// # Preconditions
    ///
    /// 调用者必须保证 `root` 目录已经存在。
    pub fn from_root_and_init<P: Into<PathBuf>>(root: P) -> Result<Self> {
        // 我不希望当我目录写错时给我建一个垃圾目录
        // 检查根目录是否存在，如果不存在，先自己建好
        let root: PathBuf = root.into();
        if !root.is_dir() {
            bail!("保存目录{root:?}不存在")
        }

        // 但是我可以接受创建 `MONSTER_SIREN_DIR_NAME` 目录，
        // 因为这个结果是可预测的，不会是其他名字。
        // 创建 `MONSTER_SIREN_DIR_NAME` 目录
        let monster_siren = root.join(MONSTER_SIREN_DIR_NAME);
        // 定义所有子目录和文件路径
        let cover = monster_siren.join(COVER_DIR_NAME);
        let lyric = monster_siren.join(LYRIC_DIR_NAME);
        let source = monster_siren.join(SOURCE_DIR_NAME);
        let cover_de = monster_siren.join(COVER_DE_DIR_NAME);
        let data_json = monster_siren.join(DATA_JSON_FILE_NAME);
        let like_json = monster_siren.join(LIKE_JSON_FILE_NAME);

        for dir in [&lyric, &cover, &source, &cover_de] {
            fs::create_dir_all(dir).with_context(|| format!("创建目录{dir:?}失败"))?;
        }

        for file in [&data_json, &like_json] {
            if !file.is_file() {
                fs::File::create_new(file).with_context(|| format!("创建文件{file:?}失败"))?;
            }
        }

        Ok(Self {
            cover,
            lyric,
            source,
            cover_de,
            data_json,
            like_json,
        })
    }

    /// 根据根目录创建 PathContainer，不做任何初始化
    ///
    /// # Preconditions
    ///
    /// 调用者必须保证所有目录和文件已经存在。
    /// (既然你决定不做任何初始化了，那么你也不希望我给你一个少文件的Container吧)
    pub fn from_root<P: Into<PathBuf>>(root: P) -> Result<Self> {
        let root: PathBuf = root.into();
        let monster_siren = root.join(MONSTER_SIREN_DIR_NAME);
        let cover = monster_siren.join(COVER_DIR_NAME);
        let lyric = monster_siren.join(LYRIC_DIR_NAME);
        let source = monster_siren.join(SOURCE_DIR_NAME);
        let cover_de = monster_siren.join(COVER_DE_DIR_NAME);
        let data_json = monster_siren.join(DATA_JSON_FILE_NAME);
        let like_json = monster_siren.join(LIKE_JSON_FILE_NAME);

        for dir in [&root, &monster_siren, &cover, &lyric, &source, &cover_de] {
            ensure!(dir.is_dir(), "{dir:?}不存在")
        }
        for file in [&data_json, &like_json] {
            ensure!(file.is_file(), "{file:?}不存在")
        }
        Ok(Self {
            cover,
            lyric,
            source,
            cover_de,
            data_json,
            like_json,
        })
    }

    pub fn cover(&self) -> &Path {
        &self.cover
    }
    pub fn lyric(&self) -> &Path {
        &self.lyric
    }
    pub fn source(&self) -> &Path {
        &self.source
    }
    pub fn cover_de(&self) -> &Path {
        &self.cover_de
    }
    pub fn data_json(&self) -> &Path {
        &self.data_json
    }
    pub fn like_json(&self) -> &Path {
        &self.like_json
    }
}
