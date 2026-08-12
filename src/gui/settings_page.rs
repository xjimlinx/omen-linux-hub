//! Settings page — appearance, language, diagnostics, about.

use gtk::prelude::*;
use gtk::{Align, DropDown, Label, Orientation};

use crate::{capabilities, info};

pub fn build() -> gtk::Widget {
    let root = gtk::Box::new(Orientation::Vertical, 20);
    root.set_margin_top(28);
    root.set_margin_bottom(28);
    root.set_margin_start(36);
    root.set_margin_end(36);

    let title = Label::new(Some("设置"));
    title.add_css_class("title-1");
    title.set_xalign(0.0);
    root.append(&title);

    // ── Appearance ──
    let card = gtk::Box::new(Orientation::Vertical, 12);
    card.add_css_class("card");

    let appear = Label::new(Some("外观"));
    appear.add_css_class("title-4");
    appear.set_xalign(0.0);
    card.append(&appear);

    // Theme
    let theme_row = gtk::Box::new(Orientation::Horizontal, 16);
    let theme_lbl = Label::new(Some("主题"));
    theme_lbl.set_width_request(120);
    theme_lbl.set_xalign(0.0);
    theme_row.append(&theme_lbl);

    let theme_dd = DropDown::from_strings(&["深色", "浅色", "跟随系统"]);
    theme_dd.set_selected(0);
    theme_dd.connect_selected_notify(|dd| {
        let idx = dd.selected();
        // 0=dark, 1=light, 2=system
        if let Some(settings) = gtk::Settings::default() {
            let dark = match idx {
                0 => true,
                1 => false,
                _ => true,
            };
            settings.set_gtk_application_prefer_dark_theme(dark);
        }
    });
    theme_row.append(&theme_dd);
    card.append(&theme_row);

    // Language
    let lang_row = gtk::Box::new(Orientation::Horizontal, 16);
    let lang_lbl = Label::new(Some("语言"));
    lang_lbl.set_width_request(120);
    lang_lbl.set_xalign(0.0);
    lang_row.append(&lang_lbl);

    let lang_dd = DropDown::from_strings(&["中文", "English", "Türkçe"]);
    lang_dd.set_selected(0);
    lang_row.append(&lang_dd);
    card.append(&lang_row);

    root.append(&card);

    // ── Diagnostics ──
    let diag_card = gtk::Box::new(Orientation::Vertical, 12);
    diag_card.add_css_class("card");

    let diag = Label::new(Some("诊断与信息"));
    diag.add_css_class("title-4");
    diag.set_xalign(0.0);
    diag_card.append(&diag);

    let caps = capabilities::detect();
    let info_label = Label::new(Some(&format!(
        "机型：{} ({})\n家族：{} ({})\nMUX：{}\nEC 风扇控制：{}\nWMI 风扇控制：{}\nGPU 加速：{}\nCPU 降压：{}\n4 区 RGB：{}\n逐键 RGB：{}",
        caps.model_name,
        caps.product_id,
        caps.family,
        caps.model_year,
        yes_no(caps.has_mux_switch),
        yes_no(caps.supports_fan_control_ec),
        yes_no(caps.supports_fan_control_wmi),
        yes_no(caps.supports_gpu_power_boost),
        yes_no(caps.supports_undervolt),
        yes_no(caps.has_four_zone_rgb),
        yes_no(caps.has_per_key_rgb),
    )));
    info_label.set_xalign(0.0);
    info_label.set_halign(Align::Start);
    info_label.set_selectable(true);
    diag_card.append(&info_label);

    root.append(&diag_card);

    // ── About ──
    let about_card = gtk::Box::new(Orientation::Vertical, 12);
    about_card.add_css_class("card");

    let about = Label::new(Some("关于"));
    about.add_css_class("title-4");
    about.set_xalign(0.0);
    about_card.append(&about);

    let sys = info::gather();
    let version = env!("CARGO_PKG_VERSION");
    let about_label = Label::new(None);
    about_label.set_markup(&format!(
        "<span font_weight='bold' size='large'>Omen Linux Hub</span> <span foreground='#94a3b8'>v{version}</span>\n\
         <span foreground='#94a3b8'>HP OMEN 笔记本 Linux 控制工具</span>\n\n\
         <span font_weight='bold'>作者</span>\n\
         原作者：yunusemreyl（OmenCtl）\n\
         Rust 重写：xjimlinx\n\n\
         <span font_weight='bold'>系统</span>\n\
         OS：{}\n\
         内核：{}\n\n\
         <span font_weight='bold'>许可</span>\n\
         GPL-3.0-or-later"
        , sys.os, sys.kernel
    ));
    about_label.set_xalign(0.0);
    about_label.set_halign(Align::Start);
    about_label.set_selectable(true);
    about_card.append(&about_label);

    root.append(&about_card);

    root.upcast()
}

fn yes_no(b: bool) -> &'static str {
    if b { "是" } else { "否" }
}
