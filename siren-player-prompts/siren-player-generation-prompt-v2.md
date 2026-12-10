# 最终代码生成 Prompt：Rust TUI 本地音乐播放器 v2

> **版本：v2｜修订日期：2026-09-14。** 本文是完整替换版，不是追加补丁。
>
> 本次冻结六项交互：NAV-01 Browser 三分之一跟随滚动、NAV-02 Album 返回位置、NAV-03 各 Source/Playlist 独立位置记忆、UI-01 Player Bar 七行内容（含边框九行）、UI-02 PlaylistPicker 标记与文字高亮、TEXT-01 首尾间隔三个空格的连续循环。
>
> 以上行为直接写入正文及 AC-019～AC-044。不得恢复与之相反的旧布局、位置归零或末尾等待后复位逻辑。原有音频、媒体库、SQLite、快捷键、隐私和平台约束继续有效，不因本次交互修订而扩展产品范围。

本文件自包含，可单独用于从零生成完整项目，不需要提供旧代码或此前对话。与同版《TUI 音乐播放器最终冻结规格 v2》共同使用时，规格定义产品行为，本 Prompt 补充实现组织与交付责任；两份文件对六项交互和 AC 使用同一契约，不以旧版文本覆盖新版条款。

---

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
- 三行同步歌词，上下各一行留白；Player Bar 七行内容、含边框九行；
- 当前上下文 fuzzy search；
- TUI；
- Unicode 安全文本；
- NAV-01 Browser 三分之一跟随滚动；
- NAV-02 Album 父列表返回位置；
- NAV-03 各 Source/Playlist 独立位置记忆；
- UI-02 PlaylistPicker 箭头、文字选中颜色和加粗；
- TEXT-01 超长文本首尾连续循环，间隔三个空格；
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

Source 身份和 Sources 行号不是同一概念。每个自定义 Playlist 用数据库 ID 标识，当前 Browser 选择和视口按 NAV-03 独立记忆。左侧选择变化立即切换 Browser 预览，不能延迟到 Enter 才保存离开位置。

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

### 搜索状态与位置记忆的边界

Search 是当前 Browser context 的临时过滤，不是新 Source。搜索使用自己的结果索引/视口，不能把它们直接作为完整列表的索引覆盖其他 Source 的 Bookmark。

Track 搜索 Enter 后，先记录选中 CID，再按原规则创建未过滤 Source 的 PlaybackContext、清空 query 并恢复完整 Source；完整列表按该 CID 维持选中并保证可见。Search Esc 只清除当前过滤，不触发隐式播放，也不从 Album Tracks 同时返回父层。

Albums 搜索 Enter 的身份与父列表返回位置按 NAV-02。Source 实际切换时不得携带上一 Source 的 query；需要保存返回身份时用 CID 映射到未过滤 Source，而不是把过滤结果的行号当原始索引。会话内 Source Bookmark 不包含 query 或 Search history。

---

# 56. TUI Layout

主界面必须遵循：

```text
┌ Sources ────────────┬ Browser ───────────────────────────────────────────────────────┐
│                     │                                                                │
│ > Library           │ > Song A                         Artist A                      │
│   Albums            │   Song B                         Artist B                      │
│   Favorites         │   Song C                         Artist C                      │
│                     │   Song D                         Artist D                      │
│ Playlists           │   Song E                         Artist E                      │
│   Chill             │                                                                │
│   Coding            │                                                                │
│                     │                                                                │
├─────────────────────┴────────────────────────────────────────────────────────────────┤
│ Playing: Song A — Artist A                                                Sequential │
│                                                                                      │
│                                    previous lyric                                    │
│                                   > current lyric                                    │
│                                      next lyric                                      │
│                                                                                      │
│ 01:24  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  03:52     Vol 75%                │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

Lyrics 只能出现在底部 Player Bar 的三行区域。

不要重新设计独立 Lyrics Panel。

图中歌词上下两条空行是正常布局的固定内容，不是示意留白。按 UI-01 实现七行内容、九行含上下边框高度，并据此计算上方 Browser 的真实可用项目行数。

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

<!-- CONTRACT NAV-01 BEGIN -->
### NAV-01：Browser 三分之一跟随滚动

本条适用于 Browser 内的 Library、Favorites、Playlist、Albums 父列表、Album Tracks，以及这些视图的搜索结果。Sources 和弹窗只须保证自己的选中项可见，不强制使用 Browser 的三分之一锚点。

必须区分三个量：

```text
selected_index = s  // 选中项在当前可见结果集合中的索引
viewport_offset = o // 列表第一条可见项目的索引
selected_row = s - o // 选中项相对于列表内容区首行的屏幕行
```

`selected_index` 与 `viewport_offset` 是分别维护的状态。不得每帧仅由 selected_index 推导“让选中项贴底”的起点，也不得只依靠列表 Widget 的默认 ensure-visible 行为代替本条交互。

有效列表高度 `H` 只包括真正可放列表项目的 terminal rows：必须扣除 Player Bar 占用的区域、Browser 边框，以及实际存在的固定标题、提示或搜索行；不得使用整个终端高度或 Browser 外框高度代替。列表项目固定占一行，长文本不得换行增加项目高度。

默认三分之一取整规则冻结为以下语义；除法参数 `3` 集中放在 `src/config.rs`，不得各 Widget 自行取整：

```text
N = 当前结果集合长度
H > 0 时：
    margin = min(floor(H / 3), floor((H - 1) / 2))
    upper_anchor = margin
    lower_anchor = H - 1 - margin
    max_offset = max(N - H, 0)

