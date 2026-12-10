# Role

你是一名资深 Rust 桌面/TUI 工程师、音频软件工程师、终端交互工程师、SQLite 本地应用工程师和测试负责人。

你的任务是实现一个**完整、真实可运行、逻辑清晰**的 Rust TUI 本地音乐播放器。

不要只给架构建议。

不要只给示例代码。

不要生成 Demo。

你需要实现一个可以：

```bash
cargo build --release
```

成功构建，并实际用于播放本地音乐的完整项目。

---

# 1. 核心工程哲学

这是一个**优先服务项目所有者本人**的个人长期使用播放器。

工程优先级必须遵守：

```text
逻辑清晰
→ 行为确定
→ 真正可用
→ 易维护
→ 适当适配个人工作流
→ 通用性
```

这里允许存在少量明确、稳定、合理的个人媒体库约定。

不要因为追求“通用播放器”而加入不需要的复杂抽象。

尤其禁止为了未来假设提前设计：

- Plugin Framework；
- Generic Media Provider Registry；
- Generic Identifier Framework；
- Multiple Library Merge Framework；
- Streaming Architecture；
- Microservice；
- Cargo Workspace；
- Tokio Runtime；
- Generic Queue System。

如果一个简单、直接、具有清晰边界的实现已经满足当前规格，就优先采用它。

---

# 2. Project Overview

实现一个运行在 Terminal 中的本地音乐播放器。

主要目标平台：

```text
Windows 10/11
Windows Terminal
x86_64-pc-windows-msvc
```

同时保持：

```text
Linux
x86_64-unknown-linux-gnu
```

可编译运行。

播放器第一版专注：

- 本地媒体库；
- Library；
- Albums；
- Favorites；
- Playlists；
- 播放控制；
- 三种播放模式；
- 本地 LRC；
- fuzzy search；
- Vim 风格键盘操作；
- 响应式 TUI。

---

# 3. Scope

## Must Implement

必须实现：

- Canonical `data.json` 媒体库读取；
- Empty Catalog fallback scan；
- Library；
- Albums；
- Favorites；
- Playlists；
- Play/Pause；
- Previous/Next；
- Seek；
- Volume；
- Sequential；
- Repeat One；
- Shuffle；
- 本地 LRC；
- 三行同步歌词；
- 当前上下文 fuzzy search；
- TUI；
- Unicode 安全文本；
- 超长文本滚动；
- SQLite persistence；
- terminal recovery；
- logging；
- automated tests。

## Out of Scope

不得实现：

- 网络音乐；
- HTTP stream；
- 在线歌词；
- Album Art；
- Visualizer；
- EQ；
- DSP；
- Crossfade；
- ReplayGain；
- Gapless 专项；
- Bit-perfect；
- Audio Device Selector；
- MPRIS；
- Windows SMTC；
- Media Keys；
- Global Shortcut；
- Mouse；
- M3U；
- 独立 Queue；
- Artists 页面；
- Genres 页面；
- Folders 页面；
- Plugin；
- Runtime key rebinding；
- Tag editing；
- 删除/移动/重命名音乐；
- Converter；
- Telemetry；
- Analytics；
- Crash Upload；
- Installer；
- package-manager packaging；
- GitHub release pipeline。

---

# 4. Target Environment

## Windows

```text
Windows 10/11
Rust stable
Edition 2024
x86_64-pc-windows-msvc
Windows Terminal
```

Audio：

```text
Rodio
→ CPAL
→ WASAPI
```

## Linux

```text
x86_64-unknown-linux-gnu
```

允许 Linux build 依赖正常的 ALSA development package。

不要求 macOS。

---

# 5. Technology Stack

使用以下技术栈作为基线：

```toml
[package]
edition = "2024"

[dependencies]
ratatui = "0.30"
crossterm = "0.29"

rodio = "0.22"

lofty = "0.25"

rusqlite = { version = "0.40", features = ["bundled"] }

nucleo = "0.5"

lrc_rs = "1"

crossbeam-channel = "0.5"
rand = "0.9"

directories = "6"

serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "0.9"

anyhow = "1"
thiserror = "2"

tracing = "0.1"
tracing-subscriber = "0.3"
tracing-appender = "0.2"

unicode-width = "0.2"
unicode-segmentation = "1"
```

可以根据实际 API compatibility 对 patch/minor constraint 做必要调整，但：

- 不允许偷偷更换核心库；
- 不允许把 Rodio 改成 mpv；
- 不允许引入 Tokio；
- 不允许用 FFmpeg/GStreamer 重新设计播放器。

如果确实因为当前 crate API 存在编译性问题需要改变上述版本约束，应明确说明原因。

---

# 6. Audio Backend

使用：

```text
Rodio
→ CPAL
```

不要直接自行实现：

```text
Decoder
→ PCM
→ Ring Buffer
→ Sample Conversion
→ Audio Device
```

Player Engine 必须长期持有：

- Rodio output/device handle；
- Player；
- Current generation；
- 当前音频状态。

音频 output handle 不能作为 `play_file()` 的局部临时变量。

---

# 7. Supported Media

目标支持：

```text
MP3
FLAC
M4A / MP4 Audio
OGG Vorbis
Opus
WAV
```

扩展名只用于候选过滤。

真正是否可以播放：

```text
以 Decoder 成功为准
```

不支持 DRM。

---

# 8. Personal-first Media Contract

必须明确接受以下输入契约。

每首歌曲拥有：

```text
CID
```

CID：

- 唯一；
- 始终存在；
- 使用 String / opaque string；
- 不解析成有业务意义的整数。

Canonical 音频文件：

```text
<cid>.<source_fmt>
```

例如：

```text
125042.wav
```

歌词：

```text
<cid>.<lyric_fmt>
```

例如：

```text
125042.lrc
```

播放器可以依赖这些个人规则。

不要额外引入：

```text
TrackId
UUID
Generic TrackKey
```

等身份映射。

---

# 9. Library Root

Runtime config 只支持一个 Library Root。

例如：

```toml
library_root = "D:/Music"
```

实际媒体目录：

```text
D:/Music/
└── Monster Siren/
    ├── source/
    ├── lyric/
    ├── cover/
    ├── coverDe/
    ├── data.json
    └── like.json
```

MVP：

```text
cover/
coverDe/
like.json
```

