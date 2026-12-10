use super::Action;
use crossterm::event::KeyCode;

pub struct Binding {
    pub key: KeyCode,
    pub action: Action,
    pub label: &'static str,
    pub description: &'static str,
}
macro_rules! binding {
    ($key:expr,$action:ident,$label:literal,$description:literal) => {
        Binding {
            key: $key,
            action: Action::$action,
            label: $label,
            description: $description,
        }
    };
}
pub const BINDINGS: &[Binding] = &[
    binding!(KeyCode::Char('j'), MoveDown, "j / Down", "Move down"),
    binding!(KeyCode::Char('k'), MoveUp, "k / Up", "Move up"),
    binding!(KeyCode::Char('G'), GoBottom, "G", "Go to bottom"),
    binding!(KeyCode::Char(FOCUS_LEFT), FocusLeft, "h", "Focus Sources"),
    binding!(KeyCode::Char(FOCUS_RIGHT), FocusRight, "l", "Focus Browser"),
    binding!(KeyCode::Enter, Enter, "Enter", "Open / play from 0:00"),
    binding!(KeyCode::Char(' '), TogglePause, "Space", "Play / pause"),
    binding!(KeyCode::Char('n'), Next, "n", "Next track"),
    binding!(
        KeyCode::Char('N'),
        Previous,
        "N",
        "Previous from real history"
    ),
    binding!(KeyCode::Char('['), SeekBackward, "[", "Seek -5 seconds"),
    binding!(KeyCode::Char(']'), SeekForward, "]", "Seek +5 seconds"),
    binding!(KeyCode::Char('-'), VolumeDown, "-", "Volume -5%"),
    binding!(KeyCode::Char('+'), VolumeUp, "+", "Volume +5%"),
    binding!(KeyCode::Char('/'), Search, "/", "Search current browser"),
    binding!(
        KeyCode::Char('f'),
        ToggleFavorite,
        "f",
        "Toggle selected favorite"
    ),
    binding!(
        KeyCode::Char('a'),
        AddToPlaylist,
        "a",
        "Add selected track to playlist"
    ),
    binding!(
        KeyCode::Char('m'),
        CyclePlaybackMode,
        "m",
        "Cycle playback mode"
    ),
    binding!(KeyCode::Char('c'), CreatePlaylist, "c", "Create playlist"),
    binding!(
        KeyCode::Char('e'),
        RenamePlaylist,
        "e",
        "Rename selected playlist"
    ),
    binding!(
        KeyCode::Char('d'),
        DeletePlaylist,
        "d",
        "Delete playlist (confirm)"
    ),
    binding!(
        KeyCode::Char('x'),
        RemoveFromPlaylist,
        "x",
        "Remove playlist track"
    ),
    binding!(
        KeyCode::Char('K'),
        MovePlaylistTrackUp,
        "K",
        "Move playlist track up"
    ),
    binding!(
        KeyCode::Char('J'),
        MovePlaylistTrackDown,
        "J",
        "Move playlist track down"
    ),
    binding!(KeyCode::Char('r'), RefreshLibrary, "r", "Refresh library"),
    binding!(KeyCode::Char('?'), Help, "?", "Help"),
    binding!(KeyCode::Char('q'), Quit, "q", "Quit in normal mode"),
    binding!(KeyCode::Esc, Cancel, "Esc", "Back / close / cancel"),
];
/// Prefix and editing keys live beside the normal map to keep all keys centralized.
pub const TOP_PREFIX: char = 'g';
pub const GLOBAL_QUIT: char = 'c';
pub const CLEAR_INPUT: char = 'u';
pub const CONFIRM_YES: char = 'y';
pub const CONFIRM_NO: char = 'n';
pub const FOCUS_LEFT: char = 'h';
pub const FOCUS_RIGHT: char = 'l';