以上索引和锚点均为 0-based。
例如 H = 12：upper_anchor = 4，lower_anchor = 7。
```

向下 `j/↓`：先移动选中项；在到达 lower_anchor 前，viewport_offset 保持不动。继续向下且还有内容可滚动时，列表向上滚动，使选中项停留在 lower_anchor。达到最后一页 `o = max_offset` 后，列表停止滚动，选中项自然继续向下走到最后一项。

向上 `k/↑`：对称处理，使用 upper_anchor；达到第一页 `o = 0` 后，列表停止滚动，选中项自然继续向上走到第一项。

方向改变时，先让选中项在两个锚点之间自然移动，不立即把整页跳到另一侧锚点。逐步移动可采用以下等价状态转换，最后做安全的可见性裁剪：

```text
Down 实际改变选择后：o = max(o, saturating_sub(s_new, lower_anchor))
Up   实际改变选择后：o = min(o, saturating_sub(s_new, upper_anchor))
之后将 o 限制到 0..=max_offset，并确保选中项可见。
```

明确的边界与例外：

- `gg` 直接选第一项并令 `o = 0`；`G` 直接选最后一项并令 `o = max_offset`，不强制停在锚点。
- `N <= H` 时 `o = 0`，不得为了制造锚点而向末尾滚出空白页；`N = 0` 时没有有效选中项，展示 Empty UI，内部占位索引不得用于访问数组。
- `H = 0` 时不渲染项目、不做减一溢出或除零；`H = 1/2` 时锚点按公式安全退化。
- 按住方向键到首尾后，未改变选择的按键不得导致视口跳动；`draw`、tick、播放进度事件、普通焦点切换不得重新施加方向锚点。
- 返回列表、恢复书签或 resize 时，只做维持可见性和合法范围所需的最小调整，不把恢复的位置重新吸附到锚点。
- 小于 Minimum Terminal 时保留最后正常 Browser 状态和会话书签；恢复正常尺寸后再按实际 H 裁剪，不用临时 H=0 覆盖历史位置。

有效视图中的不变量：`0 <= o <= max_offset`，且非空并有显示空间时 `0 <= s < N`、`o <= s`、`s - o < H`。整数运算必须 checked/saturating 或有清晰的不变量证明，不得依靠溢出后的结果。
<!-- CONTRACT NAV-01 END -->

---

# 58. Albums Browser

<!-- CONTRACT NAV-02 BEGIN -->
### NAV-02：Album 进入与 Esc 返回

```text
Sources 实际切换到 Albums → Albums 父列表
Browser 选中 Album 并 Enter → 该 Album 的 Track 列表
Normal 模式在 Album Tracks 执行 Esc → 返回 Albums 父列表
```

进入专辑前必须保存独立的父列表书签，至少包含：Album CID、它在未过滤 Albums 父列表中的索引，以及进入时相对于列表内容区的屏幕行；也可同时保存 viewport_offset。子列表的选中项、滚动、播放和搜索不得覆盖这份父列表记录。

数据和终端尺寸未改变时，Esc 必须恢复**同一 Album、同一选中索引、同一 viewport_offset、同一屏幕行**，不是仅保证该 Album 出现在屏幕内，也不是回到第一个 Album。

数据或尺寸发生变化时，按以下顺序恢复：

```text
1. 优先在当前完整 Albums 列表中按原 Album CID 找回身份。
2. 原 CID 消失时，选择 min(原索引, 当前长度 - 1)；空列表则没有选择。
3. 尽量保留原屏幕行；以当前 H 和列表长度安全裁剪，选中项可见优先。
```

对于原屏幕行 `r_saved`，恢复可采用：`r = min(r_saved, H - 1)`，`o = saturating_sub(s, r)`，再限制到合法 offset 并确保可见；H=0 时延后可见性调整。恢复后不得再次调用会把位置归零或强制吸附到锚点的初始化逻辑。

每次从父列表 Enter 专辑都先更新父列表书签；新打开的专辑 Track 列表从第一首开始。本次不新增“每个专辑内部位置的长期访问历史”。单纯 `h/l` 切换焦点仍保留当前专辑页、该页选中项和视口。

搜索与导航层级必须分开：

- 在 Albums 搜索结果 Enter 专辑时，先保存 Album CID、其未过滤父列表索引和当时屏幕行，再清空 query、退出 Search，打开专辑。
- 此后 Esc 返回**完整 Albums 父列表**，按 CID 和原屏幕行恢复；不恢复旧 query，不把搜索结果索引误当完整父列表索引。
- 在 Album Tracks 内仍处于 Search 时，第一次 Esc 只取消搜索；回到 Normal 后第二次 Esc 才返回 Albums，不能一次 Esc 连续弹出两层。
- 退出专辑页后切到别的 Source 再回 Albums，以及从专辑页直接切走后再回 Albums，都按 NAV-03 恢复父列表书签，而不是自动重新进入专辑。

父列表书签属于会话内状态。重启恢复在专辑页、但没有会话父书签时，Esc 按当前 Album CID 定位父列表并确保可见；不得谎称恢复了从未持久化的旧屏幕行。歌曲 CID 与 Album CID 的字符串即使相同，也不得串用两种条目的身份。
<!-- CONTRACT NAV-02 END -->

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

focus 只表示当前输入接收区域，不等于选中 Track、当前播放 Track 或 Browser 上下文。单纯 h/l 不重新加载列表、不清空选择或 viewport_offset；Sources 中 Enter 只把焦点交给其当前 Browser 预览。PlaylistPicker 打开时按模态输入规则处理，下层列表不得继续响应选择移动。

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
    // 含上下边框；默认由七行内容推导为九行。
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

player lyric rows = 3
lyric padding above = 1
lyric padding below = 1
player bar content height = 7
player bar total height = 9

min width = 72
min height = 16
```

不要在 Widget 中散落数字。

推荐以 `PLAYER_LYRIC_PADDING_ROWS = 1` 配合基础内容行和边框推导总高度；确保 UI-01 行坐标与此配置一致。NAV-01 的锚点除数默认 3、TEXT-01 的三个滚动参数也集中于 config.rs，均不进入 runtime config.toml。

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

Terminal too small 期间保留最后正常 Browser 状态和会话书签，不把临时零高度写成新的历史位置；扩大后用共享布局计算有效 H，并按可见性安全裁剪。正常 72×16 仍必须容纳九行 Player Bar，不提高阈值或撤销留白。

---

# 62. Player Bar

<!-- CONTRACT UI-01 BEGIN -->
### UI-01：Player Bar 七行内容与歌词留白

本项目只采用这一种正常布局，不交付五行内容的另一分支。

“七行”指**不含上下边框的七行内容**，不是七行歌词，也不是含边框七行。内容顺序固定：

```text
内容第 1 行：Playback Status + Track + Artists + Playback Mode
内容第 2 行：完整空白行
内容第 3 行：Previous lyric
内容第 4 行：> Current lyric
内容第 5 行：Next lyric
内容第 6 行：完整空白行
内容第 7 行：Position + Gauge + Duration + Volume
```

```text
歌词内容行数 = 3
歌词上方 padding = 1 terminal row
歌词下方 padding = 1 terminal row
Player Bar 内容高度 = 1 + 1 + 3 + 1 + 1 = 7
Player Bar 含上下边框总高度 = 2 + 7 = 9 terminal rows
```

布局常量集中于 `src/config.rs`，总高度应由内容行数、歌词 padding 和边框推导或通过断言保证一致。进度行固定在最后一个内容行，不能依赖旧的第 5 行下标。不得仅增大外框却仍把歌词紧贴歌曲信息或进度行。

空白行必须是真正的整行留白，不绘制文字、分隔符或额外歌词；长标题、歌词和状态不得自动换行占用它们。歌词继续只显示 previous/current/next，当前歌词继续有 `>` 和 current lyric style。歌曲、歌词超长时分别按 TEXT-01 处理。

