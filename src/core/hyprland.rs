use crate::core::events::WindowAction;

pub fn window_action_dispatcher(action: WindowAction) -> &'static str {
    match action {
        WindowAction::ToggleFloat => "hl.dsp.window.float({ action = \"toggle\" })",
        WindowAction::SnapLeft => "orion_snap_left",
        WindowAction::SnapRight => "orion_snap_right",
        WindowAction::Fullscreen => "hl.dsp.window.fullscreen(1)",
        WindowAction::TogglePin => "hl.dsp.window.pin()",
        WindowAction::Center => "hl.dsp.window.center()",
        WindowAction::Hide => {
            "hl.dsp.window.move({ workspace = \"special:hidden\", follow = false })"
        }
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
