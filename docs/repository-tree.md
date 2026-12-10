# B2 完整项目目录

```text
siren-player/
├── docs/
│   ├── ab-changes.md
│   ├── ab-validation.md
│   ├── architecture.md
│   ├── b2-changes.md
│   ├── b2-validation.md
│   ├── decisions-needed.md
│   ├── dependencies.md
│   ├── generation-prompt.md
│   ├── repository-tree.md
│   ├── specification-v1.md
│   └── validation.md
├── examples/
│   ├── config.toml
│   ├── data.json
│   └── terminal_restore_probe.rs
├── migrations/
│   └── 001_initial.sql
├── scripts/
│   ├── verify.ps1
│   └── verify.sh
├── src/
│   ├── db/
│   │   ├── migrations.rs
│   │   ├── mod.rs
│   │   └── repository.rs
│   ├── input/
│   │   ├── keymap.rs
│   │   └── mod.rs
│   ├── library/
│   │   ├── catalog.rs
│   │   ├── fallback_scan.rs
│   │   ├── metadata.rs
│   │   └── mod.rs
│   ├── lyrics/
│   │   ├── lrc.rs
│   │   └── mod.rs
│   ├── player/
│   │   ├── engine.rs
│   │   ├── mod.rs
│   │   └── shuffle.rs
│   ├── ui/
│   │   ├── browser.rs
│   │   ├── mod.rs
│   │   ├── player_bar.rs
│   │   ├── popup.rs
│   │   ├── scrolling_text.rs
│   │   └── sources.rs
│   ├── app.rs
│   ├── config.rs
│   ├── error.rs
│   ├── lib.rs
│   ├── main.rs
│   ├── model.rs
│   ├── search.rs
│   ├── settings.rs
│   ├── terminal.rs
│   └── viewport.rs
├── tests/
│   ├── common/
│   │   └── mod.rs
│   ├── fixtures/
│   │   ├── README.md
│   │   ├── tone-alac.m4a
│   │   ├── tone.flac
│   │   ├── tone.m4a
│   │   ├── tone.mp3
│   │   ├── tone.ogg
│   │   ├── tone.opus
│   │   └── tone.wav
│   ├── browser_navigation.rs
│   ├── catalog.rs
│   ├── interaction.rs
│   ├── marquee.rs
│   ├── media.rs
│   ├── persistence.rs
│   ├── playback.rs
│   ├── player_layout.rs
│   ├── playlist_picker.rs
│   └── source_memory.rs
├── validation/
│   ├── ab/
│   │   ├── cargo-toolchain-check.log
│   │   ├── changes-from-v1.patch
│   │   ├── model-check.log
│   │   ├── model_checks.py
│   │   ├── source-audit.json
│   │   └── toolchain-install.log
│   ├── b2/
│   │   ├── audit_source.py
│   │   ├── changes-from-B.patch
│   │   ├── inherited-viewport-model-check.log
│   │   ├── model-check.log
│   │   ├── model_checks.py
│   │   ├── source-audit.json
│   │   ├── toolchain-check.log
│   │   └── toolchain-download.log
│   ├── README.md
│   ├── cargo-build-release.log
│   ├── cargo-clippy-launcher-limitation.log
│   ├── cargo-fmt.log
│   ├── cargo-test.log
│   ├── clippy-driver.log
│   ├── terminal-app.log
│   ├── terminal-guard.log
│   ├── tui-library.txt
│   └── tui-playlist-picker.txt
├── .gitignore
├── BUILD_VARIANT.txt
├── Cargo.lock
├── Cargo.toml
├── README.md
└── SHA256SUMS
```

本包是完整源码项目，不含 target/ 或预编译可执行文件。
当前验证记录见 docs/b2-validation.md；旧 v1/A/B 记录保留为历史资料。
