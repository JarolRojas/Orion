use crate::core::expose::{ExposeContext, ExposeThumbnail};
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
    SnapUp,
    SnapDown,
    SnapLeft,
    SnapRight,
    Fullscreen,
    TogglePin,
    Center,
    Hide,
    Unhide,
    MovePrevWorkspace,
    MoveNextWorkspace,
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveWindowState {
    pub floating: bool,
    pub fullscreen: bool,
    pub pinned: bool,
    pub hidden: bool,
}

impl Default for ActiveWindowState {
    fn default() -> Self {
        Self {
            floating: true,
            fullscreen: false,
            pinned: false,
            hidden: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowMenuPosition {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowMenuContext {
    pub position: Option<WindowMenuPosition>,
    pub state: ActiveWindowState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShellEvent {
    Toast(ToastMessage),
    ToggleWindowMenu(WindowMenuContext),
    CloseWindowMenu,
    ToggleExpose(ExposeContext),
    ExposeThumbnailReady(ExposeThumbnail),
    CloseExpose,
    ReloadCss,
    Quit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShellAction {
    Noop,
    Window(WindowAction),
    WatchWindowMenu(bool),
    ExposeCapture(Vec<String>),
    ExposeActivate { address: String, hidden: bool },
    ExposeClose { address: String },
}
