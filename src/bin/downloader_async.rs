//! 目前这个文件的定位属于顶层应用，没有也不需要对外面预留任何接口

use anyhow::{Context, Result, bail, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use futures::{StreamExt, stream};
use reqwest::header::{ACCEPT_ENCODING, CONTENT_ENCODING, CONTENT_LENGTH, HeaderMap, RANGE};
use reqwest::{Response, StatusCode};
use rust_crawler::api::Api;
use rust_crawler::data_structure::Cid;
use rust_crawler::data_structure::local::{AlbumInfo, DataJson, SongInfo};
use rust_crawler::path_container::PathContainer;
use rust_crawler::request::CLIENT;
use rust_crawler::{atomic_write, logger};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::fs::{self, OpenOptions};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::Mutex;

/// 断点续传时保存的远程文件信息。
///
/// MD5 使用小写十六进制；total_size 是远程文件的完整字节数。
/// MD5 上下文不写入磁盘，恢复时会重新读取 .part 文件并计算。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PartialDownloadMeta {
    expected_md5: String,
    total_size: u64,
}

/// HTTP Content-Range 中描述的字节区间。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ContentRange {
    start: u64,
    end: u64,
    total: u64,
}

/// 在原文件名后追加后缀，避免对非 UTF-8 路径进行字符串转换。
fn append_path_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut path = path.as_os_str().to_os_string();
    path.push(suffix);
    PathBuf::from(path)
}

/// 根据正式文件路径生成临时下载文件路径。
fn partial_file_path(file_path: &Path) -> PathBuf {
    append_path_suffix(file_path, ".part")
}

/// 根据正式文件路径生成临时元数据文件路径。
fn partial_meta_path(file_path: &Path) -> PathBuf {
    append_path_suffix(&partial_file_path(file_path), ".json")
}

