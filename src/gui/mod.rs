//! GTK4 GUI — full port of the Python OmenCtl interface.
//!
//! Layout: a floating sidebar (navigation) + a content stack with one
//! page per module (dashboard, fan, power, lighting, keyboard, mux,
//! settings, app profiles).

mod app;
mod app_profiles;
mod circular_gauge;
mod dashboard;
mod fan_page;
mod keyboard_page;
mod lighting_page;
mod mux_page;
mod power_page;
mod settings_page;
mod theme;
mod tray;

use std::cell::RefCell;

use gtk::prelude::*;
use gtk::Application;

thread_local! {
    static WINDOW: RefCell<Option<gtk::ApplicationWindow>> = RefCell::new(None);
}

pub fn run() {
    let app = Application::builder()
        .application_id("com.omenlinuxhub.gui")
        .build();
    app.connect_activate(|app| {
        theme::apply();
        let win_exists = WINDOW.with(|w| w.borrow().is_some());
        if win_exists {
            // Reopening (e.g. from the tray) presents the hidden window
            WINDOW.with(|w| {
                if let Some(win) = w.borrow().as_ref() {
                    win.present();
                }
            });
        } else {
            let win = app::build_ui(app);
            WINDOW.with(|w| {
                *w.borrow_mut() = Some(win);
            });
        }
    });
    let _ = app.run();
}

/// Helper: dispatch a D-Bus fan mode change and log the result.
pub(crate) fn set_fan(mode: &str) {
    match crate::dbus::fan_set_mode(mode) {
        Some(resp) => eprintln!("fan {mode}: {resp}"),
        None => eprintln!("fan {mode}: daemon unavailable"),
    }
}

/// Highlight only the active button in a group (suggested-action = accent).
/// Callers pass the full button list and the index of the active one.
pub(crate) fn highlight_only(buttons: &[gtk::Button], active: usize) {
    for (i, btn) in buttons.iter().enumerate() {
        if i == active {
            btn.add_css_class("suggested-action");
        } else {
            btn.remove_css_class("suggested-action");
        }
    }
}

/// Helper: dispatch a D-Bus power profile change and log the result.
pub(crate) fn set_power(profile: &str) {
    match crate::dbus::power_set_profile(profile) {
        Some(resp) => eprintln!("power {profile}: {resp}"),
        None => eprintln!("power {profile}: daemon unavailable"),
    }
}


