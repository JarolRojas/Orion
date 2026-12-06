mod items;

use crate::core::events::{ShellAction, WindowAction, WindowMenuContext};
use crate::core::i18n::Language;
use async_channel::Sender;
use gtk4::prelude::*;
use gtk4::{
    gdk, glib, Application, Box, EventControllerKey, Fixed, GestureClick, Orientation, Separator,
    Widget, Window,
};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use items::{action_button, submenu_button, SubmenuOptions};

pub struct WindowMenuPopup {
    window: Window,
    fixed: Fixed,
    main_card: Box,
    sub_card: Box,
    windowed: bool,
    language: Language,
    actions: Sender<ShellAction>,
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

        let fixed = Fixed::new();
        let main_card = card("orion-window-menu-card");
        let sub_card = card("orion-window-submenu-card");
        fixed.put(&main_card, 0.0, 0.0);
        fixed.put(&sub_card, 0.0, 0.0);
        sub_card.set_visible(false);
        window.set_child(Some(&fixed));
        install_controllers(&window, &fixed, &main_card, &sub_card);
        Self {
            window,
            fixed,
            main_card,
            sub_card,
            windowed,
            language,
            actions,
        }
    }

    pub fn toggle(&self, context: WindowMenuContext) {
        self.rebuild(&context);
        self.sub_card.set_visible(false);
        if self.window.is_visible() {
            self.window.set_visible(false);
            return;
        }
        if !self.windowed {
            let position = context
                .position
                .unwrap_or(crate::core::events::WindowMenuPosition { x: 16, y: 48 });
            self.fixed.move_(
                &self.main_card,
                f64::from(position.x),
                f64::from(position.y),
            );
        }
        self.window.present();
    }

    fn rebuild(&self, context: &WindowMenuContext) {
        while let Some(child) = self.main_card.first_child() {
            self.main_card.remove(&child);
        }
        let state = context.state;
        self.append_action(WindowAction::ToggleFloat, state);
        self.append_submenu(false, 32.0, state);
        if state.floating {
            self.append_action(WindowAction::Center, state);
        }
        append_separator(&self.main_card);
        self.append_action(WindowAction::Fullscreen, state);
        self.append_action(WindowAction::TogglePin, state);
        let visibility_action = if state.hidden {
            WindowAction::Unhide
        } else {
            WindowAction::Hide
        };
        self.append_action(visibility_action, state);
        append_separator(&self.main_card);
        self.append_submenu(true, if state.floating { 128.0 } else { 96.0 }, state);
        append_separator(&self.main_card);
        self.append_action(WindowAction::Close, state);
    }

    fn append_action(&self, action: WindowAction, state: crate::core::events::ActiveWindowState) {
        self.main_card.append(&action_button(
            &self.window,
            &self.sub_card,
            &self.actions,
            self.language,
            action,
            state,
            true,
        ));
    }

    fn append_submenu(
        &self,
        workspace: bool,
        row_offset: f64,
        state: crate::core::events::ActiveWindowState,
    ) {
        self.main_card.append(&submenu_button(
            &self.window,
            &self.fixed,
            &self.main_card,
            &self.sub_card,
            &self.actions,
            SubmenuOptions {
                language: self.language,
                state,
                workspace,
                row_offset,
            },
        ));
    }
}

fn append_separator(card: &Box) {
    let separator = Separator::new(Orientation::Horizontal);
    separator.add_css_class("orion-menu-sep");
    card.append(&separator);
}

fn card(class: &str) -> Box {
    let card = Box::new(Orientation::Vertical, 2);
    card.add_css_class(class);
    card
}

fn configure_surface(window: &Window, windowed: bool) {
    if windowed {
        return;
    }
    window.init_layer_shell();
    window.set_namespace(Some("orion-popover-window-menu"));
    window.set_layer(Layer::Overlay);
    window.set_keyboard_mode(KeyboardMode::Exclusive);
    for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
        window.set_anchor(edge, true);
    }
}

fn install_controllers(window: &Window, fixed: &Fixed, main_card: &Box, sub_card: &Box) {
    let click = GestureClick::new();
    let menu = window.clone();
    let main = main_card.clone();
    let sub = sub_card.clone();
    let root = fixed.clone();
    click.connect_pressed(move |_, _, x, y| {
        if outside(&main, &root, x, y) && (!sub.is_visible() || outside(&sub, &root, x, y)) {
            sub.set_visible(false);
            menu.set_visible(false);
        }
    });
    fixed.add_controller(click);

    let keys = EventControllerKey::new();
    let menu = window.clone();
    let sub = sub_card.clone();
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            sub.set_visible(false);
            menu.set_visible(false);
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    window.add_controller(keys);
}

fn outside(widget: &impl IsA<Widget>, fixed: &Fixed, x: f64, y: f64) -> bool {
    widget.compute_bounds(fixed).is_none_or(|bounds| {
        x < f64::from(bounds.x())
            || y < f64::from(bounds.y())
            || x > f64::from(bounds.x()) + f64::from(bounds.width())
            || y > f64::from(bounds.y()) + f64::from(bounds.height())
    })
}
