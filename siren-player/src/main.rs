#![forbid(unsafe_code)]
use anyhow::{Context, Result};
use crossterm::event::{self, Event};
use ratatui::{Terminal, backend::CrosstermBackend};
use siren_player::{
    app::{App, Effect},
    config::{INPUT_POLL, TICK},
    db::Repository,
    input::InputResolver,
    library::LibraryHandle,
    player::engine::PlayerHandle,
    settings::{AppPaths, Settings},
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
    let paths = AppPaths::discover()?;
    paths.prepare()?;
    let appender = tracing_appender::rolling::daily(&paths.logs, "siren-player.log");
    let (writer, _log_guard) = tracing_appender::non_blocking(appender);
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::INFO)
        .with_writer(writer)
        .try_init()
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    tracing::info!(database=%paths.database.display(), "Starting siren-player");
    TerminalGuard::install_panic_hook();
    let (settings, config_error) = match Settings::load(&paths.config) {
        Ok(s) => (s, None),
        Err(e) => (Settings::default(), Some(e.to_string())),
    };
    let mut repository = Repository::open(&paths.database).with_context(|| {
        format!(
            "Cannot open state database {}. The existing file was preserved.",
            paths.database.display()
        )
    })?;
    let mut app = App::new(
        repository.load_state()?,
        repository.favorites()?,
        repository.playlists()?,
        settings.library_root,
    );
    if let Some(error) = config_error {
        app.show_error(format!("{error}\n{}", paths.config.display()));
    }
    if app.root.is_none() {
        app.notice = format!(
            "Setup: set library_root in {} and restart",
            paths.config.display()
        );
    }
    let _terminal_guard = TerminalGuard::enter()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    terminal.clear()?;
    terminal.draw(|frame| {
        ui::prepare(&mut app, frame.area());
        ui::draw(frame, &app);
    })?;
    let mut player = PlayerHandle::spawn()?;
    let mut library = LibraryHandle::spawn(paths.database.clone())?;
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
                            let effects = app.handle_action(action, &mut repository);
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
    let saved = repository.save_state(&app.runtime_state());
    match &saved {
        Ok(()) => tracing::info!("Runtime state committed"),
        Err(error) => tracing::error!(%error, "Runtime state save failed"),
    }
    player.shutdown();
    library.shutdown();
    let checkpoint = repository.checkpoint();
    result?;
    saved.context("Could not save runtime state; existing database preserved")?;
    checkpoint.context("Could not checkpoint state; existing database and WAL preserved")?;
    Ok(())
}
fn main() {
    if let Err(error) = run() {
        eprintln!("siren-player: {error:#}");
        std::process::exit(1);
    }
}