不参与核心业务。

---

# 10. Canonical Downloader Schema

需要兼容下面语义的数据。

SongInfo：

```rust
struct SongInfo {
    name: String,
    artists: Vec<String>,
    album_cid: String,
    mv_fmt: String,
    lyric_fmt: String,
    source_fmt: String,
    mv_cover_fmt: String,
}
```

AlbumInfo：

```rust
struct AlbumInfo {
    name: String,
    songs: Vec<Cid>,
    intro: String,
    belong: String,
    cover_fmt: String,
    cover_de_fmt: String,
}
```

SongStatus：

```rust
struct SongStatus {
    mv: bool,
    lyric: bool,
    source: bool,
    mv_cover: bool,
    source_md5: String,
    mission_accomplished: bool,
}
```

AlbumStatus：

```rust
struct AlbumStatus {
    cover: bool,
    cover_de: bool,
    mission_accomplished: bool,
}
```

DataJson 语义：

```rust
struct DataJson(
    HashMap<Cid, SongInfo>,
    HashMap<Cid, AlbumInfo>,
    HashMap<Cid, SongStatus>,
    HashMap<Cid, AlbumStatus>,
);
```

注意：

这是 tuple struct。

Serde JSON 顶层需要兼容四元素 tuple/array 结构。

不要自行把文件格式改成：

```json
{
  "songs": {},
  "albums": {}
}
```

---

# 11. Downloader Compatibility Boundary

以上类型只是外部 DTO。

不要让播放器核心层依赖 Downloader 实现结构。

建立类似：

```text
MonsterSirenCatalogReader
```

负责：

```text
data.json
→ deserialize
→ validate
→ convert
→ LibrarySnapshot
```

下游：

```text
App
Browser
Search
Playback
Lyrics
```

全部只认识播放器自己的领域对象。

不要在 App 到处操作：

```text
data.0
data.1
```

---

# 12. Core Domain Models

保持简单。

推荐：

```rust
type Cid = String;

struct Track {
    cid: Cid,
    path: PathBuf,

    title: String,
    artists: Vec<String>,

    album_cid: Option<Cid>,

    duration: Option<Duration>,

    source_fmt: Option<String>,
    lyric_fmt: Option<String>,

    available: bool,
}

struct Album {
    cid: Cid,
    name: String,
    songs: Vec<Cid>,
}

enum LibraryMode {
    Canonical,
    Fallback,
    CachedOffline,
}

struct LibrarySnapshot {
    mode: LibraryMode,
    tracks: HashMap<Cid, Track>,
    albums: HashMap<Cid, Album>,
    library_order: Vec<Cid>,
}
```

可以做合理字段调整。

不要加入额外 TrackId。

Favorite 不必塞入 Track；可以由 App 的 `HashSet<Cid>` 管理。

---

# 13. Canonical Metadata

Canonical Mode：

```text
SongInfo.name
→ Track.title

SongInfo.artists
→ Track.artists

SongInfo.album_cid
→ album association

AlbumInfo.name
→ Album.name

AlbumInfo.songs
→ Album.songs
```

这些数据是业务权威来源。

即使 Embedded Tag 与 Catalog 不一致：

```text
仍然使用 Catalog
```

Lofty 不覆盖以上数据。

---

# 14. Album Ordering

Canonical Mode：

```text
AlbumInfo.songs
```

就是最终曲序。

不要要求：

- Track Number；
- Disc Number。

例如：

```text
songs = [C, A, B]
```

Album 页面必须显示：

```text
C
A
B
```

---

# 15. Catalog Validation

非空 Canonical Catalog 加载后做轻量一致性校验。

应检测：

- JSON 结构错误；
- AlbumInfo.songs 中不存在的 Song CID；
- 重复 Album song CID；
- SongInfo 非空 album_cid 指向不存在 Album；
- 明显互相矛盾的 album relation。

这些错误：

```text
Catalog Error
```

不得：

- panic；
- 修改 data.json；
- 自动写修复；
- 自动降级 Tag reconstruction。

---

# 16. Empty Catalog

以下视为 Empty：

- `data.json` 不存在；
- `data.json` 0 bytes；
- JSON 合法但 Song map empty。

前提是基本 `Monster Siren` directory 存在。

UI 弹出确认：

```text
当前 Catalog 中没有歌曲。
是否扫描 source/ 目录？
```

No：

```text
Empty Library
```

Yes：

```text
启动 Fallback Scan worker
```

---

# 17. Malformed Catalog

如果：

```text
data.json 非空
```

但无法解析：

```text
Catalog Error
```

绝对不能偷偷：

```text
scan source/
```

代替。

用户修复后：

```text
r
→ Refresh
```

---

# 18. Fallback Scan

Fallback Scan 仅在用户明确确认 Empty Catalog 后执行。

只读取：

```text
Monster Siren/source/
```

的直接子文件。

使用：

```rust
std::fs::read_dir
```

即可。

不要递归。

不要为此引入复杂 scanner framework。

CID：

```text
file_stem()
```

例如：

```text
source/125042.wav
→ "125042"
```

相同 CID 多个 audio file：

```text
冲突
→ warning/error
→ skip CID
```

---

# 19. Fallback Metadata

Fallback Mode 使用 Lofty best-effort。

规则：

```text
Title:
Lofty title
→ CID

Artists:
Lofty artist
→ ["Unknown Artist"]

Album:
Lofty album
→ "Unknown Album"
```

Fallback Album grouping：

```text
按 Album name
```

Fallback Album sorting：

```text
Disc Number
→ Track Number
→ Title
```

如果 Tag 不完整也必须正常显示。

---

# 20. Lyrics Discovery

Canonical：

```text
lyric/<cid>.<lyric_fmt>
```

Fallback：

```text
lyric/<cid>.lrc
```

Track discovery 只来自 source。

孤立歌词：

```text
ignore
```

---

# 21. SongStatus

可以读取 SongStatus 作为提示。

实际播放可用性仍结合：

```text
source file exists
```

判断。

`mission_accomplished` 不决定 source playback。

不要在普通启动对所有 `source_md5` 做全文件 MD5。

---

# 22. Library Offline

SQLite 必须允许保存最近一次成功 LibrarySnapshot 的 derived cache。

如果：

```text
Library Root 暂时不可访问
```

