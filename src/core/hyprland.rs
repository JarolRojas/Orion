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
