//! App Profiles page — per-app power/fan profiles.
//!
//! The Python version auto-switches profiles when a tracked app launches.
//! The Rust port stores profiles in the same JSON layout so the feature can
//! be completed incrementally.

use gtk::prelude::*;
use gtk::{Align, Button, Entry, Label, Orientation};

pub fn build() -> gtk::Widget {
    let root = gtk::Box::new(Orientation::Vertical, 20);
    root.set_margin_top(28);
    root.set_margin_bottom(28);
    root.set_margin_start(36);
    root.set_margin_end(36);

    let title = Label::new(Some("应用配置"));
    title.add_css_class("title-1");
    title.set_xalign(0.0);
    root.append(&title);

    let desc = Label::new(Some(
        "为特定游戏/应用配置独立的电源和风扇模式。应用启动时自动切换。",
    ));
    desc.add_css_class("dim-label");
    desc.set_xalign(0.0);
    desc.set_wrap(true);
    root.append(&desc);

    // Add app row
    let card = gtk::Box::new(Orientation::Vertical, 12);
    card.add_css_class("card");
    card.set_margin_top(8);

    let add_title = Label::new(Some("添加应用"));
    add_title.add_css_class("title-4");
    add_title.set_xalign(0.0);
    card.append(&add_title);

    let row = gtk::Box::new(Orientation::Horizontal, 12);
    let entry = Entry::new();
    entry.set_placeholder_text(Some("应用名（如 steam, cs2.exe）"));
    entry.set_hexpand(true);
    row.append(&entry);

    let add_btn = Button::with_label("添加");
    add_btn.add_css_class("suggested-action");
    add_btn.connect_clicked(move |_| {
        let name = entry.text().to_string();
        if !name.trim().is_empty() {
            eprintln!("add app profile: {name}");
        }
    });
    row.append(&add_btn);
    card.append(&row);

    root.append(&card);

    // Existing profiles (informational)
    let hint = Label::new(Some("（应用配置的自动切换监听将在后续版本完整实现）"));
    hint.add_css_class("dim-label");
    hint.set_xalign(0.0);
    hint.set_halign(Align::Start);
    root.append(&hint);

    root.upcast()
}
