use orion::core::hyprland::parse_active_window_state;

#[test]
fn detects_per_desktop_hidden_workspaces() {
    for workspace in ["special:hidden-1", "special:hidden-3"] {
        let json = format!(r#"{{"workspace":{{"name":"{workspace}"}}}}"#);
        assert!(parse_active_window_state(&json).hidden);
    }
}

#[test]
fn detects_legacy_hidden_workspace() {
    let json = r#"{"workspace":{"name":"special:hidden"}}"#;
    assert!(parse_active_window_state(json).hidden);
}

#[test]
fn does_not_mark_normal_workspace_as_hidden() {
    let json = r#"{"workspace":{"name":"2"}}"#;
    assert!(!parse_active_window_state(json).hidden);
}

#[test]
fn returns_default_state_for_malformed_json() {
    assert!(!parse_active_window_state("not-json").hidden);
}
