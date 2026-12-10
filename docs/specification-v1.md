# 第一部分：最终需求基线

## 1. 项目定位

这是一个首先服务于项目所有者本人、计划长期实际使用的本地 TUI 音乐播放器。

项目不是以“适配任意用户、任意目录、任意媒体库规范”为首要目标。

工程优先级：

```text
逻辑清晰
→ 行为确定
→ 真正可用
→ 易维护
→ 适当适配个人工作流
→ 最后才是通用性
```

允许通过少量明确、稳定、合理的个人约定降低代码复杂度。

不为了理论上的未来扩展提前加入大量抽象层。

---

## 2. MVP 必须实现

- 本地媒体库。
- Library 浏览。
- Albums 浏览。
- Favorites。
- 自定义 Playlists。
- 播放 / 暂停。
- Previous / Next。
- ±5 秒 Seek。
- 应用内部音量。
- Sequential。
- Repeat One。
- Shuffle。
- 本地 LRC 歌词。
- Player Bar 固定三行歌词。
- 当前歌词同步。
- 实时 fuzzy search。
- Vim 风格键盘操作。
- Canonical `data.json` 读取。
- Empty Catalog 时询问是否执行 fallback scan。
- SQLite 保存播放器用户状态。
- 启动恢复当前歌曲和 PlaybackContext，但从 0:00 停止，不自动播放。
- Windows 10/11 优先。
- Linux 可编译运行。

---

## 3. 明确不实现

MVP 不实现：

- 在线音乐。
- HTTP stream。
- 在线歌词。
- M3U/M3U8/PLS/XSPF。
- 独立可编辑 Queue。
- Artists 页面。
- Genres 页面。
- Folders 页面。
- Album Art 显示。
- Visualizer。
- EQ。
- DSP。
- Crossfade。
- ReplayGain。
- Gapless 专项保证。
- Bit-perfect 专项保证。
- Audio Device Selector。
- MPRIS。
- Windows SMTC。
- Media Keys。
- 全局快捷键。
- Discord RPC。
- Plugin System。
- Mouse。
- 运行时 Key Rebinding。
- 音乐 Tag 编辑。
- 删除、移动、重命名用户音乐文件。
- 自动转换非规范歌曲。
- 自动下载歌词。
- 自动更新。
- Installer。
- Winget/Scoop/deb/rpm。
- GitHub Release 自动化。
- Telemetry。
- Analytics。
- Crash Reporting。
- 网络请求。
- IPC Remote Control。
- 多实例协调。

---

## 4. 目标环境

### Windows

主要环境：

```text
Windows 10/11
x86_64-pc-windows-msvc
Windows Terminal
```

### Linux

次要环境：

```text
x86_64-unknown-linux-gnu
现代 Linux Terminal
```

Linux 构建允许依赖系统 ALSA development files。

macOS 不属于 MVP。

---

## 5. 技术栈

```text
Rust Edition 2024

TUI
├── ratatui 0.30
└── crossterm 0.29

Audio
└── rodio 0.22
    └── CPAL
        ├── Windows → WASAPI
        └── Linux → 系统音频 backend

Audio metadata
└── lofty 0.25

Database
└── rusqlite 0.40 + bundled

Search
└── nucleo 0.5

Lyrics
└── lrc_rs 1
    （必须包在自己的歌词领域模型后面）

Concurrency
└── crossbeam-channel 0.5

Shuffle
└── rand 0.9

Configuration / Serialization
├── directories 6
├── serde 1
├── serde_json 1
└── toml 0.9

Errors
├── anyhow 1
└── thiserror 2

Logging
├── tracing 0.1
├── tracing-subscriber 0.3
└── tracing-appender 0.2

Unicode text
├── unicode-width
└── unicode-segmentation
```

不使用 Tokio。

不显式从 CPAL/Symphonia 开始编写音频 Pipeline。

---

## 6. Personal-first Media Contract

播放器允许依赖以下个人媒体库契约：

1. 每首歌曲拥有 CID。
2. CID 在媒体库内唯一。
3. CID 作为 opaque string 使用。
4. 不把 CID 解析成具有业务意义的整数。
5. 音频资源命名为 `<cid>.<format>`。
6. 歌词资源按 CID 命名。
7. `data.json` 中歌曲 HashMap key 就是 CID。
8. `SongInfo.album_cid` 表示歌曲所属 Album。
9. `AlbumInfo.songs` 中 CID 的数组顺序就是专辑正式曲序。
10. Player 对 Downloader Library 只读。
11. 违反媒体库契约的数据允许明确报错。
12. 不要求播放器自动修复所有非规范输入。
13. 不为了兼容非规范媒体建立 Generic Identifier Framework、Provider Registry 或 Plugin Architecture。

---

## 7. Canonical Library 布局

只配置一个 Library Root。

例如：

```toml
library_root = "D:/Music"
```

对应：

```text
D:/Music/
└── Monster Siren/
    ├── source/
    │   └── <cid>.<source_fmt>
    ├── lyric/
    │   └── <cid>.<lyric_fmt>
    ├── cover/
    ├── coverDe/
    ├── data.json
    └── like.json
```

