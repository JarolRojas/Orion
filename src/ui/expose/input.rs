use super::render::select;
use super::{current_windows, hide_inner, render_inner, send, upgrade, Inner};
use crate::core::events::ShellAction;
use crate::core::expose_layout::slot_next_index;
use gtk4::{gdk, glib, EventControllerKey};
use std::rc::{Rc, Weak};

pub(super) fn controller(inner: &Rc<Inner>) -> EventControllerKey {
    let weak = Rc::downgrade(inner);
    let keys = EventControllerKey::new();
    keys.connect_key_pressed(move |_, key, _, state| {
        handle_key(&weak, key, state);
        glib::Propagation::Stop
    });
    keys
}

pub(super) fn activate_window(inner: &Rc<Inner>, address: &str) {
    hide_inner(inner.clone());
    send(
        &inner.actions,
        ShellAction::ExposeActivate {
            address: address.to_owned(),
            hidden: inner.hidden.get(),
        },
    );
}

pub(super) fn close_window(inner: &Rc<Inner>, address: &str) {
    send(
        &inner.actions,
        ShellAction::ExposeClose {
            address: address.to_owned(),
        },
    );
    inner
        .context
        .borrow_mut()
        .windows
        .retain(|win| win.address != address);
    inner
        .context
        .borrow_mut()
        .hidden
        .retain(|win| win.address != address);
    inner.cards.borrow_mut().remove(address);
    inner.selected.set(0);
    render_inner(inner);
}

fn handle_key(weak: &Weak<Inner>, key: gdk::Key, state: gdk::ModifierType) {
    use gdk::Key;
    if matches!(key, Key::Escape)
        || (matches!(key, Key::Tab | Key::ISO_Left_Tab)
            && state.contains(gdk::ModifierType::SUPER_MASK))
    {
        upgrade(weak, hide_inner);
    } else if matches!(key, Key::Tab | Key::ISO_Left_Tab) {
        upgrade(weak, |inner| {
            inner.hidden.set(!inner.hidden.get());
            inner.selected.set(0);
            render_inner(&inner);
        });
    } else if matches!(key, Key::Left | Key::Right | Key::Up | Key::Down) {
        upgrade(weak, |inner| move_selection(&inner, key));
    } else if matches!(key, Key::Return | Key::KP_Enter | Key::space) {
        upgrade(weak, |inner| {
            let windows = current_windows(&inner);
            if let Some(win) = windows.get(inner.selected.get()) {
                let address = win.address.clone();
                activate_window(&inner, &address);
            }
        });
    }
}

fn move_selection(inner: &Rc<Inner>, key: gdk::Key) {
    let (dx, dy) = match key {
        gdk::Key::Left => (-1, 0),
        gdk::Key::Right => (1, 0),
        gdk::Key::Up => (0, -1),
        gdk::Key::Down => (0, 1),
        _ => (0, 0),
    };
    let next = slot_next_index(&inner.slots.borrow(), inner.selected.get(), dx, dy);
    select(inner, next);
}
