use orion::core::hyprland::parse_workspace_event;
use orion::core::i18n::{tr, workspace_toast_label, I18nKey, Language};
use orion::core::ipc::{
    decode_command, decode_response, encode_command, encode_response, IpcCommand, IpcResponse,
};
use orion::core::settings::{
    default_config_path, load_from_path, save_to_path, Settings, ThemeMode,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let sequence = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "orion-core-test-{}-{nonce}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn join(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn translates_all_messages_and_workspace_labels() {
    assert_eq!(
        tr(Language::En, I18nKey::DaemonUnreachable),
        "The Orion daemon is unreachable"
    );
    assert_eq!(
        tr(Language::Es, I18nKey::DaemonUnreachable),
        "No se puede contactar con el demonio de Orion"
    );
    assert_eq!(
        tr(Language::En, I18nKey::SettingsRecovered),
        "Settings were corrupt and have been reset to defaults"
    );
    assert_eq!(
        tr(Language::Es, I18nKey::SettingsRecovered),
        "La configuración estaba dañada y se restablecieron los valores predeterminados"
    );
    assert_eq!(tr(Language::En, I18nKey::CssReloaded), "CSS reloaded");
    assert_eq!(tr(Language::Es, I18nKey::CssReloaded), "CSS recargado");
    assert_eq!(workspace_toast_label(Language::En, "4"), "Desktop 4");
    assert_eq!(workspace_toast_label(Language::Es, "4"), "Escritorio 4");
}

#[test]
fn missing_settings_use_defaults() {
    let temp = TempDir::new();
    let (settings, recovered) = load_from_path(&temp.join("missing.json"));

    assert_eq!(settings, Settings::default());
    assert!(!recovered);
}

#[test]
fn settings_roundtrip_preserves_values() {
    let temp = TempDir::new();
    let path = temp.join("nested/config.json");
    let expected = Settings {
        language: Language::Es,
        theme: ThemeMode::Light,
        terminal: "alacritty".to_owned(),
        kb_layout: "latam".to_owned(),
    };

    save_to_path(&path, &expected).unwrap();
    let (actual, recovered) = load_from_path(&path);

    assert_eq!(actual, expected);
    assert!(!recovered);
}

#[test]
fn corrupt_settings_recover_defaults() {
    let temp = TempDir::new();
    let path = temp.join("config.json");
    fs::write(&path, "{not valid json").unwrap();

    let (settings, recovered) = load_from_path(&path);

    assert_eq!(settings, Settings::default());
    assert!(recovered);
}

#[test]
fn ipc_commands_and_responses_roundtrip() {
    let commands = vec![
        IpcCommand::Ping,
        IpcCommand::Toggle,
        IpcCommand::Launcher,
        IpcCommand::Settings,
        IpcCommand::WindowMenu,
        IpcCommand::ReloadCss,
        IpcCommand::Quit,
        IpcCommand::Toast {
            message: "Desktop 4".to_owned(),
            icon: Some("display".to_owned()),
            duration_ms: Some(1500),
        },
    ];

    for command in commands {
        let encoded = encode_command(&command).unwrap();
        assert_eq!(decode_command(&encoded).unwrap(), command);
    }

    let responses = [
        IpcResponse::Ok {
            message: Some("ready".to_owned()),
        },
        IpcResponse::Err {
            message: "invalid command".to_owned(),
        },
    ];
    for response in responses {
        let encoded = encode_response(&response).unwrap();
        assert_eq!(decode_response(&encoded).unwrap(), response);
    }
}

#[test]
fn ipc_rejects_malformed_input() {
    assert!(decode_command("{not json").is_err());
    assert!(decode_command(r#"{"command":"unknown"}"#).is_err());
    assert!(decode_response(r#"{"status":"err"}"#).is_err());
}

#[test]
fn parses_supported_workspace_events() {
    assert_eq!(parse_workspace_event("workspace>>4").as_deref(), Some("4"));
    assert_eq!(
        parse_workspace_event("workspacev2>>4,4").as_deref(),
        Some("4")
    );
    assert_eq!(
        parse_workspace_event("  workspace>>dev\n").as_deref(),
        Some("dev")
    );
}

#[test]
fn ignores_invalid_and_special_workspace_events() {
    for line in [
        "",
        "focusedmon>>HDMI-A-1,4",
        "workspace>>",
        "workspacev2>>,",
        "workspace>>special:magic",
        "workspacev2>>special:magic,special:magic",
        "special:workspace",
    ] {
        assert_eq!(parse_workspace_event(line), None, "fixture: {line}");
    }
}

#[test]
fn save_reports_invalid_parent_as_io_error() {
    let temp = TempDir::new();
    let file = temp.join("not-a-directory");
    fs::write(&file, "file").unwrap();
    let path = Path::new(&file).join("config.json");

    assert!(save_to_path(&path, &Settings::default()).is_err());
}

#[test]
fn default_config_path_targets_settings_json() {
    let path = default_config_path().unwrap();

    assert!(path.ends_with("orion/settings.json"));
    assert_eq!(Settings::default().terminal, "ghostty");
}
