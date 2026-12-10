# Rust 简易 TUI 音乐播放器技术路线

> Windows 优先，同时尽量保持 Linux 可移植性  
> 调研基准：2026-09-10  
> 目标：本地音乐播放器，支持歌单、收藏、三种播放模式、歌词、进度、歌单内搜索和 Vim 风格快捷键。

---

## 1. 结论先行

如果目标是“**先把一个稳定、好维护的本地 TUI 播放器做出来**”，我推荐下面这条路线：

| 层 | 推荐库 | 用途 |
|---|---|---|
| TUI | `ratatui` | 布局、列表、段落、进度条、弹窗 |
| 终端后端 / 输入 | `crossterm` | Windows/Linux 终端控制、键盘事件、raw mode |
| 音频播放 | `rodio` | 播放、暂停、音量、进度、seek |
| 音频底层 | `cpal` | 由 `rodio` 间接使用；Windows 走 WASAPI |
| 解码 | Symphonia | `rodio` 当前默认解码后端，通常无需直接依赖 |
| 音频元数据 | `lofty` | 标题、艺术家、专辑、时长、Tag |
| 本地数据库 | `rusqlite` + `bundled` | 曲库、歌单、收藏、设置 |
| 搜索 | `nucleo` | 类似 fzf 的快速模糊搜索 |
| LRC 歌词 | `lrc_rs`，或自己封装一个极小解析器 | 时间轴歌词 |
| 文件扫描 | `walkdir` | 递归扫描音乐目录 |
| 通道 | `crossbeam-channel` | UI / 播放器 / 扫描线程之间通信 |
| 配置目录 | `directories` | Windows/Linux 的配置、数据目录 |
| 配置序列化 | `serde` + `toml` | 快捷键、音乐目录等配置 |
| 日志 | `tracing` + `tracing-appender` | 将日志写文件，避免破坏 TUI |

核心建议是：

**`ratatui + crossterm + rodio + lofty + rusqlite + nucleo`。**

对于这个项目，不建议一开始直接使用 `cpal` 写播放层，也不建议直接使用 Symphonia 自己做“解码 → PCM → 音频设备输出”的整套管线。`rodio` 已经把这些基础工作封装好了，而且当前版本本身默认使用 Symphonia 解码。

---

## 2. 为什么这条路线适合 Windows

### 2.1 TUI：Ratatui + Crossterm

`ratatui` 当前默认就以 Crossterm 作为主要后端之一，而 Crossterm 支持 Windows、Linux 和 macOS。

这意味着你的 UI 基本不需要为 Windows 和 Linux 写两套代码。

适合：

- Windows Terminal
- PowerShell
- cmd
- Linux 常见终端
- SSH 中的现代终端

对于“现代终端”这个目标，我建议：

- 默认使用 Unicode 绘制边框和进度条；
- 不要强依赖 Nerd Font；
- 图标只作为可选配置；
- 不要把 True Color 作为功能正确性的前提；
- 小窗口需要有降级布局。

Ratatui 当前文档明确将 Crossterm 后端作为 Linux/macOS/Windows 的通用选择。

---

### 2.2 播放：Rodio

`rodio` 非常适合这个项目的第一版。

它目前直接提供：

- `play()`
- `pause()`
- `is_paused()`
- `set_volume()`
- `get_pos()`
- `try_seek()`
- `stop()`
- 播放队列
- 音频文件解码

因此你做进度条时不需要自己累计 `Instant` 来“猜播放时间”，可以以播放器返回的位置为准。

当前 Rodio 的主要播放器对象是 `rodio::Player`，典型初始化思路类似：

```rust
let device = rodio::DeviceSinkBuilder::open_default_sink()?;
let player = rodio::Player::connect_new(device.mixer());

let file = std::fs::File::open(path)?;
let source = rodio::Decoder::try_from(file)?;

player.append(source);
```

一个非常重要的点：

> **音频设备句柄必须一直存活。**

不要只在 `play_file()` 的局部变量里创建音频输出设备；一旦对象被 drop，播放就会结束。

所以最好让独立的 `PlayerEngine` 长期持有：

```text
PlayerEngine
├── DeviceSink / 输出设备句柄
├── rodio::Player
├── 当前 Track
├── generation
└── 播放状态
```

---

### 2.3 Windows 的音频后端

Rodio 的底层使用 CPAL。

CPAL 当前在 Windows 上默认支持 **WASAPI**，因此第一版完全没有必要去碰 ASIO。

对于普通本地播放器：

```text
TUI
 ↓
rodio
 ↓
cpal
 ↓
WASAPI
 ↓
Windows 音频设备
```

已经足够。

如果以后真的要做：

- 极低延迟；
- 专业声卡；
- 独占模式；
- 自定义 buffer；
- 精确音频时钟；

再考虑直接下探到 CPAL。

对于目前这个项目，直接下探属于过度设计。

---

## 3. 推荐总体架构

我建议使用“**单向事件流 + 独立播放器线程**”。

不要设计成：

```text
Arc<Mutex<巨大 App>>
```

然后 UI、播放器、扫描器全部争抢同一把锁。

更合适的是：