fn is_valid_md5_hex(value: &str) -> bool {
    value.len() == 32 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// 从磁盘读取续传元数据。
///
/// 文件不存在时返回 None；内容损坏或 MD5 格式错误时返回错误，
/// 调用者可以清理这组临时文件并重新开始下载。
async fn load_partial_meta(meta_path: &Path) -> Result<Option<PartialDownloadMeta>> {
    if !fs::try_exists(meta_path).await? {
        return Ok(None);
    }

    let content = fs::read_to_string(meta_path)
        .await
        .with_context(|| format!("读取续传元数据 {} 失败", meta_path.display()))?;
    let mut meta: PartialDownloadMeta = serde_json::from_str(&content)
        .with_context(|| format!("解析续传元数据 {} 失败", meta_path.display()))?;

    ensure!(
        is_valid_md5_hex(&meta.expected_md5),
        "续传元数据中的 MD5 格式错误: {}",
        meta_path.display()
    );
    meta.expected_md5.make_ascii_lowercase();

    Ok(Some(meta))
}

/// 原子保存续传元数据，避免程序中断时留下半截 JSON。
async fn save_partial_meta(meta_path: &Path, meta: &PartialDownloadMeta) -> Result<()> {
    let content = serde_json::to_vec_pretty(meta).context("序列化续传元数据失败")?;
    atomic_write(meta_path, content)
        .await
        .with_context(|| format!("保存续传元数据 {} 失败", meta_path.display()))
}

/// 解析 Content-MD5，并转换为小写十六进制字符串。
fn parse_content_md5(headers: &HeaderMap) -> Result<String> {
    let value = headers
        .get("content-md5")
        .context("服务器响应缺少 Content-MD5")?
        .to_str()
        .context("Content-MD5 不是有效字符串")?;
    let bytes = STANDARD
        .decode(value)
        .context("Content-MD5 不是有效的 Base64")?;

    ensure!(bytes.len() == 16, "Content-MD5 解码后不是 16 字节");
    Ok(hex::encode(bytes))
}

/// 解析形如 `bytes 100-199/1000` 的 Content-Range。
fn parse_content_range(headers: &HeaderMap) -> Result<ContentRange> {
    let value = headers
        .get("content-range")
        .context("206 响应缺少 Content-Range")?
        .to_str()
        .context("Content-Range 不是有效字符串")?;
    let value = value
        .strip_prefix("bytes ")
        .context("Content-Range 不以 bytes 开头")?;
    let (range, total) = value.split_once('/').context("Content-Range 缺少总长度")?;
    let (start, end) = range
        .split_once('-')
        .context("Content-Range 缺少起止位置")?;

    let parsed = ContentRange {
        start: start.parse().context("Content-Range 起始位置无效")?,
        end: end.parse().context("Content-Range 结束位置无效")?,
        total: total.parse().context("Content-Range 总长度无效")?,
    };

    ensure!(parsed.start <= parsed.end, "Content-Range 起止位置颠倒");
    ensure!(parsed.end < parsed.total, "Content-Range 超出文件总长度");
    Ok(parsed)
}

/// Range 下载要求 HTTP 响应字节与本地文件字节一一对应。
fn check_identity_encoding(headers: &HeaderMap) -> Result<()> {
    if let Some(value) = headers.get(CONTENT_ENCODING) {
        ensure!(
            value.to_str()?.eq_ignore_ascii_case("identity"),
            "服务器返回了非 identity 的 Content-Encoding，不能安全续传"
        );
    }
    Ok(())
}

fn parse_full_response_meta(response: &Response) -> Result<PartialDownloadMeta> {
    ensure!(
        response.status() == StatusCode::OK,
        "完整下载请求预期返回 200，实际为 {}",
        response.status()
    );
    check_identity_encoding(response.headers())?;

    let total_size = response
        .headers()
        .get(CONTENT_LENGTH)
        .context("完整下载响应缺少 Content-Length")?
        .to_str()
        .context("Content-Length 不是有效字符串")?
        .parse::<u64>()
        .context("Content-Length 不是有效的字节数")?;

    Ok(PartialDownloadMeta {
        expected_md5: parse_content_md5(response.headers())?,
        total_size,
    })
}

fn parse_partial_response_meta(response: &Response) -> Result<(PartialDownloadMeta, ContentRange)> {
    ensure!(
        response.status() == StatusCode::PARTIAL_CONTENT,
        "续传响应预期返回 206，实际为 {}",
        response.status()
    );
    check_identity_encoding(response.headers())?;

    let range = parse_content_range(response.headers())?;
    let segment_size = range.end - range.start + 1;

    if let Some(content_length) = response.headers().get(CONTENT_LENGTH) {
        let content_length = content_length
            .to_str()
            .context("Content-Length 不是有效字符串")?
            .parse::<u64>()
            .context("Content-Length 不是有效的字节数")?;
        ensure!(
            content_length == segment_size,
            "Content-Length 与 Content-Range 描述的分段长度不一致"
        );
    }

    Ok((
        PartialDownloadMeta {
            expected_md5: parse_content_md5(response.headers())?,
            total_size: range.total,
        },
        range,
    ))
}

/// 重新读取 .part 文件并重建 MD5 上下文。
///
/// 使用固定大小缓冲区，不会把整个文件载入内存。
async fn hash_partial_file(part_path: &Path) -> Result<(md5::Context, u64)> {
    let mut file = fs::File::open(part_path)
        .await
        .with_context(|| format!("打开临时文件 {} 失败", part_path.display()))?;
    let mut hasher = md5::Context::new();
    let mut buffer = vec![0u8; 256 * 1024];
    let mut total = 0u64;

    loop {
        let bytes_read = file
            .read(&mut buffer)
            .await
            .with_context(|| format!("读取临时文件 {} 失败", part_path.display()))?;
        if bytes_read == 0 {
            break;
        }

        hasher.consume(&buffer[..bytes_read]);
        total = total
            .checked_add(bytes_read as u64)
            .context("临时文件长度溢出")?;
    }

    Ok((hasher, total))
}

/// 将 HTTP 响应体分块写入 .part，并同步更新 MD5 上下文。
///
/// 网络中断或写入失败时，尽可能 flush/sync 已写入的数据，供下次恢复。
async fn stream_response_to_part(
    response: Response,
    part_path: &Path,
    append: bool,
    hasher: &mut md5::Context,
) -> Result<u64> {
    let mut options = OpenOptions::new();
    options.create(true).write(true);
    if append {
        options.append(true);
    } else {
        options.truncate(true);
    }

    let mut file = options
        .open(part_path)
        .await
        .with_context(|| format!("打开临时文件 {} 失败", part_path.display()))?;
    let mut response = response;
    let mut received = 0u64;
    let mut stream_error = None;

    loop {
        let chunk = match response.chunk().await {
            Ok(Some(chunk)) => chunk,
            Ok(None) => break,
            Err(error) => {
                stream_error = Some(anyhow::Error::new(error).context("接收 HTTP 下载数据失败"));
                break;
            }
        };

        if let Err(error) = file.write_all(&chunk).await {
            stream_error = Some(
                anyhow::Error::new(error)
                    .context(format!("写入临时文件 {} 失败", part_path.display())),
            );
            break;
        }

        hasher.consume(chunk.as_ref());
        match received.checked_add(chunk.len() as u64) {
            Some(total) => received = total,
            None => {
                stream_error = Some(anyhow::anyhow!("本次接收字节数溢出"));
                break;
            }
        }
    }

    // 即使网络中断，也尽量让已经写入的字节落到文件系统。
    let flush_result = file.flush().await;
    let sync_result = file.sync_data().await;

    if let Some(error) = stream_error {
        if let Err(flush_error) = flush_result {
            log::warn!("flush 临时文件失败: {flush_error}");
        }
        if let Err(sync_error) = sync_result {
            log::warn!("同步临时文件失败: {sync_error}");
        }
        return Err(error).context("下载中断；已尽可能保留当前已写入的数据");
    }

    flush_result.context("刷新临时文件失败")?;
    sync_result.context("同步临时文件失败")?;
    Ok(received)
}

async fn remove_file_if_exists(path: &Path) -> Result<()> {
    match fs::remove_file(path).await {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).with_context(|| format!("删除文件 {} 失败", path.display())),
    }
}

