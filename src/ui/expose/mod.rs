mod card;
mod input;
mod render;

use crate::core::events::ShellAction;
use crate::core::expose::{ExposeContext, ExposeThumbnail};
use crate::core::expose_layout::ExposeSlot;
use crate::core::i18n::Language;
use async_channel::Sender;
use card::CardWidget;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box, Button, Fixed, GestureClick, Orientation, Overlay,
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
    windowed: bool,
    context: RefCell<ExposeContext>,
    thumbnails: RefCell<HashMap<String, ExposeThumbnail>>,
    cards: RefCell<HashMap<String, CardWidget>>,
    slots: RefCell<Vec<ExposeSlot>>,
    canvas: Fixed,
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
            for edge in [
                gtk4_layer_shell::Edge::Left,
                gtk4_layer_shell::Edge::Right,
                gtk4_layer_shell::Edge::Top,
                gtk4_layer_shell::Edge::Bottom,
            ] {
                window.set_anchor(edge, true);
            }
        } else {
            window.set_default_size(render::WINDOWED_SIZE.0, render::WINDOWED_SIZE.1);
        }

        let root = Overlay::new();
        let backdrop = Box::new(Orientation::Vertical, 0);
        backdrop.add_css_class("orion-expose-backdrop");
        root.set_child(Some(&backdrop));
        let canvas = Fixed::new();
        canvas.add_css_class("orion-expose-canvas");
        canvas.set_hexpand(true);
        canvas.set_vexpand(true);
        root.add_overlay(&canvas);
        let tabs = Box::new(Orientation::Horizontal, 4);
        tabs.add_css_class("orion-expose-tabs");
        tabs.set_halign(gtk4::Align::Center);
        tabs.set_valign(gtk4::Align::Start);
        tabs.set_margin_top(16);
        let windows_tab = Button::new();
        let hidden_tab = Button::new();
        windows_tab.add_css_class("orion-numeric");
        hidden_tab.add_css_class("orion-numeric");
        tabs.append(&windows_tab);
        tabs.append(&hidden_tab);
        root.add_overlay(&tabs);
        window.set_child(Some(&root));

        let inner = Rc::new(Inner {
            window,
            actions,
            language,
            windowed,
            context: RefCell::new(ExposeContext::default()),
            thumbnails: RefCell::new(HashMap::new()),
            cards: RefCell::new(HashMap::new()),
            slots: RefCell::new(Vec::new()),
            canvas,
            windows_tab,
            hidden_tab,
            hidden: Cell::new(false),
            selected: Cell::new(0),
        });
        let overlay = Self { inner };
        overlay.wire(&backdrop);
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

    fn wire(&self, backdrop: &Box) {
        // The canvas covers the backdrop, so empty-space clicks land on both.
        // Tiles and buttons claim their own presses before these gestures run.
        for target in [
            backdrop.upcast_ref::<gtk4::Widget>(),
            self.inner.canvas.upcast_ref(),
        ] {
            let weak = Rc::downgrade(&self.inner);
            let click = GestureClick::new();
            click.connect_released(move |_, _, _, _| upgrade(&weak, hide_inner));
            target.add_controller(click);
        }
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