```text
                     ┌──────────────────┐
 Keyboard / Resize ─▶│                  │
                     │   TUI / App      │
 PlayerEvent ───────▶│   主线程          │
 ScanEvent ─────────▶│                  │
                     └────────┬─────────┘
                              │
             PlayerCommand    │
                              ▼
                     ┌──────────────────┐
                     │  Player Engine   │
                     │    独立线程       │
                     │                  │
                     │ rodio::Player    │
                     │ DeviceSink       │
                     └──────────────────┘

                         ▲
                         │
                  Music Library
                         │
            ┌────────────┴─────────────┐
            │                          │
       SQLite / rusqlite          Scanner Thread
                                  walkdir + lofty
```

主线程负责：

- Crossterm 输入；
- Ratatui 绘制；
- 页面状态；
- 当前焦点；
- 搜索状态；
- 播放队列逻辑；
- 歌单操作；
- 数据库的短操作。

播放器线程负责：

- 打开输出设备；
- 加载歌曲；
- 播放 / 暂停；
- seek；
- 音量；
- 报告当前播放位置；
- 报告播放结束；
- 音频错误。

文件扫描线程负责：

- 遍历目录；
- 读取 metadata；
- 通过 channel 把结果逐批发送给 App。

这样整个程序不会因为扫几千首歌曲就卡住 UI。

---

## 4. 不需要 Tokio 起步

这个项目第一版**完全可以不用 Tokio**。

建议先使用：

```text
std::thread
+
crossbeam-channel
+
crossterm::event::poll()
```

原因是：

- 播放本身由 Rodio/CPAL 管理；
- SQLite 是本地数据库；
- 音乐扫描是同步文件 IO；
- TUI 是一个典型事件循环；
- 暂时没有网络 API。

如果第一版就加入 Tokio，你会额外面对：

- async runtime 生命周期；
- blocking 文件操作；
- SQLite 与 async 的关系；
- TUI input stream；
- select；
- 音频线程与 async runtime 混合。

这些对当前功能没有明显收益。

以后加入：

- 网络歌词；
- 在线音乐；
- Discord Rich Presence；
- HTTP API；
- 远程控制；

再引入 Tokio更合适。

---

## 5. 推荐事件模型

建议明确区分三类对象：

```rust
enum PlayerCommand {
    Load {
        track_id: i64,
        path: std::path::PathBuf,
        generation: u64,
    },
    TogglePause,
    Pause,
    Resume,
    SeekRelative(i64),
    SeekAbsolute(std::time::Duration),
    SetVolume(f32),
    Stop,
    Shutdown,
}

enum PlayerEvent {
    Loaded {
        generation: u64,
        duration: std::time::Duration,
    },
    Position {
        generation: u64,
        position: std::time::Duration,
        duration: std::time::Duration,
    },
    Ended {
        generation: u64,
    },
    Error {
        generation: Option<u64>,
        message: String,
    },
}

enum AppEvent {
    Key(crossterm::event::KeyEvent),
    Resize(u16, u16),
    Player(PlayerEvent),
    LibraryScan(/* ... */),
    Tick,
}
```

其中 `generation` 很值得加入。

假设：

1. A 正在播放；
2. 用户按下一曲，立即切换到 B；
3. A 的“播放结束事件”晚了一点才到；
4. 如果没有版本号，App 可能误认为 B 也结束了，然后直接跳到 C。

处理方式：

```text
load A → generation = 10
load B → generation = 11

收到 Ended(10)
当前 generation = 11

=> 忽略这个过期事件
```

这是一种非常便宜但有效的竞态保护。

---

## 6. Rodio 播放结束检测

可以有两种实现。

### 方案 A：轮询

播放器线程每隔约 100 ms 检查：

```rust
player.empty()
```

同时发送：

```rust
player.get_pos()
```

优点是简单。

---

### 方案 B：尾部 Callback

Rodio 当前提供 `EmptyCallback` 一类 Source，可以在歌曲结束后触发回调。

思路：

```text
append(song)
append(end_callback)
```

回调发送：

```text
PlayerEvent::Ended { generation }
```

我更倾向于：

- 结束事件使用 callback；
- 进度使用 100 ms 左右的状态更新；
- 所有事件带 generation。

---

## 7. UI 刷新频率

播放器不是游戏，不需要 60 FPS。

建议：

```text
键盘输入：立即响应
播放器 Position：100 ms 一次
UI tick：50~100 ms
歌词刷新：跟随 Position
数据库刷新：按事件
```

10~20 FPS 对进度条已经很流畅，而且 CPU 占用更低。

---

## 8. TUI 页面设计

第一版可以做成这种布局：

```text
┌ Playlists ───────┬ Tracks ───────────────────────┬ Lyrics ─────────────┐
│ Library          │ > 01 Song A      Artist A     │ previous line       │
│ Favorites        │   02 Song B      Artist B     │ CURRENT LINE        │
│ Chill            │   03 Song C      Artist C     │ next line           │
│ Coding           │   04 Song D      Artist D     │                     │
│                  │                                │                     │
│                  │                                │                     │
├──────────────────┴────────────────────────────────┴─────────────────────┤
│ ▶ Song A — Artist A                      🔀 Shuffle                    │
│ 01:24  ━━━━━━━━━━━━━━━━━━━━──────────────  03:52      Vol 75%           │
└─────────────────────────────────────────────────────────────────────────┘
```

不过不要要求 Nerd Font。

默认最好使用：

```text
Playing
Paused
Shuffle
Repeat One
```

或者普通 Unicode 字符。

---

## 9. 响应式布局

TUI 很容易忽略终端尺寸变化。