`cover/`、`coverDe/` MVP 不使用。

`like.json` MVP 不读、不写。

---

## 8. Canonical data.json

播放器需要兼容现有 Downloader 的 tuple struct JSON 数据布局：

```rust
DataJson(
    HashMap<Cid, SongInfo>,
    HashMap<Cid, AlbumInfo>,
    HashMap<Cid, SongStatus>,
    HashMap<Cid, AlbumStatus>,
)
```

但这些 DTO 只能存在于 Catalog Adapter / Infrastructure 层。

播放器内部不得到处直接访问：

```text
DataJson.0
DataJson.1
DataJson.2
DataJson.3
```

推荐数据流：

```text
data.json
    ↓
MonsterSirenCatalogReader
    ↓
LibrarySnapshot
    ↓
App / Browser / Search / Playback
```

---

## 9. Canonical Metadata 权威来源

Canonical Mode：

```text
Title
→ SongInfo.name

Artists
→ SongInfo.artists

Album identity
→ SongInfo.album_cid

Album name
→ AlbumInfo.name

Album order
→ AlbumInfo.songs
```

Lofty 不允许覆盖以上业务 metadata。

Lofty 主要负责：

- duration；
- 必要的音频文件探测；
- fallback mode 的 Tag metadata；
- 必要的技术属性。

`artists` 在领域模型中保持：

```rust
Vec<String>
```

不得为了 UI 永久压扁成单个字符串。

---

## 10. CID 即 Track Identity

不增加额外播放器 TrackId。

核心引用统一使用：

```rust
type Cid = String;
```

或语义完全等价的轻量 Cid newtype。

以下均直接引用 CID：

- Current Track；
- Favorites；
- Playlist entries；
- Album entries；
- PlaybackContext；
- Playback History。

---

## 11. Canonical Album

Canonical Album 不依赖：

- Track Number；
- Disc Number。

唯一曲序权威：

```rust
AlbumInfo.songs: Vec<Cid>
```

Albums 页面按 Album name 排序。

进入 Album 后：

```text
Browser Track Order
=
AlbumInfo.songs Order
```

---

## 12. Catalog 校验原则

Canonical Catalog 可假定符合个人规范，但仍需有清晰错误边界。

以下属于 Catalog inconsistency：

- 非空 `data.json` 无法反序列化；
- SongInfo 指向不存在的非空 `album_cid`；
- AlbumInfo.songs 引用不存在的 Song CID；
- 同一个 Song 的 album_cid 与 AlbumInfo.songs 关系明显冲突；
- AlbumInfo.songs 内重复 CID；
- 其它使关系无法唯一解释的结构错误。

出现结构错误：

```text
Catalog Error
→ 不进入自动 fallback scan
→ 不修改 data.json
→ 不使用 Tag 猜测修复
→ 用户修复后执行 Refresh
```

---

## 13. Empty Catalog

以下视为 Empty Catalog：

- `data.json` 不存在，但 `Monster Siren` 基本目录存在；
- `data.json` 为 0 bytes；
- `data.json` 合法但 SongInfo map 为空。

显示确认：

```text
当前 Catalog 中没有歌曲。
是否扫描 source/ 目录？
```

选择 No：

```text
保持 Empty Library
```

选择 Yes：

```text
后台执行 Fallback Scan
```

---

## 14. Fallback Scan

Fallback Scan 不是正常 Catalog 的平级事实来源。

只有用户面对 Empty Catalog 并明确确认后才执行。

规则：

```text
只扫描:
Monster Siren/source/ 的直接子文件

不递归。

每个文件:
file_stem == CID
```

例如：

```text
source/125042.wav
→ CID = "125042"
```

如果相同 CID 出现多个音频文件：

```text
source/125042.wav
source/125042.flac
```

则：

```text
报告该 CID 冲突
跳过该 CID
```

Fallback metadata：

```text
Title
→ Lofty title
→ 缺失时 CID/file stem

Artists
→ Lofty artist
→ 缺失时 ["Unknown Artist"]

Album
→ Lofty album
→ 缺失时 "Unknown Album"

Album ordering
→ Disc Number
→ Track Number
→ Title
```

这里 Disc/Track Number 仅属于 fallback adapter 的 best-effort 信息，不进入 Canonical Contract。

---

## 15. Fallback Lyrics

Fallback Scan 同样需要关联歌词。

Track discovery 仍然来自 `source/`。

对应歌词：

```text
lyric/<cid>.lrc
```

`lyric/` 不是独立 Track discovery source。

孤立歌词文件直接忽略。

---

## 16. Canonical Lyrics

Canonical Mode：

```text
lyric/<cid>.<SongInfo.lyric_fmt>
```

若 lyric_fmt 为空：

```text
No lyrics
```

若状态表示有歌词但文件不存在：

```text
No lyrics
+ warning log
```

不得影响音频播放。

---

## 17. SongStatus / AlbumStatus

`SongStatus` 可以用于资源状态提示。

但实际文件存在性仍需检查。

`mission_accomplished` 不决定音频是否可以播放。

`source_md5` 可以读取保存，但普通启动不执行全库 MD5 重算。

