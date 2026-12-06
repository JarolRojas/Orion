use crate::core::events::WindowAction;
use crate::core::hyprland::window_action_dispatcher;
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
