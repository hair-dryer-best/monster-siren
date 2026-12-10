这些是本项目生成的 0.5 秒、440 Hz 正弦测试音，不含第三方歌曲。

`media.rs` 使用真实 Rodio Decoder 检查 WAV、MP3、FLAC、AAC/M4A、ALAC/M4A、OGG Vorbis 的解码与 Seek，无需声卡。
`tone.opus` 用于复现冻结依赖不支持 Opus 的规格冲突，不能据此声称播放器支持 Opus。

编码时使用 FFmpeg；运行应用或运行测试均不需要 FFmpeg。