`AlbumStatus` MVP 基本不消费。

---

## 18. Library Offline

用户的音乐目录暂时不可访问不能被理解为“整个媒体库已删除”。

播放器允许在 SQLite 中保存最近一次成功 LibrarySnapshot 的派生缓存。

如果启动时 Library Root 暂时不可访问：

```text
加载上一次成功 cache
→ 展示歌曲
→ 全部标记 unavailable
→ 显示 Library Offline warning
```

该 cache 不是 Canonical Source of Truth。

Library 恢复后 Refresh：

```text
重新读取 data.json
→ Canonical data 覆盖 derived cache
```

Malformed non-empty Catalog 不允许因为 cache 存在而静默隐藏错误。

---

## 19. Library Refresh

启动：

```text
尽快显示 TUI
→ 后台加载/同步 Library
```

支持手动：

```text
r
→ Refresh Library
```

Canonical Mode：

```text
重新读取 data.json
→ 校验资源
→ 使用 file size / mtime 避免无必要 metadata probe
```

Fallback Mode：

```text
重新读取 source/ 直接子文件
→ 更新歌词关联
```

不实现 filesystem watcher。

---

## 20. 浏览模型

Sources：

```text
Library
Albums
Favorites

Playlists
├── ...
└── ...
```

不实现 Artists / Genres / Folders 页面。

---

## 21. Library 排序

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
显式 position
```

Album Tracks：

```text
Canonical:
AlbumInfo.songs

Fallback:
Disc → Track → Title
```

---

## 22. Playlist

支持：

- Create；
- Rename；
- Delete；
- Add Track；
- Remove Track；
- Move Track Up；
- Move Track Down。

同一 Playlist 中：

```text
同一 CID 最多出现一次
```

删除 Playlist 或 Playlist entry：

```text
绝不删除磁盘文件
```

不支持外部 Playlist 格式。

---

## 23. Favorites

Favorites 为播放器自身状态。

存 SQLite。

不与 Downloader `like.json` 同步。

`f`：

```text
Toggle Favorite
```

---

## 24. 没有独立 Queue

MVP 没有用户可编辑 Queue。

播放顺序由：

```text
PlaybackContext
```

负责。

可产生 PlaybackContext 的 Source：

- Library；
- Favorites；
- Playlist；
- Album。

---

## 25. PlaybackContext

结构概念：

```rust
struct PlaybackContext {
    source: PlaybackSource,
    track_cids: Vec<Cid>,
    current_index: usize,
}
```

它是 snapshot。

当从某个 Source Enter 播放 Track 时创建。

播放开始后，即使用户：

- 修改 Playlist；
- 取消 Favorite；
- Reorder Playlist；

当前 PlaybackContext 不立即改变。

下次从该 Source 再次 Enter Track 时建立新 snapshot。

---

## 26. Playback State

状态：

```text
Idle
Loading
Playing
Paused
Stopped
```

不需要长期 `Seeking` 状态。

没有网络，因此没有 Buffering。

Audio Error 通过事件和 popup 表示，不建立永久 Error state。

---

## 27. 启动状态

没有恢复歌曲：

```text
Idle
```

恢复成功：

```text
current_cid = previous current
position = 0:00
status = Stopped
```

不自动播放。

---

## 28. 手动 Stop

MVP 没有 Stop 快捷键。

`Stopped` 主要来自：

- 启动恢复；
- Sequential 结束；
- 播放错误。

Stopped 且存在 Current Track：

```text
Space
→ 从 0:00 播放 Current Track
```

Idle：

```text
Space
→ no-op
```

---

## 29. Enter

在 Track 上 Enter：

```text
建立/更新 PlaybackContext
→ 加载选中 Track
→ 从 0:00 开始
→ Playing
```

在当前正在播放的相同 CID 上 Enter：

```text
从 0:00 重新播放
```

如果 Load/Decode 失败：

```text
Current CID 保留为尝试加载的 CID
status = Stopped
position = 0
显示 Error Popup
等待用户操作
```

---

## 30. Pause

```text
Space:
Playing → Paused
Paused → Playing
```

Paused 状态 Seek：

```text
位置改变
仍保持 Paused
```

Paused 状态执行：

- Enter；
- Next；
- Previous；

新歌曲都：

```text
从 0:00
→ Playing
```

---

## 31. Sequential

自然播放：

```text
A → B → C → Stop
```

最后一首结束：

```text
Stopped
```

不循环回第一首。

---

## 32. Repeat One

自然结束：

```text
A → A → A
```

每次从 0:00 重新播放。

手动 Next 不受 RepeatOne 阻止。

如果当前是 PlaybackContext 最后一首并执行手动 Next：

```text
Stopped
```

---

## 33. Shuffle

使用 shuffle permutation/bag。

不得每次：

```rust
random(0..len)
```

进入 Shuffle 时：

```text
当前 Track 不重新播放
当前 Track 作为当前点
其余 Context Track 形成随机排列
```

一轮向前播放中：

```text
同一 Track 不重复
```

一轮耗尽：

```text
生成下一轮随机排列
```

若 Context size > 1：

```text
下一轮第一首不得立即等于刚刚播放的 Track
```

任何显式跳转（例如用户 Enter 新 Track）允许重新建立新的 Shuffle round。

Shuffle bag 不跨重启持久化。

---

## 34. Previous

Previous 定义：

```text
真实播放历史
```

不是：

- Context index - 1；
- 当前播放超过 N 秒回到 0；
- 重新随机。

历史只存在当前程序运行期间。

历史记录成功发生的不同 Track 切换。

自然 RepeatOne 对同一 CID 的重复不额外压入相同历史。

Enter 同一 CID 重新播放不产生新 history entry。

执行 Previous：

```text
pop 最近历史
→ 恢复该 CID
→ 恢复与该历史 Track 对应的 PlaybackContext
→ Playing
```

执行 Previous 本身不把刚离开的 Current Track重新压回 history。

因此连续 Previous 可以继续向更早历史回退。

没有 history：

```text
no-op
```

Previous history 不持久化。

---

## 35. Next

Next 永远根据当前 PlaybackMode 和 PlaybackContext 计算。

Previous 后再执行 Next：

- Sequential：从恢复后的 Context/current index 向后；
- RepeatOne：手动 Next 仍进入 Context 下一项；
- Shuffle：重新从当前 Track 建立/继续适用的 Shuffle sequence。

---

## 36. Track End

自然结束：

### Sequential

```text
有下一首
→ load next

