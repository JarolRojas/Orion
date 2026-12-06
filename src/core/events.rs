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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowMenuPosition {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShellEvent {
    Toast(ToastMessage),
    ToggleWindowMenu(Option<WindowMenuPosition>),
    ReloadCss,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShellAction {
    Noop,
    Window(WindowAction),
}
