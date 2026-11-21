//! 目前这个文件的定位属于顶层应用，没有也不需要对外面预留任何接口

use anyhow::{Context, Result, bail};
use futures::{StreamExt, stream};
use rust_crawler::api::Api;
use rust_crawler::data_structure::Cid;
use rust_crawler::data_structure::local::{AlbumInfo, DataJson, SongInfo};
use rust_crawler::path_container::PathContainer;
use rust_crawler::request::CLIENT;
use rust_crawler::{atomic_write, logger};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::fs;
use tokio::sync::Mutex;

/// 校验数据MD5一致性，并赋值校验通过的MD5值
///
/// 核心规则：
/// 1. 从响应头提取Content-MD5（base64编码），与接收数据的MD5（base64编码）对比；
/// 3. 校验失败/无Content-MD5头时返回false，全部成功返回true。
///
/// # 参数
/// - `server_md5_b64`: 从响应头中提取出的MD5；
/// - `received_data`: 待校验的二进制数据（本地文件/网络接收数据）。
///
/// # 返回值
/// 校验结果：true=一致，false=不一致/无Content-MD5头。
fn check_md5(server_md5_b64: &str, received_data: &[u8]) -> bool {
    // TODO: 需要做成流式解析
    unimplemented!()

    // 计算数据MD5并转为base64（与服务端格式对齐）
    // let computed_md5 = md5::compute(&received_data);
    // let computed_md5_b64 = STANDARD.encode(computed_md5.as_slice());
    // log::debug!("computed_md5_b64  {computed_md5_b64}");
    // log::debug!("  server_md5_b64  {server_md5_b64}");
    //
    // if computed_md5_b64 == server_md5_b64 {
    //     log::debug!("MD5 校验通过");
    //     true
    // } else {
    //     log::debug!("MD5 校验不通过");
    //     false
    // }
}

/// 单次下载尝试：处理核心下载逻辑 + MD5校验
///
/// 核心业务规则：
/// 1. 首次下载时若文件已存在，先校验本地文件MD5，一致则直接返回；
/// 2. 下载完成后必须校验MD5，失败则触发重试；
/// 3. 所有错误向上传播，由上层处理重试逻辑。
///
/// # 参数
/// - `url`: 下载链接（非空）；
/// - `file_path`: 文件保存路径；
/// - `attempt`: 当前重试次数（1=首次尝试）。
///
/// # 返回值
/// - Ok(())：下载/校验成功；
/// - Err(...)：下载/校验失败（触发上层重试）。
async fn try_download(
    url: &str,
    file_path: &Path,
    attempt: usize, // 重试次数（1为首次）
) -> Result<String> {
    let response = CLIENT.get(url).send().await?.error_for_status()?;

    // 提取并解析响应头中的Content-MD5（base64编码）
    let server_md5_b64 = match response
        .headers()
        .get("Content-MD5")
        .and_then(|value| value.to_str().ok())
    {
        Some(server_md5_b64) => server_md5_b64.to_string(),
        None => unimplemented!(), // TODO! 服务器没返回MD5??? 这种事情可能发生吗? 干脆直接丢个panic得了
    };

    // 有些时候因为各种原因，比如数据结构改变，json数据丢失了，可能会有些用？留着也不妨碍
    // 歌曲源文件+首次尝试+文件已存在：先校验本地文件MD5
    if file_path.exists() && attempt == 1 {
        // 本地文件MD5一致则无需重新下载
        if check_md5(&server_md5_b64, &fs::read(file_path).await?) {
            return Ok(server_md5_b64);
        }
    }

    // 消耗响应体获取数据
    let received_data = response.bytes().await?;

    // 歌曲源文件：校验下载数据的MD5，失败则返回错误触发重试
    if !check_md5(&server_md5_b64, &received_data) {
        bail!("MD5校验失败");
    }

    // 写入文件（所有校验通过/非歌曲文件走到这一步）
    atomic_write(file_path, received_data).await?;

    Ok(server_md5_b64)
}