无 Current Track 时显示 `No track selected`。无歌词时，previous 和 next 为空，current 为 `No lyrics`，上下两条 padding 仍保留。Idle、Loading、Playing、Paused、Stopped、无歌词和切歌时都不得塌缩为五行内容。

Minimum Terminal 继续为 `72×16`。正常布局在这一尺寸仍须使用九行 Player Bar，并给上方 Sources/Browser 留出可操作区域；不得为规避布局问题偷偷提高最小高度。低于最小尺寸按既有 Terminal too small 规则处理，扩大后恢复此七行内容布局，并重新计算 Browser 有效列表高度。

Player Bar 始终只读，不获得键盘焦点，不增加独立 Lyrics Panel。
<!-- CONTRACT UI-01 END -->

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

这些 horizontal scrolling 均采用 TEXT-01 的无缝首尾循环。当前 Sources 名称、Browser 的 Track/Album 项、PlaylistPicker 的选中名称也适用；未获得当前输入焦点的列表行只截断。所有列表项目固定单行，箭头不滚动，不能用 Wrap 破坏选中行几何。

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

实现 `ui/scrolling_text.rs` 或语义等价的统一组件。

<!-- CONTRACT TEXT-01 BEGIN -->
### TEXT-01：统一的无缝首尾循环 ScrollingText

所有适用的超长文本必须复用同一个 ScrollingText 组件，不得在 Browser、Sources、Player Bar 或 PlaylistPicker 各自实现字符串切片和计时算法。

适用对象：当前拥有输入焦点的选中项目（含 Sources 名称、Browser Track/Album、PlaylistPicker 目标）、Player Bar 的当前歌曲文字、三条可见歌词。未获焦点的普通/选中列表行只做 display-width 安全截断；模态弹窗打开时，下层列表不被误判为当前输入焦点。Player Bar 自身不获取焦点，其当前歌曲和歌词按既有只读展示规则允许滚动。

先进行统一 terminal sanitization，再按 Unicode grapheme cluster 划分文本，并用 terminal display width 裁剪。不得按 byte offset 或拆开的 Unicode scalar 拼接；不得让 ANSI/control characters、内嵌换行或半个宽字符破坏布局。

滚动轨道固定为：

```text
清理后的原文本 + 三个 ASCII 空格 + 清理后的原文本 + 三个 ASCII 空格 + …
```

三个空格是 U+0020，占三个 terminal cells；它们是新增间隔，原文本本身的合法空格仍保留。轨道在逻辑上无限循环，实现只须持有有限字素环或等价有界表示，不能随播放时间持续复制文本。

`src/config.rs` 的 compile-time 配置语义为：

```rust
pub struct ScrollConfig {
    pub initial_delay: std::time::Duration, // 默认 800 ms，只在本次滚动会话开始时等待
    pub step_interval: std::time::Duration, // 默认 200 ms，每步前进一个完整字素
    pub gap_spaces: usize,                 // 默认 3，首尾间隔空格数
}
```

到达尾部后，直接经过空格并显示下一份文本的开头；尾部和下一轮开头可同时出现在同一窗口。不得在尾部暂停、走回头路或把窗口突然复位到开头；周期回绕不重置 initial_delay。不得保留有效的 `end_delay` 字段或执行“末尾等待后复位”的旧分支。

确定性的计时语义：

```text
D = initial_delay = 800 ms
S = step_interval = 200 ms（必须 > 0，非法值需校验或安全钳制）
R = 文本字素数量 + gap_spaces
steps = floor(max(elapsed - D, 0) / S)
offset = steps mod R
```

因此开始至 elapsed=800ms 显示初始窗口，第一次移动发生在 elapsed=1000ms；后续每 200ms 前进一个完整字素。对于全角字素，一步可对应两个 terminal cells，这是字素步进而非字节或半字移动。长时间运行必须先取模再做窄整数转换，避免时间累计溢出。

ASCII 验收样例：`text = ABCDEFG`、`width = 5`、`gap_spaces = 3`，相邻 step 必须依次显示：

```text
ABCDE
BCDEF
CDEFG
DEFG␠
EFG␠␠
FG␠␠␠
G␠␠␠A
␠␠␠AB
␠␠ABC
␠ABCD
ABCDE
BCDEF
```

以上 `␠` 仅是文档中表示空格的记号，实际输出必须为空格，不显示这个记号。回到 ABCDE 后的下一步必须直接是 BCDEF，不再次停留 800ms。

组件生命周期和边界：

- 新选中对象、当前歌曲或该显示槽中的实际文本改变时，从 offset=0 开始新的 initial_delay。Browser/Sources 从不活跃重新获得输入焦点时允许开启新的展示会话；这不得改变垂直选择或视口。
- 不同显示槽独立计时；打开/移动 PlaylistPicker 不重置 Player Bar，歌词行变化不重置 Browser；稳定显示对象的普通 draw/tick 不得重置。
- 超长且 active 才循环；清理后文本宽度小于或等于可用宽度时，完整静态显示，不补上循环副本或分隔空格。
- active 的长文本不显示省略号；inactive 的长文本仍使用 ellipsis。宽度为 0 或空文本安全返回空显示，不取模零长度环。
- 右边界放不下完整字素时留空，不输出半个 CJK/Emoji；字素宽于整个窗口时不得死循环。裁剪结果的 terminal width 始终不超过窗口宽度。
- 窗口比三个间隔空格还窄时，经过间隔可短暂全空，随后开头正常进入；不能因此停止滚动或删除间隔。
- Resize 使用新宽度裁剪，不能把循环改回末尾复位式；宽度变化不应在每帧重复初始化时间。

单元测试应接收可注入 elapsed/clock，覆盖首轮等待、跨接缝和至少两轮循环；不得用真实 sleep 让测试变慢或依赖机器时序。渲染只展示组件结果，不能用阻塞循环推进动画。
<!-- CONTRACT TEXT-01 END -->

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

非颜色指示不是文字高亮的替代品。按 UI-02，PlaylistPicker 选中名称与箭头必须同时使用 THEME.selected + BOLD，并保留非颜色指示；不能只绘制 `>` 或只给箭头上色。最终样式通过 TestBackend 的 cell 检查验收。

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

<!-- CONTRACT UI-02 BEGIN -->
### UI-02：PlaylistPicker 必须同时有标记与文字高亮

Browser 选中 Track 后按 `a` 打开 PlaylistPicker，用于选择添加目标。打开后弹窗接管选择输入；Browser 的选中项、视口和 Source 书签不得被弹窗的 j/k 覆盖。

选中目标必须**同时**具有：

```text
非颜色指示：>
文字高亮：THEME.selected
强调：BOLD
```