且存在 cache：

```text
加载 cache
→ LibraryMode::CachedOffline
→ 所有 Tracks available=false
→ UI 显示 Library Offline
```

不要把离线盘当作所有歌曲被删除。

Refresh 成功后：

```text
Canonical/Fallback snapshot
→ replace cache
```

---

# 23. Library Worker

Library 操作不能阻塞 TUI。

使用独立 worker thread。

负责：

- Catalog deserialize；
- Catalog validate；
- fallback scan；
- Lofty metadata；
- duration probe；
- derived cache preparation。

通过：

```text
crossbeam-channel
```

发送事件。

---

# 24. Incremental Metadata Probe

保存：

- file size；
- modified time；
- duration cache。

如果：

```text
size + mtime unchanged
```

不必每次重新 Lofty probe。

不要在 UI thread 扫几千个文件。

---

# 25. Browser Sources

左侧 Sources：

```text
Library
Albums
Favorites

Playlists
  User Playlist 1
  User Playlist 2
```

不实现 Artists 等其它 Source。

---

# 26. Sorting

Library：

```text
Title
→ Artists
```

Favorites：

```text
Title
→ Artists
```

Albums：

```text
Album name
```

Playlist：

```text
position
```

Album：

```text
Canonical → AlbumInfo.songs
Fallback  → disc/track/title
```

---

# 27. Playlist

实现：

```text
Create
Rename
Delete
Add Track
Remove Track
Move Up
Move Down
```

同一个 Playlist：

```text
CID unique
```

不允许重复 Track。

删除 Playlist：

```text
Confirm modal
```

Remove Track：

```text
无需确认
```

任何 Playlist 操作都不能修改音乐文件。

---

# 28. Favorites

Favorites 存播放器 SQLite。

不要读取/写入 `like.json`。

`f`：

```text
toggle current selected Track favorite
```

---

# 29. No Independent Queue

本项目没有用户可编辑 Queue。

不要建立：

```text
Queue Add Next
Queue Clear
Queue Reorder
Queue Persist
```

对应 UI。

使用 PlaybackContext。

---

# 30. PlaybackContext

定义：

```rust
enum PlaybackSource {
    Library,
    Favorites,
    Playlist(i64),
    Album(Cid),
}

struct PlaybackContext {
    source: PlaybackSource,
    track_cids: Vec<Cid>,
    current_index: usize,
}
```

从 Track Enter 播放时创建 snapshot。

Search 时 Enter Track：

```text
context = unfiltered original Source
```

不是 Search Result list。

PlaybackContext 建立后不因 Source mutation 自动改变。

---

# 31. Playback Status

定义：

```rust
enum PlaybackStatus {
    Idle,
    Loading,
    Playing,
    Paused,
    Stopped,
}
```

不建立 Buffering。

Seek 不要求单独 Seeking state。

---

# 32. Playback State

推荐：

```rust
struct PlaybackState {
    current_cid: Option<Cid>,
    generation: u64,

    status: PlaybackStatus,
    mode: PlaybackMode,

    position: Duration,
    duration: Option<Duration>,

    volume: f32,

    context: Option<PlaybackContext>,

    history: Vec<HistoryEntry>,

    shuffle: Option<ShuffleState>,
}
```

---

# 33. Playback Modes

```rust
enum PlaybackMode {
    Sequential,
    RepeatOne,
    Shuffle,
}
```

`m`：

```text
Sequential
→ RepeatOne
→ Shuffle
→ Sequential
```

---

# 34. Play / Enter

Track Enter：

1. 基于当前未过滤 Source 建立 PlaybackContext。
2. current_index 指向所选 Track。
3. generation += 1。
4. `PlayerCommand::Load`。
5. 成功后 Playing。
6. 从 0:00 开始。

Enter 当前相同 CID：

```text
restart from 0
```

---

# 35. Pause

Space：

```text
Playing → Paused
Paused → Playing
```

Paused Seek：

```text
仍 Paused
```

Paused 时：

```text
Enter
Next
Previous
```

均使新 Track：

```text
Playing from 0
```

---

# 36. Stopped

没有手动 Stop 快捷键。

Stopped 来源：

- restored session；
- Sequential end；
- playback error。

Stopped + Current CID + Space：

```text
restart current from 0
```

Idle + Space：

```text
no-op
```

---

# 37. Sequential

```text
A → B → C → Stop
```

最后一首自然结束：

```text
status = Stopped
```

Current CID 保持最后一首。

---

# 38. Repeat One

自然结束：

```text
same CID
→ restart 0
```

手动 Next：

```text
按 Context 下一项
```

最后一项手动 Next：

```text
Stopped
```

---

# 39. Shuffle

不要每次独立 random index。

维护：

```rust
struct ShuffleState {
    order: Vec<Cid>,
    index: usize,
}
```

进入 Shuffle：

- 当前 Track 不重新开始；
- 创建包含当前 Context 的 random order；
- 当前 Track 作为当前点；
- 其余 Tracks 随机排列。

forward round 内：

```text
不重复
```

一轮结束：

```text
new permutation
```

Context size > 1：

```text
new round first != previous current
```

Shuffle 不跨 restart 保存。

---

# 40. Previous History

Previous 必须使用真实播放历史。

不要实现：

```text
播放超过 5 秒 → restart
```

不要实现：

```text
context index - 1
```

History entry 建议保存：

```rust
struct HistoryEntry {
    cid: Cid,
    context: PlaybackContext,
}
```

在成功切换到不同 CID 前，把旧 current + context 压入 history。

以下不增加重复 history：

- RepeatOne same CID；
- Enter same CID restart。

Previous：

```text
pop history
→ restore historical context
→ play historical CID
```

Previous 操作本身不把刚离开的 Track 压回 history。

history empty：

```text
no-op
```

不持久化 history。

---

# 41. Next After Previous

Previous 后 Context 已恢复成历史 Track 对应的 Context。

因此：

Sequential：

```text
Next → historical context current_index + 1
```

RepeatOne：

```text
manual Next → context next
```

Shuffle：

```text
以当前 Track/Context 建立或继续新的明确 shuffle sequence
```

任何显式历史跳转允许 reset shuffle forward round。

---

# 42. Track End

Player 通知 Ended 后：

### Sequential

```text
has next → load next
no next  → Stopped
```

