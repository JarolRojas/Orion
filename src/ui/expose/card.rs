use crate::core::expose::{ExposeThumbnail, ExposeWindow};
use crate::core::i18n::{expose_label, ExposeKey, Language};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{gdk, Box, Button, ContentFit, Image, Label, Orientation, Overflow, Overlay, Picture};

pub struct CardWidget {
    pub root: Overlay,
    pub button: Button,
    picture: Picture,
    fallback: Box,
}

pub fn build_card(
    win: &ExposeWindow,
    selected: bool,
    language: Language,
    on_activate: impl Fn() + 'static,
    on_close: impl Fn() + 'static,
) -> CardWidget {
    let root = Overlay::new();
    root.add_css_class("orion-expose-card-wrap");
    if selected {
        root.add_css_class("orion-expose-card-selected");
    }

    let button = Button::new();
    button.add_css_class("orion-expose-card");
    button.connect_clicked(move |_| on_activate());
    root.set_child(Some(&button));

    let content = Box::new(Orientation::Vertical, 8);
    let preview = Box::new(Orientation::Vertical, 0);
    preview.add_css_class("orion-expose-preview");
    preview.set_size_request(280, 168);
    preview.set_overflow(Overflow::Hidden);

    let picture = Picture::new();
    picture.set_content_fit(ContentFit::Contain);
    picture.set_hexpand(true);
    picture.set_vexpand(true);
    picture.set_visible(false);
    preview.append(&picture);

    let fallback = Box::new(Orientation::Vertical, 0);
    fallback.add_css_class("orion-expose-fallback");
    fallback.set_valign(gtk4::Align::Center);
    fallback.set_halign(gtk4::Align::Center);
    fallback.set_hexpand(true);
    fallback.set_vexpand(true);
    let icon = Image::from_icon_name(&resolve_icon_name(&win.class));
    icon.set_pixel_size(48);
    fallback.append(&icon);
    preview.append(&fallback);
    content.append(&preview);

    let title = Label::new(Some(&win.title));
    title.add_css_class("orion-expose-title");
    title.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    title.set_max_width_chars(28);
    title.set_tooltip_text(Some(&win.title));
    content.append(&title);
    button.set_child(Some(&content));

    let close = Button::new();
    close.add_css_class("orion-expose-close");
    close.set_halign(gtk4::Align::End);
    close.set_valign(gtk4::Align::Start);
    close.set_child(Some(&Image::from_icon_name("window-close-symbolic")));
    close.set_tooltip_text(Some(expose_label(language, ExposeKey::CloseWindow)));
    close.connect_clicked(move |_| on_close());
    root.add_overlay(&close);

    CardWidget {
        root,
        button,
        picture,
        fallback,
    }
}

impl CardWidget {
    pub fn apply_thumbnail(&self, thumb: &ExposeThumbnail) {
        let bytes = glib::Bytes::from_owned(thumb.pixels.clone());
        let Ok(width) = i32::try_from(thumb.width) else {
            return;
        };
        let Ok(height) = i32::try_from(thumb.height) else {
            return;
        };
        let texture = gdk::MemoryTexture::new(
            width,
            height,
            gdk::MemoryFormat::B8g8r8a8Premultiplied,
            &bytes,
            thumb.stride as usize,
        );
        self.button.add_css_class("orion-expose-card-loaded");
        self.picture.set_paintable(Some(&texture));
        self.picture.set_visible(true);
        self.fallback.set_visible(false);
    }
}

fn resolve_icon_name(class: &str) -> String {
    const FALLBACK: &str = "application-x-executable-symbolic";
    let Some(display) = gdk::Display::default() else {
        return FALLBACK.to_string();
    };
    let name = class.to_lowercase();
    if !name.is_empty() && gtk4::IconTheme::for_display(&display).has_icon(&name) {
        name
    } else {
        FALLBACK.to_string()
    }
}
