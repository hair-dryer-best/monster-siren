# Siren Player — B2 版

面向个人 Monster Siren 媒体库的 Rust TUI 本地音乐播放器。**本包是以用户确认采用的 B 版为基线的完整源码项目，不是补丁包，也不含预编译 exe。**

本次更新：切换 Sources 后恢复各列表的歌曲选择及可见位置；添加歌单弹窗同时显示箭头和选中高亮；长文本改为连续首尾循环，中间默认三个空格。B 版的 Browser 三分之一跟随滚动、Album 的 Esc 返回，以及 **7 行 Player 内容 / 含边框 9 行、三行歌词上下各空一行**均保留。

新增的各 Source 位置记忆只在当前程序运行期间有效，不新增数据库字段，也不更改原有跨重启状态格式。Library、Favorites、Albums 父列表和各自定义 Playlist 分别记忆。Sources → Albums 仍进入专辑列表，而不是自动打开之前的专辑子列表。

**验证边界：本环境没有 cargo / rustc，工具链获取在 DNS 阶段失败。没有执行 Rust 编译、rustfmt、Clippy、Cargo 测试或真实终端/音频验收。** 实际完成了源码差异范围及逐字节保护检查、有限词法检查和独立 Python 行为模型检查。新增 **34 项待执行 Rust 回归测试**；当前共 141 项。详见 [B2 修改说明](docs/b2-changes.md) 和 [B2 验证记录](docs/b2-validation.md)。旧 v1/A/B 日志不代表 B2 已通过编译或测试。

音频能力及原有依赖限制没有在本次重新认证或修改，历史说明保留于 [依赖限制](docs/decisions-needed.md)。本包继续使用原有配置和数据库位置；替换前关闭旧进程，备份播放器自有配置和状态。无需删除或重建数据库，不要同时运行多个版本。

## 构建

使用 Rust 1.89 或更新的 stable 工具链，保留随包附带的 `Cargo.lock`。首次构建需要从 crates.io 下载依赖；播放器本身不联网。测试不依赖真实声卡，也不需要 FFmpeg。

### Windows 10/11

安装 Rust MSVC 工具链、Visual Studio Build Tools 的“使用 C++ 的桌面开发”及 Windows SDK。在 Windows Terminal 中：

```powershell
rustup default stable-x86_64-pc-windows-msvc
rustup component add rustfmt clippy
cd siren-player
cargo build --release --locked
.\target\release\siren-player.exe
```

### Linux

Debian/Ubuntu 构建依赖：

```bash
sudo apt install build-essential pkg-config libasound2-dev
rustup component add rustfmt clippy
cd siren-player
cargo build --release --locked
./target/release/siren-player
```

其他发行版安装对应 ALSA development files 与 C 编译器。使用系统默认音频设备，无设备选择菜单。macOS 不在范围内。

## 首次运行

1. 启动一次，程序创建带注释的默认配置，并显示设置提示。
2. 用 `q` 退出，在下表路径中填写 `library_root`。
3. 再次启动。Library 在后台加载，`h/l` 切换 Sources/Browser，`j/k` 移动，`Enter` 打开或播放。
4. 使用 `?` 查看快捷键；终端至少为 72×16。

```toml
# 必须是 Monster Siren 的父目录，不是 source/ 本身。
library_root = "D:/Music"
```

Linux 示例：`library_root = "/home/me/Music"`。配置只包含这一项；不提供配置 CLI/环境覆盖、运行时主题或键位配置。错误 TOML、未知字段不会被自动覆盖。修改根目录后重启。

