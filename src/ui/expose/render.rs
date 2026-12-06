use super::card::build_card;
use super::input::{activate_window, close_window};
use super::{upgrade, Inner};
use crate::core::expose::ExposeWindow;
use crate::core::expose_layout::compute_gnome_layout;
use crate::core::i18n::{expose_label, ExposeKey};
use gtk4::prelude::*;
use gtk4::{Button, Label};
use std::rc::Rc;

pub(super) const WINDOWED_SIZE: (i32, i32) = (1080, 680);

pub(super) fn current_windows(inner: &Inner) -> Vec<ExposeWindow> {
    let context = inner.context.borrow();
    if inner.hidden.get() {
        context.hidden.clone()
    } else {
        context.windows.clone()
    }
}

fn canvas_size(inner: &Inner) -> (i32, i32) {
    if inner.windowed {
        return WINDOWED_SIZE;
    }
    let context = inner.context.borrow();
    (context.monitor_width, context.monitor_height)
}

/// Moves the selection highlight without rebuilding any tile.
pub(super) fn select(inner: &Inner, index: usize) {
    let slots = inner.slots.borrow();
    let cards = inner.cards.borrow();
    for (slot_index, slot) in slots.iter().enumerate() {
        if let Some(card) = cards.get(&slot.address) {
            card.set_selected(slot_index == index);
        }
    }
    inner.selected.set(index);
}

pub(super) fn render_inner(inner: &Rc<Inner>) {
    let windows = current_windows(inner);
    inner.windows_tab.set_label(&format!(
        "{} ({})",
        expose_label(inner.language, ExposeKey::TabWindows),
        inner.context.borrow().windows.len()
    ));
    inner.hidden_tab.set_label(&format!(
        "{} ({})",
        expose_label(inner.language, ExposeKey::TabHidden),
        inner.context.borrow().hidden.len()
    ));
    set_tab_selected(&inner.windows_tab, !inner.hidden.get());
    set_tab_selected(&inner.hidden_tab, inner.hidden.get());
    while let Some(child) = inner.canvas.first_child() {
        inner.canvas.remove(&child);
    }
    inner.cards.borrow_mut().clear();
    inner.slots.borrow_mut().clear();
    let (mon_w, mon_h) = canvas_size(inner);
    if windows.is_empty() {
        let key = if inner.hidden.get() {
            ExposeKey::EmptyHidden
        } else {
            ExposeKey::EmptyWindows
        };
        let empty = Label::new(Some(expose_label(inner.language, key)));
        empty.add_css_class("orion-expose-empty");
        empty.set_size_request(480, -1);
        inner.canvas.put(
            &empty,
            f64::from(mon_w / 2 - 240),
            f64::from(mon_h / 2 - 16),
        );
        return;
    }
    let slots = compute_gnome_layout(&windows, mon_w, mon_h);
    let selected = inner.selected.get().min(windows.len() - 1);
    inner.selected.set(selected);
    for (index, (win, slot)) in windows.iter().zip(&slots).enumerate() {
        let weak = Rc::downgrade(inner);
        let address = win.address.clone();
        let activate = move || upgrade(&weak, |inner| activate_window(&inner, &address));
        let weak = Rc::downgrade(inner);
        let address = win.address.clone();
        let close = move || upgrade(&weak, |inner| close_window(&inner, &address));
        let card = build_card(
            win,
            slot,
            index == selected,
            inner.language,
            activate,
            close,
        );
        if let Some(thumb) = inner.thumbnails.borrow().get(&win.address) {
            card.apply_thumbnail(thumb);
        }
        inner
            .canvas
            .put(&card.root, f64::from(slot.x), f64::from(slot.y));
        inner.cards.borrow_mut().insert(win.address.clone(), card);
    }
    *inner.slots.borrow_mut() = slots;
}

fn set_tab_selected(button: &Button, selected: bool) {
    if selected {
        button.add_css_class("selected");
    } else {
        button.remove_css_class("selected");
    }
}