高亮至少覆盖箭头及当前歌单名称的全部可见字符，不能只改变箭头的颜色，也不能让名称仍使用普通行样式。默认 `THEME.selected = Yellow`，未选中行为 `THEME.normal` 且不带选中 BOLD；使用统一 Theme，不在 popup 中硬编码颜色。颜色失效时仍能靠箭头确定当前目标。

每个 Playlist 固定占一行。按弹窗**实际 inner Rect**计算可用宽度，扣除标记区和必要 padding 后再渲染名称；禁止根据旧固定宽度截断后交给带 Wrap 的 Paragraph 再次换行。默认标记区为两个 terminal cells：选中行 `> `，普通行两个空格。

当前选中的超长名称使用统一 TEXT-01 首尾循环；未选中名称安全截断加省略号。箭头固定，不属于滚动轨道。歌单较多时垂直滚动要保证目标可见；底部操作提示占独立固定行，不与歌单混排，也不参加选中索引计算。

当前选中名称的滚动计时独立于 Browser、当前歌曲及歌词。打开弹窗或实际更换目标时重置弹窗计时；已经在首尾但继续按 j/k 不重置；不能在每次 draw 或 tick 重置。

`j/k` 或方向键移动目标，Enter 添加到屏幕所选歌单，Esc 取消且不写入。重复添加同一 CID 仍只显示非致命提示，不生成重复 entry；无可用歌单时明确显示空状态，Enter 不得越界或写入错误目标。关闭弹窗后回到原 Browser 位置，不自动播放或改变 PlaybackContext。

必须用 TestBackend 检查具体 cell 的颜色/Modifier；只断言字符串中出现 `>` 的测试不足以验收本条。
<!-- CONTRACT UI-02 END -->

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

### 会话导航记忆不等于跨重启持久化

NAV-02 的 Album 父列表书签与 NAV-03 的多 Source 位置表只要求在本次进程会话内有效。SQLite 仍保存上面列出的 last selected Source、last Browser state 和播放恢复数据；不能因为新增会话记忆就删掉已有启动恢复要求，也不要求把所有访问过的歌单位置写入数据库。

仅焦点移动、逐项浏览和每帧绘制不得新增 SQLite 写入。重启时没有持久化过的会话屏幕行不承诺精确恢复；现有 Browser state 恢复后按实际列表、身份和尺寸做安全裁剪。数据库 schema/migration、播放从 0:00 停止恢复、不保存搜索词等原有原则不变。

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

### 布局准备与只读绘制

Browser 方向跟随、Source/Album 书签恢复和尺寸裁剪由 App/轻量视口状态负责；draw 只消费结果。可在绘制前用实际 Frame area 执行不访问 Infrastructure 的 layout/prepare 步骤，再以共享的几何计算绘制。

计算有效列表 H 与实际渲染必须使用同一套布局：扣除九行 Player Bar、边框和实际固定提示/搜索行。禁止一个路径仍按旧 Player Bar 高度估算行数；禁止 Widget 为了“让选择可见”再次覆盖已经恢复好的 viewport_offset。方向性锚定只能响应真实方向移动，不能在每帧 draw 中施加。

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

### 交互回归测试与交付闸门

NAV-01、NAV-02、NAV-03、UI-01、UI-02、TEXT-01 是阻断验收的功能需求，不是可留到 Polish 的可选体验建议。最终验收中的 AC-019～AC-043 必须逐项落实到实际 Rust 测试，AC-044 以真实交付审计记录验收；一项行为 AC 可由多个测试覆盖，但不得用“已考虑”“代码看起来正确”替代测试结果。

至少采用三层验证：

1. 纯状态/组件测试：检查 Browser 选中索引、viewport_offset、屏幕行、不变量和循环文本的确定时间输出。
2. App Action 序列测试：经实际 Action 处理入口执行 j/k、h/l、Enter、Esc、搜索、刷新与歌单操作；不能只直接构造一个已经正确的最终状态。
3. Ratatui TestBackend 渲染测试：检查选中对象的真实屏幕行、箭头与文字高亮 cell、歌词上下空白行、边框和进度行位置；不能只断言内存索引或某段文字存在。

测试夹具至少包括 100 首歌曲、100 个专辑、超过弹窗可见高度的歌单数，以及同 CID 出现在不同歌单、中文/Emoji/组合字符长文本。测试不得依赖真实声卡；播放隔离检查使用既有 Fake Audio Backend。对返回/Source 切换测试，同时断言未产生 PlayerCommand::Load、当前 PlaybackContext 和播放状态未被导航修改。

项目必须交付 `docs/interaction-acceptance.md`，列出每项 AC 对应的测试文件、测试函数、执行命令、实际状态与未执行原因；并给出可在真实终端复现六项交互的按键步骤。

交付前实际执行并保留结果：

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --locked
cargo build --release --locked
```

需要真实生成并随项目交付有效 Cargo.lock，不能手工编造锁文件。正常用户构建方式仍支持 `cargo build --release`。Windows/Linux 的验证结果分别列出，不能把 Linux 编译通过等同于 Windows 已验证。

若缺少工具链、系统依赖、真实终端或音频设备，应逐项标记“未执行/受阻”并说明原因，不得写成“通过”；可以交付完整候选源码，但不得宣称已经全部验收通过。静态审查、伪代码、独立 Python 行为模型、旧版本测试日志以及新增测试数量均不能替代当前交付源码的实际编译与测试。

任何已执行测试失败都必须修复或明确报告；不能通过删除用例、弱化断言、改回旧交互期望来制造通过。真实终端人工验收与自动化结果分开记录。只有实际验证通过的范围才能在交付说明中声称通过。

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

三行仅指歌词，不能据此缩减 Player Bar 总内容。必须按 UI-01 把它们放在内容第 3/4/5 行，上下分别为第 2/6 行空白，第 1 行是歌曲信息，第 7 行是进度音量，总高度含边框九行。任何歌词状态变化不得侵占 padding。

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
browser viewport_offset / visible rows
runtime source bookmarks
album parent bookmark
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

<!-- CONTRACT NAV-03 BEGIN -->
### NAV-03：Sources 切换时的独立位置记忆

必须为 Library、Favorites、Albums 父列表和每一个自定义 Playlist 分别保存会话内 Browser 位置；不得只设置一份“上一次列表位置”。

建议采用轻量 SourceKey 和 Bookmark，命名可调整，但语义不能缺失：

```text
SourceKey = Library | Favorites | Albums | Playlist(数据库 ID)
Bookmark = 选中对象的稳定身份 + 原索引 + 原屏幕行
           （viewport_offset 可直接保存，或由索引和屏幕行等价推导）