无下一首
→ Stopped
```

### RepeatOne

```text
reload same CID
```

### Shuffle

```text
advance shuffle
```

若自动目标歌曲加载失败：

```text
Error Popup
→ Stopped
→ 不自动继续尝试下一首
```

---

## 37. Playback Error

以下属于普通运行错误：

- 文件不存在；
- 权限不足；
- unsupported format；
- corrupted file；
- Decoder error；
- Audio Device error；
- fatal seek error。

统一原则：

```text
显示清晰错误
写日志
停止当前播放流程
不自动跳过
等待用户决定下一步
TUI 保持可操作
```

---

## 38. Audio Device

只使用系统默认输出设备。

MVP 不提供设备选择。

输出设备消失：

```text
Stopped
+ Error
```

不自动重连。

用户修复系统设备后重新播放即可。

Player Engine 必须长期持有 Rodio output/device handle。

不得让音频设备对象因局部作用域结束而提前 drop。

---

## 39. Supported Media

MVP 目标格式：

```text
MP3
FLAC
M4A / MP4 audio
OGG Vorbis
Opus
WAV
```

扩展名只是预筛选。

最终可播放性由 Decoder 决定。

DRM 不支持。

---

## 40. Seek

快捷键：

```text
[ → -5 sec
] → +5 sec
```

目标位置：

```text
clamp(0, duration)
```

使用 Rodio seek API。

不得通过 UI Tick 模拟 Seek。

---

## 41. Volume

播放器自身软件音量：

```text
0.0 .. 1.0
```

UI：

```text
0% .. 100%
```

快捷键：

```text
- → -5%
+ → +5%
```

不控制系统音量。

MVP 不单独实现 Mute。

---

## 42. Playback Mode Cycle

```text
m:

Sequential
→ Repeat One
→ Shuffle
→ Sequential
```

切换 Mode 不重新播放当前歌曲。

---

## 43. Search

`/`：

```text
进入 Search Mode
```

搜索范围为当前 Browser context：

```text
Library
→ Library Tracks

Favorites
→ Favorites Tracks

Playlist
→ 当前 Playlist

Album Tracks
→ 当前 Album

Albums List
→ Album name
```

搜索特性：

- 实时；
- fuzzy；
- Nucleo；
- Title；
- Artists；
- Album；
- ASCII case-insensitive；
- Unicode；
- 中文；
- 多关键词。

不做：

- 拼音；
- Regex；
- Accent Folding。

Search Result 仅改变 View Filter。

不改变原 Source / Context order。

Search Mode Enter：

```text
播放选中结果
→ 清空 query
→ 退出 Search Mode
→ 返回完整当前 Source
```

PlaybackContext 仍基于未过滤原始 Source。

Esc：

```text
清空 search
→ Normal
```

---

## 44. 主 TUI

宽屏核心布局：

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

结构：

```text
Main Screen
├── Sources
├── Browser
└── Player Bar
    ├── Current Track / Status / Mode
    ├── Previous Lyric
    ├── Current Lyric
    ├── Next Lyric
    └── Position / Progress / Duration / Volume
```

Lyrics 不拥有独立主 Panel。

---

## 45. Sources

固定：

```text
Library
Albums
Favorites

Playlists
  ...
