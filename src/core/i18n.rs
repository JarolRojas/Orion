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

pub fn workspace_toast_label(language: Language, workspace: &str) -> String {
    match language {
        Language::En => format!("Desktop {workspace}"),
        Language::Es => format!("Escritorio {workspace}"),
    }
}
