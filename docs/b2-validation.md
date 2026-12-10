# B2 验证记录

## 结论边界

源码修改、独立模型检查、限定范围检查和完整源码打包已完成。**没有执行 Rust 编译、Cargo 测试、Clippy、rustfmt、真实终端交互或声卡播放验收。** 本环境找不到 `cargo` 和 `rustc`；请求官方工具链下载元数据时 DNS 解析失败（curl exit 6）。没有用历史日志或 Python 模型冒充 Rust 实现的运行结果。

因此本交付不声称“全量验收通过”或“绝对零回归”。

## 本次已执行

| 检查 | 结果和范围 |
| --- | --- |
| B 基线及源码范围审计 | 通过。只改动五个生产代码文件；受保护文件与 B 逐字节一致 |
| Rust 词法和括号配对 | 通过。42 个 Rust 文件；Pygments lexer 的有限检查，不是语法解析器、类型检查或编译 |
| 新 Source 位置模型 | 通过。368,830 个原位置恢复组合、50,000 个删除/重排/缩放组合、10,000 次独立歌单切换 |
| 连续循环滚动模型 | 通过。94,600 个 ASCII 帧对比和 15,000 个 Unicode 宽度/字素案例 |
| 选择弹窗几何模型 | 通过。5,964 个宽度、列表长度和选择位置组合；不是 TestBackend 的真实输出 |
| 继承的 B 视口模型重新运行 | 通过。706,714 次移动、644,250 个父列表恢复组合、100,000 个随机裁剪/恢复案例、482 个 A/B 高度模型组合 |
| Rust 回归测试编写 | 新增 34 项，当前共 141 项，**均未在本环境执行** |

Python Unicode 模型使用 `regex` / `wcwidth`，不等同于锁文件里的 Rust Unicode crate。独立模型用于检验交互规则和边界，不代替实际实现验收。

打包时另检查 ZIP CRC、逐文件 `SHA256SUMS` 及最终 ZIP SHA-256。整个压缩包的 SHA-256 见同名外部校验文件，不在 ZIP 内循环引用自身摘要。

## 待执行的 Rust 检查

原有 `scripts/verify.sh` / `scripts/verify.ps1` 原样保留。使用可用的 Rust 工具链执行：

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --locked
cargo build --release --locked
```

由于本环境没有运行 rustfmt，格式也未得到工具确认；需要规范化时先执行 `cargo fmt` 再检查。新增测试随 `cargo test` 自动发现，使用临时 SQLite、Fake/App 事件边界以及 Ratatui TestBackend，不要求真实声卡。

| 新测试文件 | 数量 | 主要覆盖 |
| --- | ---: | --- |
| `tests/source_memory.rs` | 18 | 完整屏幕往返、共享 CID 独立位置、Library/Favorites、边界和 gg/G、搜索退出、重命名、重排、删除、刷新、缩放、ID 复用、播放上下文与持久化格式 |
| `tests/marquee.rs` | 9 | 首次停顿、完整循环轨道、连续多圈、三空格、静态/短文本、零宽度、Unicode、控制字符清理、极大时间 |
| `tests/playlist_picker.rs` | 7 | 选中箭头/颜色/粗体、滚动后目标一致、长名称不换行、独立计时、添加和重复添加、取消和错误弹窗、空列表与最小尺寸 |

原有 `tests/interaction.rs` 的两处 marquee 帧期望更新，原有 `tests/browser_navigation.rs` 的一项 Source/Albums 返回期望更新，原因均为用户明确要求的新交互，而不是删除或跳过测试。

## 本次证据

所有新记录在 `validation/b2/`：

- `source-audit.json` / `audit_source.py`：B 基线 SHA、修改范围、受保护文件、代码哈希、有限词法检查。
- `model-check.log` / `model_checks.py`：本次 Source、循环滚动、弹窗模型及执行结果。
- `inherited-viewport-model-check.log`：在本版本重新运行的旧 B 视口模型结果。
- `toolchain-check.log`：四条 Cargo 检查因找不到可执行文件而未运行。
- `toolchain-download.log`：实际 DNS 失败记录。
- `changes-from-B.patch`：本次代码和测试的差异，便于审查；完整代码仍在正常项目路径。

复现 Python 检查（仅供辅助审阅；Python 不是播放器运行依赖）：

```bash
python validation/b2/model_checks.py
python validation/ab/model_checks.py
python validation/b2/audit_source.py /path/to/siren-player-B-lyrics-spacing.zip
```

前两项中新模型需要 Python 的 `regex`、`wcwidth`；范围审计需要 `Pygments`。没有把这些包加入播放器的 Cargo 依赖。

## 真实终端验收清单

1. 歌单 P 中部选中一首歌，记住屏幕第一可见歌曲和箭头行；h → 切到歌单 Q → 切回 P → l。P 应恢复原歌曲及原屏幕行。分别测试反向移动后的非锚点行、最后一页、空/短歌单、窗口缩放后返回。
2. 在多个歌单中选择不同位置，重复往返；重命名或删除歌单后再验证。进入 Albums 中部的专辑再 Esc，以及从专辑子列表切换 Source 后返回父列表，均应保持合理位置且无越界。
3. 按 a 打开目标歌单弹窗，j/k 选到屏幕外的歌单；箭头、选中颜色和粗体始终在同一行，Enter 实际添加到该行对应目标，Esc 不添加。长名称不能挤动下一行或底部提示。
4. 焦点停留在长中文/emoji 名称，观察末尾、三个空格、开头连续通过；不要出现末尾停住后突然复位。切换选中对象会重置，未选中项仍截断。观察 Player 歌名和三行歌词的循环效果。
5. 验证播放/暂停、Previous/Next、搜索播放上下文仍符合原语义；Player 仍为 7 行内容，只有三行歌词，上下各空一行。

`validation/` 根目录和 `docs/validation.md` 是 v1 历史记录；`validation/ab/` 与 `docs/ab-*.md` 是上一轮 A/B 历史记录。它们不能当作本次 Rust 检查的通过证据。