建议至少做三档。

### 宽终端

例如宽度 >= 120：

```text
Playlist | Tracks | Lyrics
```

### 中等终端

例如 80~119：

```text
Tracks | Lyrics
```

歌单改成快捷键打开的 popup。

### 窄终端

例如 < 80：

```text
Tracks
```

歌词通过 `L` 或 Tab 切换成单独页面。

这样 Windows Terminal 窗口缩小时不会完全不可用。

---

## 10. Vim 风格快捷键

建议不要完整模拟 Vim。

只借用最有价值的习惯。

### Normal Mode

| Key | 功能 |
|---|---|
| `j` / `↓` | 下一项 |
| `k` / `↑` | 上一项 |
| `g g` | 顶部 |
| `G` | 底部 |
| `Enter` | 播放选中歌曲 |
| `Space` | 播放 / 暂停 |
| `n` | 下一首 |
| `N` | 上一首 |
| `h` / `l` | 切换面板，或左右移动焦点 |
| `[` | 后退 5 秒 |
| `]` | 前进 5 秒 |
| `/` | 搜索 |
| `f` | 收藏 / 取消收藏 |
| `a` | 添加到歌单 |
| `m` | 切换播放模式 |
| `L` | 歌词页 / 歌词面板 |
| `?` | 帮助 |
| `q` | 退出 |

### Search Mode

```text
/hello
```

进入：

```rust
UiMode::Search
```

此时：

| Key | 功能 |
|---|---|
| 字符输入 | 修改 query |
| Backspace | 删除 |
| `Ctrl+U` | 清空 |
| `Enter` | 播放选中的搜索结果 |
| `Esc` | 返回 Normal |

不要让 Normal Mode 和 Search Mode 共用同一套字符语义。

建议状态：

```rust
enum UiMode {
    Normal,
    Search,
    PlaylistPicker,
    Help,
}
```

后续要做 command palette，也可以增加：

```text
:
```

模式。

---

## 11. 搜索：推荐 Nucleo

如果只是十几首歌，自己写：

```rust
title.contains(query)
```

也可以。

但播放器的曲库通常很快就会超过几百首，因此建议直接抽象搜索层。

`nucleo` 是一个面向交互式模糊搜索的高层库，其设计目标就是让 fzf/skim 一类实时匹配容易嵌入 TUI；搜索工作可以在后台完成，不阻塞主 UI。

可以把：

```text
title
artist
album
```

拼成 searchable columns。

例如用户输入：

```text
numb link
```

仍然可以匹配：

```text
Numb — Linkin Park
```

### 很重要：搜索结果不要自动成为播放队列

例如当前歌单：

```text
A
B
C
D
E
```

用户搜索：

```text
D
```

然后播放 D。

建议播放器仍知道当前播放上下文来自原歌单，而不是突然把 queue 变成只有搜索结果。

可以保存：

```rust
struct PlaybackContext {
    playlist_id: Option<i64>,
    track_ids: Vec<i64>,
    current_index: usize,
}
```

UI 的 filter 和 Player 的 queue 是两个不同概念。

---

## 12. 三种播放模式

建议第一版明确只做：

```rust
enum PlaybackMode {
    Sequential,
    RepeatOne,
    Shuffle,
}
```

### Sequential

```text
A → B → C → D → Stop
```

如果你更喜欢常见播放器的“列表循环”：

```text
A → B → C → D → A
```

只需要修改末尾行为，不需要改变整体架构。

### RepeatOne

```text
A → A → A
```

### Shuffle

不建议每次：

```rust
random(0..len)
```

因为会出现：

```text
A → D → D → A → D
```

更好的实现是维护一个随机排列：

```text
原列表:
A B C D E

本轮 shuffle:
C E A D B
```

播放完一轮后重新 shuffle。

同时维护：

```rust
history: Vec<TrackId>
```

这样“上一首”才符合用户预期。

---

## 13. 曲库扫描

建议 MVP 仅支持本地目录。

配置：

```toml
music_dirs = [
    "D:/Music",
    "E:/Albums",
]
```

扫描：

```text
walkdir
   ↓
按扩展名预过滤
   ↓
lofty 读取 metadata
   ↓
Track
   ↓
SQLite
```

第一批建议支持：

```text
mp3
flac
m4a
mp4
ogg
opus
wav
```

最终能否成功播放应该仍以 Decoder 返回结果为准，不要只信扩展名。

---

## 14. Metadata：推荐 Lofty

`lofty` 专门处理音频 metadata。

目前支持的主要格式包括：

- AAC
- APE
- AIFF
- FLAC
- MP3
- MP4
- Opus
- Ogg Vorbis
- WAV
- WavPack

建议转换成自己的领域模型：

```rust
struct Track {
    id: TrackId,
    path: PathBuf,

    title: String,
    artist: Option<String>,
    album: Option<String>,

    duration: Duration,

    favorite: bool,
}
```

不要让整个项目到处传：

```text
lofty::TaggedFile
```

库的类型应该止于 infrastructure 层。

---

## 15. Metadata fallback

很多本地音乐文件的 Tag 并不完整。

建议：

```text
title:
Tag title
    ↓ missing
文件名 stem

artist:
Tag artist
    ↓ missing
"Unknown Artist"

album:
Tag album
    ↓ missing
"Unknown Album"
```

例如：

```text
D:\Music\Daft Punk\Discovery\01 - One More Time.flac
```

