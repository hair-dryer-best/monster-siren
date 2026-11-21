//! 目前这个文件的定位属于顶层应用，没有对外面预留任何接口

use anyhow::{Context, Result, bail};
use base64::Engine;
use base64::engine::general_purpose;
use reqwest::header::{HeaderMap, HeaderValue};
use rust_crawler::api::Api;
use rust_crawler::data_structure::Cid;
use rust_crawler::data_structure::local::{AlbumInfo, DataJson, SongInfo};
use rust_crawler::{atomic_write, logger};
use rust_crawler::path_container::PathContainer;
use rust_crawler::request::CLIENT;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::fs;

/// 校验数据MD5一致性，并赋值校验通过的MD5值
///
/// 核心规则：
/// 1. 从响应头提取Content-MD5（base64编码），与接收数据的MD5（base64编码）对比；
/// 2. 校验通过时，将MD5值转为十六进制字符串并赋值给传入的可变参数；
/// 3. 校验失败/无Content-MD5头时返回false。
///
/// # 参数
/// - `md5`: 输出参数，校验通过时会被赋值为十六进制格式的MD5字符串；
/// - `headers`: 响应头，从中提取Content-MD5字段；
/// - `received_data`: 待校验的二进制数据（本地文件/网络接收数据）。
///
/// # 返回值
/// 校验结果：true=一致，false=不一致/无Content-MD5头。
fn check_md5(md5: &mut String, headers: &HeaderMap<HeaderValue>, received_data: &Vec<u8>) -> bool {
    // 提取并解析响应头中的Content-MD5（base64编码）
    let server_md5_b64 = match headers
        .get("Content-MD5")
        .and_then(|value| value.to_str().ok())
        .map(|s| s.to_string())
    {
        None => return false,
        Some(server_md5_b64) => server_md5_b64,
    };

    // 计算数据MD5并转为base64（与服务端格式对齐）
    let computed_md5 = md5::compute(&received_data);
    let computed_md5_b64 = general_purpose::STANDARD.encode(computed_md5.as_slice());
    log::debug!("computed_md5_b64  {computed_md5_b64}");
    log::debug!("  server_md5_b64  {server_md5_b64}");

    if computed_md5_b64 == server_md5_b64 {
        log::debug!("MD5 校验通过");
        *md5 = hex::encode(computed_md5.0);
        true
    } else {
        log::debug!("MD5 校验不通过");
        false
    }
}

/// 单次下载尝试：处理核心下载逻辑 + MD5校验
///
/// 核心业务规则：
/// 1. 歌曲源文件：首次下载时若文件已存在，先校验本地文件MD5，一致则直接返回；
/// 2. 歌曲源文件：下载完成后必须校验MD5，失败则触发重试；
/// 3. 非歌曲文件（如歌词/封面）：无需MD5校验，完整接收数据即成功；
/// 4. 所有错误向上传播，由上层处理重试逻辑。
///
/// # 参数
/// - `url`: 下载链接（非空）；
/// - `file_path`: 文件保存路径；
/// - `md5`: 仅歌曲源文件需传入（Some），用于MD5校验和赋值；非歌曲文件传None；
/// - `attempt`: 当前重试次数（1=首次尝试）。
///
/// # 返回值
/// - Ok(())：下载/校验成功；
/// - Err(...)：下载/校验失败（触发上层重试）。
async fn try_download(
    url: &str,
    file_path: &Path,
    md5: &mut Option<&mut String>,
    attempt: usize, // 重试次数（1为首次）
) -> Result<()> {
    let response = CLIENT.get(url).send().await?.error_for_status()?;

    // 先提取响应头（消耗response前必须提取，否则会被消耗）
    let headers = response.headers().clone();

    // 歌曲源文件+首次尝试+文件已存在：先校验本地文件MD5
    if let Some(md5) = md5
        && file_path.exists()
        && attempt == 1
    {
        log::info!("文件已存在，读取本地文件进行MD5校验");
        // 本地文件MD5一致则无需重新下载
        if check_md5(md5, &headers, &fs::read(file_path).await?) {
            return Ok(());
        }
    }

    // 消耗响应体获取数据
    let received_data = response.bytes().await?.to_vec();

    // 歌曲源文件：校验下载数据的MD5，失败则返回错误触发重试
    if let Some(md5) = md5
        && !check_md5(md5, &headers, &received_data)
    {
        bail!("MD5校验失败");
    }

    // 写入文件（所有校验通过/非歌曲文件走到这一步）
    atomic_write(file_path, received_data).await?;
    log::info!("文件保存成功");

    Ok(())
}

