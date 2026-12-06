use crate::core::events::{ActiveWindowState, WindowAction, WindowMenuPosition};
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveWindowSnapshot {
    pub address: String,
    pub at: [i32; 2],
    pub size: [i32; 2],
    pub workspace_id: i32,
    pub floating: bool,
    pub fullscreen: bool,
    pub pinned: bool,
}

pub fn parse_active_window_snapshot(active_window_json: &str) -> Option<ActiveWindowSnapshot> {
    let window: serde_json::Value = serde_json::from_str(active_window_json).ok()?;
    let address = window.get("address")?.as_str()?;
    if address.is_empty() {
        return None;
    }
    let at = serde_json::from_value(window.get("at")?.clone()).ok()?;
    let size = serde_json::from_value(window.get("size")?.clone()).ok()?;
    let workspace_id = i32::try_from(window.pointer("/workspace/id")?.as_i64()?).ok()?;
    let floating = window
        .get("floating")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let fullscreen = window.get("fullscreen").is_some_and(|fullscreen| {
        fullscreen.as_i64().is_some_and(|value| value != 0) || fullscreen.as_bool().unwrap_or(false)
    });
    let pinned = window
        .get("pinned")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    Some(ActiveWindowSnapshot {
        address: address.to_owned(),
        at,
        size,
        workspace_id,
        floating,
        fullscreen,
        pinned,
    })
}

#[derive(Deserialize)]
struct ActiveWindow {
    at: [i32; 2],
    size: [i32; 2],
    monitor: i32,
}

#[derive(Deserialize)]
struct Monitor {
    id: i32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    scale: f64,
    transform: i32,
}

pub fn compute_window_menu_position(
    active_window_json: &str,
    monitors_json: &str,
    menu_w: i32,
    menu_h: i32,
) -> Option<WindowMenuPosition> {
    let window: ActiveWindow = serde_json::from_str(active_window_json).ok()?;
    let monitors: Vec<Monitor> = serde_json::from_str(monitors_json).ok()?;
    let monitor = monitors
        .iter()
        .find(|monitor| monitor.id == window.monitor)?;
    if monitor.scale <= 0.0 || !monitor.scale.is_finite() {
        return None;
    }

    let mut mon_w = (monitor.width as f64 / monitor.scale) as i32;
    let mut mon_h = (monitor.height as f64 / monitor.scale) as i32;
    if matches!(monitor.transform, 1 | 3 | 5 | 7) {
        std::mem::swap(&mut mon_w, &mut mon_h);
    }

    let raw_x = window.at[0] + window.size[0] - menu_w - 8 - monitor.x;
    let raw_y = window.at[1] + 4 - monitor.y;
    Some(WindowMenuPosition {
        x: raw_x.clamp(8, (mon_w - menu_w - 8).max(8)),
        y: raw_y.clamp(8, (mon_h - menu_h - 8).max(8)),
    })
}

pub fn parse_active_window_state(active_window_json: &str) -> ActiveWindowState {
    let mut state = ActiveWindowState::default();
    let window: serde_json::Value = match serde_json::from_str(active_window_json) {
        Ok(window) => window,
        Err(_) => return state,
    };
    state.floating = window
        .get("floating")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(state.floating);
    state.fullscreen = window.get("fullscreen").is_some_and(|fullscreen| {
        fullscreen.as_i64().is_some_and(|value| value != 0) || fullscreen.as_bool().unwrap_or(false)
    });
    state.pinned = window
        .get("pinned")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    state.hidden = window
        .pointer("/workspace/name")
        .and_then(serde_json::Value::as_str)
        == Some("special:hidden");
    state
}

pub fn window_action_dispatcher(action: WindowAction) -> &'static str {
    match action {
        WindowAction::ToggleFloat => "hl.dsp.window.float({ action = \"toggle\" })",
        WindowAction::SnapUp => "orion_snap_up",
        WindowAction::SnapDown => "orion_snap_down",
        WindowAction::SnapLeft => "orion_snap_left",
        WindowAction::SnapRight => "orion_snap_right",
        WindowAction::Fullscreen => "hl.dsp.window.fullscreen(1)",
        WindowAction::TogglePin => "hl.dsp.window.pin()",
        WindowAction::Center => "hl.dsp.window.center()",
        WindowAction::Hide => {
            "hl.dsp.window.move({ workspace = \"special:hidden\", follow = false })"
        }
        WindowAction::Unhide => "orion_unhide_window",
        WindowAction::MovePrevWorkspace => "hl.dsp.window.move({ workspace = \"r-1\" })",
        WindowAction::MoveNextWorkspace => "hl.dsp.window.move({ workspace = \"r+1\" })",
        WindowAction::Close => "hl.dsp.window.close()",
    }
}

pub fn parse_workspace_event(line: &str) -> Option<String> {
    let line = line.trim();
    let payload = line
        .strip_prefix("workspace>>")
        .or_else(|| line.strip_prefix("workspacev2>>"))?;

    let workspace = payload.split(',').next().unwrap_or("").trim();
    if workspace.is_empty() || workspace.starts_with("special:") {
        None
    } else {
        Some(workspace.to_owned())
    }
}
