use orion::core::events::{ActiveWindowState, WindowAction, WindowMenuPosition};
use orion::core::hyprland::{
    compute_window_menu_position, parse_active_window_snapshot, window_action_dispatcher,
    ActiveWindowSnapshot,
};
use orion::core::i18n::{window_action_label, window_submenu_label, Language, WindowSubmenu};

#[test]
fn translates_every_window_action_in_english_and_spanish() {
    let state = ActiveWindowState::default();
    let cases = [
        (
            WindowAction::ToggleFloat,
            "Switch to tiled",
            "Pasar a mosaico",
        ),
        (WindowAction::SnapUp, "Up", "Arriba"),
        (WindowAction::SnapDown, "Down", "Abajo"),
        (WindowAction::SnapLeft, "Left", "Izquierda"),
        (WindowAction::SnapRight, "Right", "Derecha"),
        (WindowAction::Fullscreen, "Fullscreen", "Pantalla completa"),
        (WindowAction::TogglePin, "Pin window", "Fijar ventana"),
        (
            WindowAction::Center,
            "Center on screen",
            "Centrar en pantalla",
        ),
        (WindowAction::Hide, "Hide", "Ocultar"),
        (WindowAction::Unhide, "Hide", "Ocultar"),
        (WindowAction::MovePrevWorkspace, "Left", "Izquierda"),
        (WindowAction::MoveNextWorkspace, "Right", "Derecha"),
        (WindowAction::Close, "Close window", "Cerrar ventana"),
    ];

    for (action, english, spanish) in cases {
        assert_eq!(window_action_label(Language::En, action, state), english);
        assert_eq!(window_action_label(Language::Es, action, state), spanish);
    }
}

#[test]
fn translates_state_dependent_window_actions() {
    let cases = [
        (
            WindowAction::ToggleFloat,
            ActiveWindowState {
                floating: false,
                ..ActiveWindowState::default()
            },
            "Switch to floating",
            "Hacer flotante",
        ),
        (
            WindowAction::Fullscreen,
            ActiveWindowState {
                fullscreen: true,
                ..ActiveWindowState::default()
            },
            "Exit fullscreen",
            "Restaurar tamaño",
        ),
        (
            WindowAction::TogglePin,
            ActiveWindowState {
                pinned: true,
                ..ActiveWindowState::default()
            },
            "Unpin window",
            "Desfijar ventana",
        ),
        (
            WindowAction::Hide,
            ActiveWindowState {
                hidden: true,
                ..ActiveWindowState::default()
            },
            "Show",
            "Mostrar",
        ),
        (
            WindowAction::Unhide,
            ActiveWindowState {
                hidden: true,
                ..ActiveWindowState::default()
            },
            "Show",
            "Mostrar",
        ),
    ];
    for (action, state, english, spanish) in cases {
        assert_eq!(window_action_label(Language::En, action, state), english);
        assert_eq!(window_action_label(Language::Es, action, state), spanish);
    }
}

#[test]
fn translates_window_submenu_titles() {
    for (submenu, english, spanish) in [
        (WindowSubmenu::Snap, "Snap window", "Ajustar ventana"),
        (
            WindowSubmenu::MoveWorkspace,
            "Move to desktop",
            "Mover de escritorio",
        ),
    ] {
        assert_eq!(window_submenu_label(Language::En, submenu), english);
        assert_eq!(window_submenu_label(Language::Es, submenu), spanish);
    }
}

#[test]
fn maps_every_window_action_to_its_hyprland_dispatcher() {
    let cases = [
        (
            WindowAction::ToggleFloat,
            "hl.dsp.window.float({ action = \"toggle\" })",
        ),
        (WindowAction::SnapUp, "orion_snap_up"),
        (WindowAction::SnapDown, "orion_snap_down"),
        (WindowAction::SnapLeft, "orion_snap_left"),
        (WindowAction::SnapRight, "orion_snap_right"),
        (WindowAction::Fullscreen, "hl.dsp.window.fullscreen(1)"),
        (WindowAction::TogglePin, "hl.dsp.window.pin()"),
        (WindowAction::Center, "hl.dsp.window.center()"),
        (
            WindowAction::Hide,
            "hl.dsp.window.move({ workspace = \"special:hidden\", follow = false })",
        ),
        (
            WindowAction::MovePrevWorkspace,
            "hl.dsp.window.move({ workspace = \"r-1\" })",
        ),
        (
            WindowAction::MoveNextWorkspace,
            "hl.dsp.window.move({ workspace = \"r+1\" })",
        ),
        (WindowAction::Close, "hl.dsp.window.close()"),
    ];

    for (action, expression) in cases {
        assert_eq!(window_action_dispatcher(action), expression);
    }
}

#[test]
fn computes_window_menu_position_at_active_window_top_right() {
    let window = r#"{"at":[500,100],"size":[600,400],"monitor":0}"#;
    let monitors = r#"[{"id":0,"x":0,"y":0,"width":1920,"height":1080,"scale":1.0,"transform":0}]"#;

    assert_eq!(
        compute_window_menu_position(window, monitors, 240, 360),
        Some(WindowMenuPosition { x: 852, y: 104 })
    );
}

#[test]
fn clamps_window_menu_position_inside_monitor() {
    let window = r#"{"at":[1700,900],"size":[400,300],"monitor":0}"#;
    let monitors = r#"[{"id":0,"x":0,"y":0,"width":1920,"height":1080,"scale":1.0,"transform":0}]"#;

    assert_eq!(
        compute_window_menu_position(window, monitors, 240, 360),
        Some(WindowMenuPosition { x: 1672, y: 712 })
    );
}

#[test]
fn computes_window_menu_position_with_scaled_rotated_monitor() {
    let window = r#"{"at":[400,700],"size":[300,200],"monitor":0}"#;
    let monitors = r#"[{"id":0,"x":0,"y":0,"width":1920,"height":1080,"scale":2.0,"transform":1}]"#;

    assert_eq!(
        compute_window_menu_position(window, monitors, 200, 300),
        Some(WindowMenuPosition { x: 332, y: 652 })
    );
}

#[test]
fn rejects_malformed_window_menu_position_json() {
    assert_eq!(
        compute_window_menu_position("not-json", "[]", 240, 360),
        None
    );
}

#[test]
fn parses_valid_active_window_snapshot() {
    let json = r#"{"address":"0x123","at":[10,20],"size":[300,200],"workspace":{"id":2},"floating":true,"fullscreen":1,"pinned":false}"#;
    assert_eq!(
        parse_active_window_snapshot(json),
        Some(ActiveWindowSnapshot {
            address: "0x123".into(),
            at: [10, 20],
            size: [300, 200],
            workspace_id: 2,
            floating: true,
            fullscreen: true,
            pinned: false,
        })
    );
}

#[test]
fn rejects_malformed_or_empty_active_window_snapshot() {
    assert_eq!(parse_active_window_snapshot("not-json"), None);
    assert_eq!(parse_active_window_snapshot("{}"), None);
}
