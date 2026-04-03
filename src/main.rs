mod api;
mod data_structure;
mod downloader;
mod error;
mod logger;
mod path_container;
mod request;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    logger::init(log::Level::Debug)?;

    // let root = r"D:\多媒体文件\音乐\test";
    let root = r"D:\多媒体文件\音乐\";
    let path = path_container::PathContainer::from_root(root)?;
    let like = data_structure::local::LikeJson::try_from(&path)?;
    log::debug!("{like:?}");
    if let Err(e) = downloader::download(root).await {
        log::error!("发生错误：{e}");
        return Err(e);
    }
    Ok(())
}
