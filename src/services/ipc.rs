use crate::core::events::{ActiveWindowState, ShellEvent, ToastMessage, WindowMenuContext};
use crate::core::hyprland::{compute_window_menu_position, parse_active_window_state};
use crate::core::ipc::{
    decode_command, decode_response, encode_command, encode_response, IpcCommand, IpcResponse,
};
use async_channel::Sender;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::process::Command;
use tokio::time::timeout;

const WINDOW_MENU_WIDTH: i32 = 240;
const WINDOW_MENU_HEIGHT: i32 = 400;

struct SocketCleanup(PathBuf);

impl Drop for SocketCleanup {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub async fn send_command(path: &Path, command: &IpcCommand) -> Result<IpcResponse, String> {
    let payload = encode_command(command).map_err(|error| error.to_string())?;
    timeout(Duration::from_secs(2), async {
        let mut stream = UnixStream::connect(path)
            .await
            .map_err(|error| error.to_string())?;
        stream
            .write_all(payload.as_bytes())
            .await
            .map_err(|error| error.to_string())?;
        stream
            .write_all(b"\n")
            .await
            .map_err(|error| error.to_string())?;

        let mut reader = BufReader::new(stream);
        let mut response = String::new();
        reader
            .read_line(&mut response)
            .await
            .map_err(|error| error.to_string())?;
        decode_response(&response).map_err(|error| error.to_string())
    })
    .await
    .map_err(|_| "IPC request timed out".to_owned())?
}

async fn query_window_menu_context() -> WindowMenuContext {
    let mut context = WindowMenuContext {
        position: None,
        state: ActiveWindowState::default(),
    };
    let Some(active_window) = query_hyprland_json("activewindow").await else {
        return context;
    };
    context.state = parse_active_window_state(&active_window);
    if let Some(monitors) = query_hyprland_json("monitors").await {
        context.position = compute_window_menu_position(
            &active_window,
            &monitors,
            WINDOW_MENU_WIDTH,
            WINDOW_MENU_HEIGHT,
        );
    }
    context
}

async fn query_hyprland_json(query: &str) -> Option<String> {
    let output = timeout(
        Duration::from_secs(1),
        Command::new("hyprctl").args(["-j", query]).output(),
    )
    .await
    .ok()?
    .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}

pub async fn run_server(socket_path: PathBuf, events: Sender<ShellEvent>) -> Result<(), String> {
    if let Some(parent) = socket_path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    match fs::metadata(&socket_path) {
        Ok(_) => fs::remove_file(&socket_path).map_err(|error| error.to_string())?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.to_string()),
    }

    let listener = UnixListener::bind(&socket_path).map_err(|error| error.to_string())?;
    let _cleanup = SocketCleanup(socket_path);
    loop {
        let (stream, _) = listener.accept().await.map_err(|error| error.to_string())?;
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        reader
            .read_line(&mut line)
            .await
            .map_err(|error| error.to_string())?;

        let mut quit = false;
        let response = match decode_command(&line) {
            Err(_) => IpcResponse::Err {
                message: "invalid command".into(),
            },
            Ok(IpcCommand::Ping) => IpcResponse::Ok {
                message: Some("pong".into()),
            },
            Ok(IpcCommand::Toast {
                message,
                icon,
                duration_ms,
            }) => {
                events
                    .send(ShellEvent::Toast(ToastMessage {
                        title: message,
                        icon,
                        duration_ms: duration_ms.unwrap_or(1800),
                    }))
                    .await
                    .map_err(|error| error.to_string())?;
                IpcResponse::Ok { message: None }
            }
            Ok(IpcCommand::WindowMenu) => {
                let context = query_window_menu_context().await;
                events
                    .send(ShellEvent::ToggleWindowMenu(context))
                    .await
                    .map_err(|error| error.to_string())?;
                IpcResponse::Ok { message: None }
            }
            Ok(IpcCommand::Expose) => {
                let context = crate::services::expose::query_expose_context().await;
                events
                    .send(ShellEvent::ToggleExpose(context))
                    .await
                    .map_err(|error| error.to_string())?;
                IpcResponse::Ok { message: None }
            }
            Ok(IpcCommand::ReloadCss) => {
                events
                    .send(ShellEvent::ReloadCss)
                    .await
                    .map_err(|error| error.to_string())?;
                IpcResponse::Ok { message: None }
            }
            Ok(IpcCommand::Quit) => {
                events
                    .send(ShellEvent::Quit)
                    .await
                    .map_err(|error| error.to_string())?;
                quit = true;
                IpcResponse::Ok { message: None }
            }
            Ok(IpcCommand::Toggle | IpcCommand::Launcher | IpcCommand::Settings) => {
                IpcResponse::Ok { message: None }
            }
        };

        let mut payload = encode_response(&response).map_err(|error| error.to_string())?;
        payload.push('\n');
        reader
            .get_mut()
            .write_all(payload.as_bytes())
            .await
            .map_err(|error| error.to_string())?;
        if quit {
            break;
        }
    }
    Ok(())
}
