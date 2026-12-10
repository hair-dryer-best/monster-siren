# A/B 本次验证记录

日期：2026-09-14。版本：**B**。

## 结论边界

代码修改与完整源码打包已完成，但**没有完成 Rust 编译、Clippy、Cargo 测试或真实终端验收**。本环境没有 `cargo` / `rustc`；尝试从官方 Rust 安装入口取得工具链时，网络请求在 DNS 解析阶段失败。没有为了绕过此限制更换项目依赖、音频后端或锁文件。

此文只记录本次实际完成的检查，不作“保证零回归”或“已全量验收通过”的承诺。

## 已执行

| 检查 | 本次结果 | 证据 / 边界 |
| --- | --- | --- |
| A/B 生产代码差异范围 | 通过 | 两版之间仅 `config.rs` 与 `ui/player_bar.rs` 不同；Browser 实现逐字节相同 |
| A Player Bar 与 v1 一致 | 通过 | A 的 `src/ui/player_bar.rs` 与原 ZIP 完全相同 |
| 依赖、数据库和原有测试保留 | 通过 | Cargo.toml、Cargo.lock、model.rs、DB/migration、原有 tests/fixtures 等逐字节检查 |
| Rust 文件词法与括号配对检查 | 通过 | 使用 Pygments Rust lexer；只是有限静态检查，不是 Rust parser、类型检查或编译 |
| 独立 Python 导航行为模型 | 通过 | 706,714 次移动、644,250 个原位置返回组合、100,000 个随机裁剪/恢复案例 |
| A/B 高度几何模型 | 通过 | 482 个终端高度 / 版本组合；仅模型，不是 Ratatui 的实际输出 |
| 新增 Rust 测试编写 | 32 项 | 5 个纯 viewport 单元测试、24 个导航集成测试、3 个布局测试；未执行 |

模型还检查了 10,000 项列表、专辑重排/删除后的定位、窗口变小时的视觉行裁剪。它用于核对算法规则，**不代表 Rust 实现已运行**。

记录位于 `validation/ab/`：

- `source-audit.json`：本版本代码改动范围、保留项与词法检查结果。
- `model-check.log`、`model_checks.py`：可复现的独立模型检查。
- `cargo-toolchain-check.log`：四条 Cargo 验证命令因缺少可执行文件而未运行。
- `toolchain-install.log`：实际工具链获取失败记录。
- `changes-from-v1.patch`：相对上传 v1 的生产代码及新增测试 diff。

## 未执行，不能写成通过

| 命令 / 项目 | 状态 |
| --- | --- |
| `cargo fmt --check` | 无 Cargo/Rust 工具链，未执行 |
| `cargo clippy --all-targets --all-features -- -D warnings` | 未执行 |
| `cargo test --locked` | 未执行；包括原有 75 项和新增 32 项 |
| `cargo build --release --locked` | 未执行；不附带本次编译产物 |
| Windows MSVC / Windows Terminal 实测 | 未执行 |
| Linux 实际 TUI、真实键盘长按、真实声卡播放 | 未执行 |

`docs/validation.md` 和 `validation/` 根目录原有日志是用户提供的 **v1 历史记录**，并非 A/B 的执行结果。原有音频能力限制保留在 `docs/decisions-needed.md`，本次没有修复或重新认证它们。

## 在有 Rust 的环境中验收

先执行 README 中的四条标准检查或原有 `scripts/verify.sh` / `scripts/verify.ps1`。新增 Ratatui TestBackend 测试随 `cargo test` 一同运行，不要求真实声卡。模型检查可用 `python validation/ab/model_checks.py` 单独复现，但不能代替 Cargo。

手工交互验收重点：

1. 在长 Library 连续 j：先移动选中项，随后约 2/3 位置跟随滚动，到最后一页后选中项继续下移。连续 k 验证反向；反向切换不应立刻跳到另一锚点。
2. 在 Albums 中部 / 最后一页选中专辑，记住可见列表首项及选中项的屏幕行；Enter 后在子列表移动或播放，再 Esc。相同尺寸与数据下应回到同一专辑、同一视觉行。
3. 分别验证专辑列表搜索后 Enter、子列表搜索后的两次 Esc、打开帮助、h/l 焦点切换、刷新引起的排序变化 / 目标删除、缩小再恢复窗口。
4. A 必须仍为原来的 5 行内容；B 必须为 7 行内容，歌词上下各有一行真正空白。无歌词、长中文/emoji 歌词、最小终端尺寸下也不应覆盖状态行或进度行。
