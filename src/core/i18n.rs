use crate::core::events::WindowAction;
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

pub fn window_action_label(language: Language, action: WindowAction) -> &'static str {
    match (language, action) {
        (Language::En, WindowAction::ToggleFloat) => "Toggle floating",
        (Language::Es, WindowAction::ToggleFloat) => "Alternar modo flotante",
        (Language::En, WindowAction::SnapLeft) => "Snap left",
        (Language::Es, WindowAction::SnapLeft) => "Ajustar a la izquierda",
        (Language::En, WindowAction::SnapRight) => "Snap right",
        (Language::Es, WindowAction::SnapRight) => "Ajustar a la derecha",
        (Language::En, WindowAction::Fullscreen) => "Fullscreen",
        (Language::Es, WindowAction::Fullscreen) => "Pantalla completa",
        (Language::En, WindowAction::TogglePin) => "Toggle pin",
        (Language::Es, WindowAction::TogglePin) => "Alternar anclado",
        (Language::En, WindowAction::Center) => "Center",
        (Language::Es, WindowAction::Center) => "Centrar",
        (Language::En, WindowAction::Hide) => "Hide",
        (Language::Es, WindowAction::Hide) => "Ocultar",
        (Language::En, WindowAction::MovePrevWorkspace) => "Move to previous workspace",
        (Language::Es, WindowAction::MovePrevWorkspace) => "Mover al escritorio anterior",
        (Language::En, WindowAction::MoveNextWorkspace) => "Move to next workspace",
        (Language::Es, WindowAction::MoveNextWorkspace) => "Mover al escritorio siguiente",
        (Language::En, WindowAction::Close) => "Close",
        (Language::Es, WindowAction::Close) => "Cerrar",
    }
}

pub fn workspace_toast_label(language: Language, workspace: &str) -> String {
    match language {
        Language::En => format!("Desktop {workspace}"),
        Language::Es => format!("Escritorio {workspace}"),
    }
}