没有 title 时至少显示：

```text
01 - One More Time
```

而不是空白。

---

## 16. SQLite 数据模型

第一版不需要 ORM。

`rusqlite` 足够。

推荐：

```sql
CREATE TABLE tracks (
    id            INTEGER PRIMARY KEY,
    path          TEXT NOT NULL UNIQUE,

    title         TEXT NOT NULL,
    artist        TEXT,
    album         TEXT,

    duration_ms   INTEGER NOT NULL,

    file_size     INTEGER,
    modified_at   INTEGER,

    favorite      INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE playlists (
    id            INTEGER PRIMARY KEY,
    name          TEXT NOT NULL UNIQUE,
    created_at    INTEGER NOT NULL
);

CREATE TABLE playlist_tracks (
    playlist_id   INTEGER NOT NULL,
    track_id      INTEGER NOT NULL,
    position      INTEGER NOT NULL,

    PRIMARY KEY (playlist_id, track_id),

    FOREIGN KEY (playlist_id)
        REFERENCES playlists(id)
        ON DELETE CASCADE,

    FOREIGN KEY (track_id)
        REFERENCES tracks(id)
        ON DELETE CASCADE
);

CREATE INDEX idx_playlist_tracks_order
ON playlist_tracks(playlist_id, position);
```

收藏直接放：

```text
tracks.favorite
```

即可。

第一版没必要再设计一个 favourites join table。

---

## 17. 为什么推荐 rusqlite 的 bundled feature

Windows 环境中最烦的一类问题就是：

```text
用户机器有没有 sqlite3.dll？
链接的是哪个 SQLite？
路径在哪里？
```

`rusqlite` 的 `bundled` feature 会把 SQLite 一起构建，官方文档也明确将其描述为避免系统 SQLite 依赖、对 Windows 很实用的方案。

因此：

```toml
rusqlite = {
    version = "0.40",
    features = ["bundled"]
}
```

对于一个自己发布的桌面 CLI/TUI 应用，这是很合理的默认值。

---

## 18. 扫描不要每次重新解析所有歌曲

保存：

```text
path
file_size
modified_at
```

下次扫描：

```text
path exists?
    │
    ├─ no  → remove/mark missing
    │
    └─ yes
        │
        ├─ size + mtime unchanged → skip metadata parsing
        │
        └─ changed → lofty re-read
```

对于几千甚至几万首歌，这个优化非常明显。

---

## 19. Lyrics：第一版只做本地 LRC

不要在 MVP 就做：

- 网易云接口；
- QQ Music；
- Musixmatch；
- Spotify；
- 多平台匹配；
- 歌词下载缓存；
- token/cookie。

第一版约定：

```text
music/
├── song.mp3
└── song.lrc
```

或者：

```text
song.flac
song.lrc
```

根据同 stem 自动匹配。

---

## 20. LRC 解析

可以使用 `lrc_rs`，当前版本已经支持：

- 普通 LRC；
- metadata tag；
- A2 enhanced LRC；
- word-level timestamp。

不过建议再包一层：

```rust
trait LyricsParser {
    fn parse(&self, input: &str) -> Result<Lyrics>;
}
```

你自己的模型：

```rust
struct LyricLine {
    at: Duration,
    text: String,
}

struct Lyrics {
    lines: Vec<LyricLine>,
}
```

这样以后即使更换 parser，也不影响 UI。

对于第一版其实只需要支持：

```text
[00:12.30]Hello
[00:15.20]World
```

以及：

```text
[offset:+250]
```

就已经足够。

---

## 21. 歌词同步

假设：

```rust
lyrics.lines
```

已经按时间排序。

每次收到：

```text
position = 01:24.350
```

查找满足：

```text
line[i].time <= position < line[i + 1].time
```

的 `i`。

不要每次从第一行线性扫描。

可以使用：

```text
binary_search_by
partition_point
```

得到当前行。

复杂度：

```text
O(log n)
```

虽然歌词通常很短，但代码也更干净。

---

## 22. 歌词显示

推荐显示：

```text
      previous 2

      previous 1

>     current line

      next 1

      next 2
```

当前行高亮。

当当前歌词变化时，让当前行尽量保持在 Lyrics panel 中部，而不是每 100 ms 调整 scroll。

只有：

```text
current_lyric_index changed
```

才改变歌词 viewport。

这样画面更稳定。

---

## 23. 进度条

Ratatui 自带 Gauge，可以直接实现：

```text
01:24 ━━━━━━━━━━━━━━━━━━━━━──────────── 03:52
```

ratio：

```rust
let ratio =
    position.as_secs_f64()
    / duration.as_secs_f64();
```

记得处理：

```text
duration == 0
duration unknown
position > duration
```

因此最好：

```rust
ratio.clamp(0.0, 1.0)
```

---

## 24. seek

映射：

```text
[  → -5s
]  → +5s
```

内部：

```text
current position
    ↓
checked_add / checked_sub
    ↓
clamp(0, duration)
    ↓
PlayerCommand::SeekAbsolute
```

Rodio 当前 `Player::try_seek()` 已提供 seek API，因此不需要重新打开并手工 skip PCM 数据。

---

## 25. 音量

内部统一：

```text
0.0 .. 1.0
```

UI：

```text
Vol 75%
```

快捷键可设计：

```text
-  volume -5%
+  volume +5%
```

不要第一版做“系统音量”。

