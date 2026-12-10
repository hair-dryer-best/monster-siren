# v1 历史交付验证记录

> 以下记录来自用户提供的 v1 源码包，不是 A/B 的复跑结果。A/B 本次验证边界见 [ab-validation.md](ab-validation.md)。

验证日期：2026-09-13。实际环境：Linux x86_64、Rust 1.98.1、Cargo 1.98.1；Rust Edition 2024，锁文件随包保存。最低声明版本 1.89 来自 Lofty 0.25 的要求，**未额外用 1.89 工具链复跑**。

## 结论与边界

主体实现可构建，75 项自动化测试通过。Linux release 构建完成。真实终端协议测试覆盖 normal q、Search Ctrl+C、文本输入、歌单选择器和重启状态恢复。TerminalGuard 探针覆盖 normal、error、panic 三种退出路径。

这不等于全部原始规格已验收：Opus 和部分中途解码错误通知受冻结的 Rodio 0.22 限制，详见 [decisions-needed.md](decisions-needed.md)。Windows MSVC 原生构建、真实硬件输出/听感、真实设备拔插、各格式全部编码参数尚未在本环境验证。

## 构建检查

| 检查 | 结果 | 实际执行说明 |
| --- | --- | --- |
| `cargo check` | 通过 | 首次类型/API 检查，随后由更完整的 test/build 覆盖 |
| `cargo fmt --check` | 通过 | 指定同一工具链的 `RUSTFMT` 路径，绕过启动器查找自身路径的环境限制 |
| `cargo clippy --all-targets --all-features` | 启动器受环境阻碍 | 此运行环境不提供 `/proc/self/exe`，官方 cargo-clippy 启动器会失败 |
| 同一 Clippy driver，all targets/features，`-D warnings` | 通过，零警告 | 按 cargo-clippy 上游实现直接设置 `RUSTC_WORKSPACE_WRAPPER=clippy-driver` 后调用 cargo check；未禁用任何项目 lint |
| `cargo test --locked` | 75 passed，0 failed，0 ignored | 不需要真实声卡 |
| `cargo build --release --locked` | 通过 | Linux x86_64 原生构建；源码包不附带 Windows exe 或 Linux 二进制 |

构建环境缺少预装 Rust/ALSA development files，验证用工具链与构建依赖被放在项目外的临时目录；它们不是应用依赖变更，也没有写入仓库的 Cargo 配置。宿主环境的 `/tmp` 不可用，测试使用可写临时目录。官方 lld 启动器也需要 `/proc/self/exe`，因此本次验证使用系统 GNU linker；项目在正常机器继续使用 Cargo 默认工具链配置即可。

完整通过日志见 `validation/`。Clippy 直接入口与其标准启动器调用的是相同检查器；这里没有把启动器失败写成标准命令成功。

## 自动化测试分布

| 测试文件 | 数量 | 重点 |
| --- | ---: | --- |
| `tests/playback.rs` | 27 | Load、Pause/Resume、Seek、Ended、Error、generation、真实 Previous、shuffle permutation、启动恢复 |
| `tests/catalog.rs` | 15 | DTO/metadata 权威、正式曲序、关系校验、重复 key、路径组件、Empty/Malformed/Offline、worker 扫描授权、指纹缓存 |
| `tests/interaction.rs` | 20 | 搜索原始 Context、歌单快照、歌单 UX、键位模式、LRC、Unicode、Ratatui TestBackend、配置错误 |
| `tests/persistence.rs` | 10 | migration、损坏数据库保留、Favorites、playlist CRUD/order/cascade、runtime/cache、双连接与 checkpoint |
| `tests/media.rs` | 3 | 六种真实编码文件解码/Seek、真实 Opus 不支持证据、损坏文件初始化错误 |

`media.rs` 的 Opus 测试记录一个已知缺口，**通过该测试并不代表支持 Opus**。测试使用自产短正弦音，不含用户音乐。

## 原规格验收对应

| AC | 覆盖 |
| --- | --- |
| 001 Sequential End | 最末曲 Ended 后 Stopped、当前 CID 保留、不循环 |
| 002 Previous | A→B→D 后两次 Previous 到 B、A，恢复各自 Context |
| 003 Paused Next | 新曲 Playing、position=0，Previous/Enter 同样覆盖 |
| 004 Invalid Next | 初始解码失败停止，不继续跳过；中途错误限制另列 |
| 005 Empty Catalog | 缺失、0 字节、空歌曲 map 均要求确认，默认 No |
| 006 Malformed Catalog | 非空损坏 JSON 报错，不自动扫描，不由 cache 掩盖 |
| 007 Canonical Metadata | 真实写入相反内嵌 Tag 的音频仍使用 Catalog 标题/歌手 |
| 008 Album Order | `[C,A,B]` 正式曲序保持 |
| 009 Search Context | 搜索得到 B/D，Enter D 后 Context 仍为 A/B/C/D |
| 010 Playlist Snapshot | 删除/排序/收藏变更不改变当前快照 |
| 011 Long Text | CJK、组合字符、emoji grapheme；静态省略、焦点滚动、时序与宽度 |
| 012 Lyrics | offset、乱序/多时间标签、binary search、固定三行窗口 |
| 013 Resize | 0×0 到 72×16 以上 TestBackend 恢复，无 panic |
| 014 Generation Race | gen10 Load A 后 gen11 Load B，旧 Ended/Loaded/Position/Status/Error 均忽略 |
| 015 Library Offline | 与 root 匹配的 cache、全部 unavailable、明确提示 |
| 016 Terminal Restore | 真实 PTY normal/error/panic，光标、alternate screen、termios 均恢复 |
| 017 No Mouse | 未调用 Mouse Capture，输入处理不响应鼠标事件 |
| 018 Private Local App | 生产代码无网络请求、shell 执行、遥测或音乐目录写入接口 |

## 终端与持久化实际检查

使用 100×28 的 Linux PTY 启动真实 release 程序，载入自产 WAV 与 Catalog：

- 打开/关闭帮助，创建包含中文的歌单，进入选择器并添加歌曲。
- normal `q` 与 Search 内输入 `q` 后 Ctrl+C 退出，进程均为 0。
- 重启读回 SQLite 歌单/歌曲条目；音量由 75% 调到 60% 后重启显示 60%。
- 退出后原始 termios 完全相等，收到 Show Cursor 和 Leave Alternate Screen 控制序列。
- `examples/terminal_restore_probe.rs` 的 normal/error/panic 退出码分别为 0/1/101，三者均恢复终端；panic 为测试主动触发。

调查中观察到主数据库快照可读性异常，因此正常退出增加显式 WAL checkpoint。回归测试在主连接保存、worker 连接关闭、checkpoint 后复制主数据库，确认副本能独立读回 runtime state。最终 PTY 场景和后续单独进程读取均通过。

本次没有测量 10k 曲库或做性能 SLA 认证。结构上媒体扫描、Lofty 和 cache 写入在 worker；音频渲染不受 UI Tick 驱动；搜索使用当前 Source 的预构建 Utf32 索引。
