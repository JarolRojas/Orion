use crate::core::expose::{ExposeThumbnail, ExposeWindow};
use crate::core::expose_layout::ExposeSlot;
use crate::core::i18n::{expose_label, ExposeKey, Language};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    gdk, Align, Box, Button, ContentFit, Image, Label, Orientation, Overflow, Overlay, Picture,
};

pub struct CardWidget {
    pub root: Overlay,
    button: Button,
    picture: Picture,
    fallback: Box,
}

pub fn build_card(
    win: &ExposeWindow,
    slot: &ExposeSlot,
    selected: bool,
    language: Language,
    on_activate: impl Fn() + 'static,
    on_close: impl Fn() + 'static,
) -> CardWidget {
    let root = Overlay::new();
    root.add_css_class("orion-expose-tile-wrap");
    root.set_size_request(slot.width, slot.height);

    let button = Button::new();
    button.add_css_class("orion-expose-tile");
    button.set_hexpand(true);
    button.set_vexpand(true);
    button.connect_clicked(move |_| on_activate());
    root.set_child(Some(&button));

    let preview = Box::new(Orientation::Vertical, 0);
    preview.add_css_class("orion-expose-preview");
    preview.set_overflow(Overflow::Hidden);
    let picture = Picture::new();
    picture.set_content_fit(ContentFit::Contain);
    picture.set_can_shrink(true);
    picture.set_hexpand(true);
    picture.set_vexpand(true);
    picture.set_visible(false);
    preview.append(&picture);

    let icon_name = resolve_icon_name(&win.class);
    let fallback = Box::new(Orientation::Vertical, 12);
    fallback.add_css_class("orion-expose-fallback");
    fallback.set_valign(Align::Center);
    fallback.set_halign(Align::Center);
    fallback.set_hexpand(true);
    fallback.set_vexpand(true);
    let fallback_icon = Image::from_icon_name(&icon_name);
    fallback_icon.set_pixel_size(64);
    fallback.append(&fallback_icon);
    let fallback_title = Label::new(Some(&win.title));
    fallback_title.add_css_class("orion-expose-fallback-title");
    fallback_title.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    fallback_title.set_max_width_chars(24);
    fallback.append(&fallback_title);
    preview.append(&fallback);
    button.set_child(Some(&preview));

    let title = Label::new(Some(&win.title));
    title.add_css_class("orion-expose-title-pill");
    title.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    title.set_max_width_chars(32);
    title.set_halign(Align::Center);
    title.set_valign(Align::End);
    title.set_margin_bottom(52);
    title.set_can_target(false);
    root.add_overlay(&title);

    let badge = Box::new(Orientation::Horizontal, 0);
    badge.add_css_class("orion-expose-badge");
    badge.set_halign(Align::Center);
    badge.set_valign(Align::End);
    badge.set_margin_bottom(8);
    badge.set_can_target(false);
    let badge_icon = Image::from_icon_name(&icon_name);
    badge_icon.set_pixel_size(28);
    badge.append(&badge_icon);
    root.add_overlay(&badge);

    let close = Button::new();
    close.add_css_class("orion-expose-close");
    close.set_halign(Align::End);
    close.set_valign(Align::Start);
    close.set_child(Some(&Image::from_icon_name("window-close-symbolic")));
    close.set_tooltip_text(Some(expose_label(language, ExposeKey::CloseWindow)));
    close.connect_clicked(move |_| on_close());
    root.add_overlay(&close);

    let card = CardWidget {
        root,
        button,
        picture,
        fallback,
    };
    card.set_selected(selected);
    card
}

impl CardWidget {
    pub fn set_selected(&self, selected: bool) {
        if selected {
            self.button.add_css_class("orion-expose-tile-selected");
        } else {
            self.button.remove_css_class("orion-expose-tile-selected");
        }
    }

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
        self.button.add_css_class("orion-expose-tile-loaded");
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