| 内容 | Windows 默认路径 | Linux 默认路径 |
| --- | --- | --- |
| config.toml | `%APPDATA%\siren-player\config\config.toml` | `~/.config/siren-player/config.toml` |
| SQLite | `%LOCALAPPDATA%\siren-player\data\state.sqlite3` | `~/.local/share/siren-player/state.sqlite3` |
| 日志 | `%LOCALAPPDATA%\siren-player\data\logs\` | `~/.local/share/siren-player/logs/` |

目录由 `directories::ProjectDirs` 决定；Linux 遵循系统 XDG 目录。日志按日滚动，默认 INFO，不向 TUI 打印调试信息。

## 媒体契约

| 相对 library_root 的路径 | 用途 |
| --- | --- |
| `Monster Siren/data.json` | Downloader 原有四元素 tuple JSON，歌曲、专辑、歌曲状态、专辑状态 |
| `Monster Siren/source/<cid>.<source_fmt>` | 音频，CID 为 opaque string |
| `Monster Siren/lyric/<cid>.<lyric_fmt>` | Canonical 歌词 |
| `Monster Siren/cover/`、`coverDe/`、`like.json` | 不读取、不修改 |

完整 JSON 字段见 [示例](examples/data.json) 和附带的 [原始冻结规格](docs/specification-v1.md)。顶层必须是四元素数组，不能换成 `{"songs": ...}`。

歌曲标题和 artists 数组以 SongInfo 为准，专辑名和曲序以 AlbumInfo 为准。即使音频内嵌 Tag 不同，Canonical metadata 也不会被 Lofty 覆盖。`AlbumInfo.songs` 是唯一正式曲序；Library/Favorites 按 Title → Artists → CID 稳定排序。

损坏 JSON、重复 CID、无效专辑关系和路径穿越式组件会报告 Catalog Error，等用户修复后按 `r`。歌曲资源缺失时仍显示条目，标记 `!`。播放器不会编辑 Tag、自动修复 Catalog、修改 like.json、转换文件或删除音乐。

## Empty Catalog 与 fallback

基本 `Monster Siren` 目录存在，而 data.json 缺失、0 字节或歌曲 map 为空时，弹出确认，默认选择 **No**。只有选择 Yes 后才扫描 `source/` 的直接子音频文件。

Fallback 的 CID 来自 file stem，同 CID 多个候选音频全部跳过并记录警告。使用 Lofty 的标题/歌手/专辑；缺失时为 CID、Unknown Artist、Unknown Album。按专辑名分组，按 Disc → Track → Title → CID 排序，缺失 Disc/Track 视作 0。歌词关联 `lyric/<cid>.lrc`；不递归扫描，不根据孤立歌词创建歌曲。

当前会话进入 Fallback 后，`r` 重扫 source。重启重新尝试 Canonical Catalog；不跨重启保存扫描授权。根目录离线时只使用与该根目录匹配的上次成功派生缓存，所有条目标记 unavailable，并显示 Offline。合法空 Catalog 不会偷偷恢复旧 cache，损坏 Catalog 不会被 cache 掩盖。

## 快捷键

| 按键 | 行为 |
| --- | --- |
| `j` / ↓、`k` / ↑ | 下、上 |
| `gg`、`G` | 顶部、底部；`gg` 间隔 600ms 内 |
| `h`、`l` | Sources、Browser 焦点 |
| Enter | 打开专辑 / 从 0:00 播放所选歌曲 |
| Space | 播放 / 暂停；Stopped 时从 0:00 重播 |
| `n`、`N` | Next、真实历史 Previous |
| `[`、`]` | Seek −5s、+5s，保持暂停状态 |
| `-`、`+` | 内部音量 −5%、+5% |
| `m` | Sequential → Repeat One → Shuffle |
| `/` | 当前 Browser 内实时 fuzzy search |
| `f` | 收藏所选歌曲 / 取消收藏 |
| `a` | 打开歌单选择器，添加所选歌曲 |
| `c` | 创建歌单 |
| `e`、`d` | 重命名、删除自定义歌单（删除确认） |
| `x` | 从当前歌单移除所选歌曲 |
| `K`、`J` | 当前歌单曲目上移、下移 |
| `r` | 后台刷新媒体库 |
| `?` | 帮助，`j/k` 滚动，`?/Esc` 关闭 |
| Esc | 返回专辑列表 / 取消输入 / 关闭弹窗 |
| `q` | Normal 模式退出 |
| Ctrl+C | 任意模式保存状态并退出 |

Search/TextInput 中字符进入输入框，`q` 是普通字符；Backspace 删除一个 grapheme，Ctrl+U 清空。搜索时 ↑/↓ 选择结果，Enter 播放并清空搜索，Esc 清空并返回。确认框用 y/n 直接回答，h/l 或左右键选择，Enter 确认；Esc 等于 No。

行标志：`>` 选中，`*` 当前歌曲，`+` 收藏，`!` 不可用。Player Bar 不获取焦点。长标题、歌手和歌词按 Unicode 显示宽度处理：静态行省略，获得焦点的选中行、当前播放标题和三行歌词滚动。

## 播放语义

- Enter 创建当前未过滤 Source 的 PlaybackContext 快照；搜索结果不会成为队列。
- 改歌单、排序、取消收藏不会改变正在使用的快照；再次 Enter 时重建。
- Sequential 到末尾停止。Repeat One 只影响自然结束，手动 Next 仍前进，到末尾停止。
- Shuffle 采用 permutation，一轮内不重复，下一轮首曲不立即重复上一轮末曲（多曲时）。
- Previous 恢复成功切换前的真实歌曲和历史 Context；连续 Previous 继续回退。失败切换、同 CID 重播不增加重复历史。
- 文件/初始化解码/设备/Seek 错误弹窗并停止，不自动跳过下一首；Space 或 Enter 可主动重试。
- 重启恢复 current CID、Context、音量、模式和浏览状态，但 position=0、Stopped，不自动播放。缺失引用按规格过滤。
- 不保存播放位置、历史、shuffle bag 或搜索记录，没有独立可编辑 Queue。

LRC 使用领域模型封装 lrc_rs，支持多时间标签、乱序排序及 `[offset:+250]`。偏移按该解析库语义加到时间戳，负值下限为 0；同时间戳保留输入顺序，同一时刻取最后一行。Player Bar 始终为 previous/current/next 三行，当前行带 `>`，无歌词显示 No lyrics。

## 音频格式

**以下媒体测试结果是原 v1 的历史记录；本次 A/B 未重新执行媒体测试。**

| 格式 | 当前交付 |
| --- | --- |
| WAV / PCM | v1 历史真实文件解码、Seek 测试通过 |
| MP3 | 真实文件解码、Seek 测试通过 |
| FLAC | 真实文件解码、Seek 测试通过 |
| M4A / MP4 Audio（AAC、ALAC） | 真实 M4A 文件解码、Seek 测试通过；容器由 Rodio 探测 |
| OGG Vorbis | 真实文件解码、Seek 测试通过 |
| Opus | **当前不支持，冻结依赖冲突待确认**；显示解码错误，不自动跳过 |

扩展名仅做扫描预筛选，最终由 Decoder 决定；DRM 不支持。短测试音覆盖解码通路，不代表所有编码参数、损坏文件或设备均已认证。

## SQLite 与维护

Favorites、playlist CRUD/position、runtime state 由播放器自己的 SQLite 保存。migration 从 `PRAGMA user_version=1` 开始；数据库损坏或比本程序更新时明确报错并保留原文件，不删除重建。

媒体库 cache 是派生数据，包含歌曲 metadata、资源路径、时长、size/mtime 指纹及专辑顺序，后台 worker 使用自己的短事务写入。正常退出先保存状态，关闭两个 worker，再执行 WAL checkpoint。备份建议在程序退出后复制 state.sqlite3；异常退出时应连同仍存在的 `-wal` 和 `-shm` 文件保留。

只支持单实例实际使用。多实例 SQLite busy 错误会正常报告。

## 验证与结构

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --locked
cargo build --release --locked
```

