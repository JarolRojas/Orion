use crate::core::events::{ActiveWindowState, ShellAction, WindowAction};
use crate::core::i18n::{window_action_label, window_submenu_label, Language, WindowSubmenu};
use async_channel::Sender;
use gtk4::prelude::*;
use gtk4::{glib, Box, Button, EventControllerMotion, Fixed, Image, Label, Orientation, Window};
use std::time::Duration;

#[derive(Clone, Copy)]
pub(super) struct SubmenuOptions {
    pub language: Language,
    pub state: ActiveWindowState,
    pub workspace: bool,
    pub row_offset: f64,
}

pub(super) fn action_button(
    window: &Window,
    sub_card: &Box,
    actions: &Sender<ShellAction>,
    language: Language,
    action: WindowAction,
    state: ActiveWindowState,
    hide_sub_on_enter: bool,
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
        window_action_label(language, action, state),
        action_icon(action, state),
        false,
    )));
    if hide_sub_on_enter {
        let motion = EventControllerMotion::new();
        let submenu = sub_card.clone();
        motion.connect_enter(move |_, _, _| submenu.set_visible(false));
        button.add_controller(motion);
    }
    let window = window.clone();
    let sub_card = sub_card.clone();
    let actions = actions.clone();
    button.connect_clicked(move |_| {
        window.set_visible(false);
        sub_card.set_visible(false);
        let actions = actions.clone();
        glib::timeout_add_local_once(Duration::from_millis(45), move || {
            if let Err(error) = actions.try_send(ShellAction::Window(action)) {
                tracing::error!(%error, "Could not dispatch window action");
            }
        });
    });
    button
}

pub(super) fn submenu_button(
    window: &Window,
    fixed: &Fixed,
    main_card: &Box,
    sub_card: &Box,
    actions: &Sender<ShellAction>,
    options: SubmenuOptions,
) -> Button {
    let (label, icon, entries): (&str, &str, Vec<WindowAction>) = if options.workspace {
        (
            window_submenu_label(options.language, WindowSubmenu::MoveWorkspace),
            "user-desktop-symbolic",
            vec![
                WindowAction::MovePrevWorkspace,
                WindowAction::MoveNextWorkspace,
            ],
        )
    } else {
        (
            window_submenu_label(options.language, WindowSubmenu::Snap),
            "view-dual-symbolic",
            vec![
                WindowAction::SnapUp,
                WindowAction::SnapDown,
                WindowAction::SnapLeft,
                WindowAction::SnapRight,
            ],
        )
    };
    let button = Button::new();
    button.add_css_class("orion-menu-item");
    button.set_child(Some(&item_content(label, icon, true)));
    let window = window.clone();
    let fixed = fixed.clone();
    let main_card = main_card.clone();
    let sub_card = sub_card.clone();
    let actions = actions.clone();
    let show = move || {
        while let Some(child) = sub_card.first_child() {
            sub_card.remove(&child);
        }
        for action in entries.iter().copied() {
            sub_card.append(&action_button(
                &window,
                &sub_card,
                &actions,
                options.language,
                action,
                options.state,
                false,
            ));
        }
        if let Some(pos) = main_card.compute_bounds(&fixed) {
            let sub_x = if pos.x() > 180.0 {
                f64::from(pos.x()) - 168.0
            } else {
                f64::from(pos.x()) + 228.0
            };
            fixed.move_(&sub_card, sub_x, f64::from(pos.y()) + options.row_offset);
        }
        sub_card.set_visible(true);
    };
    let clicked_show = show.clone();
    button.connect_clicked(move |_| clicked_show());
    let motion = EventControllerMotion::new();
    motion.connect_enter(move |_, _, _| show());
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
