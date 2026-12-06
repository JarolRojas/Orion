use crate::core::events::ShellEvent;
use crate::core::expose::{
    expose_close_dispatcher, expose_focus_dispatcher, expose_unhide_dispatcher,
    parse_expose_context, ExposeContext, ExposeThumbnail,
};
use crate::core::expose_layout::parse_monitor_logical_size;
use async_channel::Sender;
use std::{path::Path, time::Duration};
use tokio::{process::Command, task, time::timeout};

use super::{expose_capture::capture_window_thumbnails, hyprland};

pub async fn query_expose_context_from_socket(socket_path: &Path) -> ExposeContext {
    let Some(clients) = hyprland::query_socket_json(socket_path, "j/clients").await else {
        return ExposeContext::default();
    };
    let Some(workspace) = hyprland::query_socket_json(socket_path, "j/activeworkspace").await
    else {
        return ExposeContext::default();
    };
    let monitors = hyprland::query_socket_json(socket_path, "j/monitors").await;
    with_monitor(parse_expose_context(&clients, &workspace), monitors)
}

fn with_monitor(mut context: ExposeContext, monitors: Option<String>) -> ExposeContext {
    if let Some(monitors) = monitors {
        let (width, height) = parse_monitor_logical_size(&monitors);
        context.monitor_width = width;
        context.monitor_height = height;
    }
    context
}

pub async fn query_expose_context() -> ExposeContext {
    if let Some(socket_path) = hyprland::default_control_socket_path().filter(|path| path.exists())
    {
        return query_expose_context_from_socket(&socket_path).await;
    }
    let Some(clients) = hyprctl_json("clients").await else {
        return ExposeContext::default();
    };
    let Some(workspace) = hyprctl_json("activeworkspace").await else {
        return ExposeContext::default();
    };
    with_monitor(
        parse_expose_context(&clients, &workspace),
        hyprctl_json("monitors").await,
    )
}

pub async fn capture_thumbnails(addresses: Vec<String>, tx: Sender<ExposeThumbnail>) {
    let capture = task::spawn_blocking(move || {
        capture_window_thumbnails(&addresses, &mut |thumbnail| {
            let _ = tx.try_send(thumbnail);
        });
    });
    let _ = timeout(Duration::from_secs(3), capture).await;
}

pub async fn stream_thumbnails(addresses: Vec<String>, events: Sender<ShellEvent>) {
    let capture = task::spawn_blocking(move || {
        capture_window_thumbnails(&addresses, &mut |thumbnail| {
            let _ = events.try_send(ShellEvent::ExposeThumbnailReady(thumbnail));
        });
    });
    let _ = timeout(Duration::from_secs(3), capture).await;
}

pub async fn activate_window(address: String, hidden: bool) {
    tokio::time::sleep(Duration::from_millis(45)).await;
    if hidden {
        let workspace_id = query_expose_context().await.active_workspace_id;
        dispatch(expose_unhide_dispatcher(&address, workspace_id)).await;
    }
    dispatch(expose_focus_dispatcher(&address)).await;
    dispatch(Some("hl.dsp.window.bring_to_top()".to_string())).await;
}

pub async fn close_window(address: String) {
    dispatch(expose_close_dispatcher(&address)).await;
}

async fn hyprctl_json(query: &str) -> Option<String> {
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

async fn dispatch(dispatcher: Option<String>) {
    let Some(dispatcher) = dispatcher else {
        return;
    };
    let command = Command::new("hyprctl")
        .args(["dispatch", &dispatcher])
        .output();
    let _ = timeout(Duration::from_secs(2), command).await;
}