### RepeatOne

```text
load current
```

### Shuffle

```text
advance shuffle
```

如果目标 load error：

```text
Stopped
Error Popup
不继续 skip
```

---

# 43. Playback Failure Policy

任何 Track failure：

```text
show error
log error
stop
wait user
```

不得自动连续跳过。

包括：

- file missing；
- permission；
- decode；
- unsupported codec；
- audio output；
- fatal seek error。

---

# 44. Audio Device

只打开默认 device。

无 Device Picker。

Device lost：

```text
Player Error
→ Stopped
```

不自动重连。

下一次用户主动 Play/Enter 时可以重新尝试初始化。

---

# 45. Rodio Engine Lifetime

Player Engine dedicated thread 长期持有 output handle。

绝对不要：

```rust
fn play_file(...) {
    let output = ...;
}
```

然后函数返回导致设备 drop。

---

# 46. Player Commands

推荐：

```rust
enum PlayerCommand {
    Load {
        cid: Cid,
        path: PathBuf,
        generation: u64,
    },

    TogglePause,
    Pause,
    Resume,

    SeekAbsolute(Duration),

    SetVolume(f32),

    Shutdown,
}
```

可加内部必要 command，但不要改变用户语义。

---

# 47. Player Events

推荐：

```rust
enum PlayerEvent {
    Loaded {
        generation: u64,
        duration: Duration,
    },

    Position {
        generation: u64,
        position: Duration,
        duration: Option<Duration>,
    },

    Ended {
        generation: u64,
    },

    Error {
        generation: Option<u64>,
        message: String,
    },
}
```

---

# 48. Generation Race Protection

每次 Load：

```text
generation += 1
```

收到旧 event：

```text
event generation != playback.generation
```

直接 ignore。

必须测试：

```text
Load A gen10
Load B gen11
Ended A gen10 arrives later
→ B must remain current
```

---

# 49. Position

使用 Rodio 实际 position。

禁止：

```rust
position += tick_interval;
```

建议：

```text
Player Position event: ~100 ms
TUI tick: ~100 ms
```

---

# 50. End Detection

保持简单。

允许 Player thread：

```text
每 ~100ms 检查 player.empty()
```

维护“上一状态是否非空”避免重复 Ended。

不需要为 Ended 引入复杂 callback system。

---

# 51. Seek

```text
[ → -5 sec
] → +5 sec
```

计算：

```text
current
→ checked add/sub
→ clamp 0..duration
→ SeekAbsolute
```

Rodio seek。

---

# 52. Volume

内部：

```text
0.0 .. 1.0
```

UI：

```text
0..100%
```

快捷键：

```text
-
+
```

步长：

```text
5%
```

---

# 53. Search

使用 Nucleo。

`/`：

```text
Search Mode
```

Track 搜索字段：

```text
title
all artists
album name
```

特性：

- fuzzy；
- realtime；
- Unicode；
- CJK；
- ASCII case insensitive；
- multi keyword。

不实现：

- pinyin；
- regex；
- accent folding。

---

# 54. Search Scope

搜索当前 Browser context：

```text
Library
Favorites
Playlist
Album
Albums list
```

Albums list：

```text
search album name
```

Track list：

```text
search track metadata
```

---

# 55. Search Enter

Enter 搜索结果：

1. 获取 selected CID。
2. 从原始未过滤 Source 构造 PlaybackContext。
3. 播放 CID。
4. 清空 query。
5. 退出 Search Mode。
6. 恢复完整当前 Source。

Search Result 本身绝对不能变成 PlaybackContext。

---

# 56. TUI Layout

主界面必须遵循：

```text
┌ Sources ──────────────┬ Browser ───────────────────────────────────────────────┐
│                       │                                                        │
│ > Library             │ > Song A                         Artist A               │
│   Albums              │   Song B                         Artist B               │
│   Favorites           │   Song C                         Artist C               │
│                       │   Song D                         Artist D               │
│ Playlists             │   Song E                         Artist E               │
│   Chill               │                                                        │
│   Coding              │                                                        │
│                       │                                                        │
├───────────────────────┴────────────────────────────────────────────────────────┤
│ Playing: Song A — Artist A                                      Sequential     │
│                              previous lyric                                    │
│                            > current lyric                                     │
│                              next lyric                                        │
│ 01:24  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  03:52         Vol 75%      │
└────────────────────────────────────────────────────────────────────────────────┘
```

Lyrics 只能出现在底部 Player Bar 的三行区域。

不要重新设计独立 Lyrics Panel。

---

# 57. Sources Panel

内容：

```text
Library
Albums
Favorites

Playlists
  ...
```

Sources 可 vertical scroll。

Browser 可 vertical scroll。

Player Bar 不获取 focus。

---

# 58. Albums Browser

Sources 选 Albums：

```text
Browser = Albums list
```

Enter Album：

```text
Browser = selected Album tracks
```

Esc：

```text
Album tracks → Albums list
```

---

# 59. Focus

只有：

```text
Sources
Browser
```

是主 focus。

默认：

```text
Browser 或 Sources 均可根据实现选择合理初始值，
但必须固定并测试。
```

建议初始 focus：

```text
Sources
```

`h/l`：

```text
switch focus
```

---

# 60. Layout Config

所有比例集中于：

```text
src/config.rs
```

例如：

```rust
pub struct LayoutConfig {
    pub sources_width_percent: u16,
    pub track_title_width_percent: u16,
    pub player_bar_height: u16,
    pub min_width: u16,
    pub min_height: u16,
}
```

默认：

```text
sources = 25%
browser = 75%

track title = 55%
artists = 45%

player bar total height = 7

min width = 72
min height = 16
```

不要在 Widget 中散落数字。

---

# 61. Terminal Too Small

低于 minimum：

```text
Terminal too small
Current: WxH
Required: >=72x16
```

不要 panic。

Resize 变大自动恢复。

---

# 62. Player Bar

Player Bar 内容固定：

```text
Line 1:
Playback Status + Track + Artists + Playback Mode

Line 2:
Previous lyric

Line 3:
> Current lyric

Line 4:
Next lyric

Line 5:
Position + Gauge + Duration + Volume
```

加上下 border 后约 7 rows。

无 Current Track：

```text
No track selected
```

无 Lyrics：