/// 带重试机制的文件下载入口
///
/// 核心规则：
/// 1. URL为空直接返回失败；
/// 2. 要下载的文件如果存在也需要MD5校验（见try_download）；
/// 3. 重试机制：最多3次，每次间隔1秒，失败则返回。
///
/// # 参数
/// - `url`: 下载链接；
/// - `file_path`: 文件保存路径；
///
/// # 返回值
/// 下载结果：Ok(md5): 成功，Err: 失败（URL空/重试3次失败）。
async fn download_file(url: &str, file_path: &Path) -> Result<String> {
    if url.is_empty() {
        bail!("");
    }

    // 最多重试3次，间隔1秒
    for i in 1..=3 {
        if i > 1 {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }

        let result = try_download(&url, file_path, i).await;
        if result.is_ok() {
            return result;
        }
    }

    // TODO: 下载全部失败
    unimplemented!()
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
/// 1. 把之前的下载状态拿出来，判断是否完成；
/// 2. 通过api获取歌曲元数据（失败则记录日志并返回）；
/// 3. 下载歌曲和歌词，更新下载状态，但不写回；
/// 4. 把最新的data_json落盘。
///
/// # 参数
/// - `cid`: 歌曲唯一标识；
/// - `path`: 路径容器（管理源文件/歌词的保存目录）；
/// - `data_json`: 用于记录歌曲状态/元数据的JSON结构。
async fn download_song(cid: &Cid, path: &PathContainer, m_data_json: &Mutex<DataJson>) -> () {
    // 获取当前状态
    let (mut sources_md5, mut lyric_md5) = {
        // ============ 加锁 ============
        let data_json = m_data_json.lock().await;
        if data_json.is_song_complete(cid) {
            return;
        }
        data_json
            .song_status()
            .get(cid)
            .map_or_default(|s| (s.source.clone(), s.lyric.clone()))
        // ============ 释放锁 ============
    };

    // 获取歌曲元数据（失败则直接返回）
    let api_response = match Api::song(cid).await {
        Ok(song) => song,
        Err(e) => {
            log::error!("获取歌曲 {cid} 元数据失败: {e}");
            log::error!("下载失败");
            return;
        }
    };

    // 下载歌曲源文件
    if sources_md5.is_none() {
        let source_path = build_file_path(cid, &api_response.source_url, path.source());
        match download_file(&api_response.source_url, &source_path).await {
            Ok(md5) => sources_md5 = Some(md5),
            Err(_) => unimplemented!(), // TODO: 错误处理暂时还没想好
        }
    }

    // 下载歌词
    if lyric_md5.is_none()
        && let Some(url) = api_response.lyric_url.as_deref()
    {
        let lyric_path = build_file_path(cid, url, path.lyric());
        match download_file(url, &lyric_path).await {
            Ok(md5) => lyric_md5 = Some(md5),
            Err(_) => unimplemented!(), // TODO: 错误处理暂时还没想好
        }
    }

    // ============ 加锁 ============
    let mut data_json = m_data_json.lock().await;

    // 更新歌曲信息
    let song_info = data_json.song_info_mut().entry(cid.clone()).or_default();
    *song_info = SongInfo {
        name: api_response.name,
        artists: api_response.artists,
        album_cid: api_response.album_cid,
        lyric_fmt: api_response
            .lyric_url
            .as_deref()
            .map(get_fmt)
            .unwrap_or("")
            .to_string(),
        source_fmt: get_fmt(&api_response.source_url).to_string(),
        ..std::mem::take(song_info)
    };

    // 更新歌曲下载状态
    let song_status = data_json.song_status_mut().entry(cid.clone()).or_default();
    song_status.source = sources_md5;
    song_status.lyric = lyric_md5;

    // 保存状态到data.json（失败仅记录日志，不中断流程）
    if let Err(e) = data_json.save_to(path).await {
        log::error!("保存歌曲状态到data.json失败: {e}");
    }
    // ============ 释放锁 ============
}

/// 下载单张专辑（包含正方形封面+长方形封面cover_de）
///
/// 核心流程：
/// 1. 把之前的下载状态拿出来，判断是否完成；
/// 2. 通过api获取专辑元数据（失败则记录日志并返回）；
/// 3. 下载两种封面，更新下载状态，但不写回；
/// 4. 把最新的data_json落盘。
///
/// # 参数
/// - `cid`: 专辑唯一标识；
/// - `path`: 路径容器（管理正方形封面/长方形封面的保存目录）；
/// - `data_json`: 用于记录专辑状态/元数据的JSON结构。
async fn download_album(cid: &Cid, path: &PathContainer, m_data_json: &Mutex<DataJson>) -> () {
    // 获取当前状态
    let (mut cover_md5, mut cover_de_md5) = {
        // ============ 加锁 ============
        let data_json = m_data_json.lock().await;
        if data_json.is_album_complete(cid) {
            return;
        }
        data_json
            .album_status()
            .get(cid)
            .map_or_default(|a| (a.cover.clone(), a.cover_de.clone()))
        // ============ 解锁 ============
    };

    // 获取专辑元数据（失败则直接返回）
    let album_detail = match Api::album(cid).await {
        Ok(data) => data,
        Err(e) => {
            log::debug!("获取专辑元数据失败: {e}");
            log::error!("下载失败");
            return;
        }
    };

    // 下载正方形封面
    if cover_md5.is_none() {
        let cover_path = build_file_path(cid, &album_detail.cover_url, path.cover());
        cover_md5 = match download_file(&album_detail.cover_url, &cover_path).await {
            Ok(md5) => Some(md5),
            Err(_) => unimplemented!(), // TODO: 错误处理暂时还没想好
        };
    }

    // 下载长方形封面（cover_de）
    if cover_de_md5.is_none() {
        let cover_de_path = build_file_path(cid, &album_detail.cover_de_url, path.cover_de());
        cover_de_md5 = match download_file(&album_detail.cover_de_url, &cover_de_path).await {
            Ok(md5) => Some(md5),
            Err(_) => unimplemented!(), // TODO: 错误处理暂时还没想好
        };
    }

    // ============ 加锁 ============
    let mut data_json = m_data_json.lock().await;

    // 更新专辑元数据
    let album_info = data_json.album_info_mut().entry(cid.clone()).or_default();
    *album_info = AlbumInfo {
        name: album_detail.name,
        songs: album_detail.songs.iter().map(|x| x.cid.clone()).collect(),
        intro: album_detail.intro,
        belong: album_detail.belong,
        cover_fmt: get_fmt(&album_detail.cover_url).to_string(),
        cover_de_fmt: get_fmt(&album_detail.cover_de_url).to_string(),
    };

    // 更新下载状态
    let album_status = data_json.album_status_mut().entry(cid.clone()).or_default();
    album_status.cover = cover_md5;
    album_status.cover_de = cover_de_md5;

    // 保存状态到data.json（失败仅记录日志，不中断流程）
    if let Err(e) = data_json.save_to(path).await {
        log::error!("保存专辑状态到data.json失败: {e}");
    }
    // ============ 解锁 ============
}

/// 批量下载所有歌曲和专辑（核心入口函数）
///
/// 核心流程：
/// 1. 初始化路径容器（创建目录）和数据存储（读取data.json）；
/// 2. 获取所有歌曲/所有专辑的cid；
/// 3. 并发下载歌曲（源文件+歌词）和专辑（正方形封面+长方形封面）；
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
    let data = Mutex::new(DataJson::try_from(&path)?);

    // 并发获取SongList, AlbumList
    let (songs, albums) = tokio::try_join!(
        async { Api::all_song().await.context("获取歌曲cid列表失败") },
        async { Api::all_album().await.context("获取专辑cid列表失败") }
    )?;

    // 获取所有歌曲的cid
    let song_cids = songs
        .list
        .into_iter()
        .map(|song| song.cid)
        .collect::<Vec<_>>();

    // 获取所有专辑的cid
    let album_cids = albums
        .into_iter()
        .map(|album| album.cid)
        .collect::<Vec<_>>();

    tokio::join!(
        // jobs：下载所有的歌曲
        stream::iter(&song_cids).for_each_concurrent(3, |cid| download_song(cid, &path, &data)),
        // jobs：下载所有的专辑
        stream::iter(&album_cids).for_each_concurrent(6, |cid| download_album(cid, &path, &data))
    );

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

#[cfg(test)]
mod md5_tests {
    use anyhow::{Context, Result, ensure};
    use base64::{Engine, engine::general_purpose::STANDARD};
    use reqwest::{
        StatusCode,
        header::{ACCEPT_ENCODING, CONTENT_ENCODING, HeaderMap, RANGE},
    };
    use rust_crawler::{api::Api, request::CLIENT};

    fn header<'a>(headers: &'a HeaderMap, name: &str) -> Result<&'a str> {
        headers
            .get(name)
            .with_context(|| format!("缺少 {name}"))?
            .to_str()
            .with_context(|| format!("{name} 不是有效字符串"))
    }

    /// 读取 Content-MD5，转换为小写十六进制
    fn get_md5(headers: &HeaderMap) -> Result<String> {
        let value = header(headers, "content-md5")?;
        let bytes = STANDARD.decode(value)?;

        ensure!(bytes.len() == 16, "MD5 长度不正确");

        Ok(hex::encode(bytes))
    }

    /// 确认响应没有经过内容编码
    fn check_encoding(headers: &HeaderMap) -> Result<()> {
        if let Some(value) = headers.get(CONTENT_ENCODING) {
            ensure!(
                value.to_str()?.eq_ignore_ascii_case("identity"),
                "响应经过了内容编码"
            );
        }
        Ok(())
    }

    /// 测试指定资源的 200 / 206 响应
    async fn verify_resource(name: &str, url: &str) -> Result<()> {
        // 1. 普通 GET：只获取响应头，不下载完整文件
        let response = CLIENT
            .get(url)
            .header(ACCEPT_ENCODING, "identity")
            .send()
            .await?;

        ensure!(response.status() == StatusCode::OK, "{name}: 非 200");

        check_encoding(response.headers())?;

        let total = header(response.headers(), "content-length")?.parse::<u64>()?;

        ensure!(total > 0, "{name}: 文件长度为 0");

        let full_md5 = get_md5(response.headers())?;

        let full_etag = response
            .headers()
            .get("etag")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("-")
            .to_string();

        drop(response);

        // 2. Range 请求：只下载最多 100 字节
        let start = if total > 100 { 100 } else { 0 };
        let end = (start + 99).min(total - 1);

        let response = CLIENT
            .get(url)
            .header(ACCEPT_ENCODING, "identity")
            .header(RANGE, format!("bytes={start}-{end}"))
            .send()
            .await?;

        ensure!(
            response.status() == StatusCode::PARTIAL_CONTENT,
            "{name}: Range 请求没有返回 206"
        );

        check_encoding(response.headers())?;

        // 3. 对比完整文件 MD5
        let partial_md5 = get_md5(response.headers())?;

        ensure!(
            full_md5 == partial_md5,
            "{name}: 200 和 206 的 Content-MD5 不一致"
        );

        // 4. 验证 Content-Range
        let content_range = header(response.headers(), "content-range")?;

        let expected_range = format!("bytes {start}-{end}/{total}");

        ensure!(
            content_range == expected_range,
            "{name}: Content-Range 不匹配"
        );

        // 5. 验证分片长度
        let expected_length = end - start + 1;

        let content_length = header(response.headers(), "content-length")?.parse::<u64>()?;

        ensure!(
            content_length == expected_length,
            "{name}: Content-Length 不匹配"
        );

        let body = response.bytes().await?;

        ensure!(
            body.len() as u64 == expected_length,
            "{name}: 实际接收字节数不匹配"
        );

        println!("------------------------------");
        println!("资源: {name}");
        println!("文件大小: {total}");
        println!("完整 MD5: {full_md5}");
        println!("ETag: {full_etag}");
        println!("Range: {expected_range}");
        println!("结果: PASS");

        Ok(())
    }

    /// 测试四种文件的 MD5 和 Range 支持情况
    #[tokio::test]
    async fn verify_all_file_headers() -> Result<()> {
        // 歌曲及歌词
        let cid = "125042".to_string();
        let song = Api::song(&cid).await?;

        verify_resource("歌曲源文件", &song.source_url).await?;

        let lyric_url = song.lyric_url.as_deref().context("测试歌曲没有歌词")?;

        verify_resource("歌词", lyric_url).await?;

        // 从列表获取一张专辑
        let album_cid = Api::all_album()
            .await?
            .into_iter()
            .next()
            .context("专辑列表为空")?
            .cid;

        let album = Api::album(&album_cid).await?;

        verify_resource("正方形封面", &album.cover_url).await?;
        verify_resource("长方形封面", &album.cover_de_url).await?;

        Ok(())
    }

    /// 真正下载歌词的两个分片，并计算完整 MD5
    #[tokio::test]
    async fn verify_lyric_resume_md5() -> Result<()> {
        let cid = "125042".to_string();
        let song = Api::song(&cid).await?;

        let url = song.lyric_url.as_deref().context("没有歌词 URL")?;

        // 第一段：前 100 字节
        let response = CLIENT
            .get(url)
            .header(ACCEPT_ENCODING, "identity")
            .header(RANGE, "bytes=0-99")
            .send()
            .await?;

        ensure!(
            response.status() == StatusCode::PARTIAL_CONTENT,
            "第一段没有返回 206"
        );

        check_encoding(response.headers())?;

        let expected_md5 = get_md5(response.headers())?;

        let range = header(response.headers(), "content-range")?;
        let (prefix, total_str) = range.split_once('/').context("Content-Range 格式错误")?;

        ensure!(prefix == "bytes 0-99", "第一段范围不正确");

        let total = total_str.parse::<u64>()?;
        ensure!(total > 100, "歌词长度不足 101 字节");

        let first = response.bytes().await?;
        ensure!(first.len() == 100, "第一段长度错误");

        // 第二段：从第 100 字节开始下载到末尾
        let mut response = CLIENT
            .get(url)
            .header(ACCEPT_ENCODING, "identity")
            .header(RANGE, "bytes=100-")
            .send()
            .await?;

        ensure!(
            response.status() == StatusCode::PARTIAL_CONTENT,
            "第二段没有返回 206"
        );

        check_encoding(response.headers())?;

        ensure!(
            get_md5(response.headers())? == expected_md5,
            "两段请求的 MD5 不一致"
        );

        let expected_range = format!("bytes 100-{}/{total}", total - 1);

        ensure!(
            header(response.headers(), "content-range")? == expected_range,
            "第二段范围不正确"
        );

        // 模拟流式接收和增量 MD5 计算
        let mut context = md5::Context::new();
        context.consume(first.as_ref());

        let mut received = first.len() as u64;

        while let Some(chunk) = response.chunk().await? {
            context.consume(chunk.as_ref());
            received += chunk.len() as u64;
        }

        ensure!(received == total, "拼接后文件长度错误");

        let actual_md5 = hex::encode(context.finalize().0);

        ensure!(actual_md5 == expected_md5, "拼接后的完整 MD5 校验失败");

        println!("------------------------------");
        println!("断点续传测试");
        println!("总大小: {total}");
        println!("服务器 MD5: {expected_md5}");
        println!("实际 MD5: {actual_md5}");
        println!("结果: PASS");

        Ok(())
    }
}
