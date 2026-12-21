use crate::model::{Playlists, RuntimeState};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use siren_common::atomic_write_sync;
use siren_common::data_structure::Cid;
use siren_common::path_container::PathContainer;
use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;

/// 持久化的用户数据及上次运行状态。
#[derive(Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct SavedState {
    pub favorites: HashSet<Cid>,
    pub playlists: Playlists,
    pub runtime: RuntimeState,
}

impl SavedState {
    pub fn save_to(&self, path: &PathContainer) -> Result<()> {
        let json = serde_json::to_vec_pretty(self)?;

        atomic_write_sync(&path.state_json, &json)?;

        Ok(())
    }
}

impl TryFrom<&PathContainer> for SavedState {
    type Error = anyhow::Error;

    fn try_from(path: &PathContainer) -> Result<Self> {
        let json_path = &path.state_json;

        // 1. 保存时atomic_write_sync自动创建文件和父目录，这里无需创建。
        // 2. 目前在无文件和空文件时都返回default没有问题，
        //    调用处理论上只关心数据，不用分清有没有文件，
        match fs::read_to_string(json_path) {
            Ok(content) if content.is_empty() => Ok(Self::default()),
            Ok(content) => {
                serde_json::from_str(&content).with_context(|| format!("{json_path:?}反序列化失败"))
            }
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e).with_context(|| format!("{json_path:?}读取失败")),
        }
    }
}
