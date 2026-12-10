# 冻结规格中的依赖限制

这是交付中尚未完全满足原规格的部分，不能将其归为原本 Out of Scope，也不能把本包标记为全部验收完成。

## Opus

1. **冲突是什么：**规格同时冻结 Rodio 0.22 音频方案，并要求目标支持 Opus。
2. **为何不能直接实现：**实际锁定的 Rodio 0.22.2 使用 Symphonia 0.5.5；其内置解码器/feature 没有 Opus。`symphonia-all` 也不会增加不存在的 codec。本包使用真实 `tone.opus` 复现初始化解码失败。
3. **当前处理：**保留冻结依赖，Opus 仍作为候选媒体显示；播放时报明确解码错误、Stopped，不自动跳过。没有偷偷调用 FFmpeg、转换音频或更换音频后端。
4. **可选方案：**

| 方案 | 结果与差异 |
| --- | --- |
| 保持当前依赖，调整 v1 支持范围 | 接受当前 Opus 不支持；主体实现可继续使用，原格式验收要求需要修改 |
| 允许增加经过许可证/Windows 构建审查的 Opus 解码依赖 | 继续使用 Rodio 输出设备和 Player，在 Decoder 边界接入 Opus；需要补齐 Seek、时长、流读取、Windows/Linux 构建测试 |

5. **需要用户确认：**是否允许为满足 Opus 格式要求增加解码依赖，并调整冻结依赖清单？具体库应在确认这一方向后再选择和验证。

## 播放中途的解码错误通知

Rodio 0.22.2 的 Symphonia adapter 在 Iterator 中会忽略部分 DecodeError，并把其它部分中途读取错误表示为 Iterator 结束。公共 Source 接口不向应用传播这些错误。因此本包可靠处理文件打开失败、初始解码失败、明确设备错误、Seek 错误，但**不能保证每一个中途损坏流都弹 Error；一部分会被 Rodio 作为 Ended 处理**。

若要求对所有这类错误严格停止并弹窗，需要允许对 Rodio 解码错误通路做小范围上游补丁/适配；这属于冻结第三方依赖边界的变更，未擅自实施。不能通过比较估计时长的猜测来保证正确性。

证据为实际下载的依赖源代码与可重复测试，参考上游：[Rodio 0.22.2 manifest](https://docs.rs/crate/rodio/0.22.2/source/Cargo.toml)、[Symphonia adapter](https://docs.rs/crate/rodio/0.22.2/source/src/decoder/symphonia.rs)。