```

Playlist 记忆必须以数据库 ID 为键，不能使用名称、Sources 行号或当前歌曲 CID 代替 Source 身份。Track 身份用 Track CID；Album 身份用 Album CID，并保持所属上下文和条目类型的区别。

Sources 中移动选中项会立即切换 Browser 预览，所以记忆保存必须发生在**Source 身份实际变化的那一次动作中，且在替换/清空旧视图之前**，不能等用户按 Enter 或再次让 Browser 获取焦点时才保存。

```text
在 Playlist P 浏览并移动到歌曲 X
→ h：焦点移到 Sources，P 的 Browser 状态不变
→ Sources 中 j/k 选到 Q：保存 P，再恢复 Q 或初始化首次访问的 Q
→ 在 Sources 中移回 P：立即恢复 P 的 X 和原视觉位置
→ l 或 Enter：仅把焦点交回 Browser，不能再次初始化 P
```

返回已访问 Source 时，在列表和终端尺寸不变的条件下，必须恢复同一 CID、同一索引、同一 viewport_offset 和同一屏幕行；不能仅恢复歌曲身份后把它贴到首行、底行或方向锚点。未访问过的 Source 才从第一项、offset=0 开始。

恢复、刷新和变更的确定规则：

- 优先按原 CID 找回；顺序改变仍选同一对象，尽量维持原屏幕行。原对象已删除时回退到原索引处的下一邻近有效项，若超出长度则取最后一项；空列表显示空状态。
- 窗口缩小或列表变短时，只做保证有效范围、可见性和不产生空白尾页所需的调整。
- 同一首歌出现在 P 和 Q 时，两份 Bookmark 互不覆盖；重命名歌单、Sources 重排或新增其他歌单不改变原歌单的记忆归属。
- 删除 Playlist 时清理对应 Bookmark；数据库未来复用同一 ID 创建的新歌单不得继承旧记忆。左侧歌单重载时也优先按 ID 维持当前 Source 身份。
- 删除正在浏览的 Playlist 后回到 Library，并恢复已有 Library Bookmark；没有 Library Bookmark 才初始化为首项。
- Sources 在首尾继续按 j/k，或 gg/G 的目标仍是当前同一 Source，不构成重新进入，不得清空 Browser 状态。仅 h/l、弹窗开关、tick 或播放事件也不得清空它。
- 从 Album Tracks 切走时，为 Albums 保存父列表书签；回到 Sources 的 Albums 项时显示父列表并恢复它，而不是保存子列表 Track CID 到父列表位置。
- 失败的 Refresh、加载中的临时空视图或 Library Offline 不能被当成对象已删除；只有成功确认的新数据或明确删除操作才触发相应失效处理。

浏览位置与播放完全独立：上述移动、恢复、清空搜索和缩放不得改变 Current Track、PlaybackContext snapshot、Previous history、Shuffle round、播放位置或播放状态，不得发送隐式 Play/Load。

这份多 Source 记忆只存在当前进程会话。原有 SQLite 的 last selected Source / last Browser state 启动恢复要求仍保留；本条不要求跨重启保存所有 Source 的访问位置，不新增搜索历史，也不为每次焦点移动写数据库。
<!-- CONTRACT NAV-03 END -->

可使用轻量 BrowserViewport 与 SourceBookmark 领域状态，或语义等价的局部模型；不需要通用路由框架或导航历史系统。父列表 Bookmark、当前 Browser 视口和 Search 过滤状态必须分开，不得靠一次 rebuild_view() 统一归零。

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

filtered_indices_or_ids 与 selected 属于当前过滤视图，不直接替代未过滤 Source 的 Bookmark。离开搜索时先取得稳定 CID，再映射回当前完整 Source；Album 父列表索引按 NAV-02 保存，不能使用过滤行号。Search query/history 不进入会话 Source Bookmark 或 SQLite 持久化。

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

此外必须区分“所在区域仍选中此项”和“此项正拥有输入焦点”：只有当前焦点选中项按 TEXT-01 滚动；Player Bar 的只读歌曲/歌词除外。PlaylistPicker 的选择不是 Browser 的选择，其箭头、THEME.selected 和 BOLD 按 UI-02 同步显示。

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
cargo clippy --all-targets --all-features -- -D warnings
cargo test --locked
cargo build --release --locked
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

命令必须对当前交付源码实际执行；无环境时按第 96、119 节明确标记未执行，不能把“必须通过”解释为可以未经执行就宣称通过。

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

另外必须交付 `docs/interaction-acceptance.md`：列出六项交互契约、AC-019～AC-044 对应测试/审计记录、实际执行状态和真实终端手动按键复现步骤。README 的布局行数、滚动说明和位置记忆范围必须与当前代码一致，不保留旧交互作为现行说明。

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
Lyrics in Player Bar, exactly three lyric lines
Player Bar = seven content rows + two border rows
One blank content row above and below the three lyric rows
Browser one-third directional follow, selection != viewport
Album parent return restores identity + visual position
Per-Source/Playlist runtime bookmarks keyed by stable identity
PlaylistPicker marker + selected text color + BOLD
ScrollingText = endless text + three spaces, no end pause/reset
Theme compile-time
Keymap compile-time
No Tokio
No network
No mouse
No auto-skip bad tracks
```

这些已确认的交互不能再次当作未指定偏好，也不能以 Widget 默认行为覆盖。NAV-01～NAV-03、UI-01～UI-02、TEXT-01 与对应 AC 是实现和评审依据。

---

# 115. Acceptance Criteria

以下 AC-001～AC-044 与同版最终冻结规格一致，全部属于验收范围。AC-019～AC-043 检查新增交互及其集成，AC-044 检查实际交付证据。

## AC-001 Sequential End

```text
Given 当前 PlaybackContext 为 [A, B, C]
And C 正在播放
And Mode = Sequential
When C 自然播放结束
Then status = Stopped
And 不重新播放 A
And Current CID 保持 C
```

## AC-002 Previous

```text
Given 成功播放历史为 A → B → D
And 当前正在播放 D
When 用户执行 Previous
Then 播放 B
And 不根据当前 Browser index 重新计算 Previous
```

## AC-003 Paused Next

```text
Given 当前歌曲处于 Paused
When 用户执行 Next
Then 加载下一歌曲
And 从 0:00 开始
And status = Playing
```

## AC-004 Invalid Next

```text
Given 当前歌曲自然结束
And 下一歌曲文件不存在或无法 Decode
When Player 尝试自动加载
Then 显示 Error Popup
And status = Stopped
And 不自动继续尝试再下一首
And TUI 保持可操作
```

## AC-005 Empty Catalog

```text
Given data.json 为 0 bytes 或合法但无 SongInfo
When Library 初始化
Then 显示是否扫描 source/ 的确认

When 用户选择 No
Then Library 保持为空

When 用户选择 Yes
Then 在后台扫描 source/ 直接子文件
And TUI 不冻结
```

## AC-006 Malformed Catalog

