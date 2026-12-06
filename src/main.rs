use orion::core::events::{ShellAction, ShellEvent, ToastMessage};
use orion::core::i18n::{tr, I18nKey};
use orion::core::ipc::{default_socket_path, IpcCommand, IpcResponse};
use orion::core::settings::{default_config_path, load_from_path, Settings};
use orion::services::{hyprland, ipc};
use std::env;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

fn main() -> ExitCode {
    let _ = tracing_subscriber::fmt().try_init();
    let mut windowed = false;
    let mut arguments = env::args().skip(1).filter(|argument| {
        if argument == "--windowed" {
            windowed = true;
            false
        } else {
            true
        }
    });
    let Some(command) = arguments.next() else {
        return run_daemon(windowed);
    };
    let command = match command.as_str() {
        "ping" => IpcCommand::Ping,
        "toast" => {
            let message = arguments.collect::<Vec<_>>().join(" ");
            if message.is_empty() {
                return ExitCode::from(2);
            }
            IpcCommand::Toast {
                message,
                icon: None,
                duration_ms: None,
            }
        }
        "toggle" => IpcCommand::Toggle,
        "launcher" => IpcCommand::Launcher,
        "window-menu" => IpcCommand::WindowMenu,
        "expose" => IpcCommand::Expose,
        "settings" => IpcCommand::Settings,
        "reload-css" => IpcCommand::ReloadCss,
        "quit" => IpcCommand::Quit,
        _ => return ExitCode::from(2),
    };
    run_client(command)
}

fn load_settings() -> (Settings, bool) {
    default_config_path()
        .map(|path| load_from_path(&path))
        .unwrap_or_default()
}

fn run_client(command: IpcCommand) -> ExitCode {
    let (settings, _) = load_settings();
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            tracing::error!(%error, "Could not create IPC runtime");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(ipc::send_command(&default_socket_path(), &command)) {
        Ok(IpcResponse::Ok { message }) => {
            if let Some(message) = message {
                println!("{message}");
            }
            ExitCode::SUCCESS
        }
        Ok(IpcResponse::Err { message }) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
        Err(error) => {
            tracing::error!(%error, "IPC request failed");
            eprintln!("{}", tr(settings.language, I18nKey::DaemonUnreachable));
            ExitCode::FAILURE
        }
    }
}

fn stop_previous_daemon() {
    let socket = default_socket_path();
    if !socket.exists() {
        return;
    }
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return;
    };
    // A stale socket simply yields a connection error, which is ignored.
    let _ = runtime.block_on(ipc::send_command(&socket, &IpcCommand::Quit));
    thread::sleep(Duration::from_millis(120));
}

fn run_daemon(windowed: bool) -> ExitCode {
    stop_previous_daemon();
    let (settings, recovered) = load_settings();
    let (events_tx, events_rx) = async_channel::unbounded();
    let (actions_tx, actions_rx) = async_channel::unbounded();
    if recovered {
        let message = tr(settings.language, I18nKey::SettingsRecovered).to_owned();
        tracing::warn!("{message}");
        let _ = events_tx.try_send(ShellEvent::Toast(ToastMessage {
            title: message,
            icon: Some("dialog-warning-symbolic".into()),
            duration_ms: 2400,
        }));
    }

    let service_events = events_tx.clone();
    let language = settings.language;
    let spawn_result = thread::Builder::new()
        .name("orion-services".into())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(error) => {
                    tracing::error!(%error, "Could not create service runtime");
                    let _ = service_events.try_send(ShellEvent::Quit);
                    return;
                }
            };
            runtime.block_on(run_services(service_events, language, actions_rx));
        });
    if let Err(error) = spawn_result {
        tracing::error!(%error, "Could not start service thread");
        return ExitCode::FAILURE;
    }

    orion::ui::run_ui(events_rx, actions_tx, settings.language, windowed);
    ExitCode::SUCCESS
}

async fn run_services(
    events: async_channel::Sender<ShellEvent>,
    language: orion::core::i18n::Language,
    actions: async_channel::Receiver<ShellAction>,
) {
    let action_events = events.clone();
    let mut menu_watch: Option<tokio::task::JoinHandle<()>> = None;
    let mut expose_capture: Option<tokio::task::JoinHandle<()>> = None;
    tokio::spawn(async move {
        while let Ok(action) = actions.recv().await {
            match action {
                ShellAction::Window(action) => {
                    orion::services::window_actions::execute_window_action(action).await;
                }
                ShellAction::WatchWindowMenu(active) => {
                    if let Some(handle) = menu_watch.take() {
                        handle.abort();
                    }
                    if active {
                        if let Some(socket) =
                            hyprland::default_control_socket_path().filter(|path| path.exists())
                        {
                            let close_events = action_events.clone();
                            menu_watch = Some(tokio::spawn(async move {
                                if hyprland::wait_for_window_change(socket).await {
                                    let _ = close_events.send(ShellEvent::CloseWindowMenu).await;
                                }
                            }));
                        }
                    }
                }
                ShellAction::ExposeCapture(addresses) => {
                    if let Some(handle) = expose_capture.take() {
                        handle.abort();
                    }
                    if !addresses.is_empty() {
                        expose_capture =
                            Some(tokio::spawn(orion::services::expose::stream_thumbnails(
                                addresses,
                                action_events.clone(),
                            )));
                    }
                }
                ShellAction::ExposeActivate { address, hidden } => {
                    tokio::spawn(orion::services::expose::activate_window(address, hidden));
                }
                ShellAction::ExposeClose { address } => {
                    tokio::spawn(orion::services::expose::close_window(address));
                }
                ShellAction::Noop => {}
            }
        }
    });
    if let Some(socket) = hyprland::default_event_socket_path().filter(|path| path.exists()) {
        tokio::spawn(hyprland::watch_workspaces(socket, language, events.clone()));
    }
    if let Err(error) = ipc::run_server(default_socket_path(), events.clone()).await {
        tracing::error!(%error, "IPC server stopped unexpectedly");
        let _ = events.send(ShellEvent::Quit).await;
    }
}