```

Sources 与 Browser 是两个可获得焦点的区域。

Player Bar 只读，不获取焦点。

---

## 46. Albums Navigation

Sources → Albums：

```text
Browser 显示 Albums List
```

Album 上 Enter：

```text
Browser 进入 Album Tracks
```

Esc：

```text
Album Tracks → Albums List
```

无需额外 Screen。

---

## 47. Layout

终端区域按当前尺寸比例计算。

默认：

```text
Sources ≈ 25%
Browser ≈ 75%
```

Track Row：

```text
Title ≈ 55%
Artists ≈ 45%
```

比例和阈值集中配置于：

```text
src/config.rs
```

Player Bar 为固定内容高度，因为必须容纳：

- Current Track 行；
- 三行 Lyrics；
- Progress 行；
- Borders。

推荐总高度：

```text
7 terminal rows
```

---

## 48. Minimum Terminal

默认：

```text
MIN_WIDTH  = 72
MIN_HEIGHT = 16
```

不足：

```text
显示 Terminal too small
```

不得 panic。

Resize 回到足够尺寸：

```text
自动恢复正常 UI
```

---

## 49. 超长文本

必须按：

```text
Terminal Display Width
```

处理。

不能按 byte length。

必须正确处理：

- CJK；
- 全角字符；
- combining characters；
- Emoji；
- UTF-8；
- 超长 metadata。

规则：

```text
静态内容
→ 截断 + ellipsis

当前焦点中的选中项
→ 超长时水平滚动

当前播放歌曲
→ 超长时水平滚动

Player Bar 三行歌词
→ 超长时水平滚动
```

未获得焦点的 selected item 不滚动。

---

## 50. ScrollingText

实现一个统一组件：

```text
ScrollingText
```

禁止各 Widget 重复写字符串切片逻辑。

负责：

- Unicode grapheme；
- terminal width；
- viewport；
- offset；
- initial delay；
- step interval；
- end delay；
- reset。

默认参数：

```text
initial_delay = 800 ms
step_interval = 200 ms
end_delay     = 800 ms
```

选中对象改变或歌曲改变：

```text
reset offset = 0
```

---

## 51. Lyrics

支持：

- 标准 LRC；
- `[offset]`；
- 当前行同步；
- 当前行高亮。

不实现：

- 手动歌词滚动；
- 在线歌词；
-逐字 UI；
- Enhanced LRC UI。

Player Bar 始终只显示：

```text
previous
current
next
```

Current lyric 有非颜色符号：

```text
>
```

当前行查找使用有序时间线 + binary search / partition_point。

---

## 52. Theme

所有 UI 颜色集中于：

```text
src/config.rs
```

Widget 中禁止散落 magic colors。

语义颜色至少包括：

```rust
ThemeConfig {
    normal,
    secondary,
    focused,
    selected,
    playing,
    lyric_current,
    lyric_inactive,
    progress,
    unavailable,
    warning,
    error,
}
```

使用基础 terminal colors。

功能正确性不得依赖 TrueColor。

当前选择状态必须同时具有：

```text
>
```

或等价非颜色指示。

---

## 53. Compile-time UI Config

`src/config.rs` 负责：

```text
LayoutConfig
ThemeConfig
ScrollConfig
UI tuning constants
```

属于：

```text
源码修改
→ 重新编译
```

不从 runtime config 读取这些值。

每个设置必须有详细注释。

---

## 54. Keymap

源码级集中配置：

```text
src/input/keymap.rs
```

编译后固定。

业务模块不得散落：

```rust
if key == 'q'
```

输入层先转成：

```rust
Action
```

App 只处理 Action。

---

## 55. Keymap

默认：

```text
j / ↓      Down
k / ↑      Up
gg         Top
G          Bottom

h / l      Focus Left / Right

Enter      Open / Play
Space      Play/Pause

n          Next
N          Previous

[          Seek -5s
]          Seek +5s

-          Volume -5%
+          Volume +5%

/          Search
f          Toggle Favorite
a          Add Track to Playlist
m          Playback Mode Cycle

?          Help
r          Refresh Library

q          Quit
Ctrl+C     Global Quit
```

Playlist management：

```text
c          Create Playlist
e          Rename selected Playlist
d          Delete selected Playlist
x          Remove selected Track from Playlist
K          Move Playlist Track Up
J          Move Playlist Track Down
```

这些均允许通过修改 `keymap.rs` 后重新编译调整。

---

## 56. Input Modes

至少：

```rust
Normal
Search
TextInput
PlaylistPicker
Help
Confirm
```

Search/TextInput：

```text
characters → 输入
Backspace  → 删除
Ctrl+U     → 清空
Esc        → Cancel / Return
Enter      → Confirm
Ctrl+C     → Global Quit
```

`q` 在输入模式是普通字符。

---

## 57. 确认操作

至少以下操作使用 Confirm：

- Empty Catalog → fallback scan；
- Delete Playlist。

普通 Remove Track 不需要二次确认。

---

## 58. Exit

Normal：

```text
q → 退出
```

任何模式：

```text
Ctrl+C → 全局退出
```

无二次退出确认。

退出时：

1. 保存 runtime state；
2. 完成短 SQLite transaction；
3. shutdown Player Engine；
4. shutdown library worker；
5. restore cursor；
6. leave alternate screen；
7. disable raw mode。

终端生命周期必须使用 RAII。

Panic hook 尽可能恢复终端。

---

## 59. Terminal Compatibility

必须支持：

- Windows Terminal；
- 常见现代 Linux terminals；
- Unicode；
- Alternate Screen；
- Raw Mode；
- Resize。

不启用 Mouse Capture。

不要求 Nerd Font。

不要求 TrueColor。

Bracketed Paste 不属于 MVP。

---

## 60. Runtime Config

Runtime 用户配置与 compile-time UI 配置分离。

推荐：

```text
src/config.rs
→ 编译期布局 / 颜色 / Scroll