/// 带重试机制的文件下载入口
///
/// 核心规则：
/// 1. URL为空直接返回失败；
/// 2. 非歌曲文件：已存在则直接返回成功；
/// 3. 歌曲文件：即使存在也需走MD5校验逻辑（见try_download）；
/// 4. 重试机制：最多3次，每次间隔1秒，失败则返回false。
///
/// # 参数
/// - `url`: 下载链接；
/// - `file_path`: 文件保存路径；
/// - `md5`: 仅歌曲源文件需传入（Some），用于MD5校验；非歌曲文件传None。
///
/// # 返回值
/// 下载结果：true=成功，false=失败（URL空/重试3次失败）。
async fn download_file(url: &str, file_path: &Path, md5: &mut Option<&mut String>) -> bool {
    if url.is_empty() {
        log::error!("下载失败：URL 为空");
        return false;
    }

    // 非歌曲文件：已存在则无需下载
    if file_path.exists() && md5.is_none() {
        log::info!("文件已存在，无需下载");
        return true;
    }

    // 最多重试3次，间隔1秒
    for i in 1..=3 {
        if i > 1 {
            tokio::time::sleep(Duration::from_secs(1)).await;
            log::info!("第 {i} 次重试下载");
        }

        match try_download(&url, file_path, md5, i).await {
            Ok(_) => {
                log::info!("下载成功");
                return true;
            }
            Err(e) => {
                log::error!("第 {i} 次下载失败: {e}");
            }
        }
    }

    log::error!("下载失败，已重试3次");
    false
}

/// 从URL提取文件后缀（取最后3个字符）
///
/// 示例："https://xxx/123.mp3" → "mp3"，空URL/长度<3返回空字符串。
///
/// # 参数
/// - `url`: 待提取后缀的URL。
///
/// # 返回值
/// 3位字符串后缀（不足3位则返回剩余全部）。
fn get_fmt(url: &str) -> &str {
    &url[url.len().saturating_sub(3)..]
}

/// 构建文件保存路径：父目录/[cid].[后缀]
///
/// # 参数
/// - `cid`: 唯一标识（歌曲/专辑cid）；
/// - `url`: 下载链接（用于提取后缀）；
/// - `parent`: 父目录路径。
///
/// # 返回值
/// 完整的文件保存路径（PathBuf）。
fn build_file_path(cid: &Cid, url: &str, parent: &Path) -> PathBuf {
    let fmt = get_fmt(url);
    let file_name = format!("{cid}.{fmt}");
    parent.join(file_name)
}

