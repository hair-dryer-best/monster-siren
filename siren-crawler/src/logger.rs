use chrono::Local;
use indicatif::{MultiProgress, ProgressDrawTarget};
use log::{Level, Metadata, Record, SetLoggerError};
use std::sync::LazyLock;

pub static PROGRESS: LazyLock<MultiProgress> =
    LazyLock::new(|| MultiProgress::with_draw_target(ProgressDrawTarget::stdout()));

pub struct Logger {
    level: Level,
}

impl log::Log for Logger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.level && metadata.target() != "reqwest::connect"
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            let message = format!(
                "[{}][{}][{:<5}] - {}",
                Local::now().format("%Y-%m-%d %H:%M:%S"),
                record.target(),
                record.level(),
                record.args()
            );
            // 把 format!() 放在闭包外面，因为 suspend() 执行闭包期间持有内部锁，我们应该尽可能缩短持锁时间。
            PROGRESS.suspend(|| println!("{message}"))
        }
    }

    fn flush(&self) {}
}

pub fn init(level: Level) -> Result<(), SetLoggerError> {
    log::set_boxed_logger(Box::new(Logger { level }))?;
    log::set_max_level(level.to_level_filter());
    Ok(())
}

#[tokio::test]
async fn progress_demo() -> anyhow::Result<()> {
    use indicatif::{ProgressBar, ProgressStyle};
    use std::time::Duration;

    init(Level::Info)?;

    log::info!("开始测试进度条");

    let songs = PROGRESS.add(ProgressBar::new(10));
    let albums = PROGRESS.add(ProgressBar::new(5));

    let style = ProgressStyle::with_template(
        "{prefix} [{bar:30.cyan/blue}] {percent:>3}% {pos:>5}/{len:5} {msg}",
    )?
    .progress_chars("=>-");

    songs.set_style(style.clone());
    albums.set_style(style);

    songs.set_prefix("歌曲");
    albums.set_prefix("专辑");

    songs.set_message("失败: 0");
    albums.set_message("失败: 0");

    for i in 1..=10 {
        songs.inc(1);

        if i % 2 == 0 {
            albums.inc(1);
        }

        if i == 3 {
            log::warn!("模拟网络连接中断");
        }

        if i == 6 {
            log::error!("模拟歌曲下载失败");
            songs.set_message("失败: 1");
        }

        tokio::time::sleep(Duration::from_millis(500)).await;
    }

    songs.finish();
    albums.finish();

    Ok(())
}
