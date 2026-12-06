use orion::core::events::WindowAction;
use orion::core::hyprland::window_action_dispatcher;
use orion::core::i18n::{window_action_label, Language};

#[test]
fn translates_every_window_action_in_english_and_spanish() {
    let cases = [
        (
            WindowAction::ToggleFloat,
            "Toggle floating",
            "Alternar modo flotante",
        ),
        (
            WindowAction::SnapLeft,
            "Snap left",
            "Ajustar a la izquierda",
        ),
        (
            WindowAction::SnapRight,
            "Snap right",
            "Ajustar a la derecha",
        ),
        (WindowAction::Fullscreen, "Fullscreen", "Pantalla completa"),
        (WindowAction::TogglePin, "Toggle pin", "Alternar anclado"),
        (WindowAction::Center, "Center", "Centrar"),
        (WindowAction::Hide, "Hide", "Ocultar"),
        (
            WindowAction::MovePrevWorkspace,
            "Move to previous workspace",
            "Mover al escritorio anterior",
        ),
        (
            WindowAction::MoveNextWorkspace,
            "Move to next workspace",
            "Mover al escritorio siguiente",
        ),
        (WindowAction::Close, "Close", "Cerrar"),
    ];

    for (action, english, spanish) in cases {
        assert_eq!(window_action_label(Language::En, action), english);
        assert_eq!(window_action_label(Language::Es, action), spanish);
    }
}

#[test]
fn maps_every_window_action_to_its_hyprland_dispatcher() {
    let cases = [
        (
            WindowAction::ToggleFloat,
            "hl.dsp.window.float({ action = \"toggle\" })",
        ),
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
