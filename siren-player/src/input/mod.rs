pub mod keymap;
use crate::config::GG_TIMEOUT;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::time::Instant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    MoveDown,
    MoveUp,
    GoTop,
    GoBottom,
    FocusLeft,
    FocusRight,
    Enter,
    TogglePause,
    Next,
    Previous,
    SeekBackward,
    SeekForward,
    VolumeDown,
    VolumeUp,
    Search,
    ToggleFavorite,
    AddToPlaylist,
    CyclePlaybackMode,
    CreatePlaylist,
    RenamePlaylist,
    DeletePlaylist,
    RemoveFromPlaylist,
    MovePlaylistTrackUp,
    MovePlaylistTrackDown,
    RefreshLibrary,
    Help,
    Quit,
    Cancel,
    Insert(char),
    Backspace,
    ClearInput,
    ConfirmYes,
    ConfirmNo,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Search,
    TextInput,
    PlaylistPicker,
    Help,
    Confirm,
    Error,
}
#[derive(Default)]
pub struct InputResolver {
    prefix: Option<Instant>,
    last_mode: Option<InputMode>,
}

impl InputResolver {
    pub fn resolve(&mut self, key: KeyEvent, mode: InputMode, now: Instant) -> Option<Action> {
        if key.kind == KeyEventKind::Release {
            return None;
        }
        if self.last_mode != Some(mode) {
            self.prefix = None;
            self.last_mode = Some(mode);
        }
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && key.code == KeyCode::Char(keymap::GLOBAL_QUIT)
        {
            return Some(Action::Quit);
        }
        let text = matches!(mode, InputMode::Search | InputMode::TextInput);
        if text {
            self.prefix = None;
            return match key.code {
                KeyCode::Char(c)
                    if key.modifiers.contains(KeyModifiers::CONTROL)
                        && c == keymap::CLEAR_INPUT =>
                {
                    Some(Action::ClearInput)
                }
                KeyCode::Char(c)
                    if !key
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                {
                    Some(Action::Insert(c))
                }
                KeyCode::Backspace => Some(Action::Backspace),
                KeyCode::Esc => Some(Action::Cancel),
                KeyCode::Enter => Some(Action::Enter),
                KeyCode::Down if mode == InputMode::Search => Some(Action::MoveDown),
                KeyCode::Up if mode == InputMode::Search => Some(Action::MoveUp),
                _ => None,
            };
        }
        if key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            self.prefix = None;
            return None;
        }
        if mode == InputMode::Confirm {
            return match key.code {
                KeyCode::Char(c) if c == keymap::CONFIRM_YES => Some(Action::ConfirmYes),
                KeyCode::Char(c) if c == keymap::CONFIRM_NO => Some(Action::ConfirmNo),
                KeyCode::Enter => Some(Action::Enter),
                KeyCode::Esc => Some(Action::Cancel),
                KeyCode::Left => Some(Action::FocusLeft),
                KeyCode::Right => Some(Action::FocusRight),
                KeyCode::Char(c) if c == keymap::FOCUS_LEFT => Some(Action::FocusLeft),
                KeyCode::Char(c) if c == keymap::FOCUS_RIGHT => Some(Action::FocusRight),
                _ => None,
            };
        }
        if mode == InputMode::Normal && key.code == KeyCode::Char(keymap::TOP_PREFIX) {
            if self
                .prefix
                .take()
                .is_some_and(|at| now.duration_since(at) <= GG_TIMEOUT)
            {
                return Some(Action::GoTop);
            }
            self.prefix = Some(now);
            return None;
        }
        self.prefix = None;
        let action = match key.code {
            KeyCode::Down => Some(Action::MoveDown),
            KeyCode::Up => Some(Action::MoveUp),
            _ => keymap::BINDINGS
                .iter()
                .find(|b| b.key == key.code)
                .map(|b| b.action.clone()),
        }?;
        match mode {
            InputMode::Normal => Some(action),
            InputMode::Help
                if matches!(
                    action,
                    Action::Help
                        | Action::Cancel
                        | Action::MoveDown
                        | Action::MoveUp
                        | Action::GoTop
                        | Action::GoBottom
                ) =>
            {
                Some(action)
            }
            InputMode::PlaylistPicker
                if matches!(
                    action,
                    Action::Enter | Action::Cancel | Action::MoveDown | Action::MoveUp
                ) =>
            {
                Some(action)
            }
            InputMode::Error if matches!(action, Action::Enter | Action::Cancel) => Some(action),
            _ => None,
        }
    }
}