也可使用 `scripts/verify.sh` 或 `scripts/verify.ps1`。A/B 本次检查与未执行项目见 [本次验证记录](docs/ab-validation.md)；[v1 历史验证记录](docs/validation.md) 不表示新版本已经复跑通过。

| 目录 / 文件 | 职责 |
| --- | --- |
| `src/main.rs`、`terminal.rs` | 生命周期、事件循环、RAII 终端恢复 |
| `src/app.rs`、`model.rs` | App、浏览/模态状态、领域模型 |
| `src/player/` | PlaybackContext/history/shuffle、命令事件、Rodio 专用线程 |
| `src/library/` | Canonical DTO 校验、metadata probe、fallback、后台 worker |
| `src/db/`、`migrations/` | SQLite 用户状态、迁移、派生缓存 |
| `src/input/`、`config.rs` | 编译期键位、布局、颜色、滚动参数 |
| `src/search.rs`、`src/lyrics/` | Nucleo 索引、LRC 领域边界 |
| `src/ui/` | 只读 Ratatui render、绘制前尺寸准备、统一 ScrollingText |
| `src/viewport.rs` | Browser 视口位置、方向锚点、边界裁剪 |
| `tests/` | 状态机、持久化、Catalog、UI、真实解码回归 |

完整文件清单见 [repository tree](docs/repository-tree.md)，工程关系见 [architecture](docs/architecture.md)。项目保持私有，不附加开源许可证；第三方依赖许可证保持各自条款，见 [依赖清单](docs/dependencies.md)。

不包含在线音乐/歌词、网络请求、鼠标、外部歌单、Tag 编辑、设备选择、EQ/DSP、Gapless 保证、MPRIS/SMTC、IPC、插件、安装器或自动更新。强制终止/断电无法保证执行终端恢复。