/// 清理无效的部分下载及其元数据。
async fn reset_partial_download(part_path: &Path, meta_path: &Path) -> Result<()> {
    remove_file_if_exists(part_path).await?;
    remove_file_if_exists(meta_path).await?;
    Ok(())
}

/// 将已通过长度和 MD5 校验的 .part 文件提升为正式文件。
async fn finalize_partial_file(part_path: &Path, file_path: &Path, meta_path: &Path) -> Result<()> {
    // 同一目录内先直接 rename：在支持覆盖的系统上保持原子替换。
    // Windows 若因目标文件已存在而失败，再移除旧目标并重试；.part 在成功前始终保留。
    if let Err(rename_error) = fs::rename(part_path, file_path).await {
        if !fs::try_exists(part_path).await? || !fs::try_exists(file_path).await? {
            return Err(rename_error).with_context(|| {
                format!(
                    "将临时文件 {} 移动到 {} 失败",
                    part_path.display(),
                    file_path.display()
                )
            });
        }

        remove_file_if_exists(file_path).await?;
        fs::rename(part_path, file_path).await.with_context(|| {
            format!(
                "移除旧目标后，仍无法将临时文件 {} 移动到 {}",
                part_path.display(),
                file_path.display()
            )
        })?;
    }

    if let Err(error) = remove_file_if_exists(meta_path).await {
        // 正式文件已经就位，元数据清理失败不应导致重复下载。
        log::warn!("清理续传元数据失败: {error:#}");
    }
    Ok(())
}

async fn send_download_request(url: &str, range_start: Option<u64>) -> Result<Response> {
    let mut request = CLIENT.get(url).header(ACCEPT_ENCODING, "identity");
    if let Some(start) = range_start {
        request = request.header(RANGE, format!("bytes={start}-"));
    }
    request.send().await.context("发送文件下载请求失败")
}

