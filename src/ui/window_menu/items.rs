use crate::core::events::{ActiveWindowState, ShellAction, WindowAction};
use crate::core::i18n::{window_action_label, window_submenu_label, Language, WindowSubmenu};
use async_channel::Sender;
use gtk4::prelude::*;
use gtk4::{glib, Box, Button, EventControllerMotion, Image, Label, Orientation, Window};
use std::time::Duration;

const SNAP: [WindowAction; 4] = [
    WindowAction::SnapUp,
    WindowAction::SnapDown,
    WindowAction::SnapLeft,
    WindowAction::SnapRight,
];
const WORKSPACE: [WindowAction; 2] = [
    WindowAction::MovePrevWorkspace,
    WindowAction::MoveNextWorkspace,
];
const GAP: i32 = 8;

#[derive(Clone)]
pub(super) struct Menu {
    pub window: Window,
    pub main_card: Box,
    pub snap_card: Box,
    pub workspace_card: Box,
    pub actions: Sender<ShellAction>,
    pub language: Language,
}

impl Menu {
    pub fn hide_subs(&self) {
        self.snap_card.set_visible(false);
        self.workspace_card.set_visible(false);
    }

    pub fn hide_all(&self) {
        let was_visible = self.window.is_visible();
        self.hide_subs();
        self.window.set_visible(false);
        if was_visible {
            let _ = self.actions.try_send(ShellAction::WatchWindowMenu(false));
        }
    }

    pub fn fill_submenus(&self, state: ActiveWindowState) {
        for (card, entries) in [
            (&self.snap_card, &SNAP[..]),
            (&self.workspace_card, &WORKSPACE[..]),
        ] {
            while let Some(child) = card.first_child() {
                card.remove(&child);
            }
            for action in entries {
                card.append(&action_button(self, *action, state, false));
            }
        }
    }

    fn show_submenu(&self, trigger: &Button, workspace: bool) {
        let (target, other) = if workspace {
            (&self.workspace_card, &self.snap_card)
        } else {
            (&self.snap_card, &self.workspace_card)
        };
        other.set_visible(false);
        // Hidden widgets measure as 0 and margins count towards the measured size.
        target.set_margin_start(0);
        target.set_margin_top(0);
        target.set_visible(true);
        let main = &self.main_card;
        let (main_x, main_y) = (main.margin_start(), main.margin_top());
        let main_w = main.width().max(main.preferred_size().1.width() - main_x);
        let sub_w = target.preferred_size().1.width().max(150);
        let row_y = trigger
            .compute_bounds(main)
            .map_or(0, |bounds| bounds.y().round() as i32);
        let sub_x = if main_x >= sub_w + 2 * GAP {
            main_x - sub_w - GAP
        } else {
            main_x + main_w + GAP
        };
        target.set_margin_start(sub_x);
        target.set_margin_top((main_y + row_y).max(GAP));
    }
}

pub(super) fn action_button(
    menu: &Menu,
    action: WindowAction,
    state: ActiveWindowState,
    hide_subs_on_enter: bool,
) -> Button {
    let button = Button::new();
    button.add_css_class("orion-menu-item");
    if action == WindowAction::Close {
        button.add_css_class("orion-menu-item-danger");
    }
    if action == WindowAction::TogglePin && state.pinned {
        button.add_css_class("orion-menu-item-active");
    }
    button.set_child(Some(&item_content(
        window_action_label(menu.language, action, state),
        action_icon(action, state),
        false,
    )));
    if hide_subs_on_enter {
        let motion = EventControllerMotion::new();
        let menu = menu.clone();
        motion.connect_enter(move |_, _, _| menu.hide_subs());
        button.add_controller(motion);
    }
    let menu = menu.clone();
    button.connect_clicked(move |_| {
        menu.hide_all();
        let actions = menu.actions.clone();
        glib::timeout_add_local_once(Duration::from_millis(45), move || {
            if let Err(error) = actions.try_send(ShellAction::Window(action)) {
                tracing::error!(%error, "Could not dispatch window action");
            }
        });
    });
    button
}

pub(super) fn submenu_button(menu: &Menu, workspace: bool) -> Button {
    let (submenu, icon) = if workspace {
        (WindowSubmenu::MoveWorkspace, "user-desktop-symbolic")
    } else {
        (WindowSubmenu::Snap, "view-dual-symbolic")
    };
    let button = Button::new();
    button.add_css_class("orion-menu-item");
    button.set_child(Some(&item_content(
        window_submenu_label(menu.language, submenu),
        icon,
        true,
    )));
    let (clicked_menu, clicked_button) = (menu.clone(), button.clone());
    button.connect_clicked(move |_| clicked_menu.show_submenu(&clicked_button, workspace));
    let motion = EventControllerMotion::new();
    let (menu, trigger) = (menu.clone(), button.clone());
    motion.connect_enter(move |_, _, _| menu.show_submenu(&trigger, workspace));
    button.add_controller(motion);
    button
}

fn item_content(text: &str, icon_name: &str, chevron: bool) -> Box {
    let content = Box::new(Orientation::Horizontal, 8);
    let icon = Image::from_icon_name(icon_name);
    icon.add_css_class("orion-menu-icon");
    icon.set_pixel_size(16);
    content.append(&icon);
    let label = Label::new(Some(text));
    label.set_xalign(0.0);
    label.set_hexpand(true);
    content.append(&label);
    if chevron {
        let arrow = Image::from_icon_name("pan-end-symbolic");
        arrow.add_css_class("orion-menu-chevron");
        arrow.set_pixel_size(12);
        content.append(&arrow);
    }
    content
}

fn action_icon(action: WindowAction, state: ActiveWindowState) -> &'static str {
    match action {
        WindowAction::ToggleFloat if state.floating => "view-grid-symbolic",
        WindowAction::ToggleFloat => "focus-windows-symbolic",
        WindowAction::SnapUp => "go-up-symbolic",
        WindowAction::SnapDown => "go-down-symbolic",
        WindowAction::SnapLeft | WindowAction::MovePrevWorkspace => "go-previous-symbolic",
        WindowAction::SnapRight => "go-next-symbolic",
        WindowAction::Center => "format-justify-center-symbolic",
        WindowAction::Fullscreen if state.fullscreen => "view-restore-symbolic",
        WindowAction::Fullscreen => "view-fullscreen-symbolic",
        WindowAction::TogglePin => "view-pin-symbolic",
        WindowAction::Hide | WindowAction::Unhide if state.hidden => "view-reveal-symbolic",
        WindowAction::Hide | WindowAction::Unhide => "view-conceal-symbolic",
        WindowAction::MoveNextWorkspace => "go-next-symbolic",
        WindowAction::Close => "window-close-symbolic",
    }
}