src/settings.rs
→ runtime config.toml
```

runtime `config.toml` MVP 核心：

```toml
library_root = "D:/Music"
```

配置路径使用 `directories::ProjectDirs`。

不提供：

- CLI override；
- ENV override；
- runtime theme；
- runtime keymap。

---

## 61. Config Error

缺少 config：

```text
生成或提示默认 config 位置
使用 empty/default settings
显示明确 setup 信息
```

Malformed config：

```text
不得覆盖原文件
使用 default settings
显示明确错误
```

Unknown field 建议作为配置错误暴露，以发现拼写错误。

---

## 62. Runtime State

SQLite 保存：

- volume；
- playback mode；
- last selected Source；
- last Browser state；
- current CID；
- PlaybackContext snapshot。

不保存：

- current position；
- Previous history；
- Shuffle bag；
- Search history。

重启：

```text
current CID 存在
→ Stopped at 0:00
```

如果恢复 CID 不存在：

```text
清除 Current Track / Context
继续启动
warning log
```

PlaybackContext 中其它缺失 CID：

```text
过滤缺失 CID
保留顺序
重新计算 current_index
```

---

## 63. SQLite

SQLite 是 Player-owned state database。

不是 Canonical Catalog。

主要表：

```text
favorites
playlists
playlist_tracks
runtime_state
cached_tracks
cached_albums
cached_album_tracks
```

Cache 只用于：

- 加速；
- Library Root 暂时不可访问时展示最近一次成功 snapshot。

Canonical data 可用时永远覆盖 cache。

---

## 64. Playlist Schema

建议：

```sql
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
```

需要 index：

```sql
CREATE INDEX idx_playlist_tracks_position
ON playlist_tracks(playlist_id, position);
```

---

## 65. Migration

从第一版就：

```text
PRAGMA user_version
```

建立 migrations。

不得通过：

```text
让用户删除数据库重建
```

解决 Schema 变化。

---

## 66. 文件系统规则

Player 对：

```text
Monster Siren/
```

严格只读。

禁止：

- 修改 data.json；
- 修改 like.json；
- 修改 SongInfo；
- 修改 AlbumInfo；
- 修改 SongStatus；
- 修改 AlbumStatus；
- 修改音频 Tag；
- 删除音乐；
- 移动音乐；
- 重命名音乐；
- 写 CID；
- 自动 Convert。

所有播放器自有数据写入 ProjectDirs 对应应用目录。

内部路径优先使用：

```rust
PathBuf
```

不得随意：

```rust
path.to_str().unwrap()
```

---

## 67. 安全

即使是个人应用，也必须处理：

- ANSI Escape Injection；
- terminal control sequence；
- metadata control characters；
- Unicode edge cases；
- malicious-looking file names；
- Path traversal style strings。

所有来自 Catalog/Tag/File name 的显示文本，在送入 Terminal 前清理危险控制字符。

不执行 shell command。

---

## 68. Privacy

播放器完全本地。

禁止：

- Telemetry；
- Analytics；
- Crash Upload；
- Metadata Upload；
- 未授权 Network Request。

---

## 69. Architecture

核心：

```text
                    ┌──────────────────┐
Keyboard / Resize → │ TUI / App Thread │
                    │                  │
PlayerEvent ──────→ │ App State        │
LibraryEvent ─────→ │                  │
                    └────────┬─────────┘
                             │
                    PlayerCommand
                             │
                             ▼
                    ┌──────────────────┐
                    │ Player Engine    │
                    │ Dedicated Thread │
                    │ Rodio            │
                    └──────────────────┘


                    ┌──────────────────┐
                    │ Library Worker   │
                    │ Catalog / Scan   │
                    │ Lofty            │
                    └──────────────────┘
