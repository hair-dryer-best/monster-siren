# A/B 交互修订说明

本包版本：**B**。基线：用户提供的 `siren-player-source-v1.zip`。
本次只调整 Browser 导航及 B 版 Player Bar 留白，不重新实现播放器。

## 两个版本

| 版本 | Browser 三分之一跟随滚动 | Album 返回位置 | Player 内容行 | 含边框总高度 |
| --- | --- | --- | ---: | ---: |
| A | 修复 | 修复 | 5 | 7 |
| B | 与 A 完全相同 | 与 A 完全相同 | 7 | 9 |

这里的 5/7 行均指内容行，不含上下边框。B 仍然只有 previous/current/next 三行歌词，新增的两行是空白，不是额外歌词。

### A 版内容布局

```text
状态 / 歌曲 / 歌手 / 播放模式
上一句歌词
> 当前句歌词
下一句歌词
时间 / 进度 / 总时长 / 音量
```

### B 版内容布局

```text
状态 / 歌曲 / 歌手 / 播放模式
（空白一行）
上一句歌词
> 当前句歌词
下一句歌词
（空白一行）
时间 / 进度 / 总时长 / 音量
```

## 1. Browser 滚动

以前的渲染每次用选中索引反推列表起点，因此一旦滚动就把焦点锁在最底行。现在 `browser_selected` 与 `BrowserViewport.offset` 独立保存。

向下移动时，焦点先正常下移，抵达约 2/3 处后由列表继续滚动；向上时使用约 1/3 处。方向切换后先在两个锚点之间自然移动，不直接跳到另一个锚点。实际位置按有效列表行数取整，边框和底部提示行不参与比例计算。极矮列表的锚点会自然合并或靠近边缘。

列表起点限制在 `0..=len.saturating_sub(rows)`：到最后一页后列表停止滚动，焦点继续走到最后一项；向上同理。短列表不会为制造锚点而滚出空白。`gg` / `G` 仍直接到首项 / 末项。此行为统一用于 Library、Favorites、Playlists、Albums 及专辑内曲目；Sources 的滚动设计没有改动。

`ui::prepare` 使用实际 `Frame::area()` 更新有效行数，两处主循环绘制入口均接入。`ui::draw(frame, &app)` 保持只读，不读文件、不查数据库、不调用音频。终端缩到最低尺寸以下时保留最后可用的视口；恢复尺寸后只做必要的可见性裁剪，不每个 tick 强制重新定位。

## 2. Album 返回

进入专辑前记录父列表的专辑 CID、原始列表索引和屏幕内行位置。Esc 返回时先按 CID 找回同一专辑，再恢复原先视觉行，因此不仅恢复“选中了谁”，也恢复“它在屏幕哪里”。进入子列表前清理其独立滚动位置，子列表的移动与播放不会覆盖父列表记录。

同一终端尺寸且专辑列表未变化时，恢复原来的索引和可见起点。若刷新改变了排序，优先保留专辑 CID 和原来的视觉行；若该专辑已消失，则选择原索引附近仍存在的一项，并安全裁剪；全部消失时保持空列表。窗口变小时优先确保选中专辑可见，不产生越界或尾部空页。

在 Albums 搜索结果中 Enter 打开专辑，仍沿用原有“清空搜索、退出 Search”的语义；返回时是完整 Albums 列表，并按 CID 定位，不恢复旧搜索 query。专辑内部第一次 Esc 仍只取消搜索，下一次才返回 Albums。

父列表记录仅用于当前运行期间的这一级导航，不修改 SQLite schema 或 RuntimeState 序列化格式。程序重启后若恢复在某专辑内部，Esc 仍能按专辑 CID 定位，但不会声称恢复重启前未持久化的视觉行。单纯 h/l 切换焦点不会丢位置；主动切换 Source 时丢弃不再适用的父列表记录。

## 3. 修改范围

A 的既有生产源文件改动仅有：`src/app.rs`、`src/config.rs`、`src/lib.rs`、`src/main.rs`、`src/ui/browser.rs`、`src/ui/mod.rs`；另新增一个小型纯状态模块 `src/viewport.rs`。

B 在 A 的基础上只额外改动生产文件 `src/config.rs` 与 `src/ui/player_bar.rs`：集中定义歌词留白，由其推导 Player Bar 高度，进度条放在最后一个内容行。最低终端尺寸仍是 72×16；此尺寸下 B 的 Browser 仍有 4 个有效列表行。

**没有修改** `Cargo.toml`、`Cargo.lock`、音频引擎、播放状态机、播放历史、搜索索引实现、歌词解析器、数据库代码、迁移文件、媒体库读写边界或原有快捷键。原有测试与音频 fixture 保持原样。

原压缩包中 15 个零字节 `cc*.res` / `cc*.cdtor.c` / `cc*.cdtor.o` 编译临时文件已从交付副本移除；它们不是项目源码。用户上传的原 ZIP 没有被修改。每个包重新生成 `SHA256SUMS`，不沿用旧源码的校验值。

## 4. 测试与使用

新增 32 个 Rust 测试：`src/viewport.rs` 内 5 个、`tests/browser_navigation.rs` 内 24 个、`tests/player_layout.rs` 内 3 个。覆盖滚动方向/边界、专辑返回、搜索、刷新、缩放、收藏/歌单变更、重复进入、CID 碰撞和两种歌词布局。

**当前环境未能运行 Cargo / Rust 测试。** 已运行的独立 Python 行为模型与源码范围检查不等价于编译或 Ratatui 渲染验收。具体证据及未验证项目见 [本次验证记录](ab-validation.md)。不要把历史 v1 的测试日志当成 A/B 已重新通过。

分别解压 A/B 到不同目录，避免混合覆盖。两版沿用相同应用目录与数据库；应先关闭播放器并备份播放器自有状态，然后顺序试用，不要同时运行两个版本。各包都是完整源码包，不含编译好的 Windows exe 或 Linux binary。

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --locked
cargo build --release --locked
```

可以单独运行新增测试：

```bash
cargo test --locked viewport::tests
cargo test --locked --test browser_navigation
cargo test --locked --test player_layout
```