```text
previous = blank
current  = No lyrics
next     = blank
```

---

# 63. Long Text Rules

核心原则：

```text
静态内容截断
当前 focus / current playing 内容滚动
```

具体：

未 focused selected / ordinary rows：

```text
truncate with ellipsis
```

当前 focused selected row：

```text
horizontal scrolling
```

Player Bar current track：

```text
horizontal scrolling if needed
```

三行 current-track lyrics：

```text
horizontal scrolling if needed
```

---

# 64. Unicode Width

绝对不能按：

```rust
text.len()
```

决定 TUI width。

使用：

- `unicode-width`；
- `unicode-segmentation`。

正确处理：

- Chinese；
- Japanese；
- full-width；
- combining characters；
- Emoji；
- UTF-8。

---

# 65. ScrollingText Component

实现：

```text
ui/scrolling_text.rs
```

统一负责所有 horizontal marquee。

配置：

```rust
ScrollConfig {
    initial_delay: Duration,
    step_interval: Duration,
    end_delay: Duration,
}
```

默认：

```text
800 ms
200 ms
800 ms
```

行为：

```text
start
→ initial pause
→ viewport move right
→ end pause
→ reset to start
→ repeat
```

selection/current track changed：

```text
reset offset
```

禁止每个 widget 自己写 scrolling logic。

---

# 66. Text Sanitization

Catalog/Tag/File Name 的字符串在送入 Ratatui 前进行显示层 sanitization。

至少剔除：

- ANSI ESC；
- terminal control sequences；
-不可打印危险控制字符；
- embedded newline 对 layout 的破坏。

普通 Unicode 内容保留。

---

# 67. Theme Config

全部放：

```text
src/config.rs
```

例如：

```rust
pub struct ThemeConfig {
    pub normal: Color,
    pub secondary: Color,
    pub focused: Color,
    pub selected: Color,
    pub playing: Color,

    pub lyric_current: Color,
    pub lyric_inactive: Color,

    pub progress: Color,

    pub unavailable: Color,
    pub warning: Color,
    pub error: Color,
}
```

使用 Ratatui basic colors。

推荐默认语义：

```text
normal         → White
secondary      → DarkGray
focused        → Cyan
selected       → Yellow
playing        → Green
lyric_current  → Yellow
lyric_inactive → DarkGray
progress       → Cyan
unavailable    → DarkGray
warning        → Yellow
error          → Red
```

具体颜色只允许在 config.rs 修改。

选中项必须有：

```text
>
```

或类似非颜色标志。

---

# 68. Compile-time Personalization

以下通过源码修改后重新编译：

```text
Layout
Theme
Scrolling
Keymap
```

这是有意设计。

不要建立 runtime UI settings system。

---

# 69. Keymap Architecture

实现：

```text
input/keymap.rs
```

不要让 App 处理具体 char。

应该：

```text
KeyEvent
→ Input Resolver
→ Action
→ App::handle_action()
```

推荐：

```rust
enum Action {
    MoveDown,
    MoveUp,
    GoTop,
    GoBottom,

    FocusLeft,
    FocusRight,

    Enter,
    TogglePause,

    Next,
    Previous,

    SeekBackward,
    SeekForward,

    VolumeDown,
    VolumeUp,

    Search,
    ToggleFavorite,
    AddToPlaylist,
    CyclePlaybackMode,

    CreatePlaylist,
    RenamePlaylist,
    DeletePlaylist,
    RemoveFromPlaylist,
    MovePlaylistTrackUp,
    MovePlaylistTrackDown,

    RefreshLibrary,
    Help,
    Quit,
}
```

---

# 70. Default Keymap

```text
j / ↓      MoveDown
k / ↑      MoveUp
gg         GoTop
G          GoBottom

h           FocusLeft
l           FocusRight

Enter       Enter/Open/Play
Space       PlayPause

n           Next
N           Previous

[           Seek -5 seconds
]           Seek +5 seconds

-           Volume -5%
+           Volume +5%

/           Search

f           Favorite toggle
a           Add Track to Playlist
m           Playback mode

c           Create Playlist
e           Rename Playlist
d           Delete Playlist
x           Remove Track from Playlist
K           Move Playlist Track Up
J           Move Playlist Track Down

r           Refresh Library

?           Help
q           Quit
Ctrl+C      Global Quit
```

所有 binding 在一个地方定义。

---

# 71. gg Handling

实现一个非常小的 Normal Mode prefix state。

例如：

```text
g
→ waiting for second g

gg
→ GoTop
```

超时或收到其它 key：

```text
cancel prefix
```

timeout 也放 compile-time config。

不要完整模拟 Vim。

---

# 72. Input Modes

```rust
enum UiMode {
    Normal,
    Search,
    TextInput(TextInputKind),
    PlaylistPicker,
    Help,
    Confirm(ConfirmKind),
}
```

Search/TextInput：

```text
characters → input
Backspace  → delete
Ctrl+U     → clear
Enter      → confirm
Esc        → cancel
Ctrl+C     → global quit
```

`q` 是输入字符，不是退出。

---

# 73. Playlist UX

### Create

`c`：

```text
TextInput playlist name
```

空 name：

```text
reject
```

duplicate：

```text
show validation error
```

### Rename

只有 custom Playlist 可 rename。

### Delete

`d`：

```text
Confirm modal
```

### Add

Browser selected Track + `a`：

```text
PlaylistPicker
```

已经存在：

```text
show nonfatal message
```

### Remove

只有浏览 custom Playlist Track 时：

```text
x
```

### Reorder

```text
K / J
```

只对 custom Playlist Track 有效。

---

# 74. Help Modal

`?`：

显示完整 keymap。

Esc / `?`：

关闭。

Help 内容应从 Keymap 定义或共享常量生成/维护，避免文档与真实 binding 不一致。

---

# 75. Runtime Settings

使用：

```text
settings.rs
```

读取 ProjectDirs 下：

```text
config.toml
```

最小 schema：

```rust
struct Settings {
    library_root: Option<PathBuf>,
}
```

config example：

```toml
library_root = "D:/Music"
```

---

# 76. Config Missing

如果 runtime config 不存在：

- 创建带注释的 sample/default config，或明确显示 config path；
- 不 panic；
- App 可以进入 setup/error state；
- 提示用户填写 `library_root`。