```text
Given data.json 非空
And JSON 无法解析
When Library 初始化
Then 显示 Catalog Error
And 不自动扫描 source/
And 不修改 data.json
```

## AC-007 Canonical Metadata

```text
Given SongInfo.name 与文件 Embedded Tag title 不同
When Canonical Catalog 加载
Then UI 使用 SongInfo.name
And Lofty title 不覆盖它
```

## AC-008 Album Order

```text
Given AlbumInfo.songs = [C, A, B]
When 用户打开该 Album
Then Browser 顺序为 C, A, B
```

## AC-009 Search Context

```text
Given 当前正在浏览 Playlist P
And P 原始顺序为 [A, B, C, D]
When 用户搜索后只显示 [B, D]
And 用户 Enter D
Then D 开始播放
And Search Mode 退出
And filter 清空
And PlaybackContext 仍基于 [A, B, C, D]
```

## AC-010 Playlist Snapshot

```text
Given Playlist P = [A, B, C]
And B 正在通过 P 的 PlaybackContext 播放
When 用户把 Playlist P 修改为 [B, C, A]
Then 当前 PlaybackContext 仍保持 [A, B, C]
Until 用户再次从 P Enter 一个 Track
```

## AC-011 Long Text

```text
Given 一个未获得焦点的 Track title 超出可用 terminal width
Then 使用 display width 安全截断

Given 同一 Track 成为 focused selected item
Then 使用 ScrollingText 水平滚动
```

完整循环输出、间隔和时间语义还必须通过 AC-036～AC-040；不能把任何形式的“有滚动”都视为符合验收。

---

## AC-012 Lyrics

```text
Given 当前歌曲存在合法 LRC
When position 进入下一歌词 timestamp
Then Player Bar 显示 previous/current/next
And current line 有 > 标记
And current line 使用 current lyric style
```

同时必须满足 UI-01：歌词上下各一行真正空白，Player Bar 七行内容、含边框九行；具体渲染验收见 AC-034～AC-035。

---

## AC-013 Resize

```text
Given 正常终端尺寸
When 用户缩小到低于 MIN_WIDTH/MIN_HEIGHT
Then 显示 Terminal too small
And 应用不 panic

When 用户再次扩大
Then 自动恢复正常 UI
```

Resize 不能清空原 Source/Album 位置记忆；恢复后的选中项与视口按 NAV-01～NAV-03 做必要裁剪，布局按 UI-01，不能回退旧高度。

---

## AC-014 Generation Race

```text
Given A generation=10
And 用户快速切换到 B generation=11
When A 的 Ended(10) 延迟到达
Then App 忽略 Ended(10)
And B 不被错误推进
```

## AC-015 Library Offline

```text
Given 上一次成功加载过 Library
And 当前 Library Root 临时不可访问
When 应用启动
Then 从 derived cache 展示上次 Library
And Tracks 标记 unavailable
And 不把 Library 当成已删除
```

## AC-016 Terminal Restore

```text
Given 应用已进入 raw mode + alternate screen
When 用户 q / Ctrl+C 正常退出
Then raw mode 被关闭
And alternate screen 被退出
And cursor 被恢复
```

## AC-017 No Mouse

```text
Given 应用启动
Then 不启用 Mouse Capture
```

## AC-018 Private Local App

```text
Given 正常使用播放器
Then 不执行任何未授权网络请求
And 不上传 telemetry / metadata / crash report
```

---

## AC-019 Browser 向下跟随锚点

```text
Given Browser 有 N=100 项，有效项目行 H=12，初始 s=0、o=0
When 连续执行 Down
Then 到 s=7 时 o 仍为 0
And 到 s=8 时 o=1、selected_row=7
And 到 s=40 时 o=33、selected_row=7
And Ratatui 实际选中行与该状态相符，不能贴住内容区底行
```

---

## AC-020 Browser 向上与换向

```text
Given N=100、H=12，已向下到 s=40、o=33
When 连续 Up 到 s=39、38、37
Then o 均保持 33，选中项自然上移
When 再 Up 到 s=36
Then o=32、selected_row=4
When 再 Down 到 s=37、38、39
Then o 仍为 32
When 再 Down 到 s=40
Then o=33、selected_row=7
And 换向不立即跳到另一侧锚点
```

---

## AC-021 首尾、跳转与短列表

```text
Given N=100、H=12
When Down 到 s=95
Then o=88
When 继续 Down 到 s=99
Then o 仍为 88，selected_row 依次自然下移，最终为 11
When G
Then s=99、o=88
When gg
Then s=0、o=0
And 向上到第一页后 o 不再减少，选中项可以继续到 s=0
And 穷举短列表 N<=H、N=0、H=0/1/2 时均不越界、不溢出、不滚出空白尾页
```

---

## AC-022 渲染与缩放不得覆盖恢复位置

```text
Given 已恢复 s=40、o=35、selected_row=5，H=12
When 多次 draw/tick、更新播放进度或 h/l 切换焦点
Then s=40、o=35 保持，不强制重新锚定为 row=4 或 row=7
When 缩小窗口至选中项不再可见
Then 仅作保证可见性所需的 offset 调整
When 缩到 Minimum Terminal 以下后再恢复
Then 会话书签没有被临时零高度覆盖，正常列表恢复且选择有效
```

---

## AC-023 Album Esc 完整恢复

```text
Given Albums 父列表中某 Album A 为 s=40、o=33、row=7
When Enter A，移动专辑内歌曲选中项，然后 Esc
Then Browser 回到 Albums 父列表
And 仍选中 Album A，s=40、o=33、row=7
And 不选中第一个 Album，也不把 A 重新放在首行或底行
And 连续重复进入不同专辑再返回，每次恢复各自本次进入前的父位置
```

---

## AC-024 Album 返回时的数据变化

```text
Given 已保存 Album A 的父列表身份、索引和屏幕行
When 专辑内成功 Refresh 改变父列表排序，再 Esc
Then 优先按 Album CID 找回 A，并尽量保留原屏幕行
When A 已消失
Then 使用 min(旧索引, 新长度-1) 的有效邻近项
When 父列表变空或窗口缩小
Then 进入安全空状态或进行必要裁剪，不越界、不 panic
And 子列表 Track CID 即使与另一 Album CID 同名，也不能覆盖父书签
```

---

## AC-025 仅在 Sources 预览切换也恢复 Playlist

```text
Given Playlist P 中选中 Track X，s=40、o=33、row=7
When h 到 Sources，移动 Sources 选择到 Q，再移回 P
And 整个过程中没有进入 Q 的 Browser，也没有按 Enter 确认切换
Then P 的 Browser 预览立即恢复 X、s=40、o=33、row=7
When l 或 Enter 把焦点移回 Browser
Then 上述位置仍不变
And Q 若已访问过也恢复自己的位置，未访问过才从第一项开始
```