/// 下载单首歌曲（包含源文件+歌词）
///
/// 核心流程：
/// 1. 跳过已完成下载的歌曲；
/// 2. 获取歌曲元数据（失败则记录日志并返回）；
/// 3. 保存歌曲元数据到data_json；
/// 4. 下载歌曲源文件（带MD5校验）+ 歌词（无MD5校验）；
/// 5. 更新下载状态并保存到data.json。
///
/// # 参数
/// - `cid`: 歌曲唯一标识；
/// - `path`: 路径容器（管理源文件/歌词的保存目录）；
/// - `data_json`: 用于记录歌曲状态/元数据的JSON结构。
async fn download_song(cid: &Cid, path: &PathContainer, data_json: &mut DataJson) -> () {
    let song_status = data_json.song_status_mut().entry(cid.clone()).or_default();

    // 跳过已完成下载的歌曲
    if song_status.mission_accomplished {
        log::info!("歌曲已完成下载，跳过");
        return;
    }

    // 获取歌曲元数据（失败则直接返回）
    log::debug!("获取歌曲元数据");
    let data = match Api::song(cid).await {
        Ok(data) => data,
        Err(e) => {
            log::debug!("获取歌曲元数据失败: {e}");
            log::info!("下载失败");
            return;
        }
    };

    // 保存歌曲元数据（复用原有字段，仅更新核心信息）
    {
        let song_info = data_json.song_info_mut().entry(cid.clone()).or_default();
        *song_info = SongInfo {
            name: data.name,
            artists: data.artists,
            album_cid: data.album_cid,
            lyric_fmt: data
                .lyric_url
                .as_ref()
                .map_or(String::new(), |url| get_fmt(url).to_string()),
            source_fmt: get_fmt(&data.source_url).to_string(),
            ..std::mem::take(song_info)
        };
    }

    // 重新获取状态（避免作用域导致的借用冲突）
    let song_status = data_json.song_status_mut().entry(cid.clone()).or_default();

    // 下载歌曲源文件（带MD5校验）
    {
        log::info!("--------------------");
        if song_status.source {
            log::info!("歌曲源文件已下载");
        } else {
            log::info!("下载歌曲源文件");
            let mut md5 = Some(&mut song_status.source_md5);
            let source_path = build_file_path(cid, &data.source_url, path.source());
            song_status.source = download_file(&data.source_url, &source_path, &mut md5).await;
        }
    }

    // 下载歌词（无MD5校验）
    log::info!("--------------------");
    if song_status.lyric {
        log::info!("歌词已下载");
    } else if data.lyric_url.is_none() {
        log::info!("无歌词，跳过");
    } else if let Some(lyric_url) = &data.lyric_url {
        log::info!("下载歌词");
        let lyric_path = build_file_path(cid, lyric_url, path.lyric());
        song_status.lyric = download_file(lyric_url, &lyric_path, &mut None).await;
    }

    // 更新下载完成状态：无歌词时仅需源文件完成，有歌词时需两者都完成
    song_status.mission_accomplished = match data.lyric_url {
        None => song_status.source,
        Some(_) => song_status.source && song_status.lyric,
    };

    // 保存状态到data.json（失败仅记录日志，不中断流程）
    if let Err(e) = data_json.save_to(path) {
        log::error!("保存歌曲状态到data.json失败: {e}");
    }
}

