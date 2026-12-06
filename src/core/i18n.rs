use crate::core::events::{ActiveWindowState, WindowAction};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Es,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum I18nKey {
    DaemonUnreachable,
    SettingsRecovered,
    CssReloaded,
}

pub fn tr(language: Language, key: I18nKey) -> &'static str {
    match (language, key) {
        (Language::En, I18nKey::DaemonUnreachable) => "The Orion daemon is unreachable",
        (Language::Es, I18nKey::DaemonUnreachable) => {
            "No se puede contactar con el demonio de Orion"
        }
        (Language::En, I18nKey::SettingsRecovered) => {
            "Settings were corrupt and have been reset to defaults"
        }
        (Language::Es, I18nKey::SettingsRecovered) => {
            "La configuración estaba dañada y se restablecieron los valores predeterminados"
        }
        (Language::En, I18nKey::CssReloaded) => "CSS reloaded",
        (Language::Es, I18nKey::CssReloaded) => "CSS recargado",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExposeKey {
    TabWindows,
    TabHidden,
    EmptyWindows,
    EmptyHidden,
    CloseWindow,
}

pub fn expose_label(language: Language, key: ExposeKey) -> &'static str {
    match (language, key) {
        (Language::En, ExposeKey::TabWindows) => "Windows",
        (Language::Es, ExposeKey::TabWindows) => "Ventanas",
        (Language::En, ExposeKey::TabHidden) => "Hidden",
        (Language::Es, ExposeKey::TabHidden) => "Ocultas",
        (Language::En, ExposeKey::EmptyWindows) => "No open windows on this desktop",
        (Language::Es, ExposeKey::EmptyWindows) => "No hay ventanas abiertas en este escritorio",
        (Language::En, ExposeKey::EmptyHidden) => "No hidden windows",
        (Language::Es, ExposeKey::EmptyHidden) => "No hay ventanas ocultas",
        (Language::En, ExposeKey::CloseWindow) => "Close window",
        (Language::Es, ExposeKey::CloseWindow) => "Cerrar ventana",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowSubmenu {
    Snap,
    MoveWorkspace,
}

pub fn window_submenu_label(language: Language, submenu: WindowSubmenu) -> &'static str {
    match (language, submenu) {
        (Language::En, WindowSubmenu::Snap) => "Snap window",
        (Language::Es, WindowSubmenu::Snap) => "Ajustar ventana",
        (Language::En, WindowSubmenu::MoveWorkspace) => "Move to desktop",
        (Language::Es, WindowSubmenu::MoveWorkspace) => "Mover de escritorio",
    }
}

pub fn window_action_label(
    language: Language,
    action: WindowAction,
    state: ActiveWindowState,
) -> &'static str {
    match (language, action) {
        (Language::En, WindowAction::ToggleFloat) if state.floating => "Switch to tiled",
        (Language::Es, WindowAction::ToggleFloat) if state.floating => "Pasar a mosaico",
        (Language::En, WindowAction::ToggleFloat) => "Switch to floating",
        (Language::Es, WindowAction::ToggleFloat) => "Hacer flotante",
        (Language::En, WindowAction::SnapUp) => "Up",
        (Language::Es, WindowAction::SnapUp) => "Arriba",
        (Language::En, WindowAction::SnapDown) => "Down",
        (Language::Es, WindowAction::SnapDown) => "Abajo",
        (Language::En, WindowAction::SnapLeft) => "Left",
        (Language::Es, WindowAction::SnapLeft) => "Izquierda",
        (Language::En, WindowAction::SnapRight) => "Right",
        (Language::Es, WindowAction::SnapRight) => "Derecha",
        (Language::En, WindowAction::Center) => "Center on screen",
        (Language::Es, WindowAction::Center) => "Centrar en pantalla",
        (Language::En, WindowAction::Fullscreen) if state.fullscreen => "Exit fullscreen",
        (Language::Es, WindowAction::Fullscreen) if state.fullscreen => "Restaurar tamaño",
        (Language::En, WindowAction::Fullscreen) => "Fullscreen",
        (Language::Es, WindowAction::Fullscreen) => "Pantalla completa",
        (Language::En, WindowAction::TogglePin) if state.pinned => "Unpin window",
        (Language::Es, WindowAction::TogglePin) if state.pinned => "Desfijar ventana",
        (Language::En, WindowAction::TogglePin) => "Pin window",
        (Language::Es, WindowAction::TogglePin) => "Fijar ventana",
        (Language::En, WindowAction::Hide | WindowAction::Unhide) if state.hidden => "Show",
        (Language::Es, WindowAction::Hide | WindowAction::Unhide) if state.hidden => "Mostrar",
        (Language::En, WindowAction::Hide | WindowAction::Unhide) => "Hide",
        (Language::Es, WindowAction::Hide | WindowAction::Unhide) => "Ocultar",
        (Language::En, WindowAction::MovePrevWorkspace) => "Left",
        (Language::Es, WindowAction::MovePrevWorkspace) => "Izquierda",
        (Language::En, WindowAction::MoveNextWorkspace) => "Right",
        (Language::Es, WindowAction::MoveNextWorkspace) => "Derecha",
        (Language::En, WindowAction::Close) => "Close window",
        (Language::Es, WindowAction::Close) => "Cerrar ventana",
    }
}

pub fn workspace_toast_label(language: Language, workspace: &str) -> String {
    match language {
        Language::En => format!("Desktop {workspace}"),
        Language::Es => format!("Escritorio {workspace}"),
    }
}