---

## AC-026 Source 身份隔离

```text
Given 同一 Track CID X 同时存在于 Playlist P 和 Q，位置不同
And Library、Favorites、Albums 各有自己的已访问位置
When 轮流切换这些 Source
Then 每个 Source 恢复自己的身份、索引和视口，不串用同 CID 的位置
When 重命名 P，或新建其他歌单导致 Sources 重排
Then P 仍按数据库 ID 关联自己的书签
And 不能使用名称或 Sources 行号替代这个 ID
```

---

## AC-027 歌单删除与无效切换

```text
Given P、Library 已有会话书签
When 删除正在浏览的 P
Then 清理 P 的书签，回到 Library 并恢复 Library 原位置
When 新歌单复用了已删除 P 的数据库 ID
Then 新歌单首次访问仍从首项开始，不继承 P 的旧位置
When Sources 已在首尾继续 j/k，或 gg/G 指向当前同一 Source
Then 不触发重新初始化，不清空当前 Browser 的选择、视口或父书签
```

---

## AC-028 Albums 与 Sources 往返组合

```text
Given Albums 父列表选中 A，s=40、o=33、row=7
When Enter A，然后 h 到 Sources 并实际切换到 Library
When 再选 Sources 的 Albums
Then Browser 显示 Albums 父列表，不自动进入 A 的歌曲页
And 恢复 A、s=40、o=33、row=7
When 只是 h 后立即 l，Sources 身份未变
Then 仍留在 A 的歌曲页，并保留其原选择和视口
```

---

## AC-029 搜索与父列表记忆不混淆

```text
Given Albums 搜索结果中 A 的过滤索引与完整列表索引不同
When Enter A，再 Esc 返回
Then 清空搜索并返回完整 Albums 列表，按 Album CID 找回 A
And 尽量恢复进入时屏幕行，不把过滤索引当成完整列表索引
Given Album Tracks 中仍处于 Search
When 第一次 Esc
Then 只取消搜索，仍在 Album Tracks
When 再次 Esc
Then 才返回 Albums 父列表
And 搜索词、过滤索引不得串到其他 Source 的书签或 PlaybackContext
```

---

## AC-030 记忆生命周期与临时离线

```text
Given 会话内多个 Source 都已有书签
When Refresh 失败、加载期间暂时无结果或 Library Offline
Then 不能因此清空全部书签或认定全部条目已删除
When 正常关闭再启动
Then 按既有 SQLite 契约恢复最后 Source/Browser state
And 不要求恢复全部会话访问位置，不为此新增数据库访问历史
When 启动恢复在某专辑页但没有父书签，再 Esc
Then 按该专辑 CID 找到父列表位置并确保可见，不声称恢复未存储的旧视觉行
```

---

## AC-031 PlaylistPicker 标记加文字高亮

```text
Given PlaylistPicker 有多个目标，第二项被选中
When 用 TestBackend 渲染
Then 第二项有 > 标记
And 箭头与名称可见字符的 cell 同时具有 THEME.selected 与 BOLD
And 非选中名称使用普通样式，不残留上一项的选中 BOLD
When j/k 改变目标
Then 箭头和文字高亮在同一帧移动到同一新目标
And 只检查出现 > 而不检查 cell style 的测试不能算本项通过
```

---

## AC-032 PlaylistPicker 长名称与行几何

```text
Given 多个包含 CJK/Emoji 的超长歌单名，歌单数超过弹窗有效高度
When 切换目标、让名称滚动或改变终端宽高
Then 一份歌单始终只占一个项目行，不自动换行
And 箭头固定，只有当前目标名称首尾循环，其他名称安全截断
And 当前目标保持可见，底部提示不参加歌单索引
And 名称宽度来自实际 inner Rect 减去标记区与 padding
And Enter 的目标与屏幕选中的歌单一致
```

---

## AC-033 PlaylistPicker 输入隔离与计时

```text
Given Browser 已选 Track X 并打开添加弹窗
When 在弹窗中 j/k、等待 tick、在首尾继续同方向键
Then 仅实际目标变化重置 picker 计时，draw/tick/边界 no-op 不重置
And Browser 选择、视口、Source 书签及 Player Bar 计时不被覆盖
When Esc
Then 不写入，并回到原 Browser 位置
When Enter 添加已有 CID
Then 不产生重复 entry，仅显示非致命提示
When 没有歌单
Then 展示空状态，Enter 不越界也不向错误目标写入
```

---

## AC-034 Player Bar 七行内容的真实渲染

```text
Given 正常终端尺寸并提供歌曲信息、三行歌词和播放进度
When 用 TestBackend 渲染 Player Bar
Then 含上下边框共 9 terminal rows，内部恰为 7 行
And 内容第 1 行是歌曲信息，第 7 行是进度和音量
And 第 3/4/5 行分别是 previous/current/next
And 第 2/6 行的全部内容 cells 都为空白
And 当前歌词仍有 > 和 current lyric style
And 不得只断言外框高度而漏检实际内部行坐标
```

---

## AC-035 Player Bar 状态与最小窗口

```text
Given Idle、Loading、Playing、Paused、Stopped，以及无歌词/超长歌词等夹具
When 分别在 72x16 和更大尺寸绘制
Then 均保持七行内容、两条歌词 padding 和九行含边框高度
And 上方 Sources/Browser 仍有可操作列表行，H 按真实剩余空间计算
When 缩到最小尺寸以下
Then 显示 Terminal too small，不 panic
When 扩大回来
Then 恢复上述布局，不偷偷退回五行内容，也不把 MIN_HEIGHT 提高到 18
```

---

## AC-036 首尾接缝连续输出

```text
Given active=true，text=ABCDEFG，width=5，gap_spaces=3
When 从 offset=0 开始逐步推进 0..11
Then 依次得到 TEXT-01 中列出的完整十二帧
And 包含 G 后接三个空格再接 A 的同一帧
And 空格实际为 U+0020，不输出文档中的空格记号
And 回绕不是从只含尾部的窗口突然跳回开头
```

---

## AC-037 起始等待只发生一次

```text
Given initial_delay=800ms、step_interval=200ms，text=ABCDEFG、width=5
When elapsed=0ms、799ms、800ms、999ms
Then 均显示 ABCDE
When elapsed=1000ms
Then 显示 BCDEF
When elapsed=2800ms（10 步，完成一圈）
Then 显示 ABCDE
When elapsed=3000ms
Then 立即显示 BCDEF，不再执行 800ms initial_delay
And 继续验证至少第二次接缝，且不存在 end_delay/往返滚动
```

---

## AC-038 Unicode 与安全裁剪

