use crate::core::events::{ActiveWindowState, ShellAction, WindowAction, WindowMenuContext};
use crate::core::i18n::{window_action_label, Language};
use async_channel::Sender;
use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Application, Box, Button, EventControllerKey, Image, Label, Orientation, Separator, Window,
};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::time::Duration;

const WINDOW_ACTIONS: [WindowAction; 10] = [
    WindowAction::ToggleFloat,
    WindowAction::SnapLeft,
    WindowAction::SnapRight,
    WindowAction::Center,
    WindowAction::Fullscreen,
    WindowAction::TogglePin,
    WindowAction::Hide,
    WindowAction::MovePrevWorkspace,
    WindowAction::MoveNextWorkspace,
    WindowAction::Close,
];

pub struct WindowMenuPopup {
    window: Window,
    windowed: bool,
    language: Language,
    labels: Vec<(WindowAction, Label)>,
}

impl WindowMenuPopup {
    pub fn new(
        application: &Application,
        actions: Sender<ShellAction>,
        language: Language,
        windowed: bool,
    ) -> Self {
        let window = Window::builder()
            .application(application)
            .decorated(windowed)
            .resizable(false)
            .build();
        window.add_css_class("orion-window-menu-window");
        window.add_css_class("background");
        configure_surface(&window, windowed);

        let card = Box::new(Orientation::Vertical, 2);
        card.add_css_class("orion-window-menu-card");
        let mut labels = Vec::new();
        for action in WINDOW_ACTIONS {
            if matches!(
                action,
                WindowAction::Fullscreen | WindowAction::MovePrevWorkspace | WindowAction::Close
            ) {
                let separator = Separator::new(Orientation::Horizontal);
                separator.add_css_class("orion-menu-sep");
                card.append(&separator);
            }
            let (button, label) = action_button(
                &window,
                &actions,
                language,
                action,
                ActiveWindowState::default(),
            );
            card.append(&button);
            labels.push((action, label));
        }
        window.set_child(Some(&card));

        let key_controller = EventControllerKey::new();
        let menu = window.clone();
        key_controller.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                menu.set_visible(false);
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        window.add_controller(key_controller);
        window.connect_is_active_notify(|window| {
            if !window.is_active() {
                window.set_visible(false);
            }
        });
        Self {
            window,
            windowed,
            language,
            labels,
        }
    }

    pub fn toggle(&self, context: WindowMenuContext) {
        for (action, label) in &self.labels {
            label.set_text(window_action_label(self.language, *action, context.state));
        }
        if self.window.is_visible() {
            self.window.set_visible(false);
        } else {
            if !self.windowed {
                let position = context
                    .position
                    .unwrap_or(crate::core::events::WindowMenuPosition { x: 16, y: 48 });
                self.window.set_margin(Edge::Left, position.x);
                self.window.set_margin(Edge::Top, position.y);
            }
            self.window.present();
        }
    }
}

fn configure_surface(window: &Window, windowed: bool) {
    if windowed {
        return;
    }
    window.init_layer_shell();
    window.set_namespace(Some("orion-popover-window-menu"));
    window.set_layer(Layer::Overlay);
    window.set_keyboard_mode(KeyboardMode::Exclusive);
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Left, true);
}

fn action_button(
    window: &Window,
    actions: &Sender<ShellAction>,
    language: Language,
    action: WindowAction,
    state: ActiveWindowState,
) -> (Button, Label) {
    let button = Button::new();
    button.add_css_class("orion-menu-item");
    if matches!(action, WindowAction::Close) {
        button.add_css_class("orion-menu-item-danger");
    }
    let content = Box::new(Orientation::Horizontal, 10);
    let icon = Image::from_icon_name(action_icon(action));
    icon.add_css_class("orion-menu-icon");
    icon.set_pixel_size(14);
    content.append(&icon);
    let label = Label::new(Some(window_action_label(language, action, state)));
    label.set_xalign(0.0);
    label.set_hexpand(true);
    content.append(&label);
    button.set_child(Some(&content));

    let menu = window.clone();
    let actions = actions.clone();
    button.connect_clicked(move |_| {
        menu.set_visible(false);
        let actions = actions.clone();
        glib::timeout_add_local_once(Duration::from_millis(45), move || {
            if let Err(error) = actions.try_send(ShellAction::Window(action)) {
                tracing::error!(%error, "Could not dispatch window action");
            }
        });
    });
    (button, label)
}

fn action_icon(action: WindowAction) -> &'static str {
    let name = format!("{action:?}");
    if name.contains("Close") {
        "window-close-symbolic"
    } else if name.contains("Minimize") {
        "window-minimize-symbolic"
    } else if name.contains("Maximize") {
        "window-maximize-symbolic"
    } else if name.contains("Fullscreen") {
        "view-fullscreen-symbolic"
    } else if name.contains("Float") {
        "window-duplicate-symbolic"
    } else if name.contains("Pin") {
        "pin-symbolic"
    } else if name.contains("Center") {
        "align-horizontal-center-symbolic"
    } else if name.contains("Hide") {
        "view-conceal-symbolic"
    } else if name.contains("MovePrevWorkspace") {
        "go-first-symbolic"
    } else if name.contains("MoveNextWorkspace") {
        "go-last-symbolic"
    } else if name.contains("Left") {
        "go-previous-symbolic"
    } else if name.contains("Right") {
        "go-next-symbolic"
    } else {
        "preferences-system-windows-symbolic"
    }
}
