# 工程边界

应用只有 TUI/App、Audio Engine、Library Worker 三个显式线程。Nucleo 使用其 matcher API，在当前 Source 的缓存索引中进行过滤；没有 Tokio、共享巨大 App 锁或插件框架。

```mermaid
flowchart TD
    Input[Keyboard] --> Resolver[Keymap / Action]
    Resolver --> App[App state]
    App --> Render[Read-only UI]
    App -->|PlayerCommand| Audio[Rodio engine]
    Audio -->|PlayerEvent / generation| App
    App -->|LibraryCommand| Library[Library worker]
    Library -->|LibraryEvent| App
    Library --> Catalog[Read-only catalog / files]
    Library --> Cache[Derived SQLite cache]
    App --> UserState[Short SQLite user transactions]
```

`draw(frame, &app)` 不查数据库、不读文件、不操作 Rodio。所有音频位置来自 Player::get_pos，UI Instant 仅用于滚动文本和刷新调度。Engine 持有输出设备及 Player；系统默认设备的错误回调通过独立 channel 回到 Engine。结束检测在约 100ms Tick 中调用 empty，并用 active 标记确保一次性 Ended。

## 歌曲切换

每个 Load 增加 generation。命令中的 Pause/Resume/Seek 也带 generation；App 过滤所有过期歌曲事件。Stop 会再增加 generation，以排除尚在路上的 Loaded/Position/Ended。只有当前 generation 的 Loaded 可以把状态置为 Playing 和提交待写历史。

播放历史保存 CID 与对应的完整 PlaybackContext。`committed` 是最近成功播放的歌曲，`pending_history` 是待下一次加载成功后提交的旧歌曲。Previous 消费历史而不把离开的歌曲回填，错误目标不会污染成功播放历史。该历史不写数据库。

Shuffle 使用可注入固定 seed 的 StdRng。进入该模式以 current 为首锚点，随机排列剩余项目；之后使用全量随机 permutation，若第一项等于上一轮末项，交换到其它位置。Previous/Enter 可以重建当前 forward round。

## Catalog 与 cache

Downloader DTO 仅在 `library/catalog.rs`。反序列化检查重复 JSON key；结构校验先完成，再转换为 Track/Album。Track.artists 始终保持 Vec<String>。Canonical duration probe 可复用相同路径、size、mtime 的先前结果；业务 metadata 每次从 Catalog 更新。

Cache 按配置 root 区分，不能把另一个根目录的旧 cache 显示成当前媒体库。worker 自己打开数据库连接，长扫描与批量 cache 写入不占用 UI 线程。取消标记在文件迭代边界检查；正在执行的单次系统文件读取或 decoder 初始化仍由系统调用返回后结束，不强行杀线程。

程序只在 ProjectDirs 写配置、状态和日志。用户媒体目录没有写入接口。资源路径的 CID 和格式先验证为单一路径组件，再由 PathBuf 拼接；终端显示文本统一清理 ESC/控制序列/换行和危险双向控制符，按 grapheme 与显示宽度切分。

## UI

Sources 与 Browser 上部按 25/75 分配；标题/歌手按 55/45 分配。B 版固定 9 行 Player Bar，含两行边框、状态行、三行歌词、歌词上下各一行空白及进度行。选中、当前播放、收藏、不可用均有字符标记。焦点选择与播放当前歌曲独立。

Browser 的选中索引与可见起点分别保存在 App 和 BrowserViewport。j/k 按方向在约 2/3、1/3 处跟随，视口到达首尾后选中项继续移动。实际绘制入口先根据 Frame::area 调用 ui::prepare，再调用只读 draw；隐藏 normal UI 的过小终端不清空视口。进入 Album 前保存父列表 CID、索引和视觉行，返回时优先按 CID 恢复；该记录不写入 SQLite。

SearchIndex 缓存当前 Source 的 ID 与 Utf32 文本，query 只过滤 ID。Enter 后构造 Context 时再次取完整原始 Source。UI 不持有来自 lrc_rs 的对象，只持有有序 Lyrics/LyricLine，并用 partition_point 查当前行。

设置读取错误保留原文件，并以 setup/error 界面继续。数据库初始化错误直接清楚退出；进入终端后的运行错误走 popup 或正常退出路径。TerminalGuard 在正常返回、错误返回与 unwind 时恢复终端，panic hook 在输出 panic 前先尝试恢复。