只调整应用自身播放器音量即可。

---

## 26. 推荐项目目录

第一版不需要 Cargo Workspace。

一个 crate 足够：

```text
src/
├── main.rs
│
├── app.rs
├── model.rs
├── config.rs
├── error.rs
│
├── ui/
│   ├── mod.rs
│   ├── library.rs
│   ├── tracks.rs
│   ├── lyrics.rs
│   ├── player_bar.rs
│   ├── playlist_picker.rs
│   └── help.rs
│
├── input/
│   ├── mod.rs
│   └── keymap.rs
│
├── player/
│   ├── mod.rs
│   ├── engine.rs
│   └── queue.rs
│
├── library/
│   ├── mod.rs
│   ├── scanner.rs
│   └── metadata.rs
│
├── lyrics/
│   ├── mod.rs
│   └── lrc.rs
│
└── db/
    ├── mod.rs
    └── migrations.rs
```

等项目真的变大，再拆：

```text
player-core
player-ui
player-db
```

否则过早 workspace 化只会增加开发负担。

---

## 27. App State

可以控制在类似：

```rust
struct App {
    screen: Screen,
    mode: UiMode,
    focus: Focus,

    playlists: Vec<Playlist>,
    current_playlist: Option<PlaylistId>,

    tracks: Vec<Track>,
    filtered_tracks: Vec<TrackId>,
    selected_track: usize,

    search: SearchState,

    playback: PlaybackState,
    lyrics: LyricsState,

    should_quit: bool,
}
```

其中：

```rust
struct PlaybackState {
    track_id: Option<TrackId>,
    generation: u64,

    status: PlaybackStatus,
    mode: PlaybackMode,

    position: Duration,
    duration: Duration,

    volume: f32,

    context: Option<PlaybackContext>,
}
```

UI 只读取 App State。

UI widget 不应该直接：

```text
操作 SQLite
调用 rodio
扫描文件
```

---

## 28. UI 应该接近纯函数

理想形式：

```rust
fn draw(frame: &mut Frame, app: &App)
```

然后：

```text
Input
 ↓
update App
 ↓
draw(App)
```

而不是：

```text
draw()
 ├── query sqlite
 ├── read file
 └── call player
```

这是 TUI 项目后期能不能维护下去的关键之一。

---

## 29. 终端生命周期一定要做 RAII

TUI 通常会：

```text
enable raw mode
enter alternate screen
hide cursor
```

正常退出后必须：

```text
show cursor
leave alternate screen
disable raw mode
```

否则 panic 后用户终端可能处于奇怪状态。

建议写：

```rust
struct TerminalGuard { ... }

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        // restore terminal
    }
}
```

或者使用 Ratatui 当前提供的高层 terminal 初始化/恢复能力。

同时给 panic hook 加恢复逻辑。

---

## 30. 日志不能直接 print

TUI 中不要：

```rust
println!("debug");
eprintln!("error");
```

否则屏幕会被破坏。

建议：

```text
tracing
+
tracing-appender
```

日志写到：

```text
Windows:
%LOCALAPPDATA%\<app>\logs\player.log

Linux:
~/.local/share/<app>/logs/player.log
```

实际目录通过 `directories::ProjectDirs` 获取，不要自己拼平台路径。

---

## 31. 推荐 Cargo.toml 起点

以 2026-09-10 调研到的主要版本为基准，可以从下面开始：

```toml
[package]
name = "termusic-lite"
version = "0.1.0"
edition = "2024"

[dependencies]
# TUI
ratatui = "0.30"
crossterm = "0.29"

# Audio
rodio = "0.22"

# Music metadata / scan
lofty = "0.25"
walkdir = "2"

# Database
rusqlite = { version = "0.40", features = ["bundled"] }

# Search
nucleo = "0.5"

# Lyrics
lrc_rs = "1"

# Threads / events
crossbeam-channel = "0.5"

# Shuffle
rand = "0.9"

# Config
directories = "6"
serde = { version = "1", features = ["derive"] }
toml = "0.9"

# Error handling
anyhow = "1"
thiserror = "2"

# Logging
tracing = "0.1"
tracing-subscriber = "0.3"
tracing-appender = "0.2"
```

注意：

> 不建议为了“看起来完整”而显式加入 `cpal` 和 `symphonia`。

只要 Rodio 当前的默认解码能力够用，就让 Rodio 管理这些依赖。

以后只有在需要：

- 直接选择音频 backend；
- 特殊 codec feature；
- 自己解码；
- 自己输出 PCM；

时再显式依赖它们。

---

## 32. 当前 Rodio 的格式策略

Rodio 当前默认解码后端已经是 Symphonia，并默认覆盖常见类型，包括：

```text
FLAC
MP3
MP4
Vorbis
WAV
```

如果你的曲库还有特殊 codec，再检查 Rodio 的 feature。

不要一开始无脑打开：

```text
symphonia-all
```

因为：

- 二进制更大；
- 编译依赖更多；
- 实际很可能用不到。

按需求打开即可。

---

## 33. Windows 开发环境

推荐：

```text
Rust stable
x86_64-pc-windows-msvc
Windows Terminal
Visual Studio Build Tools / C++ toolchain
```

使用 MSVC target：

```powershell
rustup default stable-x86_64-pc-windows-msvc
```

对于音频播放，WASAPI 是 CPAL 在 Windows 上的默认后端之一，不需要用户另外安装音频服务器。