/// 单次下载尝试：支持 Range 续传、流式写入和增量 MD5 校验。
///
/// DataJson 不负责记录中间进度；中断进度只保存在 .part 和 .part.json 中。
async fn try_download(url: &str, file_path: &Path) -> Result<String> {
    let part_path = partial_file_path(file_path);
    let meta_path = partial_meta_path(file_path);

    let part_exists = fs::try_exists(&part_path).await?;
    let mut stored_meta = match load_partial_meta(&meta_path).await {
        Ok(meta) => meta,
        Err(error) => {
            log::warn!("续传元数据不可用，将重新下载: {error:#}");
            reset_partial_download(&part_path, &meta_path).await?;
            None
        }
    };

    // .part 和 .part.json 必须成对存在，否则无法确认已有字节属于哪个远程文件。
    if part_exists != stored_meta.is_some() {
        reset_partial_download(&part_path, &meta_path).await?;
        stored_meta = None;
    }

    let mut offset = 0u64;
    let mut hasher = md5::Context::new();

    if let Some(meta) = stored_meta.as_ref() {
        let (partial_hasher, partial_size) = hash_partial_file(&part_path).await?;

        if partial_size > meta.total_size {
            log::warn!("临时文件大于服务器记录的总长度，清理后重新下载");
            reset_partial_download(&part_path, &meta_path).await?;
            stored_meta = None;
        } else if partial_size == meta.total_size {
            let actual_md5 = hex::encode(partial_hasher.finalize().0);
            if actual_md5 == meta.expected_md5 {
                finalize_partial_file(&part_path, file_path, &meta_path).await?;
                return Ok(meta.expected_md5.clone());
            }

            log::warn!("完整 .part 文件的 MD5 不匹配，清理后重新下载");
            reset_partial_download(&part_path, &meta_path).await?;
            stored_meta = None;
        } else {
            offset = partial_size;
            hasher = partial_hasher;
        }
    }

    let mut response = send_download_request(url, (offset > 0).then_some(offset)).await?;
    let mut append = false;
    let expected_body_size: u64;
    let active_meta: Option<PartialDownloadMeta>;

    if offset > 0 {
        match response.status() {
            StatusCode::PARTIAL_CONTENT => {
                let resume_info = match parse_partial_response_meta(&response) {
                    Ok((response_meta, range))
                        if range.start == offset
                            && stored_meta.as_ref() == Some(&response_meta) =>
                    {
                        Some((response_meta, range))
                    }
                    Ok(_) => {
                        log::warn!("服务器返回的 Range 起点或资源元数据发生变化，将从头下载");
                        None
                    }
                    Err(error) => {
                        log::warn!("无法验证 206 响应，将从头下载: {error:#}");
                        None
                    }
                };

                if let Some((response_meta, range)) = resume_info {
                    append = true;
                    expected_body_size = range.end - range.start + 1;
                    active_meta = Some(response_meta);
                } else {
                    // 资源版本变化或 206 响应不完整/无效：丢弃旧部分，完整重下。
                    drop(response);
                    response = send_download_request(url, None).await?;
                    let meta = parse_full_response_meta(&response)?;
                    reset_partial_download(&part_path, &meta_path).await?;
                    hasher = md5::Context::new();
                    expected_body_size = meta.total_size;
                    save_partial_meta(&meta_path, &meta).await?;
                    active_meta = Some(meta);
                }
            }
            StatusCode::OK => {
                // 服务器忽略 Range，返回完整文件。必须清空旧 .part，不能追加。
                let meta = parse_full_response_meta(&response)?;
                reset_partial_download(&part_path, &meta_path).await?;
                hasher = md5::Context::new();
                expected_body_size = meta.total_size;
                save_partial_meta(&meta_path, &meta).await?;
                active_meta = Some(meta);
            }
            StatusCode::RANGE_NOT_SATISFIABLE => {
                // 旧偏移不再有效，先取得并验证完整响应，再清理旧部分。
                drop(response);
                response = send_download_request(url, None).await?;
                let meta = parse_full_response_meta(&response)?;
                reset_partial_download(&part_path, &meta_path).await?;
                hasher = md5::Context::new();
                expected_body_size = meta.total_size;
                save_partial_meta(&meta_path, &meta).await?;
                active_meta = Some(meta);
            }
            status => bail!("Range 下载请求失败，服务器返回状态码 {status}"),
        }
    } else {
        let meta = parse_full_response_meta(&response)?;
        expected_body_size = meta.total_size;
        save_partial_meta(&meta_path, &meta).await?;
        active_meta = Some(meta);
    }

    let meta = active_meta.context("下载响应缺少有效的文件元数据")?;
    let received = stream_response_to_part(response, &part_path, append, &mut hasher).await?;
    ensure!(
        received == expected_body_size,
        "本次响应接收长度不完整：预期 {expected_body_size} 字节，实际 {received} 字节；已保留临时文件以便续传"
    );

    let actual_size = fs::metadata(&part_path)
        .await
        .with_context(|| format!("读取临时文件 {} 元数据失败", part_path.display()))?
        .len();
    ensure!(
        actual_size == meta.total_size,
        "文件尚未下载完整：预期 {} 字节，当前 {} 字节；已保留临时文件以便续传",
        meta.total_size,
        actual_size
    );

    let actual_md5 = hex::encode(hasher.finalize().0);
    if actual_md5 != meta.expected_md5 {
        reset_partial_download(&part_path, &meta_path).await?;
        bail!(
            "MD5 校验失败：服务器 {}，本地 {}；已清理损坏的临时文件",
            meta.expected_md5,
            actual_md5
        );
    }

    finalize_partial_file(&part_path, file_path, &meta_path).await?;
    Ok(actual_md5)
}

