#![forbid(unsafe_code)]
use anyhow::Result;
use crossterm::event::{self, Event};
use ratatui::{Terminal, backend::CrosstermBackend};
use siren_common::path_container::PathContainer;
use siren_player::{
    app::{App, Effect},
    config::{INPUT_POLL, TICK},
    input::InputResolver,
    library::LibraryHandle,
    persistence::SavedState,
    player::engine::PlayerHandle,
    settings::Settings,
    terminal::TerminalGuard,
    ui,
};
use std::{io::stdout, time::Instant};

fn dispatch(effects: Vec<Effect>, app: &mut App, player: &PlayerHandle, library: &LibraryHandle) {
    for effect in effects {
        let result = match effect {
            Effect::Player(command) => player
                .commands
                .send(command)
                .map_err(|_| "Audio worker disconnected"),
            Effect::Library(command) => library
                .commands
                .send(command)
                .map_err(|_| "Library worker disconnected"),
        };
        if let Err(error) = result {
            app.show_error(error.into());
        }
    }
}
fn run() -> Result<()> {
    let settings = Settings::load()?;
    let path = PathContainer::from_root(&settings.library_root);
    anyhow::ensure!(
        path.monster_siren.is_dir(),
        "音乐库目录 {:?} 不存在",
        path.monster_siren
    );
    let appender = tracing_appender::rolling::daily(&path.log, "siren-player.log");
    let (writer, _log_guard) = tracing_appender::non_blocking(appender);
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::INFO)
        .with_writer(writer)
        .try_init()
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    TerminalGuard::install_panic_hook();
    let SavedState {
        favorites,
        playlists,
        runtime,
    } = SavedState::try_from(&path)?;
    let mut app = App::new(runtime, favorites, playlists, settings.library_root);
    let _terminal_guard = TerminalGuard::enter()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    terminal.clear()?;
    terminal.draw(|frame| {
        ui::prepare(&mut app, frame.area());
        ui::draw(frame, &app);
    })?;
    let mut player = PlayerHandle::spawn()?;
    let mut library = LibraryHandle::spawn()?;
    let effects = app.refresh();
    dispatch(effects, &mut app, &player, &library);
    let mut input = InputResolver::default();
    let mut drawn = Instant::now();
    let result = (|| -> Result<()> {
        while !app.quit {
            app.now = Instant::now();
            let mut dirty = false;
            for event in player.events.try_iter() {
                let effects = app.on_player(event);
                dispatch(effects, &mut app, &player, &library);
                dirty = true;
            }
            for event in library.events.try_iter() {
                let effects = app.on_library(event);
                dispatch(effects, &mut app, &player, &library);
                dirty = true;
            }
            if event::poll(INPUT_POLL)? {
                match event::read()? {
                    Event::Key(key) => {
                        if let Some(action) = input.resolve(key, app.input_mode(), app.now) {
                            let effects = app.handle_action(action);
                            dispatch(effects, &mut app, &player, &library);
                            dirty = true;
                        }
                    }
                    Event::Resize(_, _) => dirty = true,
                    _ => {}
                }
            }
            if dirty || drawn.elapsed() >= TICK {
                app.now = Instant::now();
                terminal.draw(|frame| {
                    ui::prepare(&mut app, frame.area());
                    ui::draw(frame, &app);
                })?;
                drawn = Instant::now();
            }
        }
        Ok(())
    })();
    tracing::info!("Saving runtime state and shutting down workers");
    player.shutdown();
    library.shutdown();
    let runtime = app.runtime_state();

    let saved = SavedState {
        favorites: app.favorites,
        playlists: app.playlists,
        runtime,
    }
    .save_to(&path);

    if let Err(e) = &saved {
        tracing::error!("保存播放器状态失败: {e:#}");
    }

    result?;
    saved
}
fn main() {
    if let Err(error) = run() {
        eprintln!("siren-player: {error:#}");
        std::process::exit(1);
    }
}
