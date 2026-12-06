use crate::core::events::{ShellEvent, ToastMessage};
use crate::core::hyprland::{parse_active_window_snapshot, parse_workspace_event};
use crate::core::i18n::{workspace_toast_label, Language};
use async_channel::Sender;
use std::env;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::time::{sleep, timeout};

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

pub fn default_control_socket_path() -> Option<PathBuf> {
    Some(default_event_socket_path()?.with_file_name(".socket.sock"))
}

pub async fn query_socket_json(socket_path: &Path, command: &str) -> Option<String> {
    let mut stream = timeout(Duration::from_millis(500), UnixStream::connect(socket_path))
        .await
        .ok()?
        .ok()?;
    stream.write_all(command.as_bytes()).await.ok()?;
    let mut response = String::new();
    stream.read_to_string(&mut response).await.ok()?;
    Some(response)
}

pub async fn wait_for_window_change(socket_path: PathBuf) -> bool {
    let Some(json) = query_socket_json(&socket_path, "j/activewindow").await else {
        return false;
    };
    let Some(initial) = parse_active_window_snapshot(&json) else {
        return false;
    };
    loop {
        sleep(Duration::from_millis(50)).await;
        let Some(json) = query_socket_json(&socket_path, "j/activewindow").await else {
            return false;
        };
        if parse_active_window_snapshot(&json).as_ref() != Some(&initial) {
            return true;
        }
    }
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