不要把 Theme/Keymap 写进 runtime config。

---

# 77. Config Malformed

如果文件非空但 TOML invalid：

- 不覆盖；
- 记录错误；
- 使用 default settings；
- UI 明确提示。

建议：

```rust
#[serde(deny_unknown_fields)]
```

避免 typo 被静默忽略。

---

# 78. State Persistence

SQLite 保存：

```text
volume
playback_mode
last_source
browser state
current_cid
playback_context
```

不保存：

```text
position
history
shuffle order
search query/history
```

退出前保存。

---

# 79. Restart Semantics

如果上次：

```text
current_cid = A
```

且 A 仍存在：

```text
current = A
position = 0
status = Stopped
```

绝对不自动播放。

Space：

```text
restart A from 0
```

---

# 80. SQLite Schema

使用 migrations。

建议：

```sql
CREATE TABLE favorites (
    cid TEXT PRIMARY KEY
);

CREATE TABLE playlists (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    created_at INTEGER NOT NULL
);

CREATE TABLE playlist_tracks (
    playlist_id INTEGER NOT NULL,
    cid TEXT NOT NULL,
    position INTEGER NOT NULL,

    PRIMARY KEY (playlist_id, cid),

    FOREIGN KEY (playlist_id)
        REFERENCES playlists(id)
        ON DELETE CASCADE
);

CREATE INDEX idx_playlist_tracks_position
ON playlist_tracks(playlist_id, position);
```

Runtime State 可以采用单行表或 key/value + JSON。

为了代码清晰，可以使用单行：

```text
runtime_state id=1
```

复杂 `PlaybackContext` 可以 JSON serialize 到 TEXT。

这是允许的，因为它只是小型 runtime state，不是音乐 Catalog。

---

# 81. Library Cache Schema

为了支持 Library Root 暂时离线，可以有 derived cache tables：

```text
cached_tracks
cached_albums
cached_album_tracks
```

这些表不是 Source of Truth。

至少保存：

Track：

- cid；
- title；
- artists；
- album_cid；
- path；
- duration；
- source_fmt；
- lyric_fmt；
- file_size；
- modified_time。

Album：

- cid；
- name；
- order。

Canonical 成功加载后刷新 cache。

---

# 82. Cache Rules

Root Offline：

```text
cache allowed
```

Malformed non-empty Catalog：

```text
cache 不得静默掩盖错误
```

Valid Empty Catalog：

```text
不自动偷偷恢复旧 cache 作为当前 Library
```

由用户决定 fallback scan。

---

# 83. Database Errors

数据库错误属于明确错误。

不要：

```text
database corrupt
→ delete it automatically
```

原则：

```text
log
show error
preserve file
```

如果无法安全继续持久化，可以让 App 保持浏览/播放但明确提示 persistence unavailable；若实现复杂度过高，则允许以清晰 fatal error 退出，但必须恢复 Terminal。

---

# 84. Terminal Lifecycle

进入：

```text
enable raw mode
enter alternate screen
hide cursor
```

离开：

```text
show cursor
leave alternate screen
disable raw mode
```

使用 RAII：

```rust
struct TerminalGuard
```

Drop 尽最大可能 restore。

Panic Hook 在打印 panic 前尝试 restore。

---

# 85. Ctrl+C

Raw Mode 下 Ctrl+C 作为全局 action。

必须：

```text
save state best effort
shutdown workers
restore terminal
exit
```

Unix SIGTERM 不要求为了它单独引入复杂 signal subsystem；如果正常 Drop 能执行则恢复，不能保证的强制 kill 不属于 MVP。

---

# 86. UI Render Architecture

保持：

```rust
fn draw(frame: &mut Frame, app: &App)
```

Render 只消费 App state。

严禁 draw：

- SQLite query；
- file read；
- catalog parse；
- Rodio call；
- Lofty call。

---

# 87. App Main Loop

主线程负责：

- Crossterm event；
- resize；
- Action resolution；
- App state update；
- receive PlayerEvent；
- receive LibraryEvent；
- short DB action；
- Ratatui render。

建议：

```text
poll input
drain channels
update
draw when dirty / tick
```

---

# 88. Concurrency

使用：

```text
std::thread
crossbeam-channel
```

不要 Tokio。

线程：

```text
1. TUI/App main thread
2. Player Engine thread
3. Library worker
```

必要时 Library worker 内可顺序工作，不需要 thread pool。

目标只有 1k–10k Track。

---

# 89. Audio Test Boundary

允许存在一个很薄的：

```rust
trait AudioBackend
```

仅用于：

- Rodio adapter；
- test fake。

不要把整个系统改成 dependency injection framework。

---

# 90. Error Types

模块层用 `thiserror`。

binary/top level 使用 `anyhow` 做 context。

不要所有函数统一：

```rust
anyhow::Result
```

否则 UI 很难区分错误。

例如：

```rust
enum PlayerError
enum CatalogError
enum DbError
enum SettingsError
```

---

# 91. Logging

初始化：

```text
tracing subscriber
```

写 ProjectDirs data/log path。

TUI 中禁止 debug println。

使用简单 rolling file。

推荐 INFO 默认。

Debug 细节可通过 compile-time/log env 的工程方式启用，但不需要为此增加正式 CLI。

---

# 92. Security

处理 Terminal Escape Injection。

建立：

```text
sanitize_for_terminal()
```

或同等组件。

输入来自：

- data.json；
- Lofty tags；
- filename；
- Playlist name。

都不能直接允许 ESC/control sequence 破坏 TUI。

---

# 93. Filesystem

Player 不写：

```text
Monster Siren/
```

禁止：

```text
fs::remove_file(source)
fs::rename(source)
Tag write
data.json write
like.json write
```

播放器仅写自己的 ProjectDirs。

路径内部使用：

```text
Path / PathBuf
```

避免 `.to_str().unwrap()`。

---

# 94. Privacy

项目完全离线。

不要添加任何网络 dependency，除非它本身是当前核心库传递依赖且不执行网络功能。

应用运行时不得发起网络请求。

---

# 95. Performance

目标：

```text
1,000 – 10,000 Tracks
```

设计目标：

```text
TUI first visible          <~300ms
normal key response        <~50ms
search response at 10k     <~100ms
position event             ~100ms
TUI tick                   ~100ms
normal local track change  <~500ms
seek UI update             <~200ms
```

