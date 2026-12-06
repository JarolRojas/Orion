mod card;
mod input;
mod render;

use crate::core::events::ShellAction;
use crate::core::expose::{ExposeContext, ExposeThumbnail};
use crate::core::i18n::Language;
use async_channel::Sender;
use card::CardWidget;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box, Button, GestureClick, Grid, Orientation, Overlay,
    ScrolledWindow,
};
use gtk4_layer_shell::{KeyboardMode, Layer, LayerShell};
use render::{current_windows, render_inner};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

pub struct ExposeOverlay {
    inner: Rc<Inner>,
}

struct Inner {
    window: ApplicationWindow,
    actions: Sender<ShellAction>,
    language: Language,
    context: RefCell<ExposeContext>,
    thumbnails: RefCell<HashMap<String, ExposeThumbnail>>,
    cards: RefCell<HashMap<String, CardWidget>>,
    grid: Grid,
    windows_tab: Button,
    hidden_tab: Button,
    hidden: Cell<bool>,
    selected: Cell<usize>,
}

impl ExposeOverlay {
    pub fn new(
        application: &Application,
        actions: Sender<ShellAction>,
        language: Language,
        windowed: bool,
    ) -> Self {
        let window = ApplicationWindow::builder()
            .application(application)
            .build();
        window.add_css_class("orion-expose");
        window.add_css_class("background");
        if !windowed {
            window.init_layer_shell();
            window.set_namespace(Some("orion-expose"));
            window.set_layer(Layer::Overlay);
            window.set_keyboard_mode(KeyboardMode::Exclusive);
            for (edge, anchor) in [
                (gtk4_layer_shell::Edge::Left, true),
                (gtk4_layer_shell::Edge::Right, true),
                (gtk4_layer_shell::Edge::Top, true),
                (gtk4_layer_shell::Edge::Bottom, true),
            ] {
                window.set_anchor(edge, anchor);
            }
        } else {
            window.set_default_size(1080, 680);
        }

        let root = Overlay::new();
        let backdrop = Box::new(Orientation::Vertical, 0);
        backdrop.add_css_class("orion-expose-backdrop");
        root.set_child(Some(&backdrop));
        let panel = Box::new(Orientation::Vertical, 16);
        panel.add_css_class("orion-expose-panel");
        panel.set_halign(gtk4::Align::Center);
        panel.set_valign(gtk4::Align::Center);
        root.add_overlay(&panel);
        window.set_child(Some(&root));

        let tabs = Box::new(Orientation::Horizontal, 4);
        tabs.add_css_class("orion-expose-tabs");
        tabs.set_halign(gtk4::Align::Center);
        let windows_tab = Button::new();
        let hidden_tab = Button::new();
        windows_tab.add_css_class("orion-numeric");
        hidden_tab.add_css_class("orion-numeric");
        tabs.append(&windows_tab);
        tabs.append(&hidden_tab);
        panel.append(&tabs);

        let scroll = ScrolledWindow::new();
        scroll.add_css_class("orion-expose-scroll");
        scroll.set_vexpand(true);
        scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
        scroll.set_propagate_natural_width(true);
        scroll.set_propagate_natural_height(true);
        scroll.set_max_content_height(720);
        let grid = Grid::new();
        grid.add_css_class("orion-expose-grid");
        grid.set_halign(gtk4::Align::Center);
        grid.set_column_spacing(18);
        grid.set_row_spacing(18);
        scroll.set_child(Some(&grid));
        panel.append(&scroll);

        let inner = Rc::new(Inner {
            window,
            actions,
            language,
            context: RefCell::new(ExposeContext::default()),
            thumbnails: RefCell::new(HashMap::new()),
            cards: RefCell::new(HashMap::new()),
            grid,
            windows_tab,
            hidden_tab,
            hidden: Cell::new(false),
            selected: Cell::new(0),
        });
        let overlay = Self { inner };
        overlay.wire(backdrop);
        render_inner(&overlay.inner);
        overlay
    }

    pub fn toggle(&self, context: ExposeContext) {
        if self.inner.window.is_visible() {
            self.hide();
            return;
        }
        self.inner
            .hidden
            .set(context.windows.is_empty() && !context.hidden.is_empty());
        self.inner.selected.set(0);
        self.inner.thumbnails.borrow_mut().clear();
        *self.inner.context.borrow_mut() = context;
        render_inner(&self.inner);
        self.inner.window.present();
        let addresses = self
            .inner
            .context
            .borrow()
            .windows
            .iter()
            .chain(self.inner.context.borrow().hidden.iter())
            .map(|win| win.address.clone())
            .collect();
        send(&self.inner.actions, ShellAction::ExposeCapture(addresses));
    }

    pub fn apply_thumbnail(&self, thumb: ExposeThumbnail) {
        if let Some(card) = self.inner.cards.borrow().get(&thumb.address) {
            card.apply_thumbnail(&thumb);
        }
        self.inner
            .thumbnails
            .borrow_mut()
            .insert(thumb.address.clone(), thumb);
    }

    pub fn hide(&self) {
        hide_inner(Rc::clone(&self.inner));
    }

    fn wire(&self, backdrop: Box) {
        let weak = Rc::downgrade(&self.inner);
        let click = GestureClick::new();
        click.connect_released(move |_, _, _, _| upgrade(&weak, hide_inner));
        backdrop.add_controller(click);
        for (button, hidden) in [
            (&self.inner.windows_tab, false),
            (&self.inner.hidden_tab, true),
        ] {
            let weak = Rc::downgrade(&self.inner);
            button.connect_clicked(move |_| {
                upgrade(&weak, move |inner| {
                    inner.hidden.set(hidden);
                    inner.selected.set(0);
                    render_inner(&inner);
                })
            });
        }
        self.inner
            .window
            .add_controller(input::controller(&self.inner));
        let weak = Rc::downgrade(&self.inner);
        self.inner.window.connect_close_request(move |_| {
            upgrade(&weak, hide_inner);
            glib::Propagation::Stop
        });
    }
}

fn upgrade(weak: &Weak<Inner>, f: impl FnOnce(Rc<Inner>)) {
    if let Some(inner) = weak.upgrade() {
        f(inner);
    }
}

fn send(actions: &Sender<ShellAction>, action: ShellAction) {
    if let Err(error) = actions.try_send(action) {
        tracing::error!(%error, "Could not send expose action");
    }
}

fn hide_inner(inner: Rc<Inner>) {
    inner.window.set_visible(false);
    send(&inner.actions, ShellAction::ExposeCapture(Vec::new()));
}
