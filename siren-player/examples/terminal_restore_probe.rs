//! Manual PTY probe for the real TerminalGuard. Does not access the music library.
use siren_player::terminal::TerminalGuard;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    TerminalGuard::install_panic_hook();
    let _guard = TerminalGuard::enter()?;
    match std::env::args().nth(1).as_deref() {
        Some("panic") => panic!("intentional terminal restore probe"),
        Some("error") => Err("intentional terminal restore probe".into()),
        _ => Ok(()),
    }
}
