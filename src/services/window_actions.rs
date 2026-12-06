use crate::core::events::{WindowAction, WindowMenuPosition};
use crate::core::hyprland::{compute_window_menu_position, window_action_dispatcher};
use std::time::Duration;
use tokio::process::Command;
use tokio::time::timeout;

pub async fn execute_window_action(action: WindowAction) {
    let expression = window_action_dispatcher(action);
    let result = timeout(
        Duration::from_secs(2),
        Command::new("hyprctl")
            .args(["dispatch", expression])
            .status(),
    )
    .await;

    match result {
        Ok(Ok(status)) if status.success() => {}
        Ok(Ok(status)) => {
            tracing::warn!(?action, %status, "Hyprland window action failed");
        }
        Ok(Err(error)) => {
            tracing::warn!(?action, %error, "Could not execute Hyprland window action");
        }
        Err(_) => {
            tracing::warn!(?action, "Hyprland window action timed out");
        }
    }
}

pub async fn query_window_menu_position(menu_w: i32, menu_h: i32) -> Option<WindowMenuPosition> {
    let active_window = query_hyprland_json("activewindow").await?;
    let monitors = query_hyprland_json("monitors").await?;
    compute_window_menu_position(&active_window, &monitors, menu_w, menu_h)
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