`rusqlite + bundled` 会编译 SQLite，因此拥有正常的 Windows C/C++ build toolchain 会省掉大量环境问题。

---

## 34. Linux 构建注意

同一套代码大体可以直接编译到 Linux。

不过 CPAL 当前在 Linux 编译时需要 ALSA development files，即使运行环境主要使用 PipeWire/PulseAudio。

Debian / Ubuntu：

```bash
sudo apt install libasound2-dev
```

Fedora：

```bash
sudo dnf install alsa-lib-devel
```

这基本是这套路线里最明显的平台构建差异。

---

## 35. 不推荐的替代路线

### 35.1 直接 CPAL

```text
cpal
+
symphonia
+
自己的 ring buffer
+
自己的 sample conversion
+
自己的播放时钟
```

优点：

- 控制最大。

缺点：

- 大量与播放器业务无关的音频工程工作；
- seek、buffer、device change 都更麻烦；
- 很容易把 TUI 项目做成音频后端项目。

只有你明确想学习底层数字音频时才建议这样做。

---

### 35.2 调用外部 mpv

另一条很务实的路线是：

```text
TUI
 ↓
libmpv / mpv IPC
```

它的优点：

- codec 支持极强；
- 音频输出成熟；
- seek 很成熟。

缺点：

- 用户机器需要额外 runtime / DLL，或者自己打包；
- Windows 发布复杂度更高；
- 项目不再是一个相对纯粹的 Rust 本地播放器；
- IPC 和 mpv 生命周期本身又成为一层状态管理。

如果以后想播放非常多奇怪格式、网络流媒体，mpv 路线值得考虑。

对于当前“简易本地播放器”，我仍优先 Rodio。

---

### 35.3 Termion

如果 Windows 是第一优先级，就没有理由把 Termion 作为主要终端后端。

Crossterm 更符合这里的目标。

---

### 35.4 一开始做在线歌词

不推荐。

在线歌词真正麻烦的不是 HTTP，而是：

```text
Song A
Song A (Remaster)
Song A - Live
Song A feat. B
同名歌曲
专辑版本
时长不同
```

也就是匹配问题。

先把：

```text
同目录同文件名 .lrc
```

做稳定，收益更高。

---

## 36. MVP 开发顺序

我建议严格按下面顺序推进。

### Milestone 0：TUI 骨架

只完成：

```text
ratatui 初始化
crossterm input
j/k
q
窗口 resize
terminal restore
```

屏幕只有假数据。

验收：

```text
连续 resize 不崩
Ctrl+C / q 后终端正常恢复
```

---

### Milestone 1：单文件播放

完成：

```text
打开一个固定 mp3/flac
播放
暂停
seek ±5s
position
duration
volume
```

验收：

```text
Space
[
]
```

全部可靠。

先不要做歌单。

---

### Milestone 2：曲库

增加：

```text
配置 music_dirs
walkdir
lofty
SQLite
track list
```

验收：

```text
启动 → 扫描 → 能看到歌名/艺术家/时长
Enter → 播放
```

---

### Milestone 3：Queue

实现：

```text
next
previous
Sequential
RepeatOne
Shuffle
```

这时把 queue 状态彻底写成纯逻辑模块。

不要把随机播放逻辑塞在 TUI key handler 里。

---

### Milestone 4：收藏和歌单

实现：

```text
f
收藏页

创建 playlist
添加 track
删除 track
调整 position
```

第一版甚至可以暂时不做拖动排序。

---

### Milestone 5：Search

加入：

```text
/
nucleo
Esc
Enter
```

搜索：

```text
title
artist
album
```

---

### Milestone 6：LRC

加入：

```text
同名 .lrc
解析
根据 get_pos() 同步
当前行高亮
```

至此用户提出的核心功能已经全部覆盖。

---

### Milestone 7：Polish

最后再做：

```text
主题
帮助页
自定义 keymap
错误 popup
扫描进度
最近歌单
恢复上次 volume
恢复上次播放模式
```

---

## 37. 建议的错误边界

可以使用：

```text
thiserror
```

定义模块错误：

```rust
#[derive(Debug, thiserror::Error)]
enum PlayerError {
    #[error("failed to open audio output: {0}")]
    Output(String),

    #[error("failed to decode {path:?}: {source}")]
    Decode {
        path: PathBuf,
        source: String,
    },
}
```

然后 binary 最上层使用：

```text
anyhow
```

做 context 和最终错误处理。

不要在所有层都返回：

```rust
anyhow::Result
```

否则后期很难根据错误类型做 UI 提示。

---

## 38. 测试重点

这个播放器真正值得单元测试的不是“声卡有没有声音”，而是业务状态机。

### Queue

测试：

```text
Sequential next
Sequential at end
RepeatOne
Shuffle 不重复当前轮
Previous history
删除正在播放的 Track
```

### Lyrics

测试：

```text
00:00
第一行前
精确 timestamp
两行之间
最后一行后
offset
```

### Search

测试：

```text
空 query
大小写
中文
artist + title
```

### DB

使用临时 SQLite：

```text
playlist create
add
remove
favorite toggle
ordering
cascade
```

### UI

Ratatui 提供 TestBackend，可以针对重要布局做 snapshot / buffer 类测试。

---

## 39. Windows 特别需要测试的场景

至少测试：

```text
D:\Music\歌手\歌曲.mp3
```