```text
Given CJK、全角、e+组合音标、Emoji/ZWJ、危险控制序列的文本夹具
When 截断或循环经过接缝，并分别使用 width=0/1/2 和普通宽度
Then 先清理控制字符，再按完整 grapheme 渲染
And 不输出半个宽字符、不拆组合字素、不越出 terminal width
And 不让内嵌换行改变列表行数
And 对宽于窗口的单字素、空文本、长 elapsed 均不 panic、死循环或整数溢出
```

---

## AC-039 滚动触发范围与间隔边界

```text
Given 文本宽度分别小于、等于和大于可用宽度
When active=true
Then 仅超长文本循环，其余静态完整显示且不附加重复副本
When active=false
Then 超长文本使用安全 ellipsis，不执行动画
Given 超长文本窗口宽度小于或等于 gap_spaces
When 经过三个空格的间隔
Then 允许短暂全空，之后正常显示下一份开头，不停止、不去掉间隔
And 模态弹窗下方的普通列表不当作当前输入焦点
```

---

## AC-040 组件实例与显示槽计时独立

```text
Given Browser、Player Bar 歌曲和三行歌词使用统一 ScrollingText
When 打开 PlaylistPicker 或在其中改变目标
Then 不重置 Player Bar 的歌曲或歌词滚动
When 当前歌词行实际变化
Then 对应显示槽从初始窗口开始，不重置 Browser
When 对象和内容都不变，仅 draw/tick
Then 动画按 elapsed 连续前进，不因反复渲染停在首帧
And 所有调用方用同一 gap=3 的首尾循环算法，没有残留旧末尾复位实现
```

---

## AC-041 返回 Playlist 时增删与重排

```text
Given P 中已保存 Track X 的 CID、旧索引和屏幕行，随后切到 Q
When P 在合法操作后改变顺序，X 仍存在，再返回 P
Then 按 X 的 CID 找回并尽量保留旧屏幕行
When X 已被删除
Then 选择 min(旧索引, 当前长度-1)，而不是无条件第一首
When P 变短、变空或当前窗口更矮
Then 进行必要裁剪或空状态处理，不越界、不滚出空白尾页
And 变更不改写已有播放快照
```

---

## AC-042 状态与实际 Widget 接线一致

```text
Given 生产 App、输入 Action 入口和生产 UI draw，而非测试专用替代实现
When 分别完成 NAV-01 连续滚动、NAV-02 Esc、NAV-03 Sources 往返
Then 状态断言与 TestBackend 中选中项的真实 y 坐标同时成立
And 在扣除边框、提示行、九行 Player Bar 后使用同一有效 H
And 不得出现“纯状态测试通过，但 Widget 又按默认滚动把选中项贴底”的接线错误
```

---

## AC-043 浏览交互不改变播放

```text
Given 已建立 PlaybackContext snapshot，当前歌曲处于 Playing 或 Paused
When 浏览移动、Source 切换、Album 返回、弹窗取消、窗口缩放和文本滚动
Then Current CID、PlaybackContext、Previous history、Shuffle 状态不被这些动作改写
And 不产生 PlayerCommand::Load，不重播当前歌曲，也不从 UI tick 模拟音频位置
And 歌单/收藏编辑继续遵守 snapshot 规则
But 用户明确 Enter Track 或执行播放快捷键仍按原播放语义工作
```

---

## AC-044 交付证据真实且逐项可追溯

```text
Given 本次实际交付的完整源码及 Cargo.lock
When 准备验收报告
Then AC-019..AC-044 均映射到具体测试、命令或交付审计记录
And fmt、Clippy、test、release build 分别列出实际执行状态
And 自动化、Windows/Linux、真实终端与音频人工验收的范围分别写明
And 环境受阻或未执行不能写成通过，旧日志/独立模型不能替代当前 Rust 项目验证
And 有未通过/未执行的必要项目时，只能标明候选交付及剩余验收项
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

本版 NAV-01～NAV-03、UI-01～UI-02、TEXT-01 中的行为、默认数值和边界已经确定：不得再就五/七行内容、是否恢复视口、按名称/ID 记忆、是否循环和是否高亮重复要求用户选择。实现方式可局部调整，但必须保留其可观察语义和全部验收断言；真正未被规格覆盖的新行为仍按本节处理。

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
- App State；
- 独立 Browser selection/viewport、Source Bookmark 与 Album 父 Bookmark；
- 六项交互契约的测试夹具和断言清单。

## Phase 1

Terminal/TUI skeleton：

- Raw Mode；
- Alternate Screen；
- RAII restore；
- Sources；
- Browser；
- Player Bar；
- resize；
- key actions；
- NAV-01 的方向锚点、NAV-02 的 Enter/Esc、NAV-03 的 Sources 往返接线；
- UI-01 七行内容布局及上述交互的首批 TestBackend 回归测试。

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
- Player Bar three lyric lines inside seven content rows；
- 上下 padding、无歌词和最小终端布局回归。

## Phase 8

Fallback：

- Empty Catalog prompt；
- direct source scan；
- fallback metadata；
- fallback lyrics。

## Phase 9

Polish：

- 完成并验证 TEXT-01 首尾连续循环；
- 完成并验证 UI-02 PlaylistPicker 文字高亮、单行几何与独立计时；
- Theme；
- Help；
- Error Popup；
- loading/offline states。

## Phase 10

补全并运行全部 Tests + Documentation；核对 AC-001～AC-044 与实际执行证据。前面阶段已经明确的交互回归不得拖到这里才开始建模。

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
cargo clippy --all-targets --all-features -- -D warnings
cargo test --locked
cargo build --release --locked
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
7. 已知且属于 Out of Scope 的限制；
8. 六项交互的实现位置、AC-019～AC-044 测试/审计映射；
9. 每条验证命令的真实结果，以及未执行、失败、平台和人工验收边界。

最重要的目标不是“代码很多”。

最重要的目标是：

> 得到一个行为确定、模块职责清晰、可以长期实际使用、不会因为追求通用性而背负过度复杂度的个人 Rust TUI 音乐播放器。

### 完整源码与真实验收状态

交付包含全部源码、Cargo.toml、真实生成的 Cargo.lock、配置示例、测试与 fixture、README 和 `docs/interaction-acceptance.md`。支持文件交付时同时提供完整源码压缩包，而不是只给 diff 或修改片段；这不意味着增加 Installer 或 Release 自动化。

NAV-01～NAV-03、UI-01～UI-02、TEXT-01 任一未实现、相应用例失败，或必要检查未执行，均不能宣称“全部验收通过”。环境受阻时明确交付为待验证候选源码，逐项保留未执行原因；禁止伪造日志、用历史版本通过记录替代或把 Python 模型当成 Rust 工程测试。

README、源码注释、测试期望和交付说明必须与本文同步：不得让五行 Player 内容、末尾停顿复位或切回歌单归零仍作为现行行为存在。

---

