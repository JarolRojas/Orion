use crate::core::events::{ShellEvent, ToastMessage};
use crate::core::hyprland::parse_workspace_event;
use crate::core::i18n::{workspace_toast_label, Language};
use async_channel::Sender;
use std::env;
use std::path::PathBuf;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::UnixStream;

pub fn default_event_socket_path() -> Option<PathBuf> {
    let signature = env::var_os("HYPRLAND_INSTANCE_SIGNATURE").filter(|value| !value.is_empty())?;
    let runtime_dir = env::var_os("XDG_RUNTIME_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    Some(
        runtime_dir
            .join("hypr")
            .join(signature)
            .join(".socket2.sock"),
    )
}

pub async fn watch_workspaces(
    socket_path: PathBuf,
    language: Language,
    events: Sender<ShellEvent>,
) {
    let stream = match UnixStream::connect(&socket_path).await {
        Ok(stream) => stream,
        Err(error) => {
            tracing::warn!(%error, "Failed to connect to Hyprland event socket");
            return;
        }
    };

    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    let mut last_workspace: Option<String> = None;
    loop {
        line.clear();
        match reader.read_line(&mut line).await {
            Ok(0) => return,
            Ok(_) => {}
            Err(error) => {
                tracing::warn!(%error, "Failed to read Hyprland workspace event");
                return;
            }
        }

        let Some(workspace) = parse_workspace_event(&line) else {
            continue;
        };
        if last_workspace.as_deref() == Some(workspace.as_str()) {
            continue;
        }

        let toast = ToastMessage {
            title: workspace_toast_label(language, &workspace),
            icon: Some("view-grid-symbolic".into()),
            duration_ms: 1400,
        };
        if events.send(ShellEvent::Toast(toast)).await.is_err() {
            tracing::warn!("Shell event channel closed during workspace notification");
            return;
        }
        last_workspace = Some(workspace);
    }
}
