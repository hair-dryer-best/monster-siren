mod browser;
mod player_bar;
mod popup;
pub mod scrolling_text;
mod sources;

use crate::{
    app::App,
    config::{LAYOUT, THEME},
};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    widgets::Paragraph,
};

/// Layout is shared by preparation and rendering, so resize and Player Bar
/// height changes cannot leave the Browser using an outdated row count.
fn panels(area: Rect) -> [Rect; 3] {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1),
            Constraint::Length(LAYOUT.player_bar_height),
        ])
        .split(area);
    let upper = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(LAYOUT.sources_width_percent),
            Constraint::Percentage(100 - LAYOUT.sources_width_percent),
        ])
        .split(vertical[0]);
    [upper[0], upper[1], vertical[1]]
}

/// Update presentation state from the actual Frame area before read-only draw.
/// While the terminal is too small, retain the last usable viewport instead of
/// losing the user's position merely because the normal UI is temporarily hidden.
pub fn prepare(app: &mut App, area: Rect) {
    if area.width >= LAYOUT.min_width && area.height >= LAYOUT.min_height {
        let [_, browser_area, _] = panels(area);
        app.set_browser_rows(browser::visible_rows(browser_area));
    }
}

/// Rendering is deliberately read-only and has no infrastructure calls.
pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    if area.width < LAYOUT.min_width || area.height < LAYOUT.min_height {
        frame.render_widget(Paragraph::new(format!("Terminal too small\nCurrent: {}x{}\nRequired: >={}x{}\nResize to continue. Ctrl+C to quit.",area.width,area.height,LAYOUT.min_width,LAYOUT.min_height)).style(Style::default().fg(THEME.warning)),area);
        return;
    }
    let [sources_area, browser_area, player_area] = panels(area);
    sources::draw(frame, app, sources_area);
    browser::draw(frame, app, browser_area);
    player_bar::draw(frame, app, player_area);
    popup::draw(frame, app);
}
