# B2 修改说明

基线：用户上传并确认采用的 `siren-player-B-lyrics-spacing.zip`。

B2 是完整源码交付。没有回退到 v1 或 A，也没有切换依赖版本。以下新交互覆盖历史规格中与之冲突的旧描述；`specification-v1.md`、`generation-prompt.md` 和 A/B 记录作为历史资料原样保留。

## 1. Sources 切换后恢复 Browser 位置

离开一个 Source 时保存选中项的 CID、索引以及选中项相对于列表第一可见行的位置。返回时先定位同一 CID，再用旧索引作删除后的回退；恢复原屏幕行，但会按当前列表长度和有效行数做安全裁剪。

自定义 Playlist 用数据库 ID 作为键，不使用歌单名称或 Sources 的行号。Library、Favorites、Albums 父列表也独立保存同类状态，因此切换经过它们不会把某个歌单的位置覆盖掉。同一个 CID 出现在多个歌单时，各歌单的选择和滚动位置仍然相互独立。

明确行为：

- 未访问过的列表从第一项开始；无内容时保持空列表和零偏移。
- 列表和终端尺寸不变时，恢复同一歌曲、同一列表起点、同一视觉行。
- 原歌曲仍存在但顺序变化时按 CID 找回；原歌曲已删除时取旧索引处的邻近有效歌曲，必要时退到最后一首。
- 窗口缩小或列表变短时优先保证选中项可见，不越界、不额外滚出空白尾页。
- Sources 在首尾继续按 j/k，或在同一首尾 Source 按 gg/G，不再触发一次虚假的重新进入。
- 删除歌单时清理它的记忆，避免 SQLite 后续复用该 ID 时新歌单继承旧位置。歌单列表重新读取后，尽量按 ID 维持左侧选中身份。
- 删除当前歌单后回到 Library，已有 Library 位置记忆也会恢复。
- Sources → Albums 仍显示专辑父列表。若从专辑歌曲页切到别的 Source，回到 Albums 时恢复原父列表位置；Enter 打开专辑、Esc 返回的 B 版规则保留。

记忆为**会话内状态**，不会增加 SQLite 写入、持久化全部访问历史或持久化搜索词。播放上下文仍独立于浏览导航。

## 2. 添加歌曲的 PlaylistPicker 高亮

选中目标同时具有 `>` 箭头、`THEME.selected` 前景色以及加粗。未选中行继续使用 `THEME.normal`。没有增加新的硬编码颜色。

弹窗按实际内框宽度减去箭头占用的两个字符计算名称宽度，一条歌单固定占一行，避免窗口变宽后长名称意外换行，把箭头、高亮和目标索引错开。保留原来的 j/k、Enter 添加、Esc 取消及多歌单垂直滚动；操作提示位于独立的固定行。

长歌单名在当前选中行使用统一的循环滚动；其他行安全截断。增加独立的 `picker_since` 计时，只在打开弹窗或实际改变目标时重置，不重置浏览、歌曲或歌词的计时。重复添加仍提示歌曲已在该歌单中；Esc 不产生添加操作。

## 3. 连续首尾循环滚动

统一修改 `src/ui/scrolling_text.rs`，而不是在不同 Widget 中复制字符串切片逻辑。

新的轨道为：

```text
原文本 + 三个 ASCII 空格 + 原文本 + 三个 ASCII 空格 + …
```

可见窗口连续前移，末尾和下一轮开头可以同时出现。不再停到末尾后突然复位，也不在每圈开头重复等待。只在选中对象/内容重置时保留原有起始等待；现有调用方的焦点规则保留。

例如文本 `ABCDEFG`、窗口宽 5 时，相邻帧依次为：

```text
ABCDE
BCDEF
CDEFG
DEFG 
EFG  
FG   
G   A
   AB
  ABC
 ABCD
ABCDE
BCDEF
```

仍按 Unicode grapheme 和终端显示宽度处理，不按 UTF-8 字节切片。CJK、组合字符及 emoji 不被拆开；窗口不足以放下完整宽字符时不输出半个字符。渲染仍先清理终端控制字符。

编译期参数位于 `src/config.rs`：

```rust
pub const SCROLL: ScrollConfig = ScrollConfig {
    initial_delay: Duration::from_millis(800),
    step_interval: Duration::from_millis(200),
    gap_spaces: 3,
};
```

旧的 `end_delay` 被 `gap_spaces` 替换，因为连续循环不再有末尾停顿。短于或等于显示宽度的内容不滚动；未激活的长文本仍使用省略号截断。极窄窗口小于或等于间隔宽度时，可以短暂只看见空格，随后开头继续进入，这不是停止或丢失文本。

## 4. 修改范围

仅修改五个生产代码文件：

| 文件 | 修改 |
| --- | --- |
| `src/app.rs` | 会话内 Source 位置；歌单重载后的身份维护和删除清理；弹窗独立计时 |
| `src/model.rs` | 仅给 `PlaybackSource`、`BrowserMode` 增加 `Hash` 派生以作内存键；字段和序列化保持原样 |
| `src/config.rs` | 循环滚动间隔参数；布局及主题配置原样保留 |
| `src/ui/popup.rs` | 逐行高亮的歌单选择器；按实际内框布局 |
| `src/ui/scrolling_text.rs` | 连续循环轨道；其余清理和静态截断逻辑保留 |

`Cargo.toml`、`Cargo.lock`、音频引擎、数据库与迁移、媒体库读取、歌词解析、快捷键、`src/viewport.rs`、Browser 主界面、Player Bar 和布局计算文件均与 B 包逐字节一致。

新增 `source_memory.rs`、`marquee.rs`、`playlist_picker.rs` 三个集成测试文件，共 34 项测试。原有两个测试中的旧期望按新需求更新：Sources 返回 Albums 不再归零；滚动末尾不再停顿后跳回。其他原有测试和所有媒体 fixture 保留。

详见 `validation/b2/changes-from-B.patch` 和 `source-audit.json`。验证范围及未执行项见 [验证记录](b2-validation.md)。