不要为了追求这些数字进行不必要微优化。

真正硬要求：

```text
Library work 不冻结 UI
UI 不影响 audio playback
rapid commands 不产生错误 state
```

---

# 96. Testing Strategy

CI / automated tests 不得要求真实声卡。

必须有：

### Unit Tests

- Sequential；
- RepeatOne；
- Shuffle；
- Previous；
- PlaybackContext；
- Search；
- Playlist；
- Favorites；
- LRC；
- Scroll；
- Config；
- Catalog conversion；
- Unicode width。

### Playback State Machine Tests

使用 Fake Audio Backend。

覆盖：

- Load；
- Pause；
- Resume；
- End；
- Error；
- Seek；
- Next；
- Previous；
- rapid generation commands。

### DB Tests

使用 temp SQLite。

覆盖：

- migration；
- favorite；
- playlist CRUD；
- ordering；
- cascade；
- runtime state。

### TUI Tests

使用 Ratatui TestBackend。

覆盖：

- Sources；
- Browser；
- Player Bar；
- Terminal too small；
- Unicode；
- long text；
- help；
- popup；
- search input。

### Integration Tests

使用临时：

```text
Monster Siren/
```

fixture。

包含：

- valid data.json；
- empty；
- 0 byte；
- malformed；
- missing source；
- fallback source；
- LRC。

---

# 97. Deterministic Shuffle Tests

Shuffle 使用 testable RNG。

测试允许固定 seed。

必须验证：

- round 内不重复；
- Context size > 1 时新 round 首 Track 不立即等于上轮最后 Track；
- one-track Context；
- Previous 不随机。

---

# 98. Critical Race Test

必须测试：

```text
Load A generation=10
Load B generation=11
Ended A generation=10 arrives
```

期望：

```text
ignore Ended A
B remains current
```

---

# 99. LRC

自己的 domain model：

```rust
struct LyricLine {
    at: Duration,
    text: String,
}

struct Lyrics {
    lines: Vec<LyricLine>,
}
```

Parser dependency 不得泄漏进 UI。

支持：

```text
[00:12.30]Hello
[offset:+250]
```

Lines 排序。

当前 index：

```text
partition_point / binary search
```

不要每 100ms 从第 1 行 linear scan。

---

# 100. Player Bar Lyrics

只显示三行：

```text
previous
> current
next
```

不用 Vertical lyrics panel。

Current lyric index 改变时：

```text
update visible window
```

长歌词行使用 ScrollingText。

---

# 101. Progress Gauge

使用 Ratatui Gauge 或等价 Widget。

ratio：

```text
position / duration
```

处理：

```text
duration unknown
duration = 0
position > duration
```

最终：

```text
clamp 0..1
```

---

# 102. User-visible Error Popup

Error Popup 至少显示：

```text
Error
<short message>

Enter / Esc to close
```

关闭 error 不自动执行其它操作。

Track load error 后仍：

```text
Stopped
```

---

# 103. Empty / Loading UI

Library loading：

```text
Loading library…
```

Empty：

```text
No tracks
```

Offline：

```text
Library offline — showing cached metadata
```

Unavailable Track：

- style `unavailable`；
- 仍可显示；
- Enter 时尝试加载并产生明确错误。

---

# 104. Source and Browser State

App 需要区分：

```text
selected source
browser mode
browser selection
focus
search
```

Browser mode 至少：

```rust
enum BrowserMode {
    Tracks(SourceKind),
    Albums,
    AlbumTracks(Cid),
}
```

具体命名可优化。

---

# 105. Search State

推荐：

```rust
struct SearchState {
    active: bool,
    query: String,
    filtered_indices_or_ids: Vec<...>,
    selected: usize,
}
```

不要复制所有 Track 对象。

---

# 106. UI Selected vs Playing

必须区分：

```text
selected Track
current playing Track
```

它们可能不同。

Theme 中：

```text
selected
playing
```

要分开。

如果一行同时：

```text
selected + playing
```

使用明确的组合 style 或优先规则。

推荐 selected focus marker `>` 始终保留。

---

# 107. No Nerd Font

不依赖 Nerd Font。

可以使用：

- Unicode box drawing；
- 普通字符；
- Gauge。

不要让图标字体成为功能条件。

---

# 108. Repository Structure

目标：

```text
src/
├── main.rs
├── app.rs
├── model.rs
├── config.rs
├── settings.rs
├── error.rs
│
├── ui/
│   ├── mod.rs
│   ├── sources.rs
│   ├── browser.rs
│   ├── player_bar.rs
│   ├── scrolling_text.rs
│   ├── playlist.rs
│   ├── help.rs
│   └── popup.rs
│
├── input/
│   ├── mod.rs
│   └── keymap.rs
│
├── player/
│   ├── mod.rs
│   ├── engine.rs
│   ├── context.rs
│   ├── history.rs
│   └── shuffle.rs
│
├── library/
│   ├── mod.rs
│   ├── catalog.rs
│   ├── fallback_scan.rs
│   ├── snapshot.rs
│   └── metadata.rs
│
├── lyrics/
│   ├── mod.rs
│   └── lrc.rs
│
└── db/
    ├── mod.rs
    ├── migrations.rs
    └── repository.rs
```

如果确实能通过合并极小文件让结构更清晰，可以适度合并。

不要为了形式强制一文件一个概念。

---

# 109. Coding Rules

必须：

```text
cargo fmt --check
cargo clippy
cargo test
cargo build --release
```

通过。

正常媒体错误：

```text
Result
```

不是 panic。

禁止 runtime：

```rust
unwrap()
expect()
```

处理外部数据，除非前面有不可违反的不变量证明并有注释。

---

# 110. Documentation

必须包含：

```text
README.md
```

README 至少说明：

1. 项目是什么；
2. Windows build；
3. Linux build；
4. config.toml；
5. Monster Siren media contract；
6. keybindings；
7. supported formats；
8. fallback scan；
9. SQLite state；
10. common errors；
11. architecture summary。

可以增加：

```text
docs/architecture.md
```

如果确实有帮助。

---

# 111. Build

最终必须保证：

```bash
cargo build --release
```

是当前正式交付方法。

不要花时间实现 release packaging。

---

# 112. License