也就是 Unicode 路径。

另外测试：

```text
路径带空格
中文文件名
日文文件名
emoji metadata
超长 title
无 metadata
无歌词
错误音频文件
音频设备不存在
拔掉 USB 声卡
```

UI 必须做到：

```text
错误可显示
程序不 panic
终端能恢复
```

---

## 40. 关于路径

第一版内部尽量一直使用：

```rust
PathBuf
```

不要过早：

```rust
path.to_str().unwrap()
```

Windows 路径本身对 Unicode 非常重要。

进入数据库层时，再明确处理持久化表示。

由于这个项目首先支持 Windows，数据库使用 UTF-8 TEXT 存路径通常足够实用；如果以后追求 Linux 上完全支持非 UTF-8 文件名，再单独设计 Unix path 的持久化策略。

---

## 41. 配置文件建议

例如：

```toml
music_dirs = [
    "D:/Music"
]

volume = 0.75
playback_mode = "sequential"

[keys]
quit = "q"
play_pause = "space"
next = "n"
previous = "N"
search = "/"
favorite = "f"
mode = "m"
seek_backward = "["
seek_forward = "]"
```

但第一版可以先 hard-code keymap。

等基本交互确定以后再开放配置，否则会在功能还没稳定时为“可配置性”写很多代码。

---

## 42. 配置和数据库分工

配置文件存：

```text
music directories
theme
keybindings
scan options
```

SQLite 存：

```text
tracks
metadata
favorites
playlists
playlist order
```

不要用一个巨大 JSON 保存整个音乐库。

SQLite 对：

```text
增量更新
排序
搜索
foreign key
数据迁移
```

都更合适。

---

## 43. 数据库 migration

即使 MVP，也建议从第一天就有：

```text
schema_version
```

例如：

```sql
PRAGMA user_version = 1;
```

启动时：

```text
0 → migration 1
1 → migration 2
...
```

播放器这种工具通常会持续增加字段。

如果没有 migration，几个月后就会陷入：

```text
“删掉数据库重建吧”
```

这对用户很糟糕。

---

## 44. 当前库成熟度判断

### Ratatui

推荐程度：

```text
★★★★★
```

它已经是 Rust TUI 领域非常自然的选择。

---

### Crossterm

```text
★★★★★
```

Windows-first 的关键。

---

### Rodio

```text
★★★★☆
```

非常适合简易播放器。

需要注意其 API 在近年仍有变化，因此最好锁定 Cargo.lock，并以你使用的 Rodio minor 版本文档为准。

---

### Symphonia

```text
★★★★☆
```

很合适做纯 Rust 解码。

但第一版让 Rodio 间接使用即可。

---

### Lofty

```text
★★★★☆
```

本地音乐 metadata 的合适选择。

---

### Rusqlite

```text
★★★★★
```

成熟、简单，而且对本地应用很合适。

---

### Nucleo

```text
★★★★★
```

搜索体验好，而且已经在 Helix 等真实应用中使用。

---

### lrc_rs

```text
★★★☆☆
```

功能很对口，但歌词解析不是整个播放器最核心、风险最高的依赖。

所以务必在它外面包自己的 `LyricsParser` / `Lyrics` model。

这样未来替换成本非常低。

---

## 45. 可以再做的一层抽象

播放器层最好暴露自己的 trait，而不是 App 到处认识 Rodio：

```rust
trait AudioEngine {
    fn load(&mut self, track: &Track) -> Result<()>;

    fn play(&mut self);
    fn pause(&mut self);

    fn seek(&mut self, position: Duration) -> Result<()>;

    fn position(&self) -> Duration;

    fn set_volume(&mut self, volume: f32);

    fn stop(&mut self);
}
```

第一版：

```text
RodioEngine
```

以后真想换：

```text
MpvEngine
```

也比较容易。

不过不需要为了 trait 而 trait。

真正有替换价值的边界推荐是：

```text
AudioEngine
LibraryRepository
LyricsProvider
```

---

## 46. 推荐领域对象

```rust
type TrackId = i64;
type PlaylistId = i64;

struct Track {
    id: TrackId,
    path: PathBuf,

    title: String,
    artist: Option<String>,
    album: Option<String>,

    duration: Duration,
    favorite: bool,
}

struct Playlist {
    id: PlaylistId,
    name: String,
}

enum PlaybackMode {
    Sequential,
    RepeatOne,
    Shuffle,
}

enum PlaybackStatus {
    Stopped,
    Playing,
    Paused,
}
```

这些对象不要依赖：

```text
ratatui
rodio
rusqlite
lofty
```

保持领域模型干净会让项目后期轻松很多。

---

## 47. 最值得避免的几个坑

### 坑 1：让 UI tick 控制“真实播放时钟”

不要：

```text
每 100ms position += 100ms
```

系统卡顿、pause、seek 后一定会产生漂移。

用 Rodio 返回的 position。

---

### 坑 2：每一帧都查询 SQLite

不要：

```text
draw_tracks()
    → SELECT ...
```

App 保持当前页面需要的数据。

数据库通过 action/event 更新。

---

### 坑 3：扫描音乐库发生在 UI 主线程

几千个文件 + metadata 读取足以造成明显卡顿。

放后台线程。

---

### 坑 4：搜索结果就是播放队列

搜索只是 view filter。

播放上下文应独立维护。

---

