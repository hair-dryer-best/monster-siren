# TUI 音乐播放器最终冻结规格 v2

> **版本：v2｜修订日期：2026-09-14。** 本文是完整替换版，不是追加补丁。
>
> 本次冻结六项交互：NAV-01 Browser 三分之一跟随滚动、NAV-02 Album 返回位置、NAV-03 各 Source/Playlist 独立位置记忆、UI-01 Player Bar 七行内容（含边框九行）、UI-02 PlaylistPicker 标记与文字高亮、TEXT-01 首尾间隔三个空格的连续循环。
>
> 以上行为直接写入正文及 AC-019～AC-044。不得恢复与之相反的旧布局、位置归零或末尾等待后复位逻辑。原有音频、媒体库、SQLite、快捷键、隐私和平台约束继续有效，不因本次交互修订而扩展产品范围。

---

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
- Player Bar 固定三行歌词，上下各一行留白；七行内容，含上下边框九行。
- 当前歌词同步。
- Browser 三分之一跟随滚动与 Album/Source 返回位置恢复。
- PlaylistPicker 箭头、选中颜色与加粗同时生效。
- 统一超长文本首尾循环，间隔三个空格。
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

Sources 身份、Browser 上下文、选中项、viewport_offset、键盘 focus 和 Search 必须分别建模。仅浏览导航不能改变播放状态；具体交互与位置记忆按 NAV-01～NAV-03，不使用一个全局索引代替多个 Source 的独立状态。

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

### 搜索状态与位置记忆的边界

Search 是当前 Browser context 的临时过滤，不是新 Source。搜索使用自己的结果索引/视口，不能把它们直接作为完整列表的索引覆盖其他 Source 的 Bookmark。

Track 搜索 Enter 后，先记录选中 CID，再按原规则创建未过滤 Source 的 PlaybackContext、清空 query 并恢复完整 Source；完整列表按该 CID 维持选中并保证可见。Search Esc 只清除当前过滤，不触发隐式播放，也不从 Album Tracks 同时返回父层。

Albums 搜索 Enter 的身份与父列表返回位置按 NAV-02。Source 实际切换时不得携带上一 Source 的 query；需要保存返回身份时用 CID 映射到未过滤 Source，而不是把过滤结果的行号当原始索引。会话内 Source Bookmark 不包含 query 或 Search history。

---

## 44. 主 TUI

宽屏核心布局：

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

结构：

```text
Main Screen
├── Sources
├── Browser
└── Player Bar
    ├── Current Track / Status / Mode
    ├── Blank Padding（1 行）
    ├── Previous Lyric
    ├── Current Lyric
    ├── Next Lyric
    ├── Blank Padding（1 行）
    └── Position / Progress / Duration / Volume
```

Lyrics 不拥有独立主 Panel。

图示中的歌词上下空行是实际布局行。Player Bar 的规范行坐标和总高度以 UI-01 为准；三行歌词与七行内容不得混淆。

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

---

## 46. Albums Navigation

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

无需额外 Screen；父子上下文继续由 Browser 表示。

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
- 歌词上方一行空白；
- 三行 Lyrics；
- 歌词下方一行空白；
- Progress 行；
- Borders。

固定含上下边框总高度：

```text
9 terminal rows（7 content rows + 2 border rows）
```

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

恢复正常 UI 时，重新计算 Browser 有效列表行数，保留合法选中身份与位置；不能因 Terminal too small 而清空会话书签。72×16 正常布局必须满足 UI-01，不允许通过提高最小尺寸或取消歌词留白规避。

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

以上“水平滚动”统一指 TEXT-01 的首尾连续循环，不是末尾停顿后复位。Sources、Browser 的 Album/Track 行与 PlaylistPicker 的当前目标都在适用范围内；列表条目固定单行，箭头固定不滚动，未获得当前输入焦点的列表项仍只截断。

---

## 50. ScrollingText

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

这里的“始终只显示三行”只约束歌词条数。Player Bar 仍必须按 UI-01 保留歌词上下各一行空白，形成七行内容、九行含边框高度。歌词时间线或显示文本实际改变时，只重置受影响显示槽的 ScrollingText，不能重置 Browser 或其他无关动画。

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

“非颜色指示”与高亮是同时满足的要求，不是二选一。PlaylistPicker 的当前目标必须按 UI-02 同时具有 `>`、`THEME.selected` 和 BOLD，覆盖歌单名称而不只是箭头；普通行与选中行可明确区分。测试必须检查 cell 样式，不能只搜索箭头字符串。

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

新交互参数也只在此集中：Browser 锚点除数默认 3、歌词上/下 padding 各 1 行、由此推导的 Player Bar 总高度 9 行、ScrollingText 的 initial_delay=800ms / step_interval=200ms / gap_spaces=3。连续循环不设置末尾等待参数。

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

### 会话导航记忆不等于跨重启持久化

NAV-02 的 Album 父列表书签与 NAV-03 的多 Source 位置表只要求在本次进程会话内有效。SQLite 仍保存上面列出的 last selected Source、last Browser state 和播放恢复数据；不能因为新增会话记忆就删掉已有启动恢复要求，也不要求把所有访问过的歌单位置写入数据库。

仅焦点移动、逐项浏览和每帧绘制不得新增 SQLite 写入。重启时没有持久化过的会话屏幕行不承诺精确恢复；现有 Browser state 恢复后按实际列表、身份和尺寸做安全裁剪。数据库 schema/migration、播放从 0:00 停止恢复、不保存搜索词等原有原则不变。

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

### 布局准备与只读绘制

Browser 方向跟随、Source/Album 书签恢复和尺寸裁剪由 App/轻量视口状态负责；draw 只消费结果。可在绘制前用实际 Frame area 执行不访问 Infrastructure 的 layout/prepare 步骤，再以共享的几何计算绘制。

计算有效列表 H 与实际渲染必须使用同一套布局：扣除九行 Player Bar、边框和实际固定提示/搜索行。禁止一个路径仍按旧 Player Bar 高度估算行数；禁止 Widget 为了“让选择可见”再次覆盖已经恢复好的 viewport_offset。方向性锚定只能响应真实方向移动，不能在每帧 draw 中施加。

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
│   ├── Playlists
│   ├── independent selection / viewport
│   ├── directional one-third follow
│   └── runtime Source bookmarks + Album parent return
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
│       ├── blank padding (1 row)
│       ├── previous lyric
│       ├── current lyric
│       ├── next lyric
│       ├── blank padding (1 row)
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

## 交互冻结约束不可降级

NAV-01～NAV-03、UI-01～UI-02、TEXT-01 均是产品行为契约。禁止以下替代实现：

```text
Browser 每帧将选中项贴底
返回 Album 或已访问 Playlist 时无条件 selected=0
只恢复 CID，但丢失原 viewport_offset / 屏幕行
以 Playlist 名称或 Sources 行号保存位置
Player Bar 五行内容，或误把七行理解为含边框高度
PlaylistPicker 只有箭头，没有歌单名称的选中高亮
长文本末尾暂停后跳回，或每圈重复 initial_delay
用静态检查或旧日志冒充本次源码编译/测试通过
```

原有 UI 纯度、播放快照独立性和会话/持久化边界不得为此破坏。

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
