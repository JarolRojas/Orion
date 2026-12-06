use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToastMessage {
    pub title: String,
    pub icon: Option<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowAction {
    ToggleFloat,
    SnapLeft,
    SnapRight,
    Fullscreen,
    TogglePin,
    Center,
    Hide,
    MovePrevWorkspace,
    MoveNextWorkspace,
    Close,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShellEvent {
    Toast(ToastMessage),
    ToggleWindowMenu,
    ReloadCss,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShellAction {
    Noop,
    Window(WindowAction),
}