```

禁止：

```text
Arc<Mutex<巨大 App>>
```

让所有模块共享修改。

---

## 70. UI 纯度

UI 理想接口：

```rust
fn draw(frame: &mut Frame, app: &App)
```

Render 不能：

- Query SQLite；
- Read files；
- Call Rodio；
- Scan directories。

---

## 71. Player Commands

至少：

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

必要时可以增加内部 command，但不能改变行为语义。

---

## 72. Player Events

至少：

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

## 73. Generation

每次新 Load：

```text
generation += 1
```

所有与具体 Track 相关的 PlayerEvent 带 generation。

过期事件：

```text
event.generation != current_generation
→ ignore
```

用于抵御快速切歌竞态。

---

## 74. Audio Position

播放位置必须来自 Rodio Player。

禁止：

```text
每 100 ms:
position += 100 ms
```

建议：

```text
Player position update ≈ 100 ms
TUI tick ≈ 100 ms
```

播放器不是 60 FPS 游戏。

---

## 75. End Detection

允许使用简单可靠的 Player thread polling：

```text
~100 ms 检查 player.empty()
```

检测一次性 Ended transition。

不为了结束通知引入复杂音频 callback architecture。

---

## 76. Player Thread 禁止事项

不得在 Audio thread：

- 查询 SQLite；
- 扫描 Library；
- 执行大型 metadata parsing；
- Render TUI；
- 做网络请求；
- 长时间持锁；
- 高频同步日志 IO。

---

## 77. Database Threading

MVP 可以让 App 主线程执行很短的 SQLite transaction：

- Favorite toggle；
- Playlist CRUD；
- Runtime state save。

长时间 Library 工作必须在 worker。

---

## 78. Logging

使用：

```text
tracing
tracing-appender
```

TUI 中禁止：

```rust
println!()
eprintln!()
```

做运行期 debug。

日志写 ProjectDirs data directory。

采用简单 rolling log。

日志不需要对本地文件路径脱敏。

---

## 79. Performance Design Targets

目标 Library：

```text
1,000 – 10,000 Tracks
```

设计目标：

```text
首次 TUI 可见：尽量 < 300 ms
普通 Key response：< 50 ms 感知延迟
Search update：10k Track 下尽量 < 100 ms
UI tick：约 100 ms
Position update：约 100 ms
Track change：本地正常文件尽量 < 500 ms
Seek UI response：尽量 < 200 ms
```

这些是设计目标，不要求对不同机器建立硬 SLA。

核心硬要求：

```text
Library load / fallback scan
不得冻结 TUI

TUI redraw
不得造成音频卡顿

快速 Next/Previous/Seek
不得产生错误 Track state
```

---

## 80. Multiple Instances

MVP 不做 single-instance lock。

不做 IPC。

多实例同时运行不属于受支持使用方式。

若 SQLite 出现 lock/busy：

```text
显示正常错误
不得 panic
```

---

## 81. CLI

MVP 不要求特殊 CLI 参数。

核心启动：

```text
<binary>
```

不要求：

- `player file.mp3`；
- `--config`；
- `--debug`；
- `--no-color`；
- remote command。

---

## 82. Build / Packaging

当前唯一正式要求：

```bash
cargo build --release
```

Windows/Linux 分别本地构建。

当前不做任何额外发布基础设施。

---

## 83. License

当前项目为个人私有项目。

不强制添加开源 LICENSE。

依赖选择尽量保持 permissive。

未经用户明确允许，不新增会显著妨碍未来 MIT / MIT OR Apache-2.0 开源的强 copyleft 依赖。

---

## 84. Repository Structure

建议保持单 crate：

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

目录允许做小幅调整，但不得破坏职责边界。

---

## 85. Coding Standard

- Rustfmt。
- Clippy。
- Edition 2024。
- 正常运行错误不得使用 panic。
- Runtime 输入不得随意 unwrap。
- 应用层尽量无 Ratatui/Rodio/Rusqlite 类型污染。
- Dependency 类型尽量止于 infrastructure boundary。
- 不为了抽象而抽象。
- Trait 只在有明确替换价值或测试价值时使用。
- `AudioBackend` 可采用薄 trait，以支持 Fake backend test。
- 不需要 Generic Metadata Provider Registry。
- 不需要 Workspace。
- 不需要 Plugin Architecture。
- Application code 原则上不写 unsafe；如确有需要必须说明原因。

---

## 86. 完整实现要求

不得用以下内容假装完成：

- TODO；
- FIXME；
- Stub；
- 空函数；
- 伪代码；
- “此处省略”；
- Demo-only logic；
- 未连接的菜单；
- 无行为快捷键。

已确认 MVP 功能必须真实工作。

---

# 第二部分：播放器状态机与决策树

```text
TUI Music Player
│
├── Platform
│   ├── Windows 10/11
│   │   ├── MSVC
│   │   └── WASAPI via CPAL/Rodio
│   └── Linux
│       └── ALSA/system audio via CPAL
│
├── Media Library
│   │
│   ├── One Library Root
│   │
│   └── Monster Siren/
│       ├── data.json
│       ├── source/
│       ├── lyric/
│       ├── cover/
│       ├── coverDe/
│       └── like.json
│
├── Catalog Load
│   │
│   ├── Valid + non-empty
│   │   └── Canonical Mode
│   │       ├── SongInfo metadata
│   │       ├── AlbumInfo metadata
│   │       └── AlbumInfo.songs order
│   │
│   ├── Empty
│   │   └── Ask user
│   │       ├── No → Empty Library
│   │       └── Yes → Fallback Scan
│   │
│   ├── Malformed non-empty
│   │   └── Catalog Error
│   │
│   └── Root offline
│       └── Cached Snapshot
│           └── Tracks unavailable
│
├── Fallback Scan
│   ├── source/ direct children only
│   ├── stem = CID
│   ├── Lofty metadata
│   ├── lyric/<cid>.lrc
│   └── no write-back
│
├── Browser
│   ├── Library
│   ├── Albums
│   ├── Favorites
│   └── Playlists
│
├── PlaybackContext
│   ├── Library snapshot
│   ├── Favorites snapshot
│   ├── Album snapshot
│   └── Playlist snapshot
│
├── Playback
│   ├── Idle
│   ├── Loading
│   ├── Playing
│   ├── Paused
│   └── Stopped
│
├── Mode
│   ├── Sequential
│   │   └── End of Context → Stop
│   ├── RepeatOne
│   │   └── Natural End → Same Track
│   └── Shuffle
│       ├── permutation
│       ├── no repeat inside forward round
│       └── new round after exhaustion
│
├── Navigation
│   ├── Next
│   │   └── current mode semantics
│   └── Previous
│       └── true runtime playback history
│
├── Search
│   ├── current Browser context
│   ├── fuzzy
│   ├── Nucleo
│   └── view filter != PlaybackContext
│
├── TUI
│   ├── Sources
│   ├── Browser
│   └── Player Bar
│       ├── track/status/mode
│       ├── previous lyric
│       ├── current lyric
│       ├── next lyric
│       └── progress/volume
│
├── Persistence
│   ├── Favorites
│   ├── Playlists
│   ├── Runtime State
│   └── Derived Catalog Cache
│
├── Concurrency
│   ├── TUI/App main thread
│   ├── Player thread
│   └── Library worker
│
└── Failure
    ├── Track failure → Error + Stop
    ├── Device failure → Error + Stop
    ├── Catalog corruption → Error
    ├── Empty Catalog → Ask fallback
    └── Terminal error → restore terminal
