pub mod expose;
pub mod osd;
pub mod theme_loader;
pub mod window_menu;

use crate::core::events::{ShellAction, ShellEvent};
use crate::core::i18n::Language;
use crate::ui::expose::ExposeOverlay;
use crate::ui::osd::OsdWindow;
use crate::ui::theme_loader::ThemeLoader;
use crate::ui::window_menu::WindowMenuPopup;
use async_channel::{Receiver, Sender};
use gtk4::gdk::Display;
use gtk4::gio::{self, ApplicationHoldGuard};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Application, STYLE_PROVIDER_PRIORITY_USER};
use std::cell::RefCell;
use std::rc::Rc;

pub fn run_ui(
    events_rx: Receiver<ShellEvent>,
    actions_tx: Sender<ShellAction>,
    language: Language,
    windowed: bool,
) {
    let application = Application::builder()
        .application_id("com.orion.Shell")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    let hold_guard: Rc<RefCell<Option<ApplicationHoldGuard>>> = Rc::new(RefCell::new(None));

    application.connect_activate(move |application| {
        if hold_guard.borrow().is_some() {
            return;
        }
        let theme = match ThemeLoader::new() {
            Ok(theme) => Rc::new(theme),
            Err(error) => {
                tracing::error!(%error, "Could not load Orion styles");
                application.quit();
                return;
            }
        };
        if let Some(display) = Display::default() {
            gtk4::style_context_add_provider_for_display(
                &display,
                theme.provider(),
                STYLE_PROVIDER_PRIORITY_USER,
            );
        }

        let osd = Rc::new(OsdWindow::new(application, windowed));
        let menu = WindowMenuPopup::new(application, actions_tx.clone(), language, windowed);
        let expose = ExposeOverlay::new(application, actions_tx.clone(), language, windowed);
        *hold_guard.borrow_mut() = Some(application.hold());
        let receiver = events_rx.clone();
        let application = application.clone();
        glib::spawn_future_local(async move {
            while let Ok(event) = receiver.recv().await {
                match event {
                    ShellEvent::Toast(toast) => osd.show_toast(&toast),
                    ShellEvent::ToggleWindowMenu(context) => {
                        expose.hide();
                        menu.toggle(context);
                    }
                    ShellEvent::CloseWindowMenu => menu.hide(),
                    ShellEvent::ToggleExpose(context) => {
                        menu.hide();
                        expose.toggle(context);
                    }
                    ShellEvent::ExposeThumbnailReady(thumb) => expose.apply_thumbnail(thumb),
                    ShellEvent::CloseExpose => expose.hide(),
                    ShellEvent::ReloadCss => {
                        if let Err(error) = theme.reload() {
                            tracing::error!(%error, "Could not reload Orion styles");
                        }
                    }
                    ShellEvent::Quit => {
                        application.quit();
                        break;
                    }
                }
            }
        });
    });
    let _ = application.run();
}
