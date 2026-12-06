use super::card::build_card;
use super::input::{activate_window, close_window};
use super::{upgrade, Inner};
use crate::core::expose::{grid_columns, ExposeWindow};
use crate::core::i18n::{expose_label, ExposeKey};
use gtk4::prelude::*;
use gtk4::{Button, Label};
use std::rc::Rc;

pub(super) fn current_windows(inner: &Inner) -> Vec<ExposeWindow> {
    let context = inner.context.borrow();
    if inner.hidden.get() {
        context.hidden.clone()
    } else {
        context.windows.clone()
    }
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
    set_selected(&inner.windows_tab, !inner.hidden.get());
    set_selected(&inner.hidden_tab, inner.hidden.get());
    while let Some(child) = inner.grid.first_child() {
        inner.grid.remove(&child);
    }
    inner.cards.borrow_mut().clear();
    if windows.is_empty() {
        let key = if inner.hidden.get() {
            ExposeKey::EmptyHidden
        } else {
            ExposeKey::EmptyWindows
        };
        let empty = Label::new(Some(expose_label(inner.language, key)));
        empty.add_css_class("orion-expose-empty");
        inner.grid.attach(&empty, 0, 0, 1, 1);
        return;
    }
    inner
        .selected
        .set(inner.selected.get().min(windows.len() - 1));
    let columns = grid_columns(windows.len());
    for (index, win) in windows.iter().enumerate() {
        let weak = Rc::downgrade(inner);
        let address = win.address.clone();
        let activate = move || upgrade(&weak, |inner| activate_window(&inner, &address));
        let weak = Rc::downgrade(inner);
        let address = win.address.clone();
        let close = move || upgrade(&weak, |inner| close_window(&inner, &address));
        let card = build_card(
            win,
            index == inner.selected.get(),
            inner.language,
            activate,
            close,
        );
        if let Some(thumb) = inner.thumbnails.borrow().get(&win.address) {
            card.apply_thumbnail(thumb);
        }
        inner.grid.attach(
            &card.root,
            (index % columns) as i32,
            (index / columns) as i32,
            1,
            1,
        );
        inner.cards.borrow_mut().insert(win.address.clone(), card);
    }
}

fn set_selected(button: &Button, selected: bool) {
    if selected {
        button.add_css_class("selected");
    } else {
        button.remove_css_class("selected");
    }
}