/// 下载单张专辑（包含正方形封面+长方形封面cover_de）
///
/// 核心流程：
/// 1. 跳过已完成下载的专辑；
/// 2. 获取专辑元数据（失败则记录日志并返回）；
/// 3. 保存专辑元数据到DataJson；
/// 4. 下载正方形封面+长方形封面（均无MD5校验）；
/// 5. 更新下载状态并保存到data.json。
///
/// # 参数
/// - `cid`: 专辑唯一标识；
/// - `path`: 路径容器（管理正方形封面/长方形封面的保存目录）；
/// - `data_json`: 用于记录专辑状态/元数据的JSON结构。
async fn download_album(cid: &Cid, path: &PathContainer, data_json: &mut DataJson) -> () {
    let album_status = data_json.album_status_mut().entry(cid.clone()).or_default();

    // 跳过已完成下载的专辑
    if album_status.mission_accomplished {
        log::info!("专辑已完成下载，跳过");
        return;
    }

    // 获取专辑元数据（失败则直接返回）
    log::debug!("获取专辑元数据");
    let data = match Api::album(cid).await {
        Ok(data) => data,
        Err(e) => {
            log::debug!("获取专辑元数据失败: {e}");
            log::error!("下载失败");
            return;
        }
    };

    // 保存专辑元数据
    {
        let album_info = data_json.album_info_mut().entry(cid.clone()).or_default();
        *album_info = AlbumInfo {
            name: data.name,
            songs: data.songs.iter().map(|x| x.cid.clone()).collect(),
            intro: data.intro,
            belong: data.belong,
            cover_fmt: get_fmt(&data.cover_url).to_string(),
            cover_de_fmt: get_fmt(&data.cover_de_url).to_string(),
        };
    }

    // 重新获取状态（避免作用域导致的借用冲突）
    let album_status = data_json.album_status_mut().entry(cid.clone()).or_default();

    // 下载正方形封面
    log::info!("--------------------");
    if album_status.cover {
        log::info!("正方形封面已下载");
    } else {
        log::info!("下载正方形封面");
        let cover_path = build_file_path(cid, &data.cover_url, path.cover());
        album_status.cover = download_file(&data.cover_url, &cover_path, &mut None).await;
    }

    // 下载长方形封面（cover_de）
    log::info!("--------------------");
    if album_status.cover_de {
        log::info!("长方形封面已下载");
    } else {
        log::info!("下载长方形封面");
        let cover_de_path = build_file_path(cid, &data.cover_de_url, path.cover_de());
        album_status.cover_de = download_file(&data.cover_de_url, &cover_de_path, &mut None).await;
    }

    // 更新下载完成状态：正方形封面+长方形封面都完成
    album_status.mission_accomplished = album_status.cover && album_status.cover_de;

    // 保存状态到data.json（失败仅记录日志，不中断流程）
    if let Err(e) = data_json.save_to(path) {
        log::error!("保存专辑状态到data.json失败: {e}");
    }
}

/// 批量下载所有歌曲和专辑（核心入口函数）
///
/// 核心流程：
/// 1. 初始化路径容器（创建目录）和数据存储（读取data.json）；
/// 2. 获取所有歌曲/所有专辑的cid；
/// 3. 逐一下载歌曲（源文件+歌词）和专辑（正方形封面+长方形封面）；
/// 4. 全程记录下载进度和状态。
///
/// # 参数
/// - `root`: 根目录路径（所有文件的保存根目录）。
///
/// # 返回值
/// - Ok(())：整体流程执行完成（单个文件失败不影响整体）；
/// - Err(...)：初始化失败（路径/数据读取错误）。
pub async fn download(root: &str) -> Result<()> {
    log::info!("根目录: {root}");

    // 初始化路径容器（创建必要目录）
    let path = PathContainer::from_root(root)?;

    // 初始化数据存储（读取/创建data.json）
    let mut data = DataJson::try_from(&path)?;

    // 获取所有歌曲的cid
    let song_cids = Api::all_song()
        .await
        .context("获取歌曲cid列表失败")?
        .list
        .into_iter()
        .map(|song| song.cid)
        .collect::<Vec<_>>();

    // 获取所有专辑的cid
    let album_cids = Api::all_album()
        .await
        .context("获取专辑cid列表失败")?
        .into_iter()
        .map(|album| album.cid)
        .collect::<Vec<_>>();

    // 下载所有的歌曲
    let song_count = song_cids.len();
    for (i, cid) in song_cids.iter().enumerate() {
        log::info!("=======================================");
        log::info!("下载歌曲 {}/{}: {}", i + 1, song_count, cid);
        download_song(&cid, &path, &mut data).await;
    }

    // 下载所有的专辑
    let album_count = album_cids.len();
    for (i, cid) in album_cids.iter().enumerate() {
        log::info!("========================================");
        log::info!("下载专辑 {}/{}: {}", i + 1, album_count, cid);
        download_album(&cid, &path, &mut data).await;
    }

    Ok(())
}

#[tokio::main]
async fn main() -> () {
    if let Err(e) = logger::init(log::Level::Debug) {
        eprintln!("日志初始化失败: {}", e);
        return;
    }

    // let root = r"D:\多媒体文件\音乐\test";
    // let root = r"D:\多媒体文件\音乐\";
    let root = r"C:\";
    if let Err(e) = download(root).await {
        log::error!("发生错误：{e}");
        return;
    }
}