当前项目私有。

Cargo.toml 不要求声明开源 license。

不要加入强 copyleft 依赖，除非用户明确批准。

---

# 113. Forbidden Implementation Shortcuts

禁止：

- TODO；
- FIXME 代替功能；
- Stub；
- placeholder；
- fake playback；
- fake search；
- fake database；
- unused menu；
- no-op key；
- “代码过长所以省略”；
- 只实现 happy path。

---

# 114. Forbidden Architectural Assumptions

禁止自行改变：

```text
Previous = true history
Sequential end = Stop
RepeatOne natural end = same song
Shuffle = no duplicate forward round
No independent Queue
Search != PlaybackContext
Canonical metadata > Lofty Tag
AlbumInfo.songs = canonical order
CID = Track identity
one Library Root
Player filesystem read-only
Lyrics in Player Bar, exactly three lines
Theme compile-time
Keymap compile-time
No Tokio
No network
No mouse
No auto-skip bad tracks
```

---

# 115. Acceptance Criteria

至少确保下面全部成立。

## Sequential End

```text
Given Context = [A,B,C]
And Current = C
And Mode = Sequential
When C ends
Then Stopped
And do not play A
```

## Previous

```text
Given playback history A→B→D
When Previous on D
Then B plays
```

## Paused Next

```text
Given Paused
When Next
Then next Track starts from 0
And state = Playing
```

## Invalid Next

```text
Given current ends
And next file is invalid
When auto advance happens
Then Error
And Stopped
And no further auto skip
```

## Canonical Metadata

```text
Given Catalog title != embedded Tag title
Then use Catalog title
```

## Album Order

```text
Given AlbumInfo.songs=[C,A,B]
Then Album Browser=[C,A,B]
```

## Empty Catalog

```text
Given empty data.json
Then ask fallback scan
```

## Malformed Catalog

```text
Given malformed non-empty data.json
Then show Catalog Error
And do not fallback automatically
```

## Search

```text
Given Playlist original=[A,B,C,D]
And filter result=[B,D]
When Enter D
Then context remains original [A,B,C,D]
```

## Long Text

```text
Given nonfocused long title
Then truncate

Given focused selected long title
Then scroll
```

## Lyrics

```text
Given LRC
When timestamp changes
Then previous/current/next updates
```

## Resize

```text
Given terminal becomes <72x16
Then no panic
And show too small
```

## Generation

```text
Given stale event gen10
And current gen11
Then ignore gen10
```

## Offline

```text
Given library disk unavailable
And cache exists
Then show cached library as unavailable
```

---

# 116. Ambiguity Blocking Rule

如果实现过程中发现任何当前规格无法唯一确定、并且会显著影响以下任一方面的问题：

- 用户可见行为；
- Playback State；
- PlaybackContext；
- Playback Mode；
- Previous / Next；
- Catalog semantics；
- Metadata；
- Filesystem behavior；
- TUI layout；
- Keyboard；
- Audio Backend；
- Third-party dependency；
- Concurrency；
- Security；
- Platform compatibility；
- Persistence；
- Build；

不要自行采用：

```text
最常见
最合理
别人家的播放器行为
```

必须暂停受影响部分并明确列出：

1. 歧义是什么；
2. 为什么现有规格无法唯一决定；
3. 可选方案；
4. 各方案差异；
5. 需要用户确认什么。

但是：

**不要把纯粹的局部代码组织、变量命名、私有函数拆分、测试辅助代码等低影响工程细节当成需要用户决定的问题。**

项目已经明确授权：

```text
只要不改变产品行为与已冻结架构原则，
优先自行选择最清晰、最少包袱的实现。
```

---

# 117. Implementation Order

严格按依赖顺序完成。

## Phase 0

先固定：

- Cargo.toml；
- Domain Models；
- Error Types；
- Settings；
- Compile-time Config；
- Keymap；
- DB schema/migrations；
- Player Command/Event；
- App State。

## Phase 1

Terminal/TUI skeleton：

- Raw Mode；
- Alternate Screen；
- RAII restore；
- Sources；
- Browser；
- Player Bar；
- resize；
- key actions。

## Phase 2

Player Engine：

- Rodio output；
- load；
- pause；
- seek；
- volume；
- position；
- ended；
- generation。

## Phase 3

Canonical Library：

- paths；
- DataJson DTO；
- deserialize；
- validate；
- LibrarySnapshot；
- duration probe。

## Phase 4

SQLite：

- favorites；
- playlists；
- state；
- cache。

## Phase 5

Playback semantics：

- Context；
- Sequential；
- RepeatOne；
- Shuffle；
- Previous history。

## Phase 6

Search：

- Nucleo；
- current context；
- Search Mode。

## Phase 7

Lyrics：

- LRC；
- sync；
- Player Bar three lines。

## Phase 8

Fallback：

- Empty Catalog prompt；
- direct source scan；
- fallback metadata；
- fallback lyrics。

## Phase 9

Polish：

- ScrollingText；
- Theme；
- Help；
- Error Popup；
- loading/offline states。

## Phase 10

Tests + Documentation。

---

# 118. Large-output Rule

如果你无法在一次输出中完整生成整个项目：

1. 不重新设计已冻结接口；
2. 不偷偷修改 Schema；
3. 不重复生成已经确认完成的文件；
4. 每个阶段尽可能保持项目可编译；
5. 下一阶段必须基于上一阶段现有代码继续；
6. 如果必须修改旧文件，明确列出修改原因和 diff 范围。

不要因为输出限制把必要实现替换成 TODO。

---

# 119. Final Deliverable

最终项目必须包含所有源文件和配置。

交付前执行/检查：

```bash
cargo fmt --check
cargo clippy --all-targets --all-features
cargo test
cargo build --release
```

修复所有由本项目代码导致的：

- compile errors；
- test failures；
- Clippy correctness warnings；
- obvious terminal lifecycle bugs。

最终给出：

1. repository tree；
2. build commands；
3. config location；
4. first-run instructions；
5. keybindings；
6. supported media；
7.已知且属于 Out of Scope 的限制。

最重要的目标不是“代码很多”。

最重要的目标是：

> 得到一个行为确定、模块职责清晰、可以长期实际使用、不会因为追求通用性而背负过度复杂度的个人 Rust TUI 音乐播放器。