### 坑 5：随机模式直接 random index

需要 shuffle bag + history。

---

### 坑 6：直接 println debug

会破坏 alternate screen。

日志写文件。

---

### 坑 7：忘记 terminal restore

一定要 RAII。

---

### 坑 8：播放器设备句柄提前 drop

音频设备句柄和 Player 都要由长期存活的 engine 持有。

---

## 48. 一个比较理想的最终数据流

用户按：

```text
Enter
```

流程：

```text
Crossterm KeyEvent
        ↓
App::handle_key()
        ↓
选中的 TrackId
        ↓
建立 / 更新 PlaybackContext
        ↓
generation += 1
        ↓
PlayerCommand::Load
        ↓
crossbeam channel
        ↓
PlayerEngine
        ↓
rodio::Decoder
        ↓
rodio::Player
        ↓
CPAL
        ↓
WASAPI
```

同时：

```text
PlayerEngine
     ↓ every ~100 ms
PlayerEvent::Position
     ↓
App
     ├── progress
     └── lyrics timeline
              ↓
          Ratatui render
```

整个依赖方向非常清晰。

---

## 49. 如果是我来实现，我会这样定 MVP

**平台**

```text
Windows 10/11
Windows Terminal 优先
Linux 能编译运行
```

**音频**

```text
MP3
FLAC
M4A/MP4
OGG
Opus
WAV
```

**功能**

```text
本地目录扫描
曲库
歌单
收藏

播放 / 暂停
上一首 / 下一首
±5 秒 seek
音量

Sequential
RepeatOne
Shuffle

LRC
进度条

/
模糊搜索

Vim 风格 j/k/gg/G
```

**明确不做**

```text
联网歌词
流媒体
均衡器
音频可视化
频谱
MPRIS
Windows SMTC
系统全局快捷键
Discord RPC
专辑图转 terminal image
拖拽
插件系统
```

这样范围是可控的。

---

## 50. 后续扩展路线

等 MVP 稳定以后，可以按收益排序扩展：

```text
1. 恢复上次播放位置
2. 自定义 keymap
3. M3U 导入 / 导出
4. 自动歌词搜索
5. Media Key
6. Windows SMTC
7. Linux MPRIS
8. 专辑封面
9. gapless
10. ReplayGain
11. 网络流
```

其中：

```text
Windows SMTC
Linux MPRIS
```

最好作为平台 integration 模块，不要污染核心播放器逻辑。

---

# 最终推荐

对于你的需求，我建议直接确定如下技术路线：

```text
Rust 2024
│
├── ratatui
│    └── crossterm
│
├── rodio
│    ├── cpal
│    │    ├── Windows → WASAPI
│    │    └── Linux   → ALSA / PipeWire / PulseAudio 等
│    └── Symphonia decoder
│
├── lofty
│
├── rusqlite
│    └── bundled SQLite
│
├── nucleo
│
├── lrc_rs
│
├── walkdir
│
├── crossbeam-channel
│
├── directories
│
└── tracing
```

软件结构：

```text
UI 主线程
   │
   ├── Ratatui render
   ├── Crossterm events
   ├── App state
   └── Queue / playlist state
          │
          │ commands
          ▼
   Player Engine thread
          │
          └── Rodio

Scanner thread
   │
   └── WalkDir + Lofty
          │
          ▼
        SQLite
```

对于第一版，这条路线的复杂度、成熟度、Windows 支持和 Linux 可移植性之间比较平衡。

最重要的设计决策不是具体选哪个 widget，而是：

1. **不要直接从 CPAL 起步。**
2. **不要一开始引入 Tokio。**
3. **播放器线程与 TUI 主线程隔离。**
4. **播放位置以 Rodio 为准，不自己模拟时钟。**
5. **搜索视图和真实播放 Queue 分离。**
6. **音乐扫描放后台线程。**
7. **SQLite 从第一版就使用 migration。**
8. **歌词 provider/parser 通过薄适配层隔离。**

按这个方向做，MVP 不会太复杂，同时未来也有足够的扩展空间。

---

# 参考资料

以下版本/能力为 2026-09-10 调研时的公开文档状态。

- Ratatui 0.30.x  
  <https://docs.rs/ratatui/latest/ratatui/>

- Ratatui Crossterm backend  
  <https://docs.rs/ratatui/latest/ratatui/backend/struct.CrosstermBackend.html>

- Crossterm event API  
  <https://docs.rs/crossterm/latest/crossterm/event/>

- Rodio 0.22.x  
  <https://docs.rs/rodio/latest/rodio/>

- Rodio Player  
  <https://docs.rs/rodio/latest/rodio/struct.Player.html>

- Rodio decoder  
  <https://docs.rs/rodio/latest/rodio/decoder/>

- CPAL  
  <https://docs.rs/cpal/latest/cpal/>

- Symphonia  
  <https://docs.rs/symphonia/latest/symphonia/>

- Lofty  
  <https://docs.rs/lofty/latest/lofty/>

- Rusqlite  
  <https://docs.rs/rusqlite/latest/rusqlite/>

- Nucleo  
  <https://docs.rs/nucleo/latest/nucleo/>

- lrc_rs  
  <https://docs.rs/lrc_rs/latest/lrc_rs/>

- directories  
  <https://docs.rs/directories/latest/directories/>

- tracing-appender  
  <https://docs.rs/tracing-appender/latest/tracing_appender/>
