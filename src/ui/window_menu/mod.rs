mod items;

use crate::core::events::{
    ActiveWindowState, ShellAction, WindowAction, WindowMenuContext, WindowMenuPosition,
};
use crate::core::i18n::Language;
use async_channel::Sender;
use gtk4::prelude::*;
use gtk4::{
    gdk, glib, Align, Application, Box, EventControllerKey, EventSequenceState, GestureClick,
    Orientation, Overlay, Separator, Window,
};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use items::{action_button, submenu_button, Menu};

pub struct WindowMenuPopup {
    menu: Menu,
    windowed: bool,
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
            .resizable(true)
            .build();
        window.add_css_class("orion-window-menu-window");
        window.add_css_class("background");
        configure_surface(&window, windowed);

        let backdrop = Box::new(Orientation::Vertical, 0);
        backdrop.add_css_class("orion-menu-backdrop");
        backdrop.set_hexpand(true);
        backdrop.set_vexpand(true);
        backdrop.set_size_request(1, 1);
        let overlay = Overlay::new();
        overlay.add_css_class("orion-menu-overlay");
        overlay.set_child(Some(&backdrop));
        let menu = Menu {
            window: window.clone(),
            main_card: card("orion-window-menu-card"),
            snap_card: card("orion-window-submenu-card"),
            workspace_card: card("orion-window-submenu-card"),
            actions,
            language,
        };
        for card in [&menu.main_card, &menu.snap_card, &menu.workspace_card] {
            overlay.add_overlay(card);
        }
        menu.hide_subs();
        window.set_child(Some(&overlay));
        install_controllers(&menu, &backdrop);
        Self { menu, windowed }
    }

    pub fn toggle(&self, context: WindowMenuContext) {
        let menu = &self.menu;
        menu.hide_subs();
        if menu.window.is_visible() {
            menu.window.set_visible(false);
            return;
        }
        self.rebuild(context.state);
        menu.fill_submenus(context.state);
        if !self.windowed {
            let position = context
                .position
                .unwrap_or(WindowMenuPosition { x: 16, y: 48 });
            menu.main_card.set_margin_start(position.x);
            menu.main_card.set_margin_top(position.y);
        }
        menu.window.present();
    }

    fn rebuild(&self, state: ActiveWindowState) {
        let menu = &self.menu;
        let card = &menu.main_card;
        while let Some(child) = card.first_child() {
            card.remove(&child);
        }
        let action = |action| card.append(&action_button(menu, action, state, true));
        action(WindowAction::ToggleFloat);
        card.append(&submenu_button(menu, false));
        if state.floating {
            action(WindowAction::Center);
        }
        append_separator(card);
        action(WindowAction::Fullscreen);
        action(WindowAction::TogglePin);
        action(if state.hidden {
            WindowAction::Unhide
        } else {
            WindowAction::Hide
        });
        append_separator(card);
        card.append(&submenu_button(menu, true));
        append_separator(card);
        action(WindowAction::Close);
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
    card.set_halign(Align::Start);
    card.set_valign(Align::Start);
    card.set_hexpand(false);
    card.set_vexpand(false);
    let consume = GestureClick::new();
    consume.set_button(0);
    consume.connect_pressed(|gesture, _, _, _| {
        gesture.set_state(EventSequenceState::Claimed);
    });
    card.add_controller(consume);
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

fn install_controllers(menu: &Menu, backdrop: &Box) {
    let click = GestureClick::new();
    click.set_button(0);
    let outside = menu.clone();
    click.connect_pressed(move |_, _, _, _| outside.hide_all());
    backdrop.add_controller(click);

    let keys = EventControllerKey::new();
    let escape = menu.clone();
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            escape.hide_all();
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    menu.window.add_controller(keys);
}
