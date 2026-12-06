use crate::core::events::ToastMessage;
use gtk4::glib::{self, SourceId};
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Box as GtkBox, Image, Label, Orientation};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

const DEFAULT_ICON: &str = "dialog-information-symbolic";

pub struct OsdWindow {
    window: ApplicationWindow,
    icon: Image,
    label: Label,
    hide_source: Rc<RefCell<Option<SourceId>>>,
}

impl OsdWindow {
    pub fn new(application: &Application, windowed: bool) -> Self {
        let window = ApplicationWindow::builder()
            .application(application)
            .decorated(false)
            .resizable(false)
            .build();
        window.add_css_class("orion-osd-window");

        if windowed {
            window.set_title(Some("Orion OSD"));
        } else {
            window.init_layer_shell();
            window.set_namespace(Some("orion-osd"));
            window.set_layer(Layer::Overlay);
            window.set_keyboard_mode(KeyboardMode::None);
            window.set_anchor(Edge::Bottom, true);
            window.set_margin(Edge::Bottom, 40);
        }

        let icon = Image::from_icon_name(DEFAULT_ICON);
        icon.set_pixel_size(20);
        icon.add_css_class("orion-osd-icon");
        let label = Label::new(None);
        label.add_css_class("orion-osd-label");

        let pill = GtkBox::new(Orientation::Horizontal, 8);
        pill.add_css_class("orion-osd-pill");
        pill.append(&icon);
        pill.append(&label);
        window.set_child(Some(&pill));

        Self {
            window,
            icon,
            label,
            hide_source: Rc::new(RefCell::new(None)),
        }
    }

    pub fn show_toast(&self, toast: &ToastMessage) {
        if let Some(source) = self.hide_source.borrow_mut().take() {
            source.remove();
        }

        let icon_name = toast
            .icon
            .as_deref()
            .filter(|name| name.ends_with("-symbolic"))
            .unwrap_or(DEFAULT_ICON);
        self.icon.set_icon_name(Some(icon_name));
        self.label.set_text(&toast.title);
        self.window.present();

        let window = self.window.downgrade();
        let hide_source = Rc::clone(&self.hide_source);
        let source =
            glib::timeout_add_local_once(Duration::from_millis(toast.duration_ms), move || {
                hide_source.borrow_mut().take();
                if let Some(window) = window.upgrade() {
                    window.set_visible(false);
                }
            });
        *self.hide_source.borrow_mut() = Some(source);
    }
}