```

---

# 第三部分：关键工程决策

## Rodio 而不是直接 CPAL

原因：

- 项目目标是播放器，不是底层音频引擎；
- 已提供 Play/Pause/Seek/Position；
- Windows 可经 CPAL 使用 WASAPI；
- 大幅减少 PCM、ring buffer、sample conversion 等无关工作。

## 不使用 Tokio

原因：

- 没有网络；
- TUI 是同步 event loop；
- 音频由 Rodio/CPAL 管理；
- Library scan 属于普通文件 IO；
- SQLite 是本地同步数据库。

使用：

```text
std::thread
+ crossbeam-channel
+ crossterm event loop
```

## Canonical Adapter 而不是复制 Downloader 架构

需要兼容现有 `data.json` 协议。

但不复制：

- Downloader 的 PathContainer 设计；
- Downloader 的 tuple access pattern；
- Downloader 的模块组织。

播放器内部只消费干净的 `LibrarySnapshot`。

## CID 直接作为身份

因为播放器首先服务项目所有者，并明确保证 CID 存在唯一。

不增加：

```text
CID → internal TrackId
```

映射。

## 不实现独立 Queue

用户不需要临时 Queue 编辑行为。

由：

```text
PlaybackContext snapshot
```

承担播放上下文。

## SQLite 不是音乐事实来源

`data.json` 是 Canonical Source of Truth。

SQLite 保存：

- Player-owned state；
- derived cache。

## 编译期 Theme / Layout / Keymap

项目优先服务个人使用。

运行时可配置不是目标。

因此：

```text
src/config.rs
src/input/keymap.rs
```

作为源码级个人定制入口，比构建复杂配置系统更符合目标。

## WalkDir 不作为必需依赖

Fallback Scan 明确只扫描：

```text
source/ direct children
```

可以使用 `std::fs::read_dir`。

无需通用递归 scanner。

---

# 第四部分：关键约束与禁止事项

## Personal-first Rule

不要为了“未来也许有人需要”加入泛化设计。

允许代码依赖项目所有者明确保证的：

- CID；
- 文件命名；
-目录布局；
- Catalog 关系；
- Album order。

## 不修改音乐库

播放器不得写：

```text
Monster Siren/
```

下任何 Downloader 管理的数据。

## 不自动掩盖损坏 Catalog

Malformed non-empty data.json：

```text
必须显式失败
```

不能偷偷 fallback。

## Search 不是 Queue

过滤后的搜索结果不得成为新的隐式 PlaybackContext。

## Previous 不是 Context index

Previous 必须按真实 runtime playback history。

## 音频时钟不能由 UI 模拟

Position 必须从 audio backend 获取。

## UI 不访问 Infrastructure

draw() 不读取磁盘、不查数据库、不调用 Rodio。

## 音频线程不得承担媒体库工作

不得扫描、查数据库或 Render。

## 不散落 Magic Key / Magic Color

按键进入：

```text
input/keymap.rs
```

颜色进入：

```text
config.rs
```

## 不滥用抽象

禁止为了“以后可能扩展”建立：

- Plugin Framework；
- Metadata Provider Registry；
- Generic Media Source framework；
-多 Library merge framework；
- Internal Track ID mapping；
- async runtime；
- micro-crate workspace。

---

# 第五部分：最终验收标准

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

## AC-012 Lyrics

```text
Given 当前歌曲存在合法 LRC
When position 进入下一歌词 timestamp
Then Player Bar 显示 previous/current/next
And current line 有 > 标记
And current line 使用 current lyric style
```

## AC-013 Resize

```text
Given 正常终端尺寸
When 用户缩小到低于 MIN_WIDTH/MIN_HEIGHT
Then 显示 Terminal too small
And 应用不 panic

When 用户再次扩大
Then 自动恢复正常 UI
```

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