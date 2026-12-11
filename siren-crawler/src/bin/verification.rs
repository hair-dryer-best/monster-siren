use anyhow::Result;
use md5::Context;
use siren_common::data_structure::Cid;
use siren_common::data_structure::local::{DataJson, SongInfo};
use siren_common::path_container::PathContainer;
use siren_crawler::logger;
use std::fmt::Debug;
use std::fs::File;
use std::io;
use std::io::{BufReader, Read, Write};
use std::path::PathBuf;
use std::time::Instant;

#[derive(Clone)]
struct Song {
    cid: Cid,
    sources_path: PathBuf,
}

impl Song {
    fn new(cid: &Cid, song_info: &SongInfo, path: &PathContainer) -> Self {
        let file_name = format!("{}.{}", cid, song_info.source_fmt);
        Self {
            cid: cid.clone(),
            sources_path: path.source().join(file_name),
        }
    }
}

impl Debug for Song {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.cid)
    }
}

fn calc_md5_fast(file_path: &PathBuf, buffer: &mut [u8]) -> Result<String> {
    let file = File::open(file_path)?;
    let mut reader = BufReader::new(file);
    let mut hasher = Context::new();
    loop {
        let bytes_read = reader.read(buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.consume(&buffer[..bytes_read]);
    }
    let digest = hasher.finalize();
    Ok(format!("{digest:x}"))
}

#[allow(dead_code)]
fn calc_md5(file_path: &PathBuf) -> Result<String> {
    // 流式读取文件并计算MD5
    let file = File::open(file_path)?;
    let mut reader = BufReader::with_capacity(256 * 1024, file); // 减少系统调用
    let mut hasher = Context::new();
    io::copy(&mut reader, &mut hasher)?;
    let digest = hasher.finalize();
    Ok(format!("{digest:x}"))
}

fn main() -> Result<()> {
    logger::init(log::Level::Debug)?;

    let root = "C:\\";
    // let root = r"D:\多媒体文件\音乐\test";
    let path = PathContainer::from_root_and_init(root)?;
    let data = DataJson::try_from(&path)?;

    log::info!("信息加载完成");
    log::info!("共 {} 首歌曲", data.song_info().len());

    let mut exist_song = vec![];
    let mut missing_song = vec![];
    for (cid, song_status) in data.song_status().iter() {
        let song = Song::new(cid, data.song_info().get(cid).unwrap(), &path);
        if song_status.source.is_some() && song.sources_path.exists() {
            exist_song.push(song);
        } else {
            missing_song.push(song);
        }
    }

    if missing_song.is_empty() {
        log::info!("无缺失歌曲");
    } else {
        log::info!("缺失歌曲：{missing_song:?}");
    }
    println!();

    let start_time = Instant::now();
    let total_count = exist_song.len();
    let mut failed_song: Vec<Song> = Vec::new();

    let mut buffer = [0u8; 256 * 1024]; // 读取缓冲区256KB，减少系统调用
    for (i, song) in exist_song.iter().enumerate() {
        print!(
            "\r第 {}/{} 首歌曲，总校验进度: {:.2}%",
            i + 1,
            total_count,
            (i + 1) as f64 / total_count as f64 * 100. // 进度百分比也从 i+1 开始
        );
        io::stdout().flush()?;

        // 计算 MD5
        // let md5_hash = &calc_md5(&song.sources_path)?;
        let md5_hash = &calc_md5_fast(&song.sources_path, &mut buffer)?;
        let expect_hash = data
            .song_status()
            .get(&song.cid)
            .unwrap()
            .source
            .as_ref()
            .unwrap();
        if md5_hash != expect_hash {
            failed_song.push(song.clone());
            println!(); // 避免污染进度行
            log::info!(
                "歌曲文件 {} 校验失败: {} != {}",
                song.cid,
                md5_hash,
                expect_hash
            );
        }
    }

    println!();
    log::info!("校验完成，耗时: {:?}", start_time.elapsed());

    if failed_song.is_empty() {
        log::info!("所有歌曲校验通过");
    } else {
        log::info!("校验失败歌曲：{failed_song:?}");
    }

    Ok(())
}
