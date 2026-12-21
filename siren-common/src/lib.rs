pub mod data_structure;
pub mod path_container;

use anyhow::{Context, Result};
use std::fs;
use std::io::Write;
use std::path::Path;
use tempfile::Builder;

/// 同步版本：安全写入并替换目标文件
/// 如果父目录没有也一并创建
pub fn atomic_write_sync(file_path: &Path, data: &[u8]) -> Result<()> {
    let parent = file_path.parent().context("无法获取目标文件的父目录")?;

    // 1. 确保目标文件的父目录存在
    fs::create_dir_all(parent).with_context(|| format!("{parent:?}创建失败"))?;

    // 1. 在目标目录创建唯一的临时文件
    let mut temp = Builder::new()
        .prefix(".crawler-")
        .suffix(".tmp")
        .tempfile_in(parent)
        .context("创建临时文件失败")?;

    // 2. 将完整内容写入临时文件
    temp.write_all(data).context("写入临时文件失败")?;

    // 3. 将文件数据和元数据同步到存储设备
    temp.as_file().sync_all().context("同步临时文件失败")?;

    // 4. 原子替换目标文件
    temp.persist(file_path)
        .map_err(|e| e.error)
        .context("替换目标文件失败")?;

    Ok(())
}

/// 异步版本：将阻塞文件操作放到专用线程池
pub async fn atomic_write<B>(file_path: &Path, data: B) -> Result<()>
where
    B: AsRef<[u8]> + Send + 'static,
{
    let file_path = file_path.to_path_buf();

    tokio::task::spawn_blocking(move || {
        atomic_write_sync(&file_path, data.as_ref())
            .with_context(|| format!("原子写入{file_path:?}失败"))
    })
    .await?
}
