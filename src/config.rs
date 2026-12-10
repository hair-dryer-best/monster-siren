//! Source-level personalization. These values never enter config.toml.
use ratatui::style::Color;
use std::time::Duration;

/// B variant: one blank content row above and below the three lyric rows.
/// The Player Bar height is derived from this so spacing cannot overlap progress.
pub const PLAYER_LYRIC_PADDING_ROWS: u16 = 1;

pub struct LayoutConfig {
    /// Sources share of the upper content area (remaining width is Browser).
    pub sources_width_percent: u16,
    /// Title share of a track row (remaining width is Artists).
    pub track_title_width_percent: u16,
    /// Seven content rows plus the top/bottom borders; still exactly three lyrics.
    pub player_bar_height: u16,
    /// Smaller terminals show a recovery message instead of the normal layout.
    pub min_width: u16,
    pub min_height: u16,
    /// Width and height of modal overlays, clipped to available terminal space.
    pub popup_width_percent: u16,
    pub popup_height: u16,
}
pub const LAYOUT: LayoutConfig = LayoutConfig {
    sources_width_percent: 25,
    track_title_width_percent: 55,
    player_bar_height: 7 + 2 * PLAYER_LYRIC_PADDING_ROWS,
    min_width: 72,
    min_height: 16,
    popup_width_percent: 80,
    popup_height: 12,
};

/// Basic terminal colors; selection/playing also have printable markers.
pub struct ThemeConfig {
    pub normal: Color,
    pub secondary: Color,
    pub focused: Color,
    pub selected: Color,
    pub playing: Color,
    pub lyric_current: Color,
    pub lyric_inactive: Color,
    pub progress: Color,
    pub unavailable: Color,
    pub warning: Color,
    pub error: Color,
}
pub const THEME: ThemeConfig = ThemeConfig {
    normal: Color::White,
    secondary: Color::DarkGray,
    focused: Color::Cyan,
    selected: Color::Yellow,
    playing: Color::Green,
    lyric_current: Color::Yellow,
    lyric_inactive: Color::DarkGray,
    progress: Color::Cyan,
    unavailable: Color::DarkGray,
    warning: Color::Yellow,
    error: Color::Red,
};

pub struct ScrollConfig {
    /// Pause once after selection/content changes, not on each wraparound.
    pub initial_delay: Duration,
    /// Move one whole grapheme per interval, never split a character.
    pub step_interval: Duration,
    /// ASCII spaces separating the tail from the next copy of the text.
    /// The marquee keeps moving through this gap without a jump or end pause.
    pub gap_spaces: usize,
}
pub const SCROLL: ScrollConfig = ScrollConfig {
    initial_delay: Duration::from_millis(800),
    step_interval: Duration::from_millis(200),
    gap_spaces: 3,
};
/// Browser movement reserves approximately one third of its usable list rows
/// beyond the selection. Down anchors near 2/3; Up near 1/3. Borders/footer do
/// not count as list rows. Values must be at least 2 to keep anchors ordered.
pub const BROWSER_SCROLL_MARGIN_DIVISOR: usize = 3;
const _: () = assert!(BROWSER_SCROLL_MARGIN_DIVISOR >= 2);
/// UI redraw and audio position sampling cadence, not an audio clock.
pub const TICK: Duration = Duration::from_millis(100);
/// Pending normal-mode g expires after this interval.
pub const GG_TIMEOUT: Duration = Duration::from_millis(600);
/// Bound input polling so that commands feel immediate.
pub const INPUT_POLL: Duration = Duration::from_millis(20);