/// 带重试机制的文件下载入口。
///
/// 最多尝试三次；网络中断时保留 .part，下次尝试会自动从已有长度继续。
/// 已经在 DataJson 中记录 MD5 的文件不会调用本函数，也不会在这里主动校验。
async fn download_file(url: &str, file_path: &Path) -> Result<String> {
    if url.is_empty() {
        bail!("下载 URL 为空");
    }

    let mut last_error = None;
    for attempt in 1..=3 {
        if attempt > 1 {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }

        match try_download(url, file_path).await {
            Ok(md5) => return Ok(md5),
            Err(error) => {
                log::warn!(
                    "下载 {} 第 {attempt}/3 次尝试失败: {error:#}",
                    file_path.display()
                );
                last_error = Some(error);
            }
        }
    }

    let error = match last_error {
        Some(error) => error,
        None => bail!("下载任务没有执行"),
    };
    Err(error).with_context(|| format!("下载文件 {} 连续三次失败", file_path.display()))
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
/// 2. 通过api获取歌曲元数据（失败则返回错误）；
/// 3. 下载歌曲和歌词，更新下载状态，但不写回；
/// 4. 把最新的data_json落盘；失败任务向上返回错误。
///
/// # 参数
/// - `cid`: 歌曲唯一标识；
/// - `path`: 路径容器（管理源文件/歌词的保存目录）；
/// - `data_json`: 用于记录歌曲状态/元数据的JSON结构。
async fn download_song(
    cid: &Cid,
    path: &PathContainer,
    m_data_json: &Mutex<DataJson>,
) -> Result<()> {
    // 获取当前状态
    let (mut sources_md5, mut lyric_md5) = {
        // ============ 加锁 ============
        let data_json = m_data_json.lock().await;
        if data_json.is_song_complete(cid) {
            return Ok(());
        }
        data_json
            .song_status()
            .get(cid)
            .map_or_default(|s| (s.source.clone(), s.lyric.clone()))
        // ============ 释放锁 ============
    };

    // 获取歌曲元数据失败时，这个任务返回错误，但不会中断其他任务。
    let api_response = Api::song(cid)
        .await
        .with_context(|| format!("获取歌曲 {cid} 元数据失败"))?;
    let mut download_failed = false;

    // 下载歌曲源文件
    if sources_md5.is_none() {
        let source_path = build_file_path(cid, &api_response.source_url, path.source());
        match download_file(&api_response.source_url, &source_path).await {
            Ok(md5) => sources_md5 = Some(md5),
            Err(e) => {
                log::error!("下载歌曲 {cid} 源文件失败: {e:#}");
                download_failed = true;
            }
        }
    }

    // 下载歌词
    if lyric_md5.is_none()
        && let Some(url) = api_response.lyric_url.as_deref()
    {
        let lyric_path = build_file_path(cid, url, path.lyric());
        match download_file(url, &lyric_path).await {
            Ok(md5) => lyric_md5 = Some(md5),
            Err(e) => {
                log::error!("下载歌曲 {cid} 歌词失败: {e:#}");
                download_failed = true;
            }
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

    // 无论某个文件是否下载失败，都先保存其他文件已成功的 MD5。
    data_json
        .save_to(path)
        .await
        .with_context(|| format!("保存歌曲 {cid} 状态到 data.json 失败"))?;
    // ============ 释放锁 ============

    ensure!(!download_failed, "歌曲 {cid} 有文件下载失败");
    Ok(())
}

/// 下载单张专辑（包含正方形封面+长方形封面cover_de）
///
/// 核心流程：
/// 1. 把之前的下载状态拿出来，判断是否完成；
/// 2. 通过api获取专辑元数据（失败则返回错误）；
/// 3. 下载两种封面，更新下载状态，但不写回；
/// 4. 把最新的data_json落盘；失败任务向上返回错误。
///
/// # 参数
/// - `cid`: 专辑唯一标识；
/// - `path`: 路径容器（管理正方形封面/长方形封面的保存目录）；
/// - `data_json`: 用于记录专辑状态/元数据的JSON结构。
async fn download_album(
    cid: &Cid,
    path: &PathContainer,
    m_data_json: &Mutex<DataJson>,
) -> Result<()> {
    // 获取当前状态
    let (mut cover_md5, mut cover_de_md5) = {
        // ============ 加锁 ============
        let data_json = m_data_json.lock().await;
        if data_json.is_album_complete(cid) {
            return Ok(());
        }
        data_json
            .album_status()
            .get(cid)
            .map_or_default(|a| (a.cover.clone(), a.cover_de.clone()))
        // ============ 解锁 ============
    };

    // 获取专辑元数据失败时，这个任务返回错误，但不会中断其他任务。
    let album_detail = Api::album(cid)
        .await
        .with_context(|| format!("获取专辑 {cid} 元数据失败"))?;
    let mut download_failed = false;

    // 下载正方形封面
    if cover_md5.is_none() {
        let cover_path = build_file_path(cid, &album_detail.cover_url, path.cover());
        cover_md5 = match download_file(&album_detail.cover_url, &cover_path).await {
            Ok(md5) => Some(md5),
            Err(e) => {
                log::error!("下载专辑 {cid} 正方形封面失败: {e:#}");
                download_failed = true;
                None
            }
        };
    }

    // 下载长方形封面（cover_de）
    if cover_de_md5.is_none() {
        let cover_de_path = build_file_path(cid, &album_detail.cover_de_url, path.cover_de());
        cover_de_md5 = match download_file(&album_detail.cover_de_url, &cover_de_path).await {
            Ok(md5) => Some(md5),
            Err(e) => {
                log::error!("下载专辑 {cid} 长方形封面失败: {e:#}");
                download_failed = true;
                None
            }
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

    // 无论某个文件是否下载失败，都先保存其他文件已成功的 MD5。
    data_json
        .save_to(path)
        .await
        .with_context(|| format!("保存专辑 {cid} 状态到 data.json 失败"))?;
    // ============ 解锁 ============

    ensure!(!download_failed, "专辑 {cid} 有文件下载失败");
    Ok(())
}

/// 批量下载所有歌曲和专辑（核心入口函数）
///
/// 核心流程：
/// 1. 初始化路径容器（创建目录）和数据存储（读取data.json）；
/// 2. 获取所有歌曲/所有专辑的cid；
/// 3. 并发下载歌曲（源文件+歌词）和专辑（正方形封面+长方形封面）；
/// 4. 全程记录下载进度和状态；所有任务结束后汇总失败数量。
///
/// # 参数
/// - `root`: 根目录路径（所有文件的保存根目录）。
///
/// # 返回值
/// - Ok(())：所有任务成功完成；
/// - Err(...)：初始化失败，或所有任务执行完后仍存在失败任务。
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

    // buffer_unordered 保持原有并发数；单个任务失败不取消其他任务。
    // 每个任务完成后返回 0（成功）或 1（失败），最后分别统计失败数量。
    let (failed_songs, failed_albums) = tokio::join!(
        stream::iter(&song_cids)
            .map(|cid| {
                let path = &path;
                let data = &data;
                async move {
                    match download_song(cid, path, data).await {
                        Ok(()) => 0usize,
                        Err(e) => {
                            log::error!("歌曲 {cid} 任务失败: {e:#}");
                            1
                        }
                    }
                }
            })
            .buffer_unordered(3)
            .fold(0usize, |count, failed| async move { count + failed }),
        stream::iter(&album_cids)
            .map(|cid| {
                let path = &path;
                let data = &data;
                async move {
                    match download_album(cid, path, data).await {
                        Ok(()) => 0usize,
                        Err(e) => {
                            log::error!("专辑 {cid} 任务失败: {e:#}");
                            1
                        }
                    }
                }
            })
            .buffer_unordered(6)
            .fold(0usize, |count, failed| async move { count + failed })
    );

    ensure!(
        failed_songs == 0 && failed_albums == 0,
        "批量下载已结束，但仍有失败任务：歌曲 {failed_songs}/{}，专辑 {failed_albums}/{}",
        song_cids.len(),
        album_cids.len()
    );
    Ok(())
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    if let Err(e) = logger::init(log::Level::Debug) {
        eprintln!("日志初始化失败: {e}");
        return std::process::ExitCode::FAILURE;
    }

    // let root = r"D:\多媒体文件\音乐\test";
    // let root = r"D:\多媒体文件\音乐\";
    let root = r"C:\";
    if let Err(e) = download(root).await {
        log::error!("发生错误：{e:#}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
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
    #[ignore = "需要访问塞壬唱片在线 API"]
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
    #[ignore = "需要访问塞壬唱片在线 API"]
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

#[cfg(test)]
mod resume_tests {
    use super::*;
    use anyhow::Context;
    use base64::engine::general_purpose::STANDARD;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::task::JoinHandle;

    async fn read_http_request(stream: &mut TcpStream) -> Result<String> {
        let mut request = Vec::new();
        let mut buffer = [0u8; 1024];

        loop {
            let count = stream.read(&mut buffer).await?;
            if count == 0 {
                break;
            }
            request.extend_from_slice(&buffer[..count]);
            if request.windows(4).any(|window| window == b"\r\n\r\n") {
                break;
            }
        }

        Ok(String::from_utf8_lossy(&request).into_owned())
    }

    fn range_header(request: &str) -> Option<String> {
        request.lines().find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("range")
                .then(|| value.trim().to_string())
        })
    }

    /// 本地测试服务器：第一次只发送一部分数据并断开；第二次可选择正常返回 206，
    /// 或模拟不支持 Range 的服务器并返回完整的 200。
    async fn start_interrupted_server(
        data: Vec<u8>,
        first_chunk_size: usize,
        ignore_second_range: bool,
    ) -> Result<(String, JoinHandle<Result<Vec<String>>>)> {
        ensure!(
            first_chunk_size > 0 && first_chunk_size < data.len(),
            "测试分段长度必须小于完整文件长度"
        );

        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let digest = md5::compute(&data);
        let md5_b64 = STANDARD.encode(digest.0);
        let total_size = data.len();

        let server = tokio::spawn(async move {
            let mut requests = Vec::new();

            for request_index in 0..2 {
                let (mut stream, _) = listener.accept().await?;
                let request = read_http_request(&mut stream).await?;
                let requested_range = range_header(&request);
                requests.push(request);

                if request_index == 0 {
                    ensure!(requested_range.is_none(), "首次请求不应携带 Range");
                    let headers = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {total_size}\r\nContent-MD5: {md5_b64}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n"
                    );
                    stream.write_all(headers.as_bytes()).await?;
                    stream.write_all(&data[..first_chunk_size]).await?;
                    stream.flush().await?;
                    // 给客户端留出读取已发送字节的时间，再模拟连接中断。
                    tokio::time::sleep(Duration::from_millis(50)).await;
                    drop(stream);
                    continue;
                }

                let requested_range = requested_range.context("第二次请求没有携带 Range")?;
                ensure!(
                    requested_range.starts_with("bytes=") && requested_range.ends_with('-'),
                    "Range 格式不正确: {requested_range}"
                );
                let start = requested_range[6..requested_range.len() - 1].parse::<usize>()?;
                ensure!(start < total_size, "Range 起点超出文件长度");

                if ignore_second_range {
                    let headers = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {total_size}\r\nContent-MD5: {md5_b64}\r\nConnection: close\r\n\r\n"
                    );
                    stream.write_all(headers.as_bytes()).await?;
                    stream.write_all(&data).await?;
                } else {
                    let end = total_size - 1;
                    let body = &data[start..];
                    let headers = format!(
                        "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {start}-{end}/{total_size}\r\nContent-MD5: {md5_b64}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    stream.write_all(headers.as_bytes()).await?;
                    stream.write_all(body).await?;
                }
                stream.flush().await?;
            }

            Ok(requests)
        });

        Ok((format!("http://{address}/file"), server))
    }

    #[tokio::test]
    async fn resumes_after_connection_is_interrupted() -> Result<()> {
        let data = (0..128).map(|value| value as u8).collect::<Vec<_>>();
        let first_chunk_size = 17;
        let (url, server) = start_interrupted_server(data.clone(), first_chunk_size, false).await?;
        let directory = tempfile::tempdir()?;
        let file_path = directory.path().join("test.bin");

        let first_attempt = try_download(&url, &file_path).await;
        ensure!(first_attempt.is_err(), "第一次请求应因服务器提前断开而失败");

        let part_path = partial_file_path(&file_path);
        let part_size = fs::metadata(&part_path).await?.len();
        ensure!(
            part_size > 0 && part_size < data.len() as u64,
            "第一次中断后应保留部分数据，实际长度为 {part_size}"
        );
        ensure!(
            fs::try_exists(&partial_meta_path(&file_path)).await?,
            "中断后应保留续传元数据"
        );

        let actual_md5 = try_download(&url, &file_path).await?;
        let expected_md5 = hex::encode(md5::compute(&data).0);
        ensure!(actual_md5 == expected_md5, "最终 MD5 不匹配");
        ensure!(fs::read(&file_path).await? == data, "最终文件内容不匹配");
        ensure!(
            !fs::try_exists(&part_path).await?,
            "成功后应清理 .part 文件"
        );
        ensure!(
            !fs::try_exists(&partial_meta_path(&file_path)).await?,
            "成功后应清理 .part.json 文件"
        );

        let requests = server.await??;
        let second_request = requests.get(1).context("测试服务器没有收到第二次请求")?;
        let expected_range = format!("range: bytes={part_size}-");
        ensure!(
            second_request
                .to_ascii_lowercase()
                .contains(expected_range.as_str()),
            "第二次请求没有从本地已有长度继续下载: {second_request}"
        );

        Ok(())
    }

    #[tokio::test]
    async fn finalizes_complete_part_without_an_http_request() -> Result<()> {
        let data = (0..96).map(|value| (value * 3) as u8).collect::<Vec<_>>();
        let directory = tempfile::tempdir()?;
        let file_path = directory.path().join("already-complete.bin");
        let part_path = partial_file_path(&file_path);
        let meta_path = partial_meta_path(&file_path);
        let expected_md5 = hex::encode(md5::compute(&data).0);

        fs::write(&part_path, &data).await?;
        save_partial_meta(
            &meta_path,
            &PartialDownloadMeta {
                expected_md5: expected_md5.clone(),
                total_size: data.len() as u64,
            },
        )
        .await?;

        // 如果实现错误地发起 HTTP 请求，这个地址会连接失败。
        let actual_md5 =
            try_download("http://127.0.0.1:0/should-not-be-requested", &file_path).await?;

        ensure!(actual_md5 == expected_md5, "恢复完成文件时 MD5 不匹配");
        ensure!(
            fs::read(&file_path).await? == data,
            "恢复后的正式文件内容不匹配"
        );
        ensure!(!fs::try_exists(&part_path).await?, "完成后 .part 应被移动");
        ensure!(
            !fs::try_exists(&meta_path).await?,
            "完成后 .part.json 应被清理"
        );
        Ok(())
    }

    #[tokio::test]
    async fn restarts_from_zero_when_server_ignores_range() -> Result<()> {
        let data = (0..128)
            .map(|value| (255 - value) as u8)
            .collect::<Vec<_>>();
        let (url, server) = start_interrupted_server(data.clone(), 19, true).await?;
        let directory = tempfile::tempdir()?;
        let file_path = directory.path().join("ignore-range.bin");

        let first_attempt = try_download(&url, &file_path).await;
        ensure!(first_attempt.is_err(), "第一次请求应因服务器提前断开而失败");

        let actual_md5 = try_download(&url, &file_path).await?;
        let expected_md5 = hex::encode(md5::compute(&data).0);
        ensure!(actual_md5 == expected_md5, "最终 MD5 不匹配");
        ensure!(fs::read(&file_path).await? == data, "最终文件内容不匹配");

        let requests = server.await??;
        let second_request = requests.get(1).context("测试服务器没有收到第二次请求")?;
        ensure!(
            second_request
                .to_ascii_lowercase()
                .contains("range: bytes="),
            "第二次请求应尝试 Range: {second_request}"
        );

        Ok(())
    }
}